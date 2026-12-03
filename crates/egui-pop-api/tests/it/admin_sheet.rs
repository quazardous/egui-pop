//! A wizard run as a sheet (`Admin::open_sheet_wizard`, `admin.wizard.open`
//! with `"sheet": true`): a window-modal dialog of form steps over the
//! window it was opened from. Its steps, Next greyed while the step is
//! not valid (Enter too), Back, Finish handing the draft to the wizard's
//! command, Escape cancelling (asking first once something was entered),
//! the step said to assistive technology; the window it was opened from
//! blocked, another window not.

use std::sync::{Arc, Mutex};

use egui::accesskit::Role;
use egui::{Key, Modifiers, ViewportId};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_pop_api::admin::model::{FORMAT, Field, FieldKind, Manifest, Wizard};
use egui_pop_api::admin::{self, ADMIN, AdminPlugin, CMD_WIZARD_OPEN};
use egui_pop_api::dialogs::{self, Answer};
use egui_pop_api::windows::{WindowSpec, WindowsPlugin};
use egui_pop_api::{App, Ctx, DefaultPlugins, Plugin, PluginError};
use egui_pop_model::commands::{CommandSpec, Origin};
use egui_pop_model::ids::{CommandId, PluginId};
use egui_pop_test::windows::MultiWindow;
use serde_json::{Value as Json, json};

const MAKE: CommandId = CommandId::from_static("shelf.make");
const ASK: CommandId = CommandId::from_static("shelf.ask");
const FREE: CommandId = CommandId::from_static("shelf.free");

/// What `shelf.make` was given, and what `shelf.free` ran.
type Made = Arc<Mutex<Vec<Json>>>;

struct Shelf(Made);

impl Plugin for Shelf {
    fn id(&self) -> PluginId {
        PluginId::from_static("shelf")
    }

    fn requires(&self) -> Vec<PluginId> {
        vec![PluginId::from_static("egui_pop.admin")]
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let (made, free) = (self.0.clone(), self.0.clone());
        ctx.command(
            CommandSpec::new(MAKE, "Make a shelf", "Shelf"),
            move |call| {
                made.lock().unwrap().push(call.args.clone());
                Ok(Json::Null)
            },
        )?
        .command(
            CommandSpec::new(ASK, "New shelf…", "Shelf").key("Ctrl+D"),
            |call| {
                let a = call.app.service(&ADMIN).ok_or("no admin")?;
                a.open_sheet_wizard(call.app, "shelf", None, Default::default())
            },
        )?
        .command(
            CommandSpec::new(FREE, "Free", "Shelf")
                .key("Ctrl+F")
                .when("!modalOpen"),
            move |_| {
                free.lock().unwrap().push(json!("free"));
                Ok(Json::Null)
            },
        )?;
        let admin = ctx.app().service(&ADMIN).expect("the admin service");
        let field = |key: &str, title: &str, kind| Field::draft("shelf", key, title, kind);
        admin.manifest(
            Manifest::new(FORMAT).wizard(
                Wizard::new("shelf", "New shelf", "shelf.make")
                    .description("A shelf for the photos to come.")
                    .step("name", "Name", |s| {
                        s.field(field("name", "Name", FieldKind::Text).required());
                    })
                    .step("size", "Size", |s| {
                        s.field(
                            field("size", "Size", FieldKind::Choice)
                                .choice(json!("small"), "Small")
                                .choice(json!("large"), "Large")
                                .default_value(json!("small")),
                        );
                    })
                    .args(json!({ "name": "${name}", "size": "${size}" }))
                    .verb("Make the shelf")
                    .no_summary(),
            ),
        );
        Ok(())
    }
}

fn harness(made: &Made) -> Harness<'static, App> {
    let app = App::builder()
        .plugins(DefaultPlugins)
        .plugin(AdminPlugin)
        .plugin(Shelf(made.clone()))
        .build(&egui::Context::default())
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 600.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    h.run();
    h
}

fn open_sheet(h: &mut Harness<'_, App>) -> Json {
    let out = h
        .state_mut()
        .run(
            &CMD_WIZARD_OPEN,
            json!({ "id": "shelf", "sheet": true }),
            Origin::User,
        )
        .now()
        .unwrap()
        .unwrap();
    h.run();
    h.run();
    out
}

fn runs(h: &mut Harness<'_, App>) {
    for _ in 0..3 {
        h.run();
    }
}

#[test]
fn its_steps_go_next_once_valid_and_finish_hands_the_draft_to_its_command() {
    let made = Made::default();
    let mut h = harness(&made);
    let s = open_sheet(&mut h);
    assert_eq!(s["step"], "name");
    assert_eq!(s["count"], 2);
    assert!(s["sheet"].is_u64(), "{s}");
    let handle = h.state().handle().clone();
    // A dialog over the window, not the Settings app.
    assert!(!admin::is_open(&handle));
    assert_eq!(h.query_all_by_role(Role::Dialog).count(), 1);
    egui_pop_test::assert_all_named(&h);
    let d = handle.service(&dialogs::DIALOGS).unwrap();
    assert_eq!(
        d.current().map(|(_, d)| d.title().to_string()).as_deref(),
        Some("New shelf")
    );
    // Said where it stands.
    let said = |h: &Harness<'_, App>| {
        egui_pop_core::a11y::announcements(&h.ctx)
            .iter()
            .map(|a| a.text.clone())
            .collect::<Vec<_>>()
    };
    assert!(
        said(&h).iter().any(|t| t == "Step 1 of 2, Name"),
        "{:?}",
        said(&h)
    );
    // Next is greyed, Enter does nothing, while the name is empty.
    assert!(h.get_by_label("Next").accesskit_node().is_disabled());
    h.key_press(Key::Enter);
    runs(&mut h);
    let a = handle.service(&ADMIN).unwrap();
    assert_eq!(a.wizard_flow().unwrap().at, "name");
    h.get_by_role_and_label(Role::TextInput, "Name").click();
    h.run();
    h.get_by_role_and_label(Role::TextInput, "Name")
        .type_text("Holidays");
    runs(&mut h);
    assert!(!h.get_by_label("Next").accesskit_node().is_disabled());
    h.get_by_label("Next").click();
    runs(&mut h);
    assert_eq!(a.wizard_flow().unwrap().at, "size");
    assert!(
        said(&h).iter().any(|t| t == "Step 2 of 2, Size"),
        "{:?}",
        said(&h)
    );
    // Back, then forward again with Alt+N.
    h.get_by_label("Back").click();
    runs(&mut h);
    assert_eq!(a.wizard_flow().unwrap().at, "name");
    h.key_press_modifiers(Modifiers::ALT, Key::N);
    runs(&mut h);
    assert_eq!(a.wizard_flow().unwrap().at, "size");
    // Finish: the command runs with the draft, the sheet closes.
    h.get_by_label("Make the shelf").click();
    runs(&mut h);
    assert_eq!(
        *made.lock().unwrap(),
        [json!({ "name": "Holidays", "size": "small" })]
    );
    assert!(a.wizard_flow().is_none());
    assert!(d.is_empty(), "{}", d.describe());
    assert_eq!(h.query_all_by_role(Role::Dialog).count(), 0);
}

#[test]
fn escape_cancels_it_and_asks_first_once_something_was_entered() {
    let made = Made::default();
    let mut h = harness(&made);
    open_sheet(&mut h);
    let handle = h.state().handle().clone();
    let a = handle.service(&ADMIN).unwrap();
    let d = handle.service(&dialogs::DIALOGS).unwrap();
    // Nothing entered: Escape ends it at once.
    h.key_press(Key::Escape);
    runs(&mut h);
    assert!(a.wizard_flow().is_none());
    assert!(d.is_empty(), "{}", d.describe());
    // Something entered: Escape asks in front of the sheet.
    open_sheet(&mut h);
    h.get_by_role_and_label(Role::TextInput, "Name").click();
    h.run();
    h.get_by_role_and_label(Role::TextInput, "Name")
        .type_text("Work");
    runs(&mut h);
    // Out of the text field first (Escape there leaves the field).
    h.key_press(Key::Escape);
    runs(&mut h);
    if a.wizard_flow().is_some() && d.len() == 1 {
        h.key_press(Key::Escape);
        runs(&mut h);
    }
    assert!(a.wizard_flow().is_some(), "asked first");
    assert_eq!(d.len(), 2, "the question in front: {}", d.describe());
    assert_eq!(d.describe()["kind"], "confirm");
    d.answer(
        Answer::Accept {
            values: Default::default(),
        },
        Origin::User,
    )
    .unwrap();
    runs(&mut h);
    assert!(a.wizard_flow().is_none());
    assert!(d.is_empty(), "{}", d.describe());
    assert!(made.lock().unwrap().is_empty(), "nothing ran");
}

#[test]
fn another_wizard_is_refused_while_a_sheet_runs_and_the_settings_app_leaves_it() {
    let made = Made::default();
    let mut h = harness(&made);
    open_sheet(&mut h);
    let handle = h.state().handle().clone();
    let a = handle.service(&ADMIN).unwrap();
    let e = a
        .open_sheet_wizard(&handle, "shelf", None, Default::default())
        .unwrap_err();
    assert_eq!(e, "the wizard `shelf` is running");
    // Closing the Settings app does not end it.
    a.close(&handle);
    runs(&mut h);
    assert!(a.wizard_flow().is_some());
}

fn multi(made: &Made) -> MultiWindow {
    let made = made.clone();
    MultiWindow::new(move |ctx| {
        App::builder()
            .plugins(DefaultPlugins)
            .plugin(WindowsPlugin)
            .plugin(AdminPlugin)
            .plugin(Shelf(made.clone()))
            .build(ctx)
            .unwrap()
    })
}

fn key_in(m: &mut MultiWindow, v: ViewportId, key: Key, mods: Modifiers) {
    m.focus(v);
    m.press(v, key, mods);
    if v == ViewportId::ROOT {
        m.root_pass();
    } else {
        m.window_pass(v);
        m.root_pass();
        m.window_pass(v);
    }
}

#[test]
fn it_blocks_the_window_it_was_opened_from_and_no_other() {
    let made = Made::default();
    let mut m = multi(&made);
    for id in ["a", "b"] {
        let name = id.to_uppercase();
        m.app()
            .open_window(WindowSpec::new(id, name.clone()), move |ui, _| {
                ui.label(name.as_str());
            });
    }
    m.root_pass();
    let va = m.app().window_viewport(&"a".into()).unwrap();
    let vb = m.app().window_viewport(&"b".into()).unwrap();
    m.window_pass(va);
    m.window_pass(vb);
    // Ctrl+D in B opens the sheet over B.
    key_in(&mut m, vb, Key::D, Modifiers::COMMAND);
    let d = m.app().service(&dialogs::DIALOGS).unwrap();
    assert!(d.current_in(vb).is_some());
    assert!(d.current_in(va).is_none());
    assert!(d.current_in(ViewportId::ROOT).is_none());
    assert!(egui_pop_core::overlay::modal_windows(m.ctx()).contains(&vb));
    assert!(!egui_pop_core::overlay::modal_windows(m.ctx()).contains(&va));
    // `!modalOpen` refuses in B, runs in A and in the main window.
    key_in(&mut m, vb, Key::F, Modifiers::COMMAND);
    assert!(made.lock().unwrap().is_empty());
    key_in(&mut m, va, Key::F, Modifiers::COMMAND);
    key_in(&mut m, ViewportId::ROOT, Key::F, Modifiers::COMMAND);
    assert_eq!(*made.lock().unwrap(), [json!("free"), json!("free")]);
    // B closing ends the wizard with it.
    let a = m.app().service(&ADMIN).unwrap();
    assert!(a.wizard_flow().is_some());
    m.request_close(vb);
    m.window_pass(vb);
    m.root_pass();
    m.root_pass();
    assert!(d.is_empty());
    assert!(a.wizard_flow().is_none(), "ended with its window");
}
