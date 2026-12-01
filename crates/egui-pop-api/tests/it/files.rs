//! The file chooser: the in-app picker driven by the keyboard (filter,
//! arrows, Enter, a typed path with completion, bookmarks, Escape), its
//! result through a `Pending`, and the `file.choose` and `file.chosen`
//! steps.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use egui::accesskit::{Role, Toggled};
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_pop_api::dialogs::{self, DIALOGS};
use egui_pop_api::files::fs::{DirItem, FileSystem, MemoryFs, Meta, SharedFs};
use egui_pop_api::files::groups::SidecarRule;
use egui_pop_api::files::preview::{
    Body, Handles, PhotoFacts, Preview, PreviewProvider, PreviewRequest, Shown,
};
use egui_pop_api::files::{
    self, CMD_EDIT_PATH, CMD_NEW_FOLDER, CMD_SELECT_ALL, CMD_TOGGLE_SELECTION, Chosen, FILES,
    FileRequest, FilesPlugin, PickerView, STEP_CHOOSE, STEP_CHOSEN,
};
use egui_pop_api::host::Pending;
use egui_pop_api::steps::Before;
use egui_pop_api::{App, Ctx, Plugin, PluginError};
use egui_pop_core::a11y;
use egui_pop_model::commands::Origin;
use egui_pop_model::ids::{OwnerId, PluginId};
use egui_pop_model::values::{Change, Set, Value};
use egui_pop_test::walk::{self, Press};
use serde_json::json;

/// The root as the picker names it: a test's `/top` is `\top` on Windows,
/// rebuilt with its own separator.
const ROOT: &str = std::path::MAIN_SEPARATOR_STR;

/// A path's text as a test writes it, `/` between its parts, is the one
/// the picker reports: Windows puts its own separator where it builds a
/// path, and both name the same file. A trailing separator (a folder in
/// the field) must be there in both.
#[track_caller]
fn assert_path(actual: impl PathText, expected: impl PathText) {
    let (a, e) = (actual.text(), expected.text());
    let ends = |t: &str| t.ends_with(['/', std::path::MAIN_SEPARATOR]);
    assert!(
        Path::new(&a) == Path::new(&e) && ends(&a) == ends(&e),
        "{a:?} is not {e:?}"
    );
}

/// What [`assert_path`] reads a path from.
trait PathText {
    fn text(&self) -> String;
}

impl PathText for &str {
    fn text(&self) -> String {
        (*self).to_string()
    }
}

impl PathText for String {
    fn text(&self) -> String {
        self.clone()
    }
}

impl PathText for serde_json::Value {
    fn text(&self) -> String {
        self.as_str()
            .unwrap_or_else(|| panic!("{self} is not a path"))
            .to_string()
    }
}

impl PathText for PathBuf {
    fn text(&self) -> String {
        self.display().to_string()
    }
}

/// A folder tree of its own per test.
fn tree(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("egui-pop-files-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for d in ["photos/2026", "notes"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    for f in [
        "photos/a.png",
        "photos/b.jpg",
        "photos/c.txt",
        "notes/todo.md",
    ] {
        std::fs::write(root.join(f), b"x").unwrap();
    }
    root
}

/// No folders or volumes of the system's in the side bar: the machine's would
/// add places, and Tab stops.
fn no_system_places(app: App) -> App {
    if let Some(f) = app.handle().service(&FILES) {
        f.set_system_places(Arc::new(Default::default));
    }
    app
}

fn harness(extra: Option<Box<dyn Plugin>>) -> Harness<'static, App> {
    harness_with(App::builder(), extra)
}

fn harness_with(
    b: egui_pop_api::AppBuilder,
    extra: Option<Box<dyn Plugin>>,
) -> Harness<'static, App> {
    let mut b = b.plugin(FilesPlugin::in_app());
    if let Some(p) = extra {
        b = b.boxed(p);
    }
    let app = no_system_places(b.build(&egui::Context::default()).unwrap());
    Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app)
}

/// Frames until the picker has settled: no frame asks for another at once,
/// the open dialog (placed once its size is known) has stopped moving, and
/// the highlighted entry's preview is done. The preview's worker repaints on
/// its own thread's time, and that stacks on the repaints of the frames around
/// it (the opening's, a text cursor's blink), so `Harness::run` and its cap on
/// the steps of one run would fail or not depending on the machine's load.
fn settle(h: &mut Harness<'static, App>) {
    let rect = |h: &Harness<'static, App>| {
        let app = h.state().handle().clone();
        let id = *app.service(&FILES)?.open_ids().first()?;
        let modal = egui::Id::unique(("egui_pop.files", id));
        h.ctx.memory(|m| m.area_rect(modal))
    };
    let mut placed = rect(h);
    for _ in 0..500 {
        let quiet = h.try_run().is_ok();
        let now = rect(h);
        let snapshot = h.state().handle().debug_snapshot();
        let loading = snapshot["files"]["open"][0]["picker"]["preview"]["state"] == "loading";
        if quiet && now == placed && !loading {
            return;
        }
        placed = now;
        if loading {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
    panic!("the picker did not settle");
}

fn choose(h: &mut Harness<'static, App>, request: FileRequest) -> Pending {
    let app = h.state().handle().clone();
    let f = app.service(&FILES).unwrap();
    let p = f.choose(&app, request);
    settle(h);
    p
}

fn result(h: &mut Harness<'static, App>, p: &Pending) -> Result<Chosen, String> {
    for _ in 0..4 {
        settle(h);
        if let Some(r) = p.take() {
            return files::chosen(&r);
        }
    }
    panic!("no result");
}

fn key(h: &mut Harness<'static, App>, key: Key, modifiers: Modifiers) {
    h.key_press_modifiers(modifiers, key);
    settle(h);
}

fn type_in(h: &mut Harness<'static, App>, text: &str) {
    h.get_by_label("Filter, or type a path").type_text(text);
    settle(h);
}

#[test]
fn the_keyboard_filters_enters_and_chooses() {
    let root = tree("keys");
    let mut h = harness(None);
    let p = choose(
        &mut h,
        FileRequest::open("Open an image")
            .directory(&root)
            .filter("Images", &["png", "jpg"]),
    );
    assert!(h.query_by_label("Open an image").is_some());
    assert!(h.query_by_label("photos").is_some());
    // The fuzzy filter, then Enter into the folder.
    type_in(&mut h, "pho");
    assert!(h.query_by_label("notes").is_none());
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert!(h.query_by_label("a.png").is_some());
    assert!(h.query_by_label("c.txt").is_none(), "the filter hides it");
    // Folders first: 2026, a.png, b.jpg; down twice is b.jpg.
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/b.jpg")]))
    );
    // The folder is a recent place now, in the store.
    assert_eq!(files::recent(h.state().handle()), vec![root.join("photos")]);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_typed_path_completes_with_tab_and_backspace_goes_up() {
    let root = tree("typed");
    let mut h = harness(None);
    let p = choose(&mut h, FileRequest::open("Open").directory(&root));
    type_in(&mut h, &format!("{}/no", root.display()));
    key(&mut h, Key::Tab, Modifiers::NONE);
    let id = h.state().handle().service(&FILES).unwrap().open_ids()[0];
    let picker = |h: &Harness<'static, App>| {
        h.state()
            .handle()
            .service(&FILES)
            .unwrap()
            .picker(id)
            .unwrap()
    };
    assert_eq!(picker(&h).text, format!("{}/notes/", root.display()));
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(picker(&h).dir, root.join("notes"));
    // The list's row, and the preview pane's title once it is selected.
    assert!(h.query_all_by_label("todo.md").next().is_some());
    // Backspace in an empty field: the parent folder.
    key(&mut h, Key::Backspace, Modifiers::NONE);
    assert_eq!(picker(&h).dir, root);
    // Escape: the field lets go of the focus, then the picker cancels.
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert!(p.take().is_none());
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert_eq!(result(&mut h, &p), Ok(Chosen::Cancelled));
    let journal = h.state().handle().events_since(0);
    assert!(journal.iter().any(|e| e.name == "file.cancelled"));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn bookmarks_are_kept_and_listed() {
    let root = tree("marks");
    let mut h = harness(None);
    let _p = choose(
        &mut h,
        FileRequest::folder("Folder").directory(root.join("photos")),
    );
    key(&mut h, Key::D, Modifiers::COMMAND);
    assert_eq!(
        files::bookmarks(h.state().handle()),
        vec![root.join("photos")]
    );
    settle(&mut h);
    assert!(h.query_by_label("Remove the bookmark").is_some());
    // The place takes back to the folder from elsewhere.
    key(&mut h, Key::ArrowUp, Modifiers::ALT);
    h.query_all_by_label("photos")
        .find(|n| n.accesskit_node().role() != Role::ListBoxOption)
        .expect("the bookmark's place")
        .click();
    settle(&mut h);
    let f = h.state().handle().service(&FILES).unwrap();
    assert_eq!(f.picker(f.open_ids()[0]).unwrap().dir, root.join("photos"));
    let _ = std::fs::remove_dir_all(root);
}

/// Replaces the chooser and refuses text files.
struct Hooks;

impl Plugin for Hooks {
    fn id(&self) -> PluginId {
        PluginId::from_static("hooks")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        ctx.replace(STEP_CHOOSE, |_, args| {
            let name = args["request"]["file_name"].as_str().unwrap_or("x");
            Ok(json!({ "paths": [format!("/chosen/{name}")] }))
        });
        ctx.before(STEP_CHOSEN, |_, args| {
            let txt = args["paths"][0]
                .as_str()
                .is_some_and(|p| Path::new(p).extension().is_some_and(|e| e == "txt"));
            if txt {
                Before::Veto("no text files".into())
            } else {
                Before::Go
            }
        });
        Ok(())
    }
}

#[test]
fn a_plugin_replaces_the_chooser_and_vetoes_a_choice() {
    let mut h = harness(Some(Box::new(Hooks)));
    let p = choose(&mut h, FileRequest::save("Save", "a.png"));
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![PathBuf::from("/chosen/a.png")]))
    );
    let p = choose(&mut h, FileRequest::save("Save", "a.txt"));
    assert_eq!(result(&mut h, &p), Err("no text files".into()));
}

#[test]
fn an_agent_answers_through_the_bridge() {
    let root = tree("agent");
    // `files.answer` writes: the application offers it to its agent.
    let mut h = harness_with(App::builder().offer_to_agents("files.answer"), None);
    let p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let snap = h.state().handle().debug_snapshot();
    let open = &snap["files"]["open"][0];
    assert_eq!(open["via"], "in_app");
    assert_eq!(open["picker"]["shown"], json!(["notes/", "photos/"]));
    let id = open["id"].as_u64().unwrap();
    let before = h.state().handle().last_event();
    let feedback = h.state_mut().debug_call(
        "files",
        "answer",
        &json!({ "id": id, "paths": [root.join("notes/todo.md")] }),
    );
    assert!(feedback.ok, "{}", feedback.message);
    // The agent's origin goes with the choice: in the result, the step,
    // the bridge's record.
    let r = (0..4)
        .find_map(|_| {
            settle(&mut h);
            p.take()
        })
        .expect("a result");
    assert_eq!(
        files::chosen(&r),
        Ok(Chosen::Paths(vec![root.join("notes/todo.md")]))
    );
    assert_eq!(
        files::chosen_origin(&r),
        Origin::Agent("debug-bridge".into())
    );
    let app = h.state().handle().clone();
    let chosen = app
        .events_since(before)
        .into_iter()
        .find(|e| e.name == "file.chosen")
        .unwrap();
    assert_eq!(chosen.data["args"]["origin"], "agent:debug-bridge");
    let last = app.debug_snapshot()["files"]["last"].clone();
    assert_eq!(
        last.as_array().unwrap().last().unwrap()["by"],
        "agent:debug-bridge"
    );
    // A person's choice says so.
    let p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let id = h.state().handle().service(&FILES).unwrap().open_ids()[0];
    h.state()
        .handle()
        .service(&FILES)
        .unwrap()
        .deliver(id, Some(vec![root.join("notes/todo.md")]))
        .unwrap();
    let r = (0..4)
        .find_map(|_| {
            settle(&mut h);
            p.take()
        })
        .expect("a result");
    assert_eq!(files::chosen_origin(&r), Origin::User);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_click_highlights_a_double_click_chooses() {
    let root = tree("mouse");
    let mut h = harness(None);
    let p = choose(
        &mut h,
        FileRequest::open("Open").directory(root.join("photos")),
    );
    h.get_by_label("b.jpg").click();
    settle(&mut h);
    let f = h.state().handle().service(&FILES).unwrap();
    assert_eq!(f.picker(f.open_ids()[0]).unwrap().highlight, 2);
    double_click(&mut h, "a.png");
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/a.png")]))
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_preview_pane_keeps_the_dialog_s_size() {
    let root = tree("preview-size");
    let mut h = harness(None);
    let app = h.state().handle().clone();
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let id = app.service(&FILES).unwrap().open_ids()[0];
    let modal = egui::Id::unique(("egui_pop.files", id));
    // The dialog's width and a list row's (rows fill the list's width).
    let measure = |h: &mut Harness<'static, App>, on: bool| {
        files::want_preview(&app, on);
        for _ in 0..3 {
            settle(h);
        }
        let dialog = h.ctx.memory(|m| m.area_rect(modal)).unwrap().width();
        let row = h.get_by_label("photos").rect().width();
        (dialog, row)
    };
    let (dialog_on, row_on) = measure(&mut h, true);
    let (dialog_off, row_off) = measure(&mut h, false);
    assert_eq!(dialog_on, dialog_off);
    assert!(
        row_on + files::preview::PANE_WIDTH <= row_off,
        "the list gives the pane its width: {row_on} with it, {row_off} without"
    );
    let _ = std::fs::remove_dir_all(root);
}

const SPLITTER: &str = "Resize the preview";

/// A harness of a size of its own, large enough for the default dialog.
fn sized_harness(size: egui::Vec2) -> Harness<'static, App> {
    let app = App::builder()
        .plugin(FilesPlugin::in_app())
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    Harness::builder()
        .with_size(size)
        .build_ui_state(|ui, app: &mut App| app.show(ui), app)
}

fn large_harness() -> Harness<'static, App> {
    sized_harness(egui::vec2(1280.0, 800.0))
}

/// The dialog of the only choice open, as drawn.
fn dialog(h: &Harness<'static, App>) -> egui::Rect {
    let app = h.state().handle().clone();
    let id = app.service(&FILES).unwrap().open_ids()[0];
    let modal = egui::Id::unique(("egui_pop.files", id));
    h.ctx.memory(|m| m.area_rect(modal)).unwrap()
}

/// Drags from a point by so much, and lets go.
fn drag(h: &mut Harness<'static, App>, from: egui::Pos2, by: egui::Vec2) {
    h.hover_at(from);
    settle(h);
    h.drag_at(from);
    settle(h);
    for i in 1..=4 {
        h.hover_at(from + by * (i as f32 / 4.0));
        settle(h);
    }
    h.drop_at(from + by);
    settle(h);
}

fn pane_value(h: &Harness<'static, App>) -> f64 {
    h.get_by_role_and_label(Role::Splitter, SPLITTER)
        .accesskit_node()
        .numeric_value()
        .unwrap()
}

#[test]
fn a_resized_dialog_is_kept_for_the_next_picker() {
    let root = tree("resize");
    let mut h = large_harness();
    let app = h.state().handle().clone();
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let before = dialog(&h);
    // The right edge: the left one stays.
    drag(
        &mut h,
        egui::pos2(before.right(), before.center().y),
        egui::vec2(100.0, 0.0),
    );
    let wider = dialog(&h);
    assert!(
        (wider.width() - before.width() - 100.0).abs() < 1.5,
        "{wider:?}"
    );
    assert!((wider.left() - before.left()).abs() < 1.5, "{wider:?}");
    // The bottom right corner, both ways.
    drag(
        &mut h,
        wider.max - egui::vec2(2.0, 2.0),
        egui::vec2(-60.0, 40.0),
    );
    let moved = dialog(&h);
    assert!(
        (moved.width() - wider.width() + 60.0).abs() < 1.5,
        "{moved:?}"
    );
    assert!(
        (moved.height() - wider.height() - 40.0).abs() < 1.5,
        "{moved:?}"
    );
    let kept = files::dialog_size(&app);
    assert_ne!(kept, egui::vec2(files::PICKER_WIDTH, files::PICKER_HEIGHT));
    // Another choice opens at that size.
    key(&mut h, Key::Escape, Modifiers::NONE);
    key(&mut h, Key::Escape, Modifiers::NONE);
    for _ in 0..3 {
        settle(&mut h);
    }
    assert!(app.service(&FILES).unwrap().open_ids().is_empty());
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    assert_eq!(dialog(&h).size(), moved.size());
    assert_eq!(files::dialog_size(&app), kept);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_dialog_stops_at_its_least_size_and_at_the_window() {
    let root = tree("resize-limits");
    let mut h = large_harness();
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let at = dialog(&h);
    drag(
        &mut h,
        at.max - egui::vec2(2.0, 2.0),
        egui::vec2(-2000.0, -2000.0),
    );
    let least = dialog(&h);
    assert!(least.width() >= files::PICKER_MIN_SIZE.x, "{least:?}");
    assert!(least.height() >= files::PICKER_MIN_SIZE.y, "{least:?}");
    assert!(least.width() < at.width() && least.height() < at.height());
    drag(
        &mut h,
        least.max - egui::vec2(2.0, 2.0),
        egui::vec2(3000.0, 3000.0),
    );
    let window = h.ctx.content_rect();
    assert!(window.contains_rect(dialog(&h)), "{:?}", dialog(&h));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_window_holds_the_dialog_and_a_size_that_no_longer_fits_is_reset() {
    let root = tree("resize-window");
    let mut h = large_harness();
    let app = h.state().handle().clone();
    files::want_dialog_size(&app, egui::vec2(1100.0, 700.0));
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let big = dialog(&h);
    assert!(big.width() > 1100.0, "{big:?}");
    // The window gets smaller while it is open: held, and the size asked
    // is not forgotten.
    h.set_size(egui::vec2(640.0, 480.0));
    for _ in 0..3 {
        settle(&mut h);
    }
    assert!(
        h.ctx.content_rect().contains_rect(dialog(&h)),
        "{:?}",
        dialog(&h)
    );
    assert_eq!(files::dialog_size(&app), egui::vec2(1100.0, 700.0));
    h.set_size(egui::vec2(1280.0, 800.0));
    for _ in 0..3 {
        settle(&mut h);
    }
    assert_eq!(dialog(&h).size(), big.size());
    // Opening in a window too small for it: back to the default.
    key(&mut h, Key::Escape, Modifiers::NONE);
    key(&mut h, Key::Escape, Modifiers::NONE);
    for _ in 0..3 {
        settle(&mut h);
    }
    h.set_size(egui::vec2(640.0, 480.0));
    settle(&mut h);
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    assert!(
        h.ctx.content_rect().contains_rect(dialog(&h)),
        "{:?}",
        dialog(&h)
    );
    assert_eq!(
        files::dialog_size(&app),
        egui::vec2(files::PICKER_WIDTH, files::PICKER_HEIGHT)
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_splitter_moves_within_its_limits_and_is_kept() {
    let root = tree("splitter");
    let mut h = large_harness();
    let app = h.state().handle().clone();
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    assert_eq!(f64::from(files::preview::PANE_WIDTH), pane_value(&h));
    // To the left, the pane takes the list's width, down to the list's
    // least width.
    let line = h.get_by_role_and_label(Role::Splitter, SPLITTER).rect();
    drag(&mut h, line.center(), egui::vec2(-2000.0, 0.0));
    let widest = pane_value(&h);
    assert!(widest > f64::from(files::preview::PANE_WIDTH));
    assert_eq!(f64::from(files::pane_width(&app)), widest);
    let row = h.get_by_label("photos").rect().width();
    assert!(
        (row - files::LIST_MIN_WIDTH).abs() < 1.0,
        "the list keeps its least width: {row}"
    );
    // To the right, down to the pane's least width.
    let line = h.get_by_role_and_label(Role::Splitter, SPLITTER).rect();
    drag(&mut h, line.center(), egui::vec2(3000.0, 0.0));
    assert_eq!(pane_value(&h), f64::from(files::PANE_MIN_WIDTH));
    // A double click gives the default back.
    let line = h.get_by_role_and_label(Role::Splitter, SPLITTER).rect();
    let pos = line.center();
    {
        let events = &mut h.input_mut().events;
        events.push(egui::Event::PointerMoved(pos));
        for _ in 0..2 {
            for pressed in [true, false] {
                events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
            }
        }
    }
    settle(&mut h);
    assert_eq!(pane_value(&h), f64::from(files::preview::PANE_WIDTH));
    assert_eq!(files::pane_width(&app), files::preview::PANE_WIDTH);
    // Another width is there for the next picker.
    files::want_pane_width(&app, 300.0);
    key(&mut h, Key::Escape, Modifiers::NONE);
    key(&mut h, Key::Escape, Modifiers::NONE);
    for _ in 0..3 {
        settle(&mut h);
    }
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    assert_eq!(pane_value(&h), 300.0);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn tab_reaches_the_splitter_and_the_arrows_move_it() {
    let root = tree("splitter-keys");
    let mut h = large_harness();
    let app = h.state().handle().clone();
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let focused = |h: &Harness<'static, App>| {
        h.get_by_role_and_label(Role::Splitter, SPLITTER)
            .is_focused()
    };
    // From the field, past the places, not through the entries.
    let mut presses = 0;
    while !focused(&h) && presses < 6 {
        key(&mut h, Key::Tab, Modifiers::NONE);
        settle(&mut h);
        presses += 1;
    }
    assert!(focused(&h), "not reached in {presses} presses");
    let start = pane_value(&h);
    key(&mut h, Key::ArrowLeft, Modifiers::NONE);
    let wider = pane_value(&h);
    assert!(wider > start, "left widens the pane after the line");
    key(&mut h, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(pane_value(&h), start);
    key(&mut h, Key::ArrowLeft, Modifiers::SHIFT);
    assert_eq!(pane_value(&h) - start, (wider - start) * 4.0);
    assert_eq!(f64::from(files::pane_width(&app)), pane_value(&h));
    // The list's keys are not taken from it, and it keeps the focus.
    let highlight =
        app.service(&FILES).unwrap().describe()["open"][0]["picker"]["highlight"].clone();
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert!(focused(&h));
    assert_eq!(
        app.service(&FILES).unwrap().describe()["open"][0]["picker"]["highlight"],
        highlight
    );
    // Enter gives the default back, and chooses nothing.
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(pane_value(&h), f64::from(files::preview::PANE_WIDTH));
    assert_eq!(app.service(&FILES).unwrap().open_ids().len(), 1);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_corner_handle_resizes_with_the_arrows() {
    let root = tree("handle-keys");
    let mut h = large_harness();
    let app = h.state().handle().clone();
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let before = files::dialog_size(&app);
    h.get_by_role_and_label(Role::Splitter, "Resize Open")
        .focus();
    settle(&mut h);
    key(&mut h, Key::ArrowRight, Modifiers::NONE);
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    settle(&mut h);
    let after = files::dialog_size(&app);
    assert!(
        after.x > before.x && after.y > before.y,
        "{before:?} {after:?}"
    );
    let value = h
        .get_by_role_and_label(Role::Splitter, "Resize Open")
        .accesskit_node()
        .value();
    assert_eq!(value, Some(format!("{} × {}", after.x, after.y)));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn toggling_the_preview_keeps_a_resized_dialog() {
    let root = tree("resize-preview");
    let mut h = large_harness();
    let app = h.state().handle().clone();
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let at = dialog(&h);
    drag(
        &mut h,
        egui::pos2(at.right(), at.center().y),
        egui::vec2(80.0, 0.0),
    );
    let size = dialog(&h).size();
    key(&mut h, Key::P, Modifiers::ALT);
    settle(&mut h);
    assert!(!files::preview_wanted(&app));
    assert!(
        h.query_by_role_and_label(Role::Splitter, SPLITTER)
            .is_none()
    );
    assert_eq!(dialog(&h).size(), size);
    key(&mut h, Key::P, Modifiers::ALT);
    settle(&mut h);
    assert!(
        h.query_by_role_and_label(Role::Splitter, SPLITTER)
            .is_some()
    );
    assert_eq!(dialog(&h).size(), size);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_list_takes_the_dialog_s_height() {
    let root = tree("resize-height");
    let mut h = large_harness();
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let top = h.get_by_role_and_label(Role::Button, "Open").rect().top();
    let at = dialog(&h);
    assert!(top < at.bottom(), "the buttons are inside");
    drag(
        &mut h,
        egui::pos2(at.center().x, at.bottom()),
        egui::vec2(0.0, 120.0),
    );
    let taller = dialog(&h);
    assert!((taller.height() - at.height() - 120.0).abs() < 1.5);
    // The buttons follow the bottom, inside the frame.
    let button = h.get_by_role_and_label(Role::Button, "Open").rect();
    assert!(
        (button.top() - top - 120.0).abs() < 1.5,
        "{button:?} from {top}"
    );
    assert!(button.bottom() < taller.bottom());
    let _ = std::fs::remove_dir_all(root);
}

/// A double click in one frame (the test kit's helper, which this crate
/// cannot depend on; see docs/upstream.md).
fn double_click(h: &mut Harness<'static, App>, label: &str) {
    let pos = row(h, label).rect().center();
    let events = &mut h.input_mut().events;
    events.push(egui::Event::PointerMoved(pos));
    for _ in 0..2 {
        for pressed in [true, false] {
            events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
    }
    h.step();
}

/// With the dialogs plugin, which asks before replacing a file.
fn saving_harness(fs: Option<files::fs::SharedFs>) -> Harness<'static, App> {
    let mut files = FilesPlugin::in_app();
    if let Some(fs) = fs {
        files = files.file_system(fs);
    }
    let app = App::builder()
        .plugin(dialogs::DialogsPlugin)
        .plugin(files)
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app)
}

/// The field's text.
fn field(h: &Harness<'static, App>) -> String {
    let snapshot = h.state().handle().debug_snapshot();
    snapshot["files"]["open"][0]["picker"]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn picker_state(h: &Harness<'static, App>, key: &str) -> serde_json::Value {
    h.state().handle().debug_snapshot()["files"]["open"][0]["picker"][key].clone()
}

/// Enter in the field, the field holding a new name typed over the stem.
fn save_as(h: &mut Harness<'static, App>, name: &str) {
    let label = "File name, or a path";
    h.get_by_label(label).type_text(name);
    settle(h);
    key(h, Key::Enter, Modifiers::NONE);
}

#[test]
fn saving_over_a_file_asks_first_and_the_answer_decides() {
    let root = tree("replace");
    let mut h = saving_harness(None);
    let p = choose(
        &mut h,
        FileRequest::save("Export", "a.png").directory(root.join("photos")),
    );
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert!(p.take().is_none(), "nothing chosen yet");
    assert!(h.query_by_label("Replace a.png?").is_some());
    // The dangerous answer is not the default: the focus is on Cancel, and
    // the Enter that reached the question did not accept it.
    assert!(
        h.query_all_by_role_and_label(Role::Button, "Cancel")
            .any(|b| b.is_focused())
    );
    // Escape closes the question only: the picker is still there, the
    // stem selected again for another name.
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert!(h.query_by_label("Replace a.png?").is_none());
    assert!(p.take().is_none());
    assert_eq!(field(&h), "a.png");
    assert!(picker_state(&h, "asking").is_null());
    assert!(h.get_by_label("File name, or a path").is_focused());
    // Again, and Replace by the keyboard: from Cancel to the verb.
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert!(h.query_by_label("Replace a.png?").is_some());
    h.get_by_role_and_label(Role::Button, "Replace").focus();
    settle(&mut h);
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/a.png")]))
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_picker_waits_under_its_question() {
    let root = tree("waits");
    let mut h = saving_harness(None);
    let p = choose(
        &mut h,
        FileRequest::save("Export", "a.png").directory(root.join("photos")),
    );
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert!(picker_state(&h, "asking").is_u64());
    // The picker's own keys do nothing meanwhile.
    key(&mut h, Key::ArrowUp, Modifiers::ALT);
    key(&mut h, Key::N, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(picker_state(&h, "dir"), json!(root.join("photos")));
    assert!(picker_state(&h, "new_folder").is_null());
    assert_eq!(h.state().handle().service(&DIALOGS).unwrap().len(), 1);
    assert!(p.take().is_none());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_new_name_asks_nothing_and_the_opt_out_neither() {
    let root = tree("no-question");
    let mut h = saving_harness(None);
    let dialogs = h.state().handle().service(&DIALOGS).unwrap();
    let p = choose(
        &mut h,
        FileRequest::save("Export", "new.png").directory(root.join("photos")),
    );
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/new.png")]))
    );
    let p = choose(
        &mut h,
        FileRequest::save("Export", "a.png")
            .directory(root.join("photos"))
            .confirm_overwrite(false),
    );
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/a.png")]))
    );
    assert!(dialogs.is_empty());
    assert!(dialogs.answered().is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn who_answers_for_the_picker_is_not_asked_again() {
    // An answer from outside the picker (the system's chooser ends this
    // way, as a run-hook and an agent do) goes straight to `file.chosen`.
    let root = tree("no-twice");
    let mut h = saving_harness(None);
    let dialogs = h.state().handle().service(&DIALOGS).unwrap();
    let p = choose(
        &mut h,
        FileRequest::save("Export", "a.png").directory(root.join("photos")),
    );
    let f = h.state().handle().service(&FILES).unwrap();
    f.deliver(f.open_ids()[0], Some(vec![root.join("photos/a.png")]))
        .unwrap();
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/a.png")]))
    );
    assert!(dialogs.is_empty());
    assert!(dialogs.answered().is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn without_the_dialogs_plugin_nothing_is_replaced_and_the_picker_says_so() {
    let root = tree("no-dialogs");
    let mut h = harness(None);
    let p = choose(
        &mut h,
        FileRequest::save("Export", "a.png").directory(root.join("photos")),
    );
    key(&mut h, Key::Enter, Modifiers::NONE);
    settle(&mut h);
    assert!(p.take().is_none());
    assert!(
        h.query_by_label_contains("no dialog can ask").is_some(),
        "{}",
        picker_state(&h, "error")
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn an_inline_picker_asks_over_the_dialog_it_is_in() {
    let root = tree("inline");
    let mut h = saving_harness(None);
    let app = h.state().handle().clone();
    let f = app.service(&FILES).unwrap();
    let (id, p) = f.choose_inline(
        &app,
        FileRequest::save("Export", "a.png").directory(root.join("photos")),
    );
    let dialogs = app.service(&DIALOGS).unwrap();
    let f2 = f.clone();
    dialogs
        .open_custom(
            &app,
            dialogs::Custom::closing("Export dialog"),
            move |ui, app, _pass| {
                f2.show_inline(ui, app, id);
            },
        )
        .unwrap();
    settle(&mut h);
    assert!(h.query_by_label("Export dialog").is_some());
    h.get_by_role_and_label(Role::Button, "Save").click();
    settle(&mut h);
    // The question is shown at once, not queued behind the dialog.
    assert!(h.query_by_label("Replace a.png?").is_some());
    assert!(h.query_by_label("Export dialog").is_none());
    key(&mut h, Key::Escape, Modifiers::NONE);
    settle(&mut h);
    // Back to the dialog and its picker, which works again.
    assert!(h.query_by_label("Export dialog").is_some());
    assert!(p.take().is_none());
    h.get_by_role_and_label(Role::Button, "Save").click();
    settle(&mut h);
    h.get_by_role_and_label(Role::Button, "Replace").click();
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/a.png")]))
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_filter_s_extension_is_added_and_follows_the_filter() {
    let root = tree("extension");
    let mut h = saving_harness(None);
    // Typing replaces the stem only: the extension is kept.
    let p = choose(
        &mut h,
        FileRequest::save("Export", "photo.png")
            .directory(&root)
            .filter("PNG", &["png"])
            .filter("JPEG", &["jpg", "jpeg"]),
    );
    h.get_by_label("File name, or a path").type_text("dawn");
    settle(&mut h);
    assert_eq!(field(&h), "dawn.png");
    // Another filter: the extension follows, the stem selected again.
    h.get_by_label("File type").click();
    settle(&mut h);
    h.get_by_label_contains("JPEG").click();
    settle(&mut h);
    assert_eq!(field(&h), "dawn.jpg");
    // All files: the name as it is.
    h.get_by_label("File type").click();
    settle(&mut h);
    h.get_by_label("All files").click();
    settle(&mut h);
    assert_eq!(field(&h), "dawn.jpg");
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("dawn.jpg")]))
    );
    // A name without an extension gets the filter's on the way out.
    let p = choose(
        &mut h,
        FileRequest::save("Export", "")
            .directory(&root)
            .filter("PNG", &["png"]),
    );
    save_as(&mut h, "plain");
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("plain.png")]))
    );
    // An extension the person typed stays.
    let p = choose(
        &mut h,
        FileRequest::save("Export", "")
            .directory(&root)
            .filter("PNG", &["png"]),
    );
    save_as(&mut h, "plain.tiff");
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("plain.tiff")]))
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn an_added_extension_that_exists_asks_too() {
    let root = tree("extension-asks");
    let mut h = saving_harness(None);
    let p = choose(
        &mut h,
        FileRequest::save("Export", "")
            .directory(root.join("photos"))
            .filter("PNG", &["png"]),
    );
    save_as(&mut h, "a");
    assert!(h.query_by_label("Replace a.png?").is_some());
    assert!(p.take().is_none());
    assert_eq!(field(&h), "a.png");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_new_folder_by_the_key_is_named_made_and_entered() {
    let root = tree("new-folder");
    let mut h = saving_harness(None);
    let p = choose(
        &mut h,
        FileRequest::save("Export", "a.png").directory(&root),
    );
    key(&mut h, Key::N, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(picker_state(&h, "new_folder"), json!(""));
    // Its name's field has the focus: typing goes there, by role and label.
    assert!(
        h.get_by_role_and_label(Role::TextInput, "Folder name")
            .is_focused()
    );
    // No name: said, and the row stays.
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert!(h.query_by_label("Type a name for the folder").is_some());
    // A folder that exists: said, the name there to fix.
    h.get_by_role_and_label(Role::TextInput, "Folder name")
        .type_text("notes");
    settle(&mut h);
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert!(h.query_by_label("notes already exists").is_some());
    assert_eq!(picker_state(&h, "new_folder"), json!("notes"));
    // A path is no name.
    for _ in 0..5 {
        key(&mut h, Key::Backspace, Modifiers::NONE);
    }
    h.get_by_role_and_label(Role::TextInput, "Folder name")
        .type_text("a/b");
    settle(&mut h);
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert!(h.query_by_label_contains("cannot name a folder").is_some());
    assert!(!root.join("a").exists());
    for _ in 0..3 {
        key(&mut h, Key::Backspace, Modifiers::NONE);
    }
    h.get_by_role_and_label(Role::TextInput, "Folder name")
        .type_text("Prints");
    settle(&mut h);
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert!(root.join("Prints").is_dir());
    // Entered; the row gone; the name to save under still in the field,
    // and the keyboard back there.
    assert_eq!(picker_state(&h, "dir"), json!(root.join("Prints")));
    assert!(picker_state(&h, "new_folder").is_null());
    assert_eq!(field(&h), "a.png");
    assert!(
        h.get_by_label("File name, or a path").is_focused(),
        "the field has the keyboard"
    );
    let journal = h.state().handle().events_since(0);
    assert!(journal.iter().any(|e| e.name == "file.folder_created"));
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("Prints/a.png")]))
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn escape_closes_the_new_folder_row_not_the_picker() {
    let root = tree("new-folder-escape");
    let mut h = saving_harness(None);
    let p = choose(&mut h, FileRequest::folder("Folder").directory(&root));
    h.get_by_role_and_label(Role::Button, "New folder").click();
    settle(&mut h);
    assert_eq!(picker_state(&h, "new_folder"), json!(""));
    h.get_by_role_and_label(Role::TextInput, "Folder name")
        .type_text("Never");
    settle(&mut h);
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert!(picker_state(&h, "new_folder").is_null());
    assert!(p.take().is_none());
    assert!(h.query_by_label("Folder").is_some(), "the picker stays");
    assert!(!root.join("Never").exists());
    // From the row's buttons too.
    h.get_by_role_and_label(Role::Button, "New folder").click();
    settle(&mut h);
    h.get_by_role_and_label(Role::Button, "Create").focus();
    settle(&mut h);
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert!(picker_state(&h, "new_folder").is_null());
    assert!(p.take().is_none());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_new_folder_key_is_a_command_and_rebinds() {
    let root = tree("new-folder-key");
    let mut h = saving_harness(None);
    let app = h.state().handle().clone();
    assert_eq!(app.keys_for(&CMD_NEW_FOLDER), vec!["Ctrl+Shift+N"]);
    app.rebind(CMD_NEW_FOLDER, Some("Ctrl+Shift+F".into()));
    settle(&mut h);
    // No picker open: the rebound key keeps the command's clause, so it is
    // not taken from whoever else wants it.
    key(&mut h, Key::F, Modifiers::COMMAND | Modifiers::SHIFT);
    let traces = app.debug_snapshot()["keys"]["traces"].clone();
    assert_eq!(traces[0]["resolution"]["kind"], "nothing", "{traces}");
    let _p = choose(&mut h, FileRequest::folder("Folder").directory(&root));
    key(&mut h, Key::N, Modifiers::COMMAND | Modifiers::SHIFT);
    assert!(picker_state(&h, "new_folder").is_null(), "no longer this");
    key(&mut h, Key::F, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(picker_state(&h, "new_folder"), json!(""));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn an_agent_makes_a_folder_and_opening_offers_none() {
    use egui_pop_model::commands::Origin;
    let root = tree("new-folder-agent");
    let mut h = saving_harness(None);
    let run = |h: &mut Harness<'static, App>, name: &str| {
        h.state_mut()
            .run(
                &CMD_NEW_FOLDER,
                json!({ "name": name }),
                Origin::Agent("test".into()),
            )
            .now()
            .unwrap()
    };
    assert!(run(&mut h, "Early").is_err(), "no picker is open");
    let _p = choose(&mut h, FileRequest::folder("Folder").directory(&root));
    let out = run(&mut h, "Prints").unwrap();
    assert_eq!(out["path"], json!(root.join("Prints")));
    assert!(root.join("Prints").is_dir());
    settle(&mut h);
    assert_eq!(picker_state(&h, "dir"), json!(root.join("Prints")));
    assert!(run(&mut h, "../out").is_err());
    let f = h.state().handle().service(&FILES).unwrap();
    f.deliver(f.open_ids()[0], None).unwrap();
    settle(&mut h);
    // Opening a file: no button, and the key does nothing to the picker.
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    assert!(h.query_by_label("New folder").is_none());
    key(&mut h, Key::N, Modifiers::COMMAND | Modifiers::SHIFT);
    assert!(picker_state(&h, "new_folder").is_null());
    assert!(run(&mut h, "Nope").is_err());
    assert!(!root.join("Nope").exists());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_read_only_file_system_refuses_a_new_folder_out_loud() {
    let fs: files::fs::SharedFs =
        std::sync::Arc::new(files::fs::MemoryFs::new().file("/demo/a.png", b"x".to_vec()));
    let mut h = saving_harness(Some(fs));
    let _p = choose(
        &mut h,
        FileRequest::save("Export", "a.png").directory("/demo"),
    );
    // The button is there, disabled.
    let button = h.get_by_role_and_label(Role::Button, "New folder");
    assert!(button.accesskit_node().is_disabled());
    // The key says why, in the dialog.
    key(&mut h, Key::N, Modifiers::COMMAND | Modifiers::SHIFT);
    assert!(h.query_by_label_contains("read-only").is_some());
    assert!(picker_state(&h, "new_folder").is_null());
    // Replacing still asks: the question does not need to write.
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert!(h.query_by_label("Replace a.png?").is_some());
}

#[test]
fn saving_kinds_round_trip_the_opt_out() {
    let r = FileRequest::save("Export", "a.png");
    assert!(r.confirm_overwrite, "on by default");
    let off = r.clone().confirm_overwrite(false);
    assert_eq!(FileRequest::from_json(&off.to_json()).unwrap(), off);
    // A request written before the option asks.
    let mut old = r.to_json();
    old.as_object_mut().unwrap().remove("confirm_overwrite");
    assert!(FileRequest::from_json(&old).unwrap().confirm_overwrite);
}

#[test]
fn no_key_accepts_the_question_from_where_its_focus_starts() {
    // The question's focus starts on Cancel: Enter or Space alone cancels it;
    // with a modifier they click no plain button (the key dispatcher takes
    // them out), so the question stays. None reaches the picker below.
    let root = tree("danger-keys");
    for (k, modifiers) in [
        (Key::Enter, Modifiers::NONE),
        (Key::Enter, Modifiers::COMMAND),
        (Key::Enter, Modifiers::ALT),
        (Key::Enter, Modifiers::SHIFT),
        (Key::Space, Modifiers::NONE),
        (Key::Space, Modifiers::COMMAND),
    ] {
        let mut h = saving_harness(None);
        let dialogs = h.state().handle().service(&DIALOGS).unwrap();
        let p = choose(
            &mut h,
            FileRequest::save("Export", "a.png").directory(root.join("photos")),
        );
        key(&mut h, Key::Enter, Modifiers::NONE);
        assert!(h.query_by_label("Replace a.png?").is_some());
        key(&mut h, k, modifiers);
        assert!(p.take().is_none(), "{k:?} {modifiers:?}: nothing chosen");
        if modifiers.any() {
            assert!(dialogs.answered().is_empty(), "{k:?} {modifiers:?}");
            assert!(h.query_by_label("Replace a.png?").is_some());
            continue;
        }
        assert_eq!(
            dialogs.answered().last().map(|(_, a, _)| a.clone()),
            Some(dialogs::Answer::Cancel),
            "{k:?} {modifiers:?}"
        );
        assert!(h.get_by_label("File name, or a path").is_focused());
    }
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn alt_up_goes_to_the_parent_folder() {
    let root = tree("alt-up");
    let mut h = harness(None);
    let _p = choose(
        &mut h,
        FileRequest::open("Open").directory(root.join("photos")),
    );
    key(&mut h, Key::ArrowUp, Modifiers::ALT);
    assert_eq!(picker_state(&h, "dir"), json!(root));
    let _ = std::fs::remove_dir_all(root);
}

/// Answers the open choice as the chooser would, and waits for its result.
fn answer(h: &mut Harness<'static, App>, p: &Pending, path: PathBuf) {
    let f = h.state().handle().service(&FILES).unwrap();
    f.deliver(f.open_ids()[0], Some(vec![path.clone()]))
        .unwrap();
    assert_eq!(result(h, p), Ok(Chosen::Paths(vec![path])));
}

/// Cancels the open choice with the keyboard: the field lets go of the
/// focus, then the picker cancels.
fn cancel(h: &mut Harness<'static, App>, p: &Pending) {
    key(h, Key::Escape, Modifiers::NONE);
    key(h, Key::Escape, Modifiers::NONE);
    assert_eq!(result(h, p), Ok(Chosen::Cancelled));
}

fn shown(h: &Harness<'static, App>, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

/// Whether an entry of that name is listed (a place of that name aside).
fn listed(h: &Harness<'static, App>, label: &str) -> bool {
    h.query_all_by_role_and_label(Role::ListBoxOption, label)
        .next()
        .is_some()
}

/// Home as the picker falls back on it.
fn home_or_root() -> PathBuf {
    files::home().unwrap_or_else(|| PathBuf::from("/"))
}

#[test]
fn a_second_opening_starts_in_the_purposes_last_folder() {
    let root = tree("purpose-again");
    let mut h = harness(None);
    let request = || {
        FileRequest::open("Import")
            .purpose("import")
            .directory(&root)
    };
    // The first time, the request's folder.
    let p = choose(&mut h, request());
    assert!(listed(&h, "photos"));
    assert!(!shown(&h, "a.png"));
    // Chosen with the keyboard, in a folder below.
    type_in(&mut h, "pho");
    key(&mut h, Key::Enter, Modifiers::NONE);
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/a.png")]))
    );
    assert_eq!(
        files::last_folder(h.state().handle(), "import"),
        Some(root.join("photos"))
    );
    // The same request starts there now, its `directory` a first-time default.
    let p = choose(&mut h, request());
    assert!(shown(&h, "a.png"));
    assert!(!listed(&h, "photos"));
    // A cancel keeps nothing: wandering off does not move the last folder.
    key(&mut h, Key::ArrowUp, Modifiers::ALT);
    assert!(listed(&h, "notes"));
    cancel(&mut h, &p);
    let p = choose(&mut h, request());
    assert!(shown(&h, "a.png"));
    assert!(!listed(&h, "notes"));
    cancel(&mut h, &p);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn two_purposes_keep_their_own_folders() {
    let root = tree("purpose-two");
    let mut h = harness(None);
    let import = || FileRequest::open("Import").purpose("import");
    let export = || FileRequest::save("Export", "new.md").purpose("export");

    let p = choose(&mut h, import().directory(&root));
    answer(&mut h, &p, root.join("photos/a.png"));
    // Another purpose does not start in it, with a folder of its own...
    let p = choose(&mut h, export().directory(root.join("notes")));
    assert!(shown(&h, "todo.md"));
    assert!(!shown(&h, "a.png"));
    answer(&mut h, &p, root.join("notes/new.md"));
    // ... or without one, though it is the last recent place too: home.
    let p = choose(&mut h, FileRequest::open("Other").purpose("other"));
    assert_eq!(picker_state(&h, "dir"), json!(home_or_root()));
    cancel(&mut h, &p);

    // Each comes back to its own.
    let p = choose(&mut h, import());
    assert!(shown(&h, "a.png"));
    assert!(!shown(&h, "todo.md"));
    cancel(&mut h, &p);
    let p = choose(&mut h, export());
    assert!(shown(&h, "todo.md"));
    assert!(!shown(&h, "a.png"));
    cancel(&mut h, &p);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_gone_last_folder_falls_back_to_the_request_then_home() {
    let root = tree("purpose-gone");
    let gone = root.join("photos/2026");
    let mut h = harness(None);
    let request = || FileRequest::folder("Folder").purpose("folder");
    // Choosing a folder keeps that folder, not its parent.
    let p = choose(&mut h, request().directory(&root));
    answer(&mut h, &p, gone.clone());
    assert_eq!(
        files::last_folder(h.state().handle(), "folder"),
        Some(gone.clone())
    );
    let p = choose(&mut h, request().directory(root.join("notes")));
    assert_eq!(picker_state(&h, "dir"), json!(gone));
    cancel(&mut h, &p);

    std::fs::remove_dir_all(&gone).unwrap();
    let p = choose(&mut h, request().directory(root.join("notes")));
    assert_eq!(picker_state(&h, "dir"), json!(root.join("notes")));
    cancel(&mut h, &p);
    let p = choose(&mut h, request());
    assert_eq!(picker_state(&h, "dir"), json!(home_or_root()));
    cancel(&mut h, &p);
    let p = choose(&mut h, request().directory(root.join("nowhere")));
    assert_eq!(picker_state(&h, "dir"), json!(home_or_root()));
    cancel(&mut h, &p);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_forced_directory_beats_the_last_folder_and_still_updates_it() {
    let root = tree("purpose-forced");
    let mut h = harness(None);
    let request = || FileRequest::open("Import").purpose("import");
    let p = choose(&mut h, request().directory(&root));
    answer(&mut h, &p, root.join("photos/a.png"));

    let p = choose(&mut h, request().force_directory(root.join("notes")));
    assert!(shown(&h, "todo.md"));
    answer(&mut h, &p, root.join("notes/todo.md"));
    assert_eq!(
        files::last_folder(h.state().handle(), "import"),
        Some(root.join("notes"))
    );
    // A forced folder that is gone gives way to the last one.
    let p = choose(&mut h, request().force_directory(root.join("nowhere")));
    assert_eq!(picker_state(&h, "dir"), json!(root.join("notes")));
    cancel(&mut h, &p);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn without_a_purpose_the_request_and_the_recent_places_decide() {
    let root = tree("purpose-none");
    let mut h = harness(None);
    let p = choose(&mut h, FileRequest::open("Open").directory(&root));
    answer(&mut h, &p, root.join("photos/a.png"));
    // The request's folder wins, on every opening.
    let p = choose(&mut h, FileRequest::open("Open").directory(&root));
    assert!(listed(&h, "photos"));
    assert!(!shown(&h, "a.png"));
    cancel(&mut h, &p);
    // Without one, the last recent place, as ever.
    let p = choose(&mut h, FileRequest::open("Open"));
    assert!(shown(&h, "a.png"));
    cancel(&mut h, &p);
    let _ = std::fs::remove_dir_all(root);
}

// Selecting: a click selects, a double click or Enter opens.

/// A row of the list (an option of its list box), or a button: the preview
/// pane may repeat a name, as a label.
fn row<'a>(h: &'a Harness<'static, App>, name: &'a str) -> egui_kittest::Node<'a> {
    h.query_by_role_and_label(Role::ListBoxOption, name)
        .unwrap_or_else(|| h.get_by_role_and_label(Role::Button, name))
}

fn click(h: &mut Harness<'static, App>, name: &str, modifiers: Modifiers) {
    row(h, name).click_modifiers(modifiers);
    settle(h);
}

/// A key through the keyboard walk's own press, then the picker settled.
fn press(h: &mut Harness<'static, App>, key: Key, modifiers: Modifiers) {
    walk::press(h, Press { modifiers, key });
    settle(h);
}

fn selected(h: &Harness<'static, App>) -> Vec<String> {
    let names = picker_state(h, "selected");
    let names = names.as_array().unwrap().iter();
    names
        .map(|p| {
            let name = Path::new(p.as_str().unwrap()).file_name().unwrap();
            name.to_string_lossy().into_owned()
        })
        .collect()
}

/// The line under the list, or an error: the live region may repeat it.
fn line(h: &Harness<'static, App>, text: &str) -> bool {
    h.query_by_role_and_label(Role::Label, text).is_some()
}

fn said(h: &Harness<'static, App>, text: &str) -> bool {
    a11y::announcements(&h.ctx).iter().any(|a| a.text == text)
}

fn highlighted(h: &Harness<'static, App>) -> String {
    let at = picker_state(h, "highlight").as_u64().unwrap() as usize;
    picker_state(h, "shown")[at].as_str().unwrap().to_string()
}

#[test]
fn a_click_selects_a_folder_and_enter_or_a_double_click_goes_in() {
    let root = tree("click-folder");
    let mut h = harness(None);
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let dir = |h: &Harness<'static, App>| PathBuf::from(picker_state(h, "dir").as_str().unwrap());
    click(&mut h, "photos", Modifiers::NONE);
    assert_eq!(dir(&h), root, "a click does not go in");
    assert_eq!(highlighted(&h), "photos/");
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(dir(&h), root.join("photos"));
    press(&mut h, Key::ArrowUp, Modifiers::ALT);
    assert_eq!(dir(&h), root);
    double_click(&mut h, "notes");
    settle(&mut h);
    assert_eq!(dir(&h), root.join("notes"));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn choosing_one_file_has_no_selection_and_no_count() {
    let root = tree("one-file");
    let mut h = harness(None);
    let p = choose(
        &mut h,
        FileRequest::open("Open").directory(root.join("photos")),
    );
    assert!(h.query_all_by_label_contains("selected").next().is_none());
    // Modifiers change nothing: the highlight goes there, one at a time.
    click(&mut h, "a.png", Modifiers::COMMAND);
    click(&mut h, "c.txt", Modifiers::SHIFT);
    assert_eq!(highlighted(&h), "c.txt");
    press(&mut h, Key::ArrowUp, Modifiers::SHIFT);
    assert_eq!(highlighted(&h), "b.jpg");
    assert_eq!(selected(&h), Vec::<String>::new());
    // No such keys here: Ctrl+A stays the field's.
    type_in(&mut h, "jp");
    press(&mut h, Key::A, Modifiers::COMMAND);
    type_in(&mut h, "b");
    assert_eq!(field(&h), "b");
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/b.jpg")]))
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn ctrl_and_shift_clicks_select_several_and_the_count_says_it() {
    let root = tree("many-clicks");
    let mut h = harness(None);
    let p = choose(
        &mut h,
        FileRequest::open_many("Many").directory(root.join("photos")),
    );
    // Nothing selected: the button acts on the entry highlighted.
    assert!(line(&h, "Goes into 2026"));
    assert!(h.query_by_role_and_label(Role::Button, "Open").is_some());
    // A click selects that one, named by the readout and counted by the verb.
    click(&mut h, "a.png", Modifiers::NONE);
    assert!(line(&h, "File: a.png"));
    assert!(said(&h, "File: a.png"), "the readout is announced");
    assert!(
        h.query_by_role_and_label(Role::Button, "Open 1 file")
            .is_some()
    );
    // Ctrl adds and takes away.
    click(&mut h, "c.txt", Modifiers::COMMAND);
    assert_eq!(selected(&h), ["a.png", "c.txt"]);
    assert!(line(&h, "Selected: 2"));
    let on = |h: &Harness<'static, App>, name| row(h, name).accesskit_node().toggled();
    assert_eq!(on(&h, "c.txt"), Some(Toggled::True));
    assert_eq!(on(&h, "b.jpg"), Some(Toggled::False));
    click(&mut h, "a.png", Modifiers::COMMAND);
    assert_eq!(selected(&h), ["c.txt"]);
    // Shift: from the last one clicked, the folders left out.
    click(&mut h, "c.txt", Modifiers::SHIFT);
    assert_eq!(selected(&h), ["a.png", "b.jpg", "c.txt"]);
    assert!(said(&h, "Selected: 3"));
    click(&mut h, "2026", Modifiers::SHIFT);
    assert_eq!(selected(&h), ["a.png"], "the range is from the same anchor");
    // A plain click starts again; a folder cannot join, and says so.
    click(&mut h, "b.jpg", Modifiers::NONE);
    assert_eq!(selected(&h), ["b.jpg"]);
    click(&mut h, "c.txt", Modifiers::COMMAND);
    click(&mut h, "2026", Modifiers::COMMAND);
    assert_eq!(selected(&h), ["b.jpg", "c.txt"]);
    assert!(h.query_by_label_contains("2026 is a folder").is_some());
    // The highlight is on the folder: Enter would go in, Ctrl+Enter chooses.
    press(&mut h, Key::Enter, Modifiers::COMMAND);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![
            root.join("photos/b.jpg"),
            root.join("photos/c.txt")
        ]))
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_double_click_opens_that_file_alone() {
    let root = tree("many-double");
    let mut h = harness(None);
    let p = choose(
        &mut h,
        FileRequest::open_many("Many").directory(root.join("photos")),
    );
    click(&mut h, "a.png", Modifiers::NONE);
    double_click(&mut h, "c.txt");
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/c.txt")]))
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_arrows_move_the_highlight_shift_extends_and_the_preview_follows() {
    let root = tree("many-keys");
    let mut h = harness(None);
    let p = choose(
        &mut h,
        FileRequest::open_many("Many").directory(root.join("photos")),
    );
    assert_eq!(highlighted(&h), "2026/");
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(highlighted(&h), "a.png");
    assert_eq!(selected(&h), Vec::<String>::new());
    press(&mut h, Key::ArrowDown, Modifiers::SHIFT);
    assert_eq!(selected(&h), ["a.png", "b.jpg"]);
    assert!(line(&h, "Selected: 2"));
    let preview = picker_state(&h, "preview");
    assert_path(preview["path"].clone(), root.join("photos/b.jpg"));
    // Plain arrows keep the selection, for Ctrl+Space further on.
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(highlighted(&h), "c.txt");
    assert_eq!(selected(&h), ["a.png", "b.jpg"]);
    press(&mut h, Key::Space, Modifiers::COMMAND);
    assert_eq!(selected(&h), ["a.png", "b.jpg", "c.txt"]);
    press(&mut h, Key::Space, Modifiers::COMMAND);
    assert_eq!(selected(&h), ["a.png", "b.jpg"]);
    // Shift, back up through the anchor Ctrl+Space set.
    press(&mut h, Key::ArrowUp, Modifiers::SHIFT);
    assert_eq!(selected(&h), ["b.jpg", "c.txt"]);
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![
            root.join("photos/b.jpg"),
            root.join("photos/c.txt")
        ]))
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn ctrl_a_selects_what_is_shown_a_typed_path_keeps_the_key() {
    let root = tree("many-all");
    let mut h = harness(None);
    let _p = choose(
        &mut h,
        FileRequest::open_many("Many").directory(root.join("photos")),
    );
    let app = h.state().handle().clone();
    assert_eq!(app.keys_for(&CMD_SELECT_ALL), vec!["Ctrl+A"]);
    assert_eq!(app.keys_for(&CMD_TOGGLE_SELECTION), vec!["Ctrl+Space"]);
    // With the filter: what it leaves, and the filter's text is not selected.
    type_in(&mut h, "pn");
    press(&mut h, Key::A, Modifiers::COMMAND);
    assert_eq!(selected(&h), ["a.png"]);
    type_in(&mut h, "g");
    assert_eq!(field(&h), "png");
    // What the filter hides stays selected, and the count says so.
    press(&mut h, Key::Backspace, Modifiers::NONE);
    press(&mut h, Key::Backspace, Modifiers::NONE);
    press(&mut h, Key::Backspace, Modifiers::NONE);
    press(&mut h, Key::A, Modifiers::COMMAND);
    assert_eq!(selected(&h), ["a.png", "b.jpg", "c.txt"]);
    assert!(line(&h, "Selected: 3"));
    type_in(&mut h, "jp");
    assert!(line(&h, "Selected: 3 (2 not shown)"));
    // In a typed path, the key is the field's.
    let path = root.join("photos").display().to_string();
    h.get_by_label("Filter, or type a path").type_text("/");
    settle(&mut h);
    press(&mut h, Key::A, Modifiers::COMMAND);
    type_in(&mut h, &path);
    assert_eq!(
        field(&h),
        path,
        "the field's text was selected and replaced"
    );
    // Another folder: the selection stays behind; nothing to select is said.
    press(&mut h, Key::Enter, Modifiers::NONE);
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(selected(&h), Vec::<String>::new());
    assert_path(picker_state(&h, "dir").clone(), root.join("photos/2026"));
    press(&mut h, Key::A, Modifiers::COMMAND);
    assert!(line(&h, "No file is shown to select"));
    assert!(picker_state(&h, "error").is_string());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_selection_keys_are_commands_and_rebind() {
    let root = tree("many-rebind");
    let mut h = harness(None);
    let app = h.state().handle().clone();
    app.rebind(CMD_SELECT_ALL, Some("Ctrl+Shift+F".into()));
    settle(&mut h);
    // No picker open: the key is not taken from whoever else wants it.
    key(&mut h, Key::F, Modifiers::COMMAND | Modifiers::SHIFT);
    let traces = app.debug_snapshot()["keys"]["traces"].clone();
    assert_eq!(traces[0]["resolution"]["kind"], "nothing", "{traces}");
    let _p = choose(
        &mut h,
        FileRequest::open_many("Many").directory(root.join("photos")),
    );
    press(&mut h, Key::A, Modifiers::COMMAND);
    assert_eq!(selected(&h), Vec::<String>::new(), "no longer this");
    press(&mut h, Key::F, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(selected(&h).len(), 3);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn choosing_a_folder_says_what_selecting_means() {
    let root = tree("folder-select");
    let mut h = harness(None);
    let p = choose(&mut h, FileRequest::folder("Folder").directory(&root));
    let name = root.file_name().unwrap().to_string_lossy().into_owned();
    // Nothing selected: the button names the folder shown, the readout its path.
    let shown = root.display().to_string();
    let verb = format!("Choose “{name}”");
    assert!(line(&h, &shown));
    assert!(h.query_by_role_and_label(Role::Button, &verb).is_some());
    let photos = root.join("photos").display().to_string();
    // A click selects, and the button and readout say so; Ctrl+Space takes it back.
    click(&mut h, "photos", Modifiers::NONE);
    assert_eq!(selected(&h), ["photos"]);
    assert!(line(&h, &photos));
    assert!(said(&h, &photos), "what it takes is announced");
    assert!(
        h.query_by_role_and_label(Role::Button, "Choose “photos”")
            .is_some()
    );
    press(&mut h, Key::Space, Modifiers::COMMAND);
    assert_eq!(selected(&h), Vec::<String>::new());
    assert!(line(&h, &shown));
    // The arrows select too, from the entry highlighted.
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(selected(&h), ["photos"]);
    // Enter goes in: the selection stays behind, and this folder is the choice.
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(selected(&h), Vec::<String>::new());
    assert_path(picker_state(&h, "dir").clone(), root.join("photos"));
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(selected(&h), ["2026"]);
    press(&mut h, Key::Enter, Modifiers::COMMAND);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/2026")]))
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn saving_a_selected_folder_goes_in_and_the_name_stays() {
    let root = tree("save-select");
    let mut h = saving_harness(None);
    let p = choose(
        &mut h,
        FileRequest::save("Save", "new.png").directory(&root),
    );
    // Selected, the button stays Save (it never turns into Open); Enter
    // goes into the folder; a file's name fills the field.
    click(&mut h, "photos", Modifiers::NONE);
    assert!(h.query_by_role_and_label(Role::Button, "Open").is_none());
    assert!(h.query_by_role_and_label(Role::Button, "Save").is_some());
    assert_eq!(field(&h), "new.png");
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_path(picker_state(&h, "dir").clone(), root.join("photos"));
    assert_eq!(field(&h), "new.png");
    assert!(h.query_by_role_and_label(Role::Button, "Save").is_some());
    // The stem is selected again: typing replaces it.
    click(&mut h, "2026", Modifiers::NONE);
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_path(picker_state(&h, "dir").clone(), root.join("photos/2026"));
    h.get_by_label("File name, or a path").type_text("dawn");
    settle(&mut h);
    assert_eq!(field(&h), "dawn.png");
    press(&mut h, Key::ArrowUp, Modifiers::ALT);
    click(&mut h, "c.txt", Modifiers::NONE);
    assert_eq!(field(&h), "c.txt");
    // An arrow onto a folder selects it; typing a name takes it back.
    press(&mut h, Key::ArrowUp, Modifiers::NONE);
    press(&mut h, Key::ArrowUp, Modifiers::NONE);
    press(&mut h, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(selected(&h), ["2026"]);
    h.get_by_label("File name, or a path").type_text("x");
    settle(&mut h);
    assert_eq!(selected(&h), Vec::<String>::new());
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/x.txt")]))
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn tab_through_the_rows_moves_the_highlight_and_the_keys_answer_there() {
    let root = tree("rows-walk");
    let mut h = harness(None);
    let _p = choose(
        &mut h,
        FileRequest::open_many("Many").directory(root.join("photos")),
    );
    let stop = walk::reach(&mut h, walk::TAB, "a.png", 40).expect("Tab reaches the rows");
    assert_eq!(stop.role, Role::ListBoxOption);
    settle(&mut h);
    assert_eq!(highlighted(&h), "a.png");
    // Space clicks the row: it selects, and the focus stays.
    press(&mut h, Key::Space, Modifiers::NONE);
    assert_eq!(selected(&h), ["a.png"]);
    assert_eq!(walk::focused(&h).unwrap().name, "a.png");
    // The arrows and Shift are the picker's from there, in the field again.
    press(&mut h, Key::ArrowDown, Modifiers::SHIFT);
    assert_eq!(selected(&h), ["a.png", "b.jpg"]);
    assert!(h.get_by_label("Filter, or type a path").is_focused());
    // Back on a folder's row, Enter goes in.
    let stop = walk::reach(&mut h, walk::SHIFT_TAB, "2026", 40);
    assert!(stop.is_some(), "Shift+Tab reaches the folder");
    settle(&mut h);
    assert_eq!(highlighted(&h), "2026/");
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_path(picker_state(&h, "dir").clone(), root.join("photos/2026"));
    let _ = std::fs::remove_dir_all(root);
}

// The grid.

/// A provider of images that notes what it is asked for, and waits while
/// `hold` is set.
#[derive(Debug, Default)]
struct Raws {
    asked: std::sync::Mutex<Vec<PathBuf>>,
    hold: std::sync::atomic::AtomicBool,
}

impl PreviewProvider for Raws {
    fn id(&self) -> &str {
        "raws"
    }
    fn handles(&self) -> Handles {
        Handles::new().extensions(&["cr3"])
    }
    fn preview(&self, request: &PreviewRequest) -> Result<Option<Preview>, String> {
        self.asked.lock().unwrap().push(request.path.clone());
        while self.hold.load(Ordering::Relaxed) && !request.cancelled() {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let image = egui::ColorImage::filled([12, 8], egui::Color32::GRAY);
        Ok(Some(Preview::new(Body::Image(Arc::new(image)))))
    }
}

/// `IMG_00000.cr3` and on, in `/raws` in memory, with a folder first.
fn raws(count: usize) -> SharedFs {
    let mut fs = MemoryFs::new().dir("/raws/Selects");
    for i in 0..count {
        fs = fs.file(format!("/raws/IMG_{i:05}.cr3"), vec![0; 16]);
    }
    Arc::new(fs)
}

/// A picker over `count` raws, in the view kept, its pane off.
fn grid_harness(count: usize, view: PickerView) -> (Harness<'static, App>, Arc<Raws>) {
    let app = App::builder()
        .plugin(FilesPlugin::in_app().file_system(raws(count)))
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    let handle = app.handle().clone();
    let provider = Arc::new(Raws::default());
    let shared: Arc<dyn PreviewProvider> = provider.clone();
    handle.service(&FILES).unwrap().previews().register(shared);
    files::want_preview(&handle, false);
    files::want_view(&handle, view);
    let h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    (h, provider)
}

/// Frames until the worker has made all that the grid has in view.
fn settle_thumbnails(h: &mut Harness<'static, App>) {
    for _ in 0..1000 {
        let quiet = h.try_run().is_ok();
        let previews = h.state().handle().debug_snapshot()["files"]["previews"].clone();
        if quiet && previews["queued"] == 0 && previews["running"].is_null() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("the thumbnails did not settle");
}

fn state(h: &Harness<'static, App>, what: &str) -> serde_json::Value {
    h.state().handle().debug_snapshot()["files"]["open"][0]["picker"][what].clone()
}

fn at(h: &Harness<'static, App>) -> u64 {
    state(h, "highlight").as_u64().unwrap()
}

#[test]
fn the_list_stays_the_view_at_first_and_has_no_grid_without_previews() {
    let (mut h, _) = grid_harness(3, PickerView::List);
    let app = h.state().handle().clone();
    assert_eq!(files::view(&app), PickerView::List);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    assert_eq!(state(&h, "view"), "details");
    assert!(h.query_by_label("Thumbnail size").is_none());
    assert!(h.query_by_label("IMG_00000.cr3").is_some());
    // Left and Right are the field's alone in the list.
    h.get_by_label("Filter, or type a path").type_text("IMG");
    settle(&mut h);
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    let before = at(&h);
    press(&mut h, Key::ArrowLeft, Modifiers::NONE);
    press(&mut h, Key::Home, Modifiers::NONE);
    assert_eq!(at(&h), before);

    // A picker without previews offers no switch, and shows a list.
    let request = FileRequest::open("Open").directory("/raws");
    let mut picker = files::FilePicker::new_in(&request, raws(3));
    picker.view = PickerView::Grid;
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(
            |ui, picker: &mut files::FilePicker| {
                picker.show(ui, &files::Places::default());
            },
            picker,
        );
    h.run();
    assert!(h.query_by_label("Thumbnails").is_none());
    assert!(h.query_by_label("IMG_00000.cr3").is_some());
}

/// The picker's selection, by name.
fn selected_names(h: &Harness<'static, App>) -> Vec<String> {
    let mut names: Vec<String> = state(h, "selected")
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let p = PathBuf::from(p.as_str().unwrap());
            p.file_name().unwrap().to_string_lossy().into_owned()
        })
        .collect();
    names.sort();
    names
}

/// Drags a rubber band from `from` to `to`, a few steps on the way; lets it
/// go when `drop`.
fn band(h: &mut Harness<'static, App>, from: egui::Pos2, to: egui::Pos2, drop: bool) {
    h.drag_at(from);
    h.run();
    for i in 1..=4 {
        h.hover_at(from + (to - from) * (i as f32 / 4.0));
        h.run();
    }
    if drop {
        h.drop_at(to);
        h.run();
    }
}

#[test]
fn a_rubber_band_in_the_grid_selects_the_files_it_crosses() {
    let (mut h, _raws) = grid_harness(3, PickerView::Grid);
    let p = choose(&mut h, FileRequest::open_many("Open").directory("/raws"));
    settle_thumbnails(&mut h);
    let folder = row(&h, "Selects").rect();
    let second = row(&h, "IMG_00001.cr3").rect();
    // From the room under the cells, over the folder and two files: the
    // folder is not a file to choose.
    let from = egui::pos2(second.center().x, second.bottom() + 40.0);
    band(&mut h, from, folder.center(), false);
    assert_eq!(selected_names(&h), ["IMG_00000.cr3", "IMG_00001.cr3"]);
    h.drop_at(folder.center());
    h.run();
    assert_eq!(selected_names(&h), ["IMG_00000.cr3", "IMG_00001.cr3"]);
    key(&mut h, Key::Enter, Modifiers::COMMAND);
    let r = loop {
        settle(&mut h);
        if let Some(r) = p.take() {
            break r;
        }
    };
    let Ok(Chosen::Paths(paths)) = files::chosen(&r) else {
        panic!("{r:?}");
    };
    assert_eq!(paths.len(), 2);
}

#[test]
fn a_rubber_band_without_keys_replaces_the_selection() {
    let (mut h, _raws) = grid_harness(3, PickerView::Grid);
    let _p = choose(&mut h, FileRequest::open_many("Open").directory("/raws"));
    settle_thumbnails(&mut h);
    row(&h, "IMG_00002.cr3").click();
    h.run();
    assert_eq!(selected_names(&h), ["IMG_00002.cr3"]);
    let first = row(&h, "IMG_00000.cr3").rect();
    let second = row(&h, "IMG_00001.cr3").rect();
    let from = egui::pos2(second.center().x, second.bottom() + 40.0);
    band(&mut h, from, first.center(), true);
    assert_eq!(selected_names(&h), ["IMG_00000.cr3", "IMG_00001.cr3"]);
    // The highlight goes to the band's last cell, in the grid's order, once
    // it is let go.
    assert_eq!(state(&h, "shown")[at(&h) as usize], "IMG_00001.cr3");
}

#[test]
fn a_rubber_band_selects_nothing_when_a_folder_is_chosen() {
    let (mut h, _raws) = grid_harness(3, PickerView::Grid);
    let _p = choose(&mut h, FileRequest::folder("Folder").directory("/raws"));
    settle_thumbnails(&mut h);
    let folder = row(&h, "Selects").rect();
    let from = egui::pos2(folder.center().x, folder.bottom() + 40.0);
    band(&mut h, from, folder.center(), true);
    assert!(selected_names(&h).is_empty());
}

#[test]
fn a_rubber_band_selects_nothing_when_one_file_is_chosen() {
    let (mut h, _raws) = grid_harness(3, PickerView::Grid);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    settle_thumbnails(&mut h);
    let first = row(&h, "IMG_00000.cr3").rect();
    let second = row(&h, "IMG_00001.cr3").rect();
    let from = egui::pos2(second.center().x, second.bottom() + 40.0);
    band(&mut h, from, first.center(), true);
    assert!(selected_names(&h).is_empty());
}

#[test]
fn only_the_cells_in_view_ask_for_a_thumbnail_among_thousands() {
    let (mut h, raws) = grid_harness(5000, PickerView::Grid);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    settle_thumbnails(&mut h);
    let asked = |raws: &Raws| raws.asked.lock().unwrap().clone();
    let first = asked(&raws);
    let columns = state(&h, "columns").as_u64().unwrap() as usize;
    assert!(columns > 1, "{columns} columns");
    assert!(!first.is_empty());
    // A dialog's worth, however many there are.
    assert!(first.len() <= 8 * columns, "{} asked", first.len());
    // What was asked is what is drawn, and the row after it; a cell far
    // away is not.
    let undrawn = first
        .iter()
        .filter(|path| {
            let name = path.file_name().unwrap().to_str().unwrap();
            h.query_by_label(name).is_none()
        })
        .count();
    assert!(undrawn <= columns, "{undrawn} asked and not drawn");
    assert!(h.query_by_label("IMG_04999.cr3").is_none());
    // Nothing more is asked while nothing moves.
    for _ in 0..5 {
        h.step();
    }
    settle_thumbnails(&mut h);
    assert_eq!(asked(&raws).len(), first.len());
    // Jumping to the end asks for the end, not for what lies between.
    press(&mut h, Key::End, Modifiers::NONE);
    settle_thumbnails(&mut h);
    let now = asked(&raws);
    assert!(h.query_by_label("IMG_04999.cr3").is_some());
    assert!(now.iter().any(|p| p.ends_with("IMG_04999.cr3")));
    assert!(
        now.len() <= first.len() * 2 + 8 * columns,
        "{} asked",
        now.len()
    );
    // In the same folder, the first cells come from the cache going back.
    press(&mut h, Key::Home, Modifiers::NONE);
    settle_thumbnails(&mut h);
    assert_eq!(
        asked(&raws).iter().filter(|p| **p == first[0]).count(),
        1,
        "already made"
    );
}

#[test]
fn a_placeholder_stands_in_and_the_frames_go_on_until_a_thumbnail_is_made() {
    let (mut h, raws) = grid_harness(40, PickerView::Grid);
    raws.hold.store(true, Ordering::Relaxed);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    // The worker holds the first; every cell is drawn all the same, and
    // the keyboard answers.
    h.try_run().ok();
    assert!(h.query_by_label("IMG_00000.cr3").is_some());
    assert!(h.query_by_label("IMG_00001.cr3").is_some());
    press(&mut h, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(at(&h), 1);
    let app = h.state().handle().clone();
    let files_service = app.service(&FILES).unwrap();
    let path = Path::new("/raws/IMG_00000.cr3");
    let meta = files_service.file_system().metadata(path).unwrap();
    let previews = files_service.previews();
    assert!(matches!(previews.thumbnail(path, &meta), Shown::Loading));
    assert!(previews.describe()["queued"].as_u64() > Some(0));
    // Made once it is let go.
    raws.hold.store(false, Ordering::Relaxed);
    settle_thumbnails(&mut h);
    assert!(matches!(previews.thumbnail(path, &meta), Shown::Ready(_)));
}

#[test]
fn the_arrows_move_in_two_dimensions_home_and_end_and_enter_as_in_the_list() {
    let (mut h, _) = grid_harness(30, PickerView::Grid);
    let p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    settle_thumbnails(&mut h);
    let columns = state(&h, "columns").as_u64().unwrap();
    assert!(columns > 1);
    assert_eq!(at(&h), 0);
    // The folder comes first, then the files: 31 entries.
    press(&mut h, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(at(&h), 1);
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(at(&h), 1 + columns);
    press(&mut h, Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(at(&h), columns);
    press(&mut h, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(at(&h), 0);
    press(&mut h, Key::End, Modifiers::NONE);
    assert_eq!(at(&h), 30);
    assert_eq!(highlighted(&h), "IMG_00029.cr3");
    press(&mut h, Key::Home, Modifiers::NONE);
    assert_eq!(at(&h), 0);
    // Enter goes into a folder...
    assert_eq!(highlighted(&h), "Selects/");
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_path(state(&h, "dir"), "/raws/Selects");
    press(&mut h, Key::Backspace, Modifiers::NONE);
    settle_thumbnails(&mut h);
    // ...and chooses a file.
    press(&mut h, Key::End, Modifiers::NONE);
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        result(&mut h, &p).unwrap(),
        Chosen::Paths(vec![PathBuf::from("/raws/IMG_00029.cr3")])
    );
}

#[test]
fn shift_extends_the_selection_in_the_grid() {
    let (mut h, _) = grid_harness(20, PickerView::Grid);
    let _p = choose(&mut h, FileRequest::open_many("Many").directory("/raws"));
    settle_thumbnails(&mut h);
    press(&mut h, Key::ArrowRight, Modifiers::NONE);
    press(&mut h, Key::ArrowRight, Modifiers::SHIFT);
    assert_eq!(selected(&h), ["IMG_00000.cr3", "IMG_00001.cr3"]);
    let columns = state(&h, "columns").as_u64().unwrap() as usize;
    press(&mut h, Key::ArrowDown, Modifiers::SHIFT);
    assert_eq!(selected(&h).len(), columns + 2);
    press(&mut h, Key::End, Modifiers::SHIFT);
    assert_eq!(selected(&h).len(), 20);
}

#[test]
fn the_field_keeps_the_keys_that_edit_its_text() {
    let (mut h, _) = grid_harness(20, PickerView::Grid);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    settle_thumbnails(&mut h);
    type_in(&mut h, "IMG");
    assert_eq!(at(&h), 0);
    press(&mut h, Key::ArrowRight, Modifiers::NONE);
    press(&mut h, Key::End, Modifiers::NONE);
    assert_eq!(at(&h), 0, "the cursor in the text moved, not the highlight");
    // Up and Down have no use there: they move the highlight, as in the list.
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert!(at(&h) > 0);
}

#[test]
fn tab_reaches_a_cell_and_the_focus_follows_the_arrows_through_a_long_grid() {
    let (mut h, _) = grid_harness(2000, PickerView::Grid);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    settle_thumbnails(&mut h);
    let stop = walk::reach(&mut h, walk::TAB, "IMG_00000.cr3", 60).expect("Tab reaches the cells");
    assert_eq!(stop.role, Role::ListBoxOption);
    settle_thumbnails(&mut h);
    assert_eq!(highlighted(&h), "IMG_00000.cr3");
    press(&mut h, Key::ArrowRight, Modifiers::NONE);
    settle_thumbnails(&mut h);
    assert_eq!(highlighted(&h), "IMG_00001.cr3");
    assert_eq!(walk::focused(&h).unwrap().name, "IMG_00001.cr3");
    // Far away: the cell is not drawn when the key is pressed, and has the
    // focus once it is, in view.
    press(&mut h, Key::End, Modifiers::NONE);
    settle_thumbnails(&mut h);
    let stop = walk::focused(&h).expect("the focus followed");
    assert_eq!(stop.name, "IMG_01999.cr3");
    assert!(stop.visible, "{stop}");
    // Enter there, as in the list.
    press(&mut h, Key::Home, Modifiers::NONE);
    settle_thumbnails(&mut h);
    assert_eq!(highlighted(&h), "Selects/");
    assert_eq!(walk::focused(&h).unwrap().name, "Selects");
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_path(state(&h, "dir"), "/raws/Selects");
    assert!(h.get_by_label("Filter, or type a path").is_focused());
}

#[test]
fn a_click_selects_a_double_click_opens_in_the_grid() {
    let (mut h, _) = grid_harness(6, PickerView::Grid);
    let p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    settle_thumbnails(&mut h);
    h.get_by_label("IMG_00002.cr3").click();
    settle_thumbnails(&mut h);
    assert_eq!(highlighted(&h), "IMG_00002.cr3");
    assert!(p.take().is_none(), "a click does not open");
    // Back to the field, whose keys go on.
    assert!(h.get_by_label("Filter, or type a path").is_focused());
    let pos = h.get_by_label("IMG_00003.cr3").rect().center();
    {
        let events = &mut h.input_mut().events;
        events.push(egui::Event::PointerMoved(pos));
        for _ in 0..2 {
            for pressed in [true, false] {
                events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
            }
        }
    }
    assert_eq!(
        result(&mut h, &p).unwrap(),
        Chosen::Paths(vec![PathBuf::from("/raws/IMG_00003.cr3")])
    );
}

#[test]
fn the_view_and_the_zoom_are_kept_for_the_next_picker() {
    use egui_pop_api::files::browser::ThumbZoom;
    let (mut h, _) = grid_harness(40, PickerView::List);
    let app = h.state().handle().clone();
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    h.get_by_label("Thumbnails").click();
    settle_thumbnails(&mut h);
    assert_eq!(state(&h, "view"), "thumbnails");
    assert_eq!(files::view(&app), PickerView::Grid);
    // A count per row: five at first.
    assert_eq!(files::thumbnail_zoom(&app), ThumbZoom::default());
    assert_eq!(state(&h, "thumbnails_per_row"), 5);
    assert_eq!(state(&h, "columns"), 5);
    // Ctrl and + or -, and Ctrl and the wheel (which egui reads as a zoom).
    press(&mut h, Key::Plus, Modifiers::COMMAND);
    settle_thumbnails(&mut h);
    assert_eq!(files::thumbnail_zoom(&app), ThumbZoom::PerRow(4));
    assert_eq!(state(&h, "columns"), 4);
    press(&mut h, Key::Minus, Modifiers::COMMAND);
    settle_thumbnails(&mut h);
    assert_eq!(files::thumbnail_zoom(&app), ThumbZoom::PerRow(5));
    let over = h.get_by_label("IMG_00000.cr3").rect().center();
    h.hover_at(over);
    h.input_mut().events.push(egui::Event::Zoom(0.8));
    settle_thumbnails(&mut h);
    assert_eq!(files::thumbnail_zoom(&app), ThumbZoom::PerRow(6));
    // A slider says it too, and the zoom stays within its limits: as many
    // as fit, one across.
    let slider = h.get_by_role_and_label(Role::Slider, "Thumbnail size");
    assert!(slider.rect().width() > 0.0);
    for _ in 0..40 {
        press(&mut h, Key::Minus, Modifiers::COMMAND);
    }
    settle_thumbnails(&mut h);
    let most = state(&h, "columns").as_u64().unwrap();
    assert!(most > 6);
    assert_eq!(files::thumbnail_zoom(&app), ThumbZoom::PerRow(most as u32));
    assert!(state(&h, "thumbnail_size").as_f64().unwrap() >= f64::from(files::THUMBNAIL_MIN_SIZE));
    for _ in 0..40 {
        press(&mut h, Key::Plus, Modifiers::COMMAND);
    }
    settle_thumbnails(&mut h);
    assert_eq!(files::thumbnail_zoom(&app), ThumbZoom::PerRow(1));
    assert_eq!(state(&h, "columns"), 1);
    // A second picker opens as the first was left.
    key(&mut h, Key::Escape, Modifiers::NONE);
    key(&mut h, Key::Escape, Modifiers::NONE);
    settle(&mut h);
    assert!(app.service(&FILES).unwrap().open_ids().is_empty());
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    settle_thumbnails(&mut h);
    assert_eq!(state(&h, "view"), "thumbnails");
    assert_eq!(state(&h, "thumbnails_per_row"), 1);
    assert_eq!(state(&h, "columns"), 1);
    // Back to the list: the grid's queue is dropped.
    h.get_by_label("Details").click();
    settle_thumbnails(&mut h);
    assert_eq!(files::view(&app), PickerView::List);
    assert!(h.query_by_label("Thumbnail size").is_none());
    assert_eq!(
        h.state().handle().debug_snapshot()["files"]["previews"]["queued"],
        0
    );
}

#[test]
fn an_old_thumbnail_size_in_points_is_read_as_a_count_per_row() {
    use egui_pop_api::files::browser::ThumbZoom;
    let (mut h, _) = grid_harness(40, PickerView::Grid);
    let app = h.state().handle().clone();
    // A settings file an older version saved: a size in points.
    let doc = egui_pop_model::values::SettingsDoc {
        values: [(files::THUMBNAIL_SIZE.to_string(), json!(256.0))].into(),
    };
    egui_pop_core::lock(&app.store()).import(&doc, &Origin::Remote("file".into()));
    assert_eq!(files::thumbnail_zoom(&app), ThumbZoom::Points(256.0));
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    settle_thumbnails(&mut h);
    // Converted at the grid's width, then kept as a count.
    let columns = state(&h, "columns").as_u64().unwrap() as u32;
    assert!((2..=4).contains(&columns), "{columns}");
    assert_eq!(files::thumbnail_zoom(&app), ThumbZoom::PerRow(columns));
    let side = state(&h, "thumbnail_size").as_f64().unwrap();
    assert!(side >= 200.0, "{side}");
}

// The columns and the order.

/// A folder of files whose size and date disagree with their names.
fn sortable() -> SharedFs {
    let at = |s| Some(UNIX_EPOCH + Duration::from_secs(s));
    Arc::new(
        MemoryFs::new()
            .file_at("/d/IMG_10.jpg", vec![0; 3000], at(100))
            .file_at("/d/IMG_9.jpg", vec![0; 10], at(300))
            .file_at("/d/notes.txt", vec![0; 500], at(200))
            .file("/d/README", vec![0; 1])
            .dir("/d/Trips")
            .dir("/d/Albums"),
    )
}

fn sort_harness() -> Harness<'static, App> {
    let app = App::builder()
        .plugin(FilesPlugin::in_app().file_system(sortable()))
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    // The window holds the dialog: without the pane, all the columns fit.
    files::want_preview(app.handle(), false);
    Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app)
}

fn shown_names(h: &Harness<'static, App>) -> Vec<String> {
    let names = picker_state(h, "shown");
    let names = names.as_array().unwrap().iter();
    names.map(|n| n.as_str().unwrap().to_string()).collect()
}

fn header_click(h: &mut Harness<'static, App>, name: &str) {
    row(h, name).click();
    settle(h);
}

#[test]
fn names_read_naturally_with_folders_first() {
    let mut h = sort_harness();
    let _p = choose(&mut h, FileRequest::open("Open").directory("/d"));
    assert_eq!(
        shown_names(&h),
        [
            "Albums/",
            "Trips/",
            "IMG_9.jpg",
            "IMG_10.jpg",
            "notes.txt",
            "README"
        ]
    );
    assert_eq!(picker_state(&h, "sort"), "name");
    assert_eq!(picker_state(&h, "folders_first"), true);
    // Ascending by name at first: the arrow's name says so.
    assert!(
        h.query_by_role_and_label(Role::Button, "Name, sorted ascending")
            .is_some()
    );
    egui_pop_test::assert_all_named(&h);
}

#[test]
fn a_header_sorts_turns_and_is_kept_for_the_next_picker() {
    let mut h = sort_harness();
    let app = h.state().handle().clone();
    let p = choose(&mut h, FileRequest::open("Open").directory("/d"));
    // The newest first, folders still first (they have no time here).
    header_click(&mut h, "Modified");
    assert_eq!(
        shown_names(&h),
        [
            "Albums/",
            "Trips/",
            "IMG_9.jpg",
            "notes.txt",
            "IMG_10.jpg",
            "README"
        ]
    );
    assert!(
        h.query_by_role_and_label(Role::Button, "Modified, sorted descending")
            .is_some()
    );
    assert_eq!(files::sort_order(&app).as_text(), "-modified");
    // The same header again turns it; what has no time stays last.
    header_click(&mut h, "Modified, sorted descending");
    assert_eq!(
        shown_names(&h)[2..],
        ["IMG_10.jpg", "notes.txt", "IMG_9.jpg", "README"]
    );
    assert_eq!(files::sort_order(&app).as_text(), "modified");
    // The largest first.
    header_click(&mut h, "Size");
    assert_eq!(
        shown_names(&h)[2..],
        ["IMG_10.jpg", "notes.txt", "IMG_9.jpg", "README"]
    );
    header_click(&mut h, "Size, sorted descending");
    assert_eq!(
        shown_names(&h)[2..],
        ["README", "IMG_9.jpg", "notes.txt", "IMG_10.jpg"]
    );
    // By extension, those without one first.
    header_click(&mut h, "Type");
    assert_eq!(
        shown_names(&h)[2..],
        ["README", "IMG_9.jpg", "IMG_10.jpg", "notes.txt"]
    );
    assert_eq!(files::sort_order(&app).as_text(), "type");
    // A click on a header leaves the keys where they were.
    assert!(h.get_by_label("Filter, or type a path").is_focused());

    cancel(&mut h, &p);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/d"));
    assert_eq!(picker_state(&h, "sort"), "type");
    assert!(
        h.query_by_role_and_label(Role::Button, "Type, sorted ascending")
            .is_some()
    );
}

#[test]
fn nonsense_in_the_store_is_the_order_by_name() {
    let mut h = sort_harness();
    let app = h.state().handle().clone();
    assert_eq!(files::sort_order(&app).as_text(), "name");
    let store = app.store();
    egui_pop_core::lock(&store)
        .set(
            Set::new(
                files::SORT,
                Change::To(Value::Text("colour".into())),
                Origin::User,
            )
            .by(&OwnerId::FRAMEWORK),
        )
        .unwrap();
    let _p = choose(&mut h, FileRequest::open("Open").directory("/d"));
    assert_eq!(picker_state(&h, "sort"), "name");
}

#[test]
fn the_highlight_stays_on_its_entry_through_a_new_order() {
    let mut h = sort_harness();
    let _p = choose(&mut h, FileRequest::open("Open").directory("/d"));
    click(&mut h, "notes.txt", Modifiers::NONE);
    assert_eq!(highlighted(&h), "notes.txt");
    let before = picker_state(&h, "highlight");
    header_click(&mut h, "Name, sorted ascending");
    assert_eq!(highlighted(&h), "notes.txt");
    assert_ne!(picker_state(&h, "highlight"), before);
}

#[test]
fn folders_first_is_a_setting_the_box_turns() {
    let mut h = sort_harness();
    let app = h.state().handle().clone();
    assert!(files::folders_first(&app));
    let p = choose(&mut h, FileRequest::open("Open").directory("/d"));
    h.get_by_role_and_label(Role::CheckBox, "Folders first")
        .click();
    settle(&mut h);
    assert!(!files::folders_first(&app));
    assert_eq!(
        shown_names(&h),
        [
            "Albums/",
            "IMG_9.jpg",
            "IMG_10.jpg",
            "notes.txt",
            "README",
            "Trips/"
        ]
    );
    cancel(&mut h, &p);
    // Kept, and the setting itself moves an open picker.
    let _p = choose(&mut h, FileRequest::open("Open").directory("/d"));
    assert_eq!(picker_state(&h, "folders_first"), false);
    files::want_folders_first(&app, true);
    settle(&mut h);
    assert_eq!(shown_names(&h)[..2], ["Albums/", "Trips/"]);
}

#[test]
fn a_row_says_its_facts_and_a_folder_has_no_size() {
    let mut h = sort_harness();
    let _p = choose(&mut h, FileRequest::open("Open").directory("/d"));
    let description =
        |h: &Harness<'static, App>, name: &str| row(h, name).accesskit_node().description();
    assert_eq!(
        description(&h, "IMG_10.jpg").as_deref(),
        Some("1970-01-01 00:01 UTC, 3.0 KB, JPG")
    );
    assert_eq!(description(&h, "README").as_deref(), Some("1 B, File"));
    assert_eq!(description(&h, "Albums").as_deref(), Some("Folder"));
}

#[test]
fn choosing_a_folder_has_no_columns_that_would_say_nothing() {
    let mut h = sort_harness();
    let _p = choose(&mut h, FileRequest::folder("Folder").directory("/d"));
    assert!(
        h.query_by_role_and_label(Role::Button, "Modified")
            .is_some()
    );
    assert!(h.query_by_role_and_label(Role::Button, "Size").is_none());
    assert!(h.query_by_role_and_label(Role::Button, "Type").is_none());
}

#[test]
fn the_grid_follows_the_same_order_and_its_headers_sort() {
    let app = App::builder()
        .plugin(FilesPlugin::in_app().file_system(sortable()))
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    let handle = app.handle().clone();
    files::want_view(&handle, PickerView::Grid);
    files::want_preview(&handle, false);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/d"));
    assert_eq!(picker_state(&h, "view"), "thumbnails");
    header_click(&mut h, "Size");
    assert_eq!(
        shown_names(&h)[2..],
        ["IMG_10.jpg", "notes.txt", "IMG_9.jpg", "README"]
    );
    // The cells lie in that order.
    let x = |h: &Harness<'static, App>, name: &str| row(h, name).rect().left();
    assert!(x(&h, "IMG_10.jpg") < x(&h, "notes.txt"));
    assert!(x(&h, "notes.txt") < x(&h, "IMG_9.jpg"));
    assert_eq!(files::sort_order(&handle).as_text(), "-size");
    // The list's keeps it.
    h.get_by_label("Details").click();
    settle(&mut h);
    assert_eq!(picker_state(&h, "view"), "details");
    assert!(row(&h, "IMG_10.jpg").rect().top() < row(&h, "notes.txt").rect().top());
}

#[test]
fn while_the_filter_ranks_the_headers_say_why_they_do_not_sort() {
    let mut h = sort_harness();
    let _p = choose(&mut h, FileRequest::open("Open").directory("/d"));
    type_in(&mut h, "img");
    assert!(row(&h, "Size").accesskit_node().is_disabled());
    // Not the order's arrow: the entries are not in that order now.
    assert!(row(&h, "Name").accesskit_node().is_disabled());
    row(&h, "Size").click();
    settle(&mut h);
    assert_eq!(picker_state(&h, "sort"), "name");
    // Emptied, they sort again.
    h.get_by_label("Filter, or type a path").focus();
    settle(&mut h);
    for _ in 0..3 {
        key(&mut h, Key::Backspace, Modifiers::NONE);
    }
    assert_eq!(field(&h), "");
    header_click(&mut h, "Size");
    assert_eq!(picker_state(&h, "sort"), "-size");
}

/// A memory folder that counts what is read of it.
#[derive(Debug)]
struct Counted {
    fs: MemoryFs,
    reads: AtomicUsize,
}

impl FileSystem for Counted {
    fn read_dir(&self, dir: &Path) -> std::io::Result<Vec<DirItem>> {
        self.fs.read_dir(dir)
    }
    fn metadata(&self, path: &Path) -> std::io::Result<Meta> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.fs.metadata(path)
    }
    fn read(&self, path: &Path, limit: usize) -> std::io::Result<Vec<u8>> {
        self.fs.read(path, limit)
    }
}

#[test]
fn a_long_folder_reads_each_fact_once_and_draws_only_the_rows_in_view() {
    let mut fs = MemoryFs::new().dir("/raws");
    for i in 0..2000 {
        fs = fs.file(format!("/raws/IMG_{i:05}.cr3"), vec![0; i % 7]);
    }
    let counted = Arc::new(Counted {
        fs,
        reads: AtomicUsize::new(0),
    });
    let reads = counted.clone();
    let request = FileRequest::open("Open").directory("/raws");
    let picker = files::FilePicker::new_in(&request, counted);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .with_max_steps(64)
        .build_ui_state(
            |ui, picker: &mut files::FilePicker| {
                picker.show(ui, &files::Places::default());
            },
            picker,
        );
    h.run();
    let read = || reads.reads.load(Ordering::Relaxed);
    // Only the rows in view are drawn; the listing reads each file's facts
    // once (off the interface thread on the system's file system).
    let (first, rows) = (read(), h.get_all_by_role(Role::Button).count());
    assert!(rows < 100, "{rows} widgets for 2000 rows");
    assert!(
        (2000..2010).contains(&first),
        "{first} reads for 2000 files"
    );
    assert!(h.query_by_label("IMG_00000.cr3").is_some());
    assert!(h.query_by_label("IMG_01999.cr3").is_none());
    // More frames read nothing more.
    h.run();
    assert_eq!(read(), first);
    // Sorting by size, then turning it, reads nothing: the facts are known.
    let size = files::sort::SortColumn::Size;
    h.state_mut()
        .set_sort(files::sort::PickerSort::default().click(size));
    h.run();
    assert_eq!(read(), first);
    let turned = h.state().sort.click(size);
    h.state_mut().set_sort(turned);
    h.run();
    assert_eq!(read(), first);
}

#[test]
fn the_arrows_bring_a_row_that_was_not_drawn_into_view() {
    let (mut h, _) = grid_harness(2000, PickerView::List);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    assert!(h.query_by_label("IMG_00200.cr3").is_none());
    for _ in 0..200 {
        h.key_press(Key::ArrowDown);
    }
    settle(&mut h);
    assert_eq!(at(&h), 200);
    let at = row(&h, "IMG_00200.cr3").rect();
    let top = row(&h, "Name, sorted ascending").rect().bottom();
    assert!(at.top() >= top - 1.0, "{at:?} under the headers at {top}");
    assert!(h.query_by_label("IMG_00000.cr3").is_none());
    // Back up, the same way.
    for _ in 0..200 {
        h.key_press(Key::ArrowUp);
    }
    settle(&mut h);
    assert!(h.query_by_label("IMG_00000.cr3").is_some());
}

#[test]
fn at_the_least_size_the_row_of_buttons_keeps_its_boxes() {
    let root = tree("least-footer");
    let mut h = large_harness();
    let _p = choose(
        &mut h,
        FileRequest::open("Open")
            .directory(&root)
            .filter("Images", &["png", "jpg"]),
    );
    let at = dialog(&h);
    drag(
        &mut h,
        at.max - egui::vec2(2.0, 2.0),
        egui::vec2(-2000.0, -2000.0),
    );
    let least = dialog(&h);
    assert!(least.width() < at.width(), "{least:?}");
    let boxes = h.get_by_role_and_label(Role::CheckBox, "Preview").rect();
    let cancel = h.get_by_role_and_label(Role::Button, "Cancel").rect();
    assert!(
        boxes.right() <= cancel.left(),
        "{boxes:?} runs into {cancel:?}"
    );
    let open = h.get_by_role_and_label(Role::Button, "Open").rect();
    assert!(open.right() <= least.right(), "{open:?} out of {least:?}");
    let _ = std::fs::remove_dir_all(root);
}

const FIELD: &str = "Filter, or type a path";

fn focused_name(h: &Harness<'static, App>) -> String {
    walk::focused(h).map(|s| s.name).unwrap_or_default()
}

#[test]
fn a_press_on_the_view_gives_the_keyboard_back_to_the_field() {
    let (mut h, _) = grid_harness(3, PickerView::List);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    click(&mut h, "Thumbnails", Modifiers::NONE);
    assert_eq!(state(&h, "view"), "thumbnails");
    assert!(h.get_by_label(FIELD).is_focused());
    h.event(egui::Event::Text("img".into()));
    settle(&mut h);
    assert_eq!(field(&h), "img");
    // A press on what is already on does the same.
    click(&mut h, "Thumbnails", Modifiers::NONE);
    assert!(h.get_by_label(FIELD).is_focused());
    click(&mut h, "Details", Modifiers::NONE);
    assert!(h.get_by_label(FIELD).is_focused());
    // By the keyboard, the focus stays where it is, to go on from there.
    walk::reach(&mut h, walk::SHIFT_TAB, "Thumbnails", 60).expect("Shift+Tab reaches the switch");
    press(&mut h, Key::Space, Modifiers::NONE);
    assert_eq!(state(&h, "view"), "thumbnails");
    assert_eq!(focused_name(&h), "Thumbnails");
}

#[test]
fn a_press_on_up_gives_the_keyboard_back_to_the_field() {
    let (mut h, _) = grid_harness(3, PickerView::List);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    click(&mut h, "Up", Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/");
    assert!(h.get_by_label(FIELD).is_focused());
}

/// A tree in memory for the breadcrumbs, the folder shown deep in it.
fn crumbs_fs() -> SharedFs {
    Arc::new(
        MemoryFs::new()
            .file("/top/file.txt", vec![0; 1])
            .file("/top/sub/a.png", vec![0; 1])
            .dir("/top/sub/empty")
            .dir("/top/IMG_10")
            .dir("/top/IMG_9")
            .dir("/top/.hidden"),
    )
}

fn crumbs_harness(fs: SharedFs) -> Harness<'static, App> {
    let app = App::builder()
        .plugin(FilesPlugin::in_app().file_system(fs))
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    Harness::builder()
        .with_size(egui::vec2(1100.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app)
}

#[test]
fn a_segment_opens_its_folder_and_the_field_keeps_the_keyboard() {
    let mut h = crumbs_harness(crumbs_fs());
    let _p = choose(
        &mut h,
        FileRequest::open("Open").directory("/top/sub/empty"),
    );
    click(&mut h, "Open folder top", Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/top");
    assert!(h.get_by_label(FIELD).is_focused());
    // The folder shown is a segment too: it says so, and it stays where it is.
    let current = row(&h, "Open folder top");
    assert_eq!(
        current.accesskit_node().description(),
        Some("The folder shown".to_string())
    );
    click(&mut h, "Open folder top", Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/top");
    assert!(h.query_by_label("Open folder sub").is_none());
    click(&mut h, &format!("Open folder {ROOT}"), Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/");
}

#[test]
fn a_segment_s_menu_lists_its_subfolders_by_name() {
    let mut h = crumbs_harness(crumbs_fs());
    let _p = choose(&mut h, FileRequest::open("Open").directory("/top/sub"));
    click(&mut h, "Subfolders of top", Modifiers::NONE);
    let names: Vec<String> = h
        .get_all_by_role(Role::Button)
        .filter_map(|n| n.accesskit_node().label())
        .filter(|l| ["IMG_9", "IMG_10", "sub", ".hidden", "file.txt"].contains(&l.as_str()))
        .collect();
    assert_eq!(names, ["IMG_9", "IMG_10", "sub"]);
    // The menu is as wide as its names, not as wide as it may get.
    assert!(row(&h, "IMG_10").rect().width() < 160.0);
    click(&mut h, "IMG_10", Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/top/IMG_10");
    assert!(h.get_by_label(FIELD).is_focused());
    // Closed by the pointer, nothing chosen: the keyboard is the field's again.
    click(&mut h, &format!("Subfolders of {ROOT}"), Modifiers::NONE);
    assert!(h.query_by_label("top").is_some());
    click(&mut h, &format!("Subfolders of {ROOT}"), Modifiers::NONE);
    assert!(h.query_by_label("top").is_none());
    assert!(h.get_by_label(FIELD).is_focused());
    // A folder with none says so.
    click(&mut h, "Subfolders of IMG_10", Modifiers::NONE);
    assert!(h.query_all_by_label("No subfolders").next().is_some());
}

#[test]
fn the_keyboard_reaches_every_segment_and_walks_its_menu() {
    let mut h = crumbs_harness(crumbs_fs());
    let _p = choose(&mut h, FileRequest::open("Open").directory("/top/sub"));
    let tour = walk::walk(&mut h, walk::SHIFT_TAB, 60);
    let names = tour.names();
    for name in [
        &format!("Open folder {ROOT}"),
        &format!("Subfolders of {ROOT}"),
        "Open folder top",
        "Subfolders of top",
        "Open folder sub",
        "Subfolders of sub",
    ] {
        assert!(names.contains(&name), "{name} not in {names:?}");
    }
    assert!(names.iter().all(|n| !n.is_empty()), "{names:?}");
    settle(&mut h);
    // By the keyboard, the menu takes the focus: the folder on the path first.
    walk::reach(&mut h, walk::TAB, "Subfolders of top", 60).expect("Tab reaches the chevron");
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(focused_name(&h), "sub");
    // The arrows go round the menu.
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(focused_name(&h), "IMG_9");
    press(&mut h, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(focused_name(&h), "sub");
    press(&mut h, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(focused_name(&h), "IMG_10");
    // Escape closes the menu, not the dialog, and the focus is back.
    press(&mut h, Key::Escape, Modifiers::NONE);
    assert!(h.query_by_label("IMG_9").is_none());
    assert_eq!(focused_name(&h), "Subfolders of top");
    assert_path(picker_state(&h, "dir"), "/top/sub");
    // Tab closes it too, rather than walking on under it.
    press(&mut h, Key::Enter, Modifiers::NONE);
    press(&mut h, Key::Tab, Modifiers::NONE);
    assert!(h.query_by_label("IMG_9").is_none());
    assert_eq!(focused_name(&h), "Subfolders of top");
    // Enter chooses, and the field has the keyboard.
    press(&mut h, Key::Enter, Modifiers::NONE);
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/top/IMG_9");
    assert!(h.get_by_label(FIELD).is_focused());
    // Enter on a segment goes there the same.
    walk::reach(&mut h, walk::SHIFT_TAB, "Open folder top", 60).expect("Shift+Tab reaches it");
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/top");
    assert!(h.get_by_label(FIELD).is_focused());
}

#[test]
fn ctrl_l_puts_the_folder_into_the_field() {
    let mut h = crumbs_harness(crumbs_fs());
    let _p = choose(&mut h, FileRequest::open("Open").directory("/top/sub"));
    walk::reach(&mut h, walk::TAB, "a.png", 60).expect("Tab reaches the rows");
    press(&mut h, Key::L, Modifiers::COMMAND);
    assert_path(field(&h), "/top/sub/");
    assert!(h.get_by_label(FIELD).is_focused());
    // The cursor is at the end: typing goes on from the folder, and Enter goes.
    h.event(egui::Event::Text("empty".into()));
    settle(&mut h);
    assert_path(field(&h), "/top/sub/empty");
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/top/sub/empty");
    assert_eq!(field(&h), "");
    // A path being typed is not replaced, a filter is.
    type_in(&mut h, "../..");
    press(&mut h, Key::L, Modifiers::COMMAND);
    assert_eq!(field(&h), "../..");
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/top");
    type_in(&mut h, "img");
    press(&mut h, Key::L, Modifiers::COMMAND);
    assert_path(field(&h), "/top/");
    // It is a command: rebindable, and an agent's too.
    let app = h.state().handle().clone();
    assert_eq!(app.keys_for(&CMD_EDIT_PATH), ["Ctrl+L"]);
    click(&mut h, &format!("Open folder {ROOT}"), Modifiers::NONE);
    h.state_mut()
        .run(&CMD_EDIT_PATH, json!({}), Origin::Agent("test".into()))
        .now()
        .unwrap()
        .unwrap();
    settle(&mut h);
    assert_path(field(&h), "/");
}

#[test]
fn a_slash_or_a_tilde_typed_on_the_list_starts_a_path() {
    let mut h = crumbs_harness(crumbs_fs());
    let _p = choose(&mut h, FileRequest::open("Open").directory("/top/sub"));
    for (typed, then) in [("/", "top"), ("~", "/x")] {
        walk::reach(&mut h, walk::TAB, "a.png", 60).expect("Tab reaches the rows");
        h.event(egui::Event::Text(typed.into()));
        settle(&mut h);
        assert_eq!(field(&h), typed);
        assert!(h.get_by_label(FIELD).is_focused());
        // Typing goes on after it, without selecting anything first.
        h.event(egui::Event::Text(then.into()));
        settle(&mut h);
        assert_eq!(field(&h), format!("{typed}{then}"));
        // Empty again, and out of a path: the rows take the keys again.
        type_clear(&mut h);
    }
    // Elsewhere than on the list, nothing is taken: a segment has the focus.
    walk::reach(&mut h, walk::SHIFT_TAB, "Open folder top", 60).expect("Shift+Tab reaches it");
    h.event(egui::Event::Text("/".into()));
    settle(&mut h);
    assert_eq!(field(&h), "");
}

/// The field emptied, with the keys a person would press.
fn type_clear(h: &mut Harness<'static, App>) {
    while !field(h).is_empty() {
        press(h, Key::Backspace, Modifiers::NONE);
    }
}

#[test]
fn the_picker_on_its_own_reads_ctrl_l_itself() {
    let picker = files::FilePicker::new_in(
        &FileRequest::open("Open").directory("/top/sub"),
        crumbs_fs(),
    );
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 600.0))
        .build_ui_state(
            |ui, p: &mut files::FilePicker| {
                p.show(ui, &files::Places::default());
            },
            picker,
        );
    h.run();
    walk::press(
        &mut h,
        Press {
            modifiers: Modifiers::COMMAND,
            key: Key::L,
        },
    );
    h.run();
    assert_path(h.state().text.clone(), "/top/sub/");
}

#[test]
fn saving_ctrl_l_keeps_the_name_and_a_path_brings_it_back() {
    let fs: SharedFs = Arc::new(MemoryFs::new().file("/d/a.txt", vec![0; 1]).dir("/d/sub"));
    let mut h = saving_harness(Some(fs));
    let p = choose(
        &mut h,
        FileRequest::save("Save", "name.png").directory("/d"),
    );
    press(&mut h, Key::L, Modifiers::COMMAND);
    assert_path(field(&h), "/d/name.png");
    // The stem is selected, as it is on opening: typing replaces it.
    save_as(&mut h, "other");
    let got = result(&mut h, &p).unwrap();
    assert!(matches!(got, Chosen::Paths(ref paths) if paths[0] == Path::new("/d/other.png")));

    let _p = choose(
        &mut h,
        FileRequest::save("Save", "name.png").directory("/d"),
    );
    h.get_by_label("File name, or a path").type_text("edited");
    settle(&mut h);
    assert_eq!(field(&h), "edited.png");
    walk::reach(&mut h, walk::TAB, "sub", 60).expect("Tab reaches the rows");
    h.event(egui::Event::Text("/".into()));
    settle(&mut h);
    assert_path(field(&h), "/");
    h.event(egui::Event::Text("d/sub".into()));
    settle(&mut h);
    press(&mut h, Key::Enter, Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/d/sub");
    assert_eq!(field(&h), "edited.png");
}

/// A path too long for the row, in the least dialog, the grid's controls beside it.
fn narrow_harness(fs: SharedFs) -> Harness<'static, App> {
    let h = crumbs_harness(fs);
    let app = h.state().handle().clone();
    files::want_dialog_size(&app, files::PICKER_MIN_SIZE);
    files::want_view(&app, PickerView::Grid);
    h
}

#[test]
fn a_long_path_in_a_narrow_dialog_keeps_its_end_and_collapses_its_start() {
    let deep = "/one-long-folder-name/two-long-folder-name/three-long-folder-name/four-folder/five";
    let fs: SharedFs = Arc::new(MemoryFs::new().dir(deep).dir(format!("{deep}/six")));
    let mut h = narrow_harness(fs);
    let _p = choose(&mut h, FileRequest::open("Open").directory(deep));
    let at = dialog(&h);
    assert!(at.width() < 800.0, "{at:?}");
    // The end of the path is there, its chevron too, inside the dialog.
    for name in ["Open folder five", "Subfolders of five"] {
        let r = row(&h, name).rect();
        assert!(r.right() <= at.right(), "{name} {r:?} out of {at:?}");
    }
    // The start is behind a button, in the same row and order.
    assert!(h.query_by_label(&format!("Open folder {ROOT}")).is_none());
    assert!(
        h.query_by_label("Open folder one-long-folder-name")
            .is_none()
    );
    let above = row(&h, "Folders above").rect();
    assert!(above.right() <= row(&h, "Open folder five").rect().left());
    // Its menu holds them, the nearest first.
    click(&mut h, "Folders above", Modifiers::NONE);
    let names: Vec<String> = h
        .get_all_by_role(Role::Button)
        .filter_map(|n| n.accesskit_node().label())
        .filter(|l| l == ROOT || l == "one-long-folder-name")
        .collect();
    assert_eq!(names, ["one-long-folder-name", ROOT]);
    click(&mut h, ROOT, Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/");
    // Now short: nothing collapses.
    assert!(h.query_by_label("Folders above").is_none());
    assert!(h.query_by_label(&format!("Open folder {ROOT}")).is_some());
}

#[test]
fn with_too_little_room_beside_the_controls_the_breadcrumbs_take_their_own_row() {
    let deep = "/one-long-folder-name/two-long-folder-name/three";
    let fs: SharedFs = Arc::new(MemoryFs::new().dir(deep));
    let mut h = narrow_harness(fs);
    // Saving adds New folder to the row, and the grid its slider.
    let _p = choose(&mut h, FileRequest::save("Save", "a.png").directory(deep));
    let at = dialog(&h);
    let up = row(&h, "Up").rect();
    let crumb = row(&h, "Open folder three").rect();
    assert!(crumb.top() >= up.bottom(), "{crumb:?} beside {up:?}");
    assert!(crumb.right() <= at.right(), "{crumb:?} out of {at:?}");
    // The field comes after them, and nothing overlaps.
    let field = h.get_by_label("File name, or a path").rect();
    assert!(field.top() >= crumb.bottom(), "{field:?} under {crumb:?}");
}

#[test]
fn a_name_too_long_for_the_row_alone_is_cut_and_stays_inside() {
    let name = "a-name-so-long-that-no-dialog-of-the-least-size-has-room-for-it-in-its-row-of-controls-and-even-a-row-of-its-own-would-not-hold-it-at-all-really";
    let deep = format!("/top/{name}");
    let fs: SharedFs = Arc::new(MemoryFs::new().dir(&deep));
    let mut h = narrow_harness(fs);
    let _p = choose(&mut h, FileRequest::open("Open").directory(&deep));
    let at = dialog(&h);
    let chevron = row(&h, &format!("Subfolders of {name}")).rect();
    assert!(chevron.right() <= at.right(), "{chevron:?} out of {at:?}");
    assert!(row(&h, &format!("Open folder {name}")).rect().width() > 40.0);
}

// Grouped files.

/// A shoot in memory: a RAW with its sidecars, a RAW with one, a JPEG with no
/// RAW, a sidecar that goes with nothing, a hidden file, a folder.
fn shoot() -> SharedFs {
    let at = |s| Some(UNIX_EPOCH + Duration::from_secs(s));
    Arc::new(
        MemoryFs::new()
            .file_at("/s/IMG_1.cr3", vec![0; 30], at(100))
            .file_at("/s/IMG_1.xmp", vec![0; 9000], at(900))
            .file_at("/s/IMG_1.jpg", vec![0; 8000], at(800))
            .file_at("/s/IMG_2.cr3", vec![0; 20], at(200))
            .file_at("/s/IMG_2.cr3.xmp", vec![0; 7000], at(700))
            .file_at("/s/alone.jpg", vec![0; 10], at(300))
            .file_at("/s/stray.xmp", vec![0; 5], at(400))
            .file_at("/s/.IMG_2.xmp", vec![0; 5], at(500))
            .dir("/s/Selects"),
    )
}

fn photo_rule() -> Arc<SidecarRule> {
    Arc::new(SidecarRule::new("test.photos", &["cr3"], &["xmp", "jpg"]).badge("jpg", "JPEG"))
}

fn grouped_harness(fs: SharedFs) -> Harness<'static, App> {
    let app = App::builder()
        .plugin(
            FilesPlugin::in_app()
                .without_builtin_previews()
                .file_system(fs)
                .grouping(photo_rule()),
        )
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    files::want_preview(app.handle(), false);
    Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app)
}

fn group_result(
    h: &mut Harness<'static, App>,
    p: &Pending,
) -> (Vec<PathBuf>, Vec<files::groups::FileGroup>) {
    for _ in 0..4 {
        settle(h);
        if let Some(r) = p.take() {
            let Ok(Chosen::Paths(paths)) = files::chosen(&r) else {
                panic!("{r:?}");
            };
            return (paths, files::chosen_groups(&r));
        }
    }
    panic!("no result");
}

const ENTRIES: [&str; 5] = [
    "Selects/",
    "alone.jpg",
    "IMG_1.cr3",
    "IMG_2.cr3",
    "stray.xmp",
];

/// The badges drawn: what each says, and where.
fn badges(h: &Harness<'static, App>) -> Vec<(String, egui::Rect)> {
    let drawn = egui_pop_core::indicator::drawn(&h.ctx);
    drawn
        .into_iter()
        .filter(|r| r.id.starts_with("files.badge:"))
        .map(|r| {
            let at = egui::pos2(r.rect[0], r.rect[1]);
            let size = egui::vec2(r.rect[2], r.rect[3]);
            (r.text.unwrap(), egui::Rect::from_min_size(at, size))
        })
        .collect()
}

#[test]
fn a_raw_and_its_sidecars_are_one_entry_and_choosing_it_gives_the_raw() {
    let mut h = grouped_harness(shoot());
    let p = choose(&mut h, FileRequest::open("Open").directory("/s"));
    assert_eq!(shown_names(&h), ENTRIES);
    assert_eq!(state(&h, "grouped"), true);
    assert_eq!(
        state(&h, "groups")[0],
        json!({
            "main": "IMG_1.cr3",
            "members": ["IMG_1.xmp", "IMG_1.jpg"],
            "badges": ["XMP", "JPEG"],
        })
    );
    // The badges are there, and take nothing from the next column.
    let main = "IMG_1.cr3 · Grouped with IMG_1.xmp, IMG_1.jpg";
    let row_rect = row(&h, main).rect();
    let marks: Vec<(String, egui::Rect)> = badges(&h)
        .into_iter()
        .filter(|(_, at)| row_rect.contains_rect(*at))
        .collect();
    let says: Vec<&str> = marks.iter().map(|(text, _)| text.as_str()).collect();
    // Painted from the end of the column: the last first.
    assert_eq!(says, ["+JPEG", "+XMP"]);
    let cell = row(&h, main);
    assert_eq!(
        cell.accesskit_node().description().as_deref(),
        Some("1970-01-01 00:01 UTC, 30 B, CR3")
    );
    let name_ends = row(&h, "Modified").rect().left();
    assert!(marks[0].1.right() <= name_ends, "over the next column");
    assert!(
        marks[1].1.right() <= marks[0].1.left(),
        "one over the other"
    );

    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    key(&mut h, Key::Enter, Modifiers::NONE);
    let (paths, groups) = group_result(&mut h, &p);
    assert_eq!(paths, [PathBuf::from("/s/IMG_1.cr3")]);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].main, Path::new("/s/IMG_1.cr3"));
    assert_eq!(
        groups[0].members,
        [Path::new("/s/IMG_1.xmp"), Path::new("/s/IMG_1.jpg")]
    );
    assert_eq!(groups[0].badges, ["XMP", "JPEG"]);
}

#[test]
fn without_a_grouping_declared_nothing_groups_and_no_switch_shows() {
    let app = App::builder()
        .plugin(FilesPlugin::in_app().file_system(shoot()))
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    let p = choose(&mut h, FileRequest::open("Open").directory("/s"));
    assert_eq!(shown_names(&h).len(), 8);
    assert_eq!(state(&h, "grouped"), false);
    assert!(h.query_by_label("Group files").is_none());
    assert!(badges(&h).is_empty());
    let app = h.state().handle().clone();
    let f = app.service(&FILES).unwrap();
    f.deliver(f.open_ids()[0], Some(vec!["/s/IMG_1.cr3".into()]))
        .unwrap();
    let (_, groups) = group_result(&mut h, &p);
    assert!(groups.is_empty());
}

#[test]
fn a_filter_refusing_the_main_file_leaves_its_sidecars_entries_of_their_own() {
    let mut h = grouped_harness(shoot());
    let _p = choose(
        &mut h,
        FileRequest::open("Open")
            .directory("/s")
            .filter("Sidecars", &["xmp"])
            .filter("Raws", &["cr3"]),
    );
    assert_eq!(
        shown_names(&h),
        ["Selects/", "IMG_1.xmp", "IMG_2.cr3.xmp", "stray.xmp"]
    );
    assert!(badges(&h).is_empty());
    // Accepted, the main file brings its group, whatever the filter says of the
    // others.
    let app = h.state().handle().clone();
    let f = app.service(&FILES).unwrap();
    let id = f.open_ids()[0];
    let mut picker = f.picker(id).unwrap();
    picker.set_filter(1);
    let names: Vec<String> = picker.visible().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["Selects", "IMG_1.cr3", "IMG_2.cr3"]);
    let group = picker.group_of(Path::new("/s/IMG_1.cr3")).unwrap();
    assert_eq!(group.member_names(), ["IMG_1.xmp", "IMG_1.jpg"]);
}

#[test]
fn several_groups_select_as_one_each_and_a_range_gives_their_main_files() {
    let mut h = grouped_harness(shoot());
    let p = choose(
        &mut h,
        FileRequest::open_many("Open")
            .directory("/s")
            .filter("Raws", &["cr3"]),
    );
    key(&mut h, Key::A, Modifiers::COMMAND);
    assert!(h.query_all_by_label("Selected: 2").next().is_some());
    key(&mut h, Key::Enter, Modifiers::COMMAND);
    let (paths, groups) = group_result(&mut h, &p);
    assert_eq!(
        paths,
        [PathBuf::from("/s/IMG_1.cr3"), PathBuf::from("/s/IMG_2.cr3")]
    );
    let mains: Vec<&Path> = groups.iter().map(|g| g.main.as_path()).collect();
    assert_eq!(
        mains,
        [Path::new("/s/IMG_1.cr3"), Path::new("/s/IMG_2.cr3")]
    );
    assert_eq!(groups[1].member_names(), ["IMG_2.cr3.xmp"]);
    assert_eq!(groups[1].badges, ["XMP"]);
}

#[test]
fn a_filter_finds_a_group_by_its_members_and_a_typed_path_takes_a_member_alone() {
    let mut h = grouped_harness(shoot());
    let _p = choose(&mut h, FileRequest::open("Open").directory("/s"));
    type_in(&mut h, "IMG_2.cr3.xmp");
    assert_eq!(shown_names(&h), ["IMG_2.cr3"]);

    // A path is a path: that file, and no group.
    let mut h = grouped_harness(shoot());
    let p = choose(&mut h, FileRequest::open("Open").directory("/s"));
    type_in(&mut h, "/s/IMG_1.jpg");
    let completions = state(&h, "completions");
    assert!(
        completions.to_string().contains("IMG_1.jpg"),
        "{completions}"
    );
    key(&mut h, Key::Enter, Modifiers::NONE);
    let (paths, groups) = group_result(&mut h, &p);
    assert_eq!(paths, [PathBuf::from("/s/IMG_1.jpg")]);
    assert!(groups.is_empty());
}

#[test]
fn an_entry_sorts_by_its_main_file_s_facts() {
    let mut h = grouped_harness(shoot());
    let _p = choose(&mut h, FileRequest::open("Open").directory("/s"));
    header_click(&mut h, "Size");
    assert_eq!(state(&h, "sort"), "-size");
    // By the raw's bytes, 30 and 20, not their sidecars' thousands.
    assert_eq!(
        shown_names(&h),
        [
            "Selects/",
            "IMG_1.cr3",
            "IMG_2.cr3",
            "alone.jpg",
            "stray.xmp"
        ]
    );
    header_click(&mut h, "Modified");
    assert_eq!(state(&h, "sort"), "-modified");
    // Selects has no date of its own in memory, and IMG_1's sidecars do not
    // bring it up: stray at 400, alone at 300, then the raws at 200 and 100.
    assert_eq!(
        shown_names(&h),
        [
            "Selects/",
            "stray.xmp",
            "alone.jpg",
            "IMG_2.cr3",
            "IMG_1.cr3"
        ]
    );
    header_click(&mut h, "Type");
    assert_eq!(
        shown_names(&h),
        [
            "Selects/",
            "IMG_1.cr3",
            "IMG_2.cr3",
            "alone.jpg",
            "stray.xmp"
        ]
    );
}

#[test]
fn the_switch_shows_every_file_is_kept_and_ends_groups() {
    let mut h = grouped_harness(shoot());
    let p = choose(&mut h, FileRequest::open_many("Open").directory("/s"));
    h.get_by_label("Group files").click();
    settle(&mut h);
    assert_eq!(state(&h, "grouped"), false);
    assert_eq!(state(&h, "groups"), json!([]));
    assert_eq!(shown_names(&h).len(), 8);
    assert!(badges(&h).is_empty());
    let app = h.state().handle().clone();
    assert!(!files::grouped(&app));

    row(&h, "IMG_1.xmp").click();
    settle(&mut h);
    assert_path(state(&h, "selected")[0].clone(), "/s/IMG_1.xmp");
    assert_eq!(state(&h, "selected").as_array().map(Vec::len), Some(1));
    assert_eq!(state(&h, "highlight"), 4);
    // The highlight on a member follows it into its group, and the member
    // leaves the selection.
    h.get_by_label("Group files").click();
    settle(&mut h);
    assert_eq!(shown_names(&h), ENTRIES);
    assert_eq!(state(&h, "selected"), json!([]));
    assert_eq!(state(&h, "highlight"), 2, "on the group that took it in");
    assert!(files::grouped(&app));

    // Off, a choice of the raw is the raw alone.
    h.get_by_label("Group files").click();
    settle(&mut h);
    row(&h, "IMG_1.cr3").click();
    settle(&mut h);
    key(&mut h, Key::Enter, Modifiers::COMMAND);
    let (paths, groups) = group_result(&mut h, &p);
    assert_eq!(paths, [PathBuf::from("/s/IMG_1.cr3")]);
    assert!(groups.is_empty());
}

#[test]
fn saving_choosing_a_folder_and_an_ungrouped_request_show_every_file() {
    let mut h = grouped_harness(shoot());
    let _p = choose(&mut h, FileRequest::save("Save", "new.cr3").directory("/s"));
    assert_eq!(state(&h, "grouped"), false);
    assert!(h.query_by_label("Group files").is_none());
    assert_eq!(shown_names(&h).len(), 8);
    key(&mut h, Key::Escape, Modifiers::NONE);
    key(&mut h, Key::Escape, Modifiers::NONE);

    let p = choose(
        &mut h,
        FileRequest::open("Open").directory("/s").ungrouped(),
    );
    assert_eq!(state(&h, "grouped"), false);
    assert!(h.query_by_label("Group files").is_none());
    assert_eq!(shown_names(&h).len(), 8);
    let app = h.state().handle().clone();
    let f = app.service(&FILES).unwrap();
    f.deliver(
        *f.open_ids().last().unwrap(),
        Some(vec!["/s/IMG_1.cr3".into()]),
    )
    .unwrap();
    let (_, groups) = group_result(&mut h, &p);
    assert!(groups.is_empty());
    // A request round-trips with it, and an old one groups.
    let request = FileRequest::open("Open").ungrouped();
    assert_eq!(FileRequest::from_json(&request.to_json()), Ok(request));
    let old = json!({ "kind": "open", "title": "Open" });
    assert!(FileRequest::from_json(&old).unwrap().group_files);
}

#[test]
fn whoever_answers_a_choice_gives_its_groups() {
    // As the system's chooser and an agent answer: a path, and no picker.
    let mut h = grouped_harness(shoot());
    let p = choose(&mut h, FileRequest::open_many("Open").directory("/s"));
    let app = h.state().handle().clone();
    let f = app.service(&FILES).unwrap();
    let paths = [
        "/s/IMG_2.cr3",
        "/s/alone.jpg",
        "/s/IMG_1.xmp",
        "/gone/a.cr3",
    ]
    .map(PathBuf::from);
    f.deliver(f.open_ids()[0], Some(paths.to_vec())).unwrap();
    let (given, groups) = group_result(&mut h, &p);
    assert_eq!(given, paths);
    assert_eq!(groups.len(), 1, "a member is that file, not its group");
    assert_eq!(groups[0].main, Path::new("/s/IMG_2.cr3"));
    let last = &h.state().handle().debug_snapshot()["files"]["last"][0]["outcome"];
    assert_path(last["groups"][0]["members"][0].clone(), "/s/IMG_2.cr3.xmp");
    assert_eq!(
        last["groups"][0]["members"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(
        h.state().handle().debug_snapshot()["files"]["groupings"],
        json!(["test.photos"])
    );
}

/// Sees `file.chosen`, and sends the choice to another raw.
#[derive(Default)]
struct Redirects(Arc<std::sync::Mutex<Vec<serde_json::Value>>>);

impl Plugin for Redirects {
    fn id(&self) -> PluginId {
        PluginId::from_static("redirects")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let seen = self.0.clone();
        ctx.before(STEP_CHOSEN, move |_, args| {
            seen.lock().unwrap().push(args["groups"].clone());
            let mut args = args.clone();
            args["paths"] = json!(["/s/IMG_2.cr3"]);
            Before::Redirect(args)
        });
        Ok(())
    }
}

#[test]
fn a_hook_sees_the_groups_and_a_redirect_gives_those_of_where_it_leads() {
    let plugin = Redirects::default();
    let seen = plugin.0.clone();
    let app = App::builder()
        .plugin(
            FilesPlugin::in_app()
                .file_system(shoot())
                .grouping(photo_rule()),
        )
        .plugin(plugin)
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    let p = choose(&mut h, FileRequest::open("Open").directory("/s"));
    let app = h.state().handle().clone();
    let f = app.service(&FILES).unwrap();
    f.deliver(f.open_ids()[0], Some(vec!["/s/IMG_1.cr3".into()]))
        .unwrap();
    let (paths, groups) = group_result(&mut h, &p);
    assert_eq!(paths, [PathBuf::from("/s/IMG_2.cr3")]);
    assert_eq!(groups[0].main, Path::new("/s/IMG_2.cr3"));
    assert_path(seen.lock().unwrap()[0][0]["main"].clone(), "/s/IMG_1.cr3");
}

/// Previews one extension, as an image, and says what it was asked.
#[derive(Debug, Default)]
struct JpegsOnly(std::sync::Mutex<Vec<PathBuf>>);

impl PreviewProvider for JpegsOnly {
    fn id(&self) -> &str {
        "jpegs"
    }
    fn handles(&self) -> Handles {
        Handles::new().mime(&["*/*"])
    }
    fn preview(&self, request: &PreviewRequest) -> Result<Option<Preview>, String> {
        self.0.lock().unwrap().push(request.path.clone());
        if request.extension().as_deref() != Some("jpg") {
            return Ok(None);
        }
        let image = egui::ColorImage::filled([12, 8], egui::Color32::GRAY);
        Ok(Some(
            Preview::new(Body::Image(Arc::new(image))).fact("From", "jpeg"),
        ))
    }
}

/// A picker of `shoot()`, with a provider of JPEGs.
fn stand_in_harness(view: PickerView, preview: bool) -> (Harness<'static, App>, Arc<JpegsOnly>) {
    let provider = Arc::new(JpegsOnly::default());
    let app = App::builder()
        .plugin(
            FilesPlugin::in_app()
                .without_builtin_previews()
                .file_system(shoot())
                .grouping(photo_rule()),
        )
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    let handle = app.handle().clone();
    let shared: Arc<dyn PreviewProvider> = provider.clone();
    handle.service(&FILES).unwrap().previews().register(shared);
    files::want_preview(&handle, preview);
    files::want_view(&handle, view);
    let h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    (h, provider)
}

fn asked(provider: &JpegsOnly) -> Vec<String> {
    let mut names: Vec<String> = provider
        .0
        .lock()
        .unwrap()
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names.dedup();
    names
}

#[test]
fn the_grid_asks_for_main_files_and_for_a_member_when_one_has_no_thumbnail() {
    let (mut h, provider) = stand_in_harness(PickerView::Grid, false);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/s"));
    // Rounds of the view: the raws, then their members in turn.
    for _ in 0..4 {
        settle_thumbnails(&mut h);
    }
    // IMG_1 has no preview: its XMP is asked, and its JPEG stands in. IMG_2 has
    // only an XMP, which gives nothing either.
    assert_eq!(
        asked(&provider),
        [
            "IMG_1.cr3",
            "IMG_1.jpg",
            "IMG_1.xmp",
            "IMG_2.cr3",
            "IMG_2.cr3.xmp",
            "alone.jpg",
            "stray.xmp",
        ]
    );
    assert!(badges(&h).iter().any(|(text, _)| text == "+XMP"));
    // A cell is said with its group's members.
    assert!(
        row(&h, "IMG_1.cr3 · Grouped with IMG_1.xmp, IMG_1.jpg")
            .rect()
            .width()
            > 0.0
    );
    // Arrows go through entries: a group is one cell.
    key(&mut h, Key::End, Modifiers::NONE);
    assert_eq!(at(&h), 4);
}

#[test]
fn a_member_is_not_asked_when_its_main_file_has_a_preview() {
    let provider = Arc::new(JpegsOnly::default());
    let fs: SharedFs = Arc::new(
        MemoryFs::new()
            .file("/j/a.jpg", vec![1; 4])
            .file("/j/a.xmp", vec![1; 4]),
    );
    let rule = SidecarRule::new("test.jpegs", &["jpg"], &["xmp"]);
    let app = App::builder()
        .plugin(
            FilesPlugin::in_app()
                .without_builtin_previews()
                .file_system(fs)
                .grouping(Arc::new(rule)),
        )
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    let handle = app.handle().clone();
    let shared: Arc<dyn PreviewProvider> = provider.clone();
    handle.service(&FILES).unwrap().previews().register(shared);
    files::want_view(&handle, PickerView::Grid);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/j"));
    settle_thumbnails(&mut h);
    assert_eq!(asked(&provider), ["a.jpg"]);
}

#[test]
fn the_pane_shows_a_member_s_image_for_a_main_file_without_one_and_its_own_facts() {
    let (mut h, _provider) = stand_in_harness(PickerView::List, true);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/s"));
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    for _ in 0..4 {
        settle(&mut h);
    }
    let preview = state(&h, "preview");
    assert_path(preview["path"].clone(), "/s/IMG_1.cr3");
    assert_path(preview["stand_in"].clone(), "/s/IMG_1.jpg");
    assert_eq!(preview["state"], "ready", "{preview}");
    assert!(h.query_by_label("Preview from IMG_1.jpg").is_some());
    // The raw's size, not the JPEG's.
    assert!(h.query_by_label("30 B").is_some());
    assert!(h.query_by_label("Grouped with").is_some());
    assert!(h.query_by_label("IMG_1.xmp").is_some());
    egui_pop_test::assert_all_named(&h);
    // A sidecar that is no image stands in for nothing.
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    for _ in 0..4 {
        settle(&mut h);
    }
    let preview = state(&h, "preview");
    assert_path(preview["path"].clone(), "/s/IMG_2.cr3");
    assert_eq!(preview["state"], "none", "{preview}");
    assert!(preview.get("stand_in").is_none());
}

#[test]
fn a_picker_on_its_own_takes_groupings_and_tells_its_caller_the_group() {
    let groupings = files::groups::Groupings::default();
    groupings.register(photo_rule());
    let mut picker = files::FilePicker::new_in(&FileRequest::open("Open").directory("/s"), shoot())
        .with_grouping(groupings.clone());
    let names: Vec<String> = picker.entries().into_iter().map(|e| e.name).collect();
    assert_eq!(names.len(), 5, "{names:?}");
    let group = picker.group_of(Path::new("/s/IMG_2.cr3")).unwrap();
    assert_eq!(group.member_names(), ["IMG_2.cr3.xmp"]);
    assert!(picker.group_of(Path::new("/s/alone.jpg")).is_none());
    // A rule taken away counts at the next listing.
    assert!(groupings.unregister("test.photos"));
    assert_eq!(picker.entries().len(), 8);
    assert!(picker.group_of(Path::new("/s/IMG_2.cr3")).is_none());
}

/// An import's options, as Helios asks them.
fn with_choices(request: FileRequest) -> FileRequest {
    request.check("only_new", "Only new photos", false).choice(
        "format",
        "Format",
        &[("jpeg", "JPEG"), ("tiff", "TIFF")],
        "jpeg",
    )
}

fn values(pairs: &[(&str, &str)]) -> files::ChoiceValues {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

#[test]
fn the_application_s_choices_come_back_with_the_paths() {
    let root = tree("choices");
    let mut h = harness(None);
    let before = h.state().handle().last_event();
    let p = choose(
        &mut h,
        with_choices(FileRequest::open("Import").directory(root.join("photos"))),
    );
    // Above the buttons, with their names.
    let check = h.get_by_role_and_label(Role::CheckBox, "Only new photos");
    assert_eq!(check.accesskit_node().toggled(), Some(Toggled::False));
    check.click();
    settle(&mut h);
    h.get_by_role_and_label(Role::ComboBox, "Format").click();
    settle(&mut h);
    h.get_by_label("TIFF").click();
    settle(&mut h);
    let snap = h.state().handle().debug_snapshot();
    assert_eq!(
        snap["files"]["open"][0]["picker"]["choices"],
        json!({ "format": "tiff", "only_new": "true" })
    );
    double_click(&mut h, "a.png");
    let r = (0..4)
        .find_map(|_| {
            settle(&mut h);
            p.take()
        })
        .expect("a result");
    assert_eq!(
        files::chosen(&r),
        Ok(Chosen::Paths(vec![root.join("photos/a.png")]))
    );
    assert_eq!(
        files::chosen_choices(&r),
        values(&[("format", "tiff"), ("only_new", "true")])
    );
    let app = h.state().handle().clone();
    let chosen = app
        .events_since(before)
        .into_iter()
        .find(|e| e.name == "file.chosen")
        .unwrap();
    assert_eq!(chosen.data["args"]["choices"]["format"], "tiff");
    // Without choices, nothing more in the result.
    let p = choose(
        &mut h,
        FileRequest::open("Open").directory(root.join("photos")),
    );
    double_click(&mut h, "a.png");
    let r = (0..4)
        .find_map(|_| {
            settle(&mut h);
            p.take()
        })
        .expect("a result");
    assert!(r.as_ref().unwrap().get("choices").is_none());
    assert!(files::chosen_choices(&r).is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn whoever_answers_sets_the_choices_checked_and_the_rest_keep_their_defaults() {
    let root = tree("choices-agent");
    let mut h = harness_with(App::builder().offer_to_agents("files.answer"), None);
    let p = choose(
        &mut h,
        with_choices(FileRequest::open("Import").directory(&root)),
    );
    let id = h.state().handle().service(&FILES).unwrap().open_ids()[0];
    let path = root.join("notes/todo.md");
    for wrong in [json!({ "format": "png" }), json!({ "recursive": "true" })] {
        let feedback = h.state_mut().debug_call(
            "files",
            "answer",
            &json!({ "id": id, "paths": [&path], "choices": wrong }),
        );
        assert!(!feedback.ok, "{wrong} was taken");
    }
    let feedback = h.state_mut().debug_call(
        "files",
        "answer",
        &json!({ "id": id, "paths": [&path], "choices": { "format": "tiff" } }),
    );
    assert!(feedback.ok, "{}", feedback.message);
    let r = (0..4)
        .find_map(|_| {
            settle(&mut h);
            p.take()
        })
        .expect("a result");
    assert_eq!(
        files::chosen_choices(&r),
        values(&[("format", "tiff"), ("only_new", "false")])
    );
    // A plugin answering through `deliver` with nothing set: the defaults.
    let p = choose(
        &mut h,
        with_choices(FileRequest::open("Import").directory(&root)),
    );
    let f = h.state().handle().service(&FILES).unwrap();
    let id = f.open_ids()[0];
    f.set_choices(id, &values(&[("only_new", "true")])).unwrap();
    f.deliver(id, Some(vec![path.clone()])).unwrap();
    let r = (0..4)
        .find_map(|_| {
            settle(&mut h);
            p.take()
        })
        .expect("a result");
    assert_eq!(
        files::chosen_choices(&r),
        values(&[("format", "jpeg"), ("only_new", "true")])
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn choices_round_trip_and_an_older_request_reads_without_them() {
    let request = with_choices(FileRequest::open("Import"));
    assert_eq!(FileRequest::from_json(&request.to_json()).unwrap(), request);
    assert!(request.choices[0].is_check());
    assert_eq!(
        request.choice_defaults(),
        values(&[("format", "jpeg"), ("only_new", "false")])
    );
    let mut older = FileRequest::open("Open").to_json();
    older.as_object_mut().unwrap().remove("choices");
    assert!(FileRequest::from_json(&older).unwrap().choices.is_empty());
}

#[test]
fn the_side_bar_lists_the_system_s_folders_and_volumes() {
    use egui_pop_api::files::places::{SystemFolder, SystemPlaces, Volume};
    let root = tree("places");
    let mut h = harness(None);
    let (photos, card) = (root.join("photos"), root.join("notes"));
    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    h.state()
        .handle()
        .service(&FILES)
        .unwrap()
        .set_system_places(Arc::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
            SystemPlaces {
                folders: vec![(SystemFolder::Pictures, photos.clone())],
                volumes: vec![Volume {
                    name: "EOS_DIGITAL".into(),
                    path: card.clone(),
                }],
            }
        }));
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    assert!(h.query_by_label("Pictures").is_some());
    assert!(h.query_by_label("Devices").is_some());
    // Read as the picker opened, not each frame.
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    h.get_by_label("EOS_DIGITAL").click();
    settle(&mut h);
    let f = h.state().handle().service(&FILES).unwrap();
    assert_eq!(f.picker(f.open_ids()[0]).unwrap().dir, root.join("notes"));
    h.get_by_label("Pictures").click();
    settle(&mut h);
    assert_eq!(f.picker(f.open_ids()[0]).unwrap().dir, root.join("photos"));
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    let _ = std::fs::remove_dir_all(root);
}

/// The side bar's bookmarks, in their order, as the picker shows them.
fn marks_shown(h: &Harness<'static, App>, names: &[&str]) -> Vec<String> {
    let mut found: Vec<(f32, String)> = names
        .iter()
        .filter_map(|n| {
            h.query_by_label(n)
                .map(|node| (node.rect().top(), (*n).to_owned()))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, n)| n).collect()
}

#[test]
fn a_bookmark_is_renamed_moved_and_removed_from_its_menu() {
    let root = tree("mark-menu");
    let mut h = harness(None);
    let app = h.state().handle().clone();
    files::set_bookmark(&app, &root.join("photos"), true);
    files::set_bookmark(&app, &root.join("notes"), true);
    // In an empty folder: the list names no entry as the bookmarks.
    let _p = choose(
        &mut h,
        FileRequest::open("Open").directory(root.join("photos/2026")),
    );
    assert_eq!(marks_shown(&h, &["photos", "notes"]), ["photos", "notes"]);
    // Down.
    h.get_by_label("photos").click_secondary();
    settle(&mut h);
    h.get_by_label("Move down").click();
    settle(&mut h);
    assert_eq!(
        files::bookmarks(&app),
        vec![root.join("notes"), root.join("photos")]
    );
    assert_eq!(marks_shown(&h, &["photos", "notes"]), ["notes", "photos"]);
    // The first has no Move up, the last no Move down.
    h.get_by_label("notes").click_secondary();
    settle(&mut h);
    assert!(h.query_by_label("Move up").is_none());
    h.key_press(Key::Escape);
    settle(&mut h);
    // Renamed: the name typed over the old one, Enter keeps it.
    h.get_by_label("photos").click_secondary();
    settle(&mut h);
    h.get_by_label("Rename…").click();
    settle(&mut h);
    let field = h.get_by_role_and_label(Role::TextInput, "Bookmark name");
    assert_eq!(field.value().as_deref(), Some("photos"));
    h.get_by_role_and_label(Role::TextInput, "Bookmark name")
        .type_text("Shoots");
    settle(&mut h);
    key(&mut h, Key::Enter, Modifiers::NONE);
    assert_eq!(
        files::bookmark_names(&app),
        vec![(root.join("photos"), "Shoots".to_owned())]
    );
    assert!(h.query_by_label("Shoots").is_some());
    assert_eq!(
        app.service(&FILES).unwrap().open_ids().len(),
        1,
        "the picker is still open"
    );
    // Escape keeps the old name, and the picker open.
    h.get_by_label("Shoots").click_secondary();
    settle(&mut h);
    h.get_by_label("Rename…").click();
    settle(&mut h);
    h.get_by_role_and_label(Role::TextInput, "Bookmark name")
        .type_text("Nope");
    settle(&mut h);
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert!(h.query_by_label("Shoots").is_some());
    assert_eq!(app.service(&FILES).unwrap().open_ids().len(), 1);
    // Removed, with its name.
    h.get_by_label("Shoots").click_secondary();
    settle(&mut h);
    h.get_by_label("Remove the bookmark").click();
    settle(&mut h);
    assert_eq!(files::bookmarks(&app), vec![root.join("notes")]);
    assert!(files::bookmark_names(&app).is_empty());
    let _ = std::fs::remove_dir_all(root);
}

/// Reads a raw's metadata, as an application's provider would.
#[derive(Debug)]
struct RawFacts;

impl PreviewProvider for RawFacts {
    fn id(&self) -> &str {
        "raw-facts"
    }
    fn handles(&self) -> Handles {
        Handles::new().extensions(&["cr3"])
    }
    fn preview(&self, _: &PreviewRequest) -> Result<Option<Preview>, String> {
        Ok(Some(
            Preview::new(Body::Empty).dimensions(6000, 4000).photo(
                PhotoFacts::default()
                    .taken("2026:01:15 10:04:00")
                    .camera("Canon EOS R6")
                    .lens("RF 35mm F1.8")
                    .shutter(1.0 / 250.0)
                    .aperture(5.6)
                    .iso(200)
                    .focal_length(35.0)
                    .rating(3),
            ),
        ))
    }
}

#[test]
fn a_photo_s_facts_show_in_one_order_with_its_rating() {
    let fs: SharedFs = Arc::new(MemoryFs::new().file_at(
        "/p/IMG_1.cr3",
        b"raw".to_vec(),
        Some(UNIX_EPOCH + Duration::from_secs(60)),
    ));
    let app = App::builder()
        .plugin(
            FilesPlugin::in_app()
                .without_builtin_previews()
                .file_system(fs),
        )
        .build(&egui::Context::default())
        .unwrap();
    let handle = app.handle().clone();
    handle
        .service(&FILES)
        .unwrap()
        .previews()
        .register(Arc::new(RawFacts));
    files::want_preview(&handle, true);
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/p"));
    // The pane's, not the list's header of the same name.
    let top = |h: &Harness<'static, App>, label: &str| {
        h.get_by_role_and_label(Role::Label, label).rect().top()
    };
    for (label, value) in [
        ("Taken", "2026-01-15 10:04:00"),
        ("Camera", "Canon EOS R6"),
        ("Lens", "RF 35mm F1.8"),
        ("Exposure", "1/250 s  f/5.6  ISO 200"),
        ("Focal length", "35 mm"),
        ("Rating", "3 of 5"),
    ] {
        assert!(
            (top(&h, label) - top(&h, value)).abs() < 1.0,
            "{label} beside {value}"
        );
    }
    // Dimensions, the photo's facts, the rating, then the file's time.
    let order = [
        "Dimensions",
        "Taken",
        "Camera",
        "Lens",
        "Exposure",
        "Focal length",
        "Rating",
        "Modified",
    ];
    for pair in order.windows(2) {
        assert!(top(&h, pair[0]) < top(&h, pair[1]), "{pair:?}");
    }
    let snap = handle.debug_snapshot();
    let photo = &snap["files"]["open"][0]["picker"]["preview"]["photo"];
    assert_eq!(photo["camera"], "Canon EOS R6");
    assert_eq!(photo["rating"], 3);
    egui_pop_test::assert_all_named(&h);
}

#[test]
fn the_picker_s_keys_hide_reload_and_go_back_and_forward() {
    let root = tree("parity");
    std::fs::write(root.join("photos/.hidden"), b"x").unwrap();
    let mut h = harness(None);
    let app = h.state().handle().clone();
    // Commands of the keymap, so they can be rebound.
    for (cmd, keys) in [
        (&files::CMD_TOGGLE_HIDDEN, "Ctrl+H"),
        (&files::CMD_RELOAD, "F5"),
        (&files::CMD_BACK, "Alt+Left"),
        (&files::CMD_FORWARD, "Alt+Right"),
        (&files::CMD_TOGGLE_PREVIEW, "Alt+P"),
    ] {
        assert_eq!(app.keys_for(cmd), [keys], "{cmd:?}");
    }
    let _p = choose(&mut h, FileRequest::open("Open").directory(&root));
    let dir = |h: &Harness<'static, App>| {
        let f = h.state().handle().service(&FILES).unwrap();
        f.picker(f.open_ids()[0]).unwrap().dir
    };
    double_click(&mut h, "photos");
    settle(&mut h);
    double_click(&mut h, "2026");
    settle(&mut h);
    assert_eq!(dir(&h), root.join("photos/2026"));
    // Back twice, forward once.
    key(&mut h, Key::ArrowLeft, Modifiers::ALT);
    key(&mut h, Key::ArrowLeft, Modifiers::ALT);
    assert_eq!(dir(&h), root);
    key(&mut h, Key::ArrowRight, Modifiers::ALT);
    assert_eq!(dir(&h), root.join("photos"));
    // Ctrl+H shows the hidden file, and hides it again.
    assert!(h.query_by_label(".hidden").is_none());
    key(&mut h, Key::H, Modifiers::COMMAND);
    assert!(h.query_by_label(".hidden").is_some());
    key(&mut h, Key::H, Modifiers::COMMAND);
    assert!(h.query_by_label(".hidden").is_none());
    // A file made since the folder was read shows after F5.
    std::fs::write(root.join("photos/new.png"), b"x").unwrap();
    settle(&mut h);
    assert!(h.query_by_label("new.png").is_none());
    key(&mut h, Key::F5, Modifiers::NONE);
    assert!(h.query_by_label("new.png").is_some());
    // Alt+P, kept.
    let before = files::preview_wanted(&app);
    key(&mut h, Key::P, Modifiers::ALT);
    assert_eq!(files::preview_wanted(&app), !before);
    // The check boxes' tips say the keys.
    h.get_by_label("Hidden files").hover();
    settle(&mut h);
    assert!(h.query_by_label("Ctrl+H").is_some());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_picker_on_its_own_reads_its_keys_itself() {
    let picker = files::FilePicker::new_in(
        &FileRequest::open("Open").directory("/top/sub"),
        crumbs_fs(),
    );
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 600.0))
        .build_ui_state(
            |ui, p: &mut files::FilePicker| {
                p.show(ui, &files::Places::default());
            },
            picker,
        );
    h.run();
    h.state_mut().up();
    h.run();
    assert_eq!(h.state().dir, Path::new("/top"));
    for (modifiers, key, dir) in [
        (Modifiers::ALT, Key::ArrowLeft, "/top/sub"),
        (Modifiers::ALT, Key::ArrowRight, "/top"),
    ] {
        walk::press(&mut h, Press { modifiers, key });
        h.run();
        assert_eq!(h.state().dir, Path::new(dir));
    }
    walk::press(
        &mut h,
        Press {
            modifiers: Modifiers::COMMAND,
            key: Key::H,
        },
    );
    h.run();
    assert!(h.state().show_hidden);
}

#[test]
fn the_entries_are_a_list_box_and_a_new_folder_is_said() {
    let root = tree("listbox");
    let mut h = harness(None);
    let _p = choose(
        &mut h,
        FileRequest::open_many("Many").directory(root.join("photos")),
    );
    // A list box named by the folder, several selectable, its entries options.
    let list = h.get_by_role_and_label(Role::ListBox, "Files in photos");
    assert!(list.accesskit_node().is_multiselectable());
    assert!(
        h.query_by_role_and_label(Role::ListBoxOption, "a.png")
            .is_some()
    );
    // The highlighted entry is its current one.
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    let list = h.get_by_role_and_label(Role::ListBox, "Files in photos");
    let current = list.accesskit_node().active_descendant().map(|n| n.label());
    assert_eq!(current, Some(Some(highlighted(&h))));
    // The preview pane is named.
    assert!(h.query_by_role_and_label(Role::Group, "Preview").is_some());
    // Another folder is said, with its count.
    double_click(&mut h, "2026");
    settle(&mut h);
    assert!(
        a11y::announcements(&h.ctx)
            .iter()
            .any(|a| a.text == "2026, entries: 0"),
        "{:?}",
        a11y::announcements(&h.ctx)
    );
    let _ = std::fs::remove_dir_all(root);
}

/// The system's chooser is a fallback: without the application allowing it,
/// neither it nor its setting is there.
#[test]
fn the_system_chooser_is_off_unless_the_application_allows_it() {
    let h = harness(None);
    let app = h.state().handle().clone();
    assert!(!app.system_file_chooser());
    assert_eq!(app.debug_snapshot()["files"]["native_allowed"], false);
    assert!(
        setting_native(&app).is_none(),
        "no setting that would change nothing"
    );
}

/// Even built with `native-dialogs`, allowed by the application and wanted by
/// the setting, the system's chooser is refused under `egui_pop_test`'s
/// harness: a choice opens the in-app picker, and no dialog reaches the
/// desktop. Run with `--features native-dialogs` too.
#[test]
fn the_harness_refuses_the_system_chooser() {
    let root = tree("refused");
    let mut h = egui_pop_test::app(
        App::builder()
            .system_file_chooser(true)
            .plugin(FilesPlugin::default()),
        egui::vec2(900.0, 640.0),
    );
    let app = h.state().handle().clone();
    app.service(&FILES)
        .unwrap()
        .set_system_places(Arc::new(Default::default));
    h.run();
    assert!(app.system_file_chooser());
    assert_eq!(
        setting_native(&app),
        Some(true),
        "allowed, the setting is declared, on"
    );
    assert!(files::system_chooser_refused(&h.ctx));
    assert_eq!(files::system_chooser_refusal(&h.ctx), Some("test harness"));
    let files_now = app.debug_snapshot()["files"].clone();
    assert_eq!(files_now["native_allowed"], true);
    assert_eq!(files_now["native"], true);
    assert_eq!(files_now["native_refused"], "test harness");
    let p = choose(&mut h, FileRequest::open("Open an image").directory(&root));
    let open = &app.debug_snapshot()["files"]["open"][0];
    assert_eq!(open["via"], "in_app");
    assert!(h.query_by_label("Open an image").is_some());
    assert!(h.query_by_label("photos").is_some());
    let f = app.service(&FILES).unwrap();
    f.deliver(f.open_ids()[0], None).unwrap();
    assert_eq!(result(&mut h, &p), Ok(Chosen::Cancelled));
    let _ = std::fs::remove_dir_all(root);
}

/// The `files.native` setting, when declared.
fn setting_native(app: &egui_pop_api::AppHandle) -> Option<bool> {
    let store = app.store();
    let store = egui_pop_core::lock(&store);
    store
        .get(&format!("settings/{}", files::SETTING_NATIVE))
        .and_then(|e| e.value.as_bool())
}

/// The picker's footer, its buttons whole, inside the dialog and the
/// window: at the default size and at the least, in a window too short for
/// the least, at one and two physical pixels a point, choosing a folder (an
/// empty one, whose list says it shows nothing) and a file.
#[test]
fn the_footer_stays_whole_at_every_size_and_scale() {
    let root = tree("footer-sizes");
    std::fs::create_dir_all(root.join("empty")).unwrap();
    for ppp in [1.0, 2.0] {
        for (window, request) in [
            (
                egui::vec2(1280.0, 800.0),
                FileRequest::open("Open").directory(&root),
            ),
            (
                egui::vec2(1280.0, 800.0),
                FileRequest::folder("Folder").directory(root.join("empty")),
            ),
            // Shorter than the picker's least size: the window holds it.
            (
                egui::vec2(700.0, 300.0),
                FileRequest::folder("Folder").directory(root.join("empty")),
            ),
        ] {
            let app = App::builder()
                .plugin(FilesPlugin::in_app())
                .build(&egui::Context::default())
                .map(no_system_places)
                .unwrap();
            let mut h = Harness::builder()
                .with_size(window)
                .with_pixels_per_point(ppp)
                .build_ui_state(|ui, app: &mut App| app.show(ui), app);
            let folder = request.kind == files::ChooseKind::Folder;
            let _p = choose(&mut h, request);
            let shell = h.ctx.content_rect();
            let at = dialog(&h);
            assert!(
                shell.contains_rect(at),
                "{ppp} {window:?}: {at:?} in {shell:?}"
            );
            let verb = if folder { "Choose “empty”" } else { "Open" };
            for label in ["Cancel", verb] {
                let button = h.get_by_role_and_label(Role::Button, label).rect();
                assert!(
                    at.contains_rect(button),
                    "{ppp} {window:?}: {label} {button:?} in {at:?}"
                );
            }
            // At the least size too, where the window allows it.
            drag(
                &mut h,
                at.max - egui::vec2(2.0, 2.0),
                egui::vec2(-2000.0, -2000.0),
            );
            let least = dialog(&h);
            for label in ["Cancel", verb] {
                let button = h.get_by_role_and_label(Role::Button, label).rect();
                assert!(
                    least.contains_rect(button),
                    "{ppp} {window:?} least: {label} {button:?} in {least:?}"
                );
            }
        }
    }
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn each_dialog_opens_in_the_mode_it_was_last_shown_in() {
    let (mut h, _) = grid_harness(3, PickerView::List);
    let app = h.state().handle().clone();
    let import = || {
        FileRequest::open("Import")
            .purpose("import")
            .directory("/raws")
    };
    let export = || {
        FileRequest::save("Export", "a.cr3")
            .purpose("export")
            .directory("/raws")
    };
    let close = |h: &mut Harness<'static, App>| {
        key(h, Key::Escape, Modifiers::NONE);
        key(h, Key::Escape, Modifiers::NONE);
        settle(h);
        assert!(app.service(&FILES).unwrap().open_ids().is_empty());
    };
    let _p = choose(&mut h, import());
    assert_eq!(state(&h, "view"), "details");
    h.get_by_label("Thumbnails").click();
    settle(&mut h);
    assert_eq!(state(&h, "view"), "thumbnails");
    assert_eq!(
        files::view_for(&app, "import").as_deref(),
        Some("thumbnails")
    );
    close(&mut h);
    // A dialog never shown opens in the mode last used; then keeps its own.
    let _p = choose(&mut h, export());
    assert_eq!(state(&h, "view"), "thumbnails");
    h.get_by_label("Details").click();
    settle(&mut h);
    assert_eq!(files::view_for(&app, "export").as_deref(), Some("details"));
    close(&mut h);
    let _p = choose(&mut h, import());
    assert_eq!(state(&h, "view"), "thumbnails");
    close(&mut h);
    let _p = choose(&mut h, export());
    assert_eq!(state(&h, "view"), "details");
    // Kept in the host's store, not in egui's memory.
    let kept = egui_pop_core::lock(&app.store())
        .get(files::VIEWS)
        .and_then(|e| e.value.as_text().map(str::to_string))
        .unwrap();
    assert!(
        kept.contains("\"import\"") && kept.contains("\"export\""),
        "{kept}"
    );
}

#[test]
fn ctrl_and_a_digit_switch_the_pickers_mode() {
    let (mut h, _) = grid_harness(3, PickerView::List);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/raws"));
    assert_eq!(state(&h, "view"), "details");
    press(&mut h, Key::Num2, Modifiers::COMMAND);
    settle(&mut h);
    assert_eq!(state(&h, "view"), "thumbnails");
    press(&mut h, Key::Num1, Modifiers::COMMAND);
    settle(&mut h);
    assert_eq!(state(&h, "view"), "details");
    // No third mode: nothing changes.
    press(&mut h, Key::Num3, Modifiers::COMMAND);
    settle(&mut h);
    assert_eq!(state(&h, "view"), "details");
    // The keys are commands of the keymap, rebindable.
    let app = h.state().handle().clone();
    assert_eq!(
        app.keys_for(&egui_pop_model::ids::CommandId::from_static(
            "file.view.mode2"
        )),
        ["Ctrl+2"]
    );
}

#[test]
fn the_picker_drawn_on_its_own_reads_ctrl_and_a_digit() {
    let request = FileRequest::open("Open").directory("/raws");
    let picker = files::FilePicker::new_in(&request, raws(3))
        .with_previews(egui_pop_api::files::preview::Previews::default());
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(
            |ui, picker: &mut files::FilePicker| {
                picker.show(ui, &files::Places::default());
            },
            picker,
        );
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num2);
    h.run();
    assert_eq!(h.state().view, PickerView::Grid);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num1);
    h.run();
    assert_eq!(h.state().view, PickerView::List);
}

/// `/r` holding `a` and `b`; `a` holding `sub` (holding `deep`) and a file.
fn folder_tree_harness() -> Harness<'static, App> {
    let fs: SharedFs = Arc::new(
        MemoryFs::new()
            .dir("/r")
            .dir("/r/a")
            .dir("/r/a/sub")
            .dir("/r/a/sub/deep")
            .dir("/r/b")
            .file("/r/a/x.png", vec![0; 3]),
    );
    let app = App::builder()
        .plugin(FilesPlugin::in_app().file_system(fs))
        .build(&egui::Context::default())
        .map(no_system_places)
        .unwrap();
    files::want_preview(app.handle(), false);
    Harness::builder()
        .with_size(egui::vec2(900.0, 640.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app)
}

#[test]
fn the_columns_are_offered_when_choosing_a_folder_only() {
    let fs: SharedFs = Arc::new(MemoryFs::new().dir("/r").dir("/r/a"));
    let picker = |r: FileRequest| files::FilePicker::new_in(&r, fs.clone()).views();
    assert_eq!(
        picker(FileRequest::folder("Folder").directory("/r")),
        [PickerView::List, PickerView::Columns]
    );
    assert_eq!(
        picker(FileRequest::open("Open").directory("/r")),
        [PickerView::List]
    );
    // Columns last used by a folder chooser: a file dialog shows details.
    let mut h = folder_tree_harness();
    let app = h.state().handle().clone();
    files::want_view(&app, PickerView::Columns);
    let _p = choose(&mut h, FileRequest::open("Open").directory("/r/a"));
    assert_eq!(picker_state(&h, "view"), "details");
    assert!(h.query_by_role_and_label(Role::Button, "Columns").is_none());
}

#[test]
fn choosing_a_folder_in_the_columns_the_selected_folder_is_the_answer() {
    let mut h = folder_tree_harness();
    let p = choose(&mut h, FileRequest::folder("Folder").directory("/r/a"));
    h.get_by_role_and_label(Role::Button, "Columns").click();
    settle(&mut h);
    assert_eq!(picker_state(&h, "view"), "columns");
    // The path's folders side by side: `/r`'s column lists `b` too.
    assert!(
        h.query_by_role_and_label(Role::ListBoxOption, "b")
            .is_some()
    );
    // Folders only: the file is not listed.
    assert!(h.query_by_label_contains("x.png").is_none());
    // The first Down selects `sub`, and its subfolders show after it.
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(selected(&h), ["sub"]);
    assert!(
        h.query_by_role_and_label(Role::ListBoxOption, "deep")
            .is_some()
    );
    // Right goes in: the folder entered is the choice.
    press(&mut h, Key::ArrowRight, Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/r/a/sub");
    assert_eq!(selected(&h), Vec::<String>::new());
    // Left comes back, the folder left selected.
    press(&mut h, Key::ArrowLeft, Modifiers::NONE);
    assert_path(picker_state(&h, "dir"), "/r/a");
    assert_eq!(selected(&h), ["sub"]);
    // A click in `/r`'s column goes there, the folder clicked selected.
    h.get_by_role_and_label(Role::ListBoxOption, "b")
        .click_accesskit();
    settle(&mut h);
    assert_path(picker_state(&h, "dir"), "/r");
    assert_eq!(selected(&h), ["b"]);
    press(&mut h, Key::Enter, Modifiers::COMMAND);
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![PathBuf::from("/r/b")]))
    );
}

/// An application's sections of places: a card and a service.
#[derive(Debug)]
struct ImportSources(PathBuf);

impl files::places::PlaceProvider for ImportSources {
    fn id(&self) -> &str {
        "test.import"
    }

    fn sections(&self) -> Vec<files::places::PlaceSection> {
        use files::places::{PlaceItem, PlaceSection};
        vec![
            PlaceSection::new("cards", "Cards")
                .item(PlaceItem::folder("EOS_DIGITAL", &self.0).badge("2 new")),
            PlaceSection::new("services", "Services")
                .item(PlaceItem::new("photos", "Photo service").icon("phosphor:cloud")),
            PlaceSection::new("empty", "Nothing"),
        ]
    }
}

#[test]
fn the_side_bar_lists_an_application_s_sections_and_their_folders() {
    let root = tree("app-places");
    let mut h = harness_with(App::builder(), None::<Box<dyn Plugin>>);
    let f = h.state().handle().service(&FILES).unwrap();
    f.place_providers()
        .register(Arc::new(ImportSources(root.join("notes"))));
    assert_eq!(f.place_providers().ids(), ["test.import"]);
    let _p = choose(
        &mut h,
        FileRequest::open("Open").directory(root.join("photos")),
    );
    let title = h.get_by_label("Cards");
    assert_eq!(title.accesskit_node().role(), Role::Heading);
    // Its badge said with its name; a service is no folder: not in the picker.
    h.get_by_label("EOS_DIGITAL, 2 new").click();
    settle(&mut h);
    assert_eq!(f.picker(f.open_ids()[0]).unwrap().dir, root.join("notes"));
    assert!(h.query_by_label("Services").is_none());
    assert!(h.query_by_label("Nothing").is_none());
    // Every place as sections, for a panel of its own.
    let places = f.places(h.state().handle());
    let ids: Vec<String> = places.sections(&h.ctx).into_iter().map(|s| s.id).collect();
    // Home first, where the machine has one; an empty section left out.
    assert_eq!(ids[ids.len() - 2..], ["cards", "services"]);
    assert!(ids.len() == 2 || ids[0] == "files.places", "{ids:?}");
    assert!(f.place_providers().unregister("test.import"));
    let _ = std::fs::remove_dir_all(root);
}

/// The primary button names its task in each kind of choice, and the
/// readout beside it says what it takes.
#[test]
fn the_primary_button_names_its_task_and_the_readout_what_it_takes() {
    let root = tree("primary");
    let mut h = saving_harness(None);
    // Opening one file: Open, which goes into a highlighted folder (as GTK).
    let p = choose(
        &mut h,
        FileRequest::open("Open an image").directory(root.join("photos")),
    );
    assert!(h.query_by_role_and_label(Role::Button, "Open").is_some());
    assert!(h.query_all_by_label("Goes into 2026").next().is_some());
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert!(h.query_all_by_label("File: a.png").next().is_some());
    h.get_by_role_and_label(Role::Button, "Open").click();
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos/a.png")]))
    );
    // Opening several: the count is in the verb.
    let p = choose(
        &mut h,
        FileRequest::open_many("Add images").directory(root.join("photos")),
    );
    h.get_by_label("a.png").click();
    settle(&mut h);
    assert!(
        h.query_by_role_and_label(Role::Button, "Open 1 file")
            .is_some()
    );
    assert!(h.query_all_by_label("File: a.png").next().is_some());
    key(&mut h, Key::A, Modifiers::COMMAND);
    assert!(
        h.query_by_role_and_label(Role::Button, "Open 3 files")
            .is_some()
    );
    assert!(h.query_all_by_label("Selected: 3").next().is_some());
    h.get_by_role_and_label(Role::Button, "Open 3 files")
        .click();
    let Ok(Chosen::Paths(paths)) = result(&mut h, &p) else {
        panic!("three files chosen");
    };
    assert_eq!(paths.len(), 3);
    // Choosing a folder: the button names the folder it takes (a new app:
    // photos is a recent place of this one now).
    let mut h = saving_harness(None);
    let p = choose(&mut h, FileRequest::folder("Folder").directory(&root));
    let shown = root.file_name().unwrap().to_string_lossy().into_owned();
    assert!(
        h.query_by_role_and_label(Role::Button, &format!("Choose “{shown}”"))
            .is_some()
    );
    h.get_by_label("photos").click();
    settle(&mut h);
    assert!(
        h.query_all_by_label(&root.join("photos").display().to_string())
            .next()
            .is_some()
    );
    h.get_by_role_and_label(Role::Button, "Choose “photos”")
        .click();
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("photos")]))
    );
    let _ = std::fs::remove_dir_all(root);
}

/// Saving, a folder selected leaves the button Save: it never turns into
/// Open, and an empty name turns it off.
#[test]
fn save_stays_save_and_needs_a_name() {
    let root = tree("save-stays");
    let mut h = saving_harness(None);
    let p = choose(
        &mut h,
        FileRequest::save("Export", "out.png").directory(&root),
    );
    let shown = root.file_name().unwrap().to_string_lossy().into_owned();
    assert!(h.query_by_label(&format!("out.png in {shown}")).is_some());
    h.get_by_label("photos").click();
    settle(&mut h);
    assert!(h.query_by_role_and_label(Role::Button, "Open").is_none());
    let save = h.get_by_role_and_label(Role::Button, "Save");
    assert!(!save.accesskit_node().is_disabled());
    // The button saves the name in the folder shown, not in the one selected.
    save.click();
    assert_eq!(
        result(&mut h, &p),
        Ok(Chosen::Paths(vec![root.join("out.png")]))
    );
    // No name: the button is off.
    let _p = choose(&mut h, FileRequest::save("Export", "").directory(&root));
    assert!(
        h.get_by_role_and_label(Role::Button, "Save")
            .accesskit_node()
            .is_disabled()
    );
    let _ = std::fs::remove_dir_all(root);
}

/// A file system whose `/top/locked` cannot be listed.
#[derive(Debug)]
struct Locked(MemoryFs);

impl FileSystem for Locked {
    fn read_dir(&self, dir: &Path) -> std::io::Result<Vec<DirItem>> {
        if dir.ends_with("locked") {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "denied",
            ));
        }
        self.0.read_dir(dir)
    }
    fn metadata(&self, path: &Path) -> std::io::Result<Meta> {
        self.0.metadata(path)
    }
    fn read(&self, path: &Path, limit: usize) -> std::io::Result<Vec<u8>> {
        self.0.read(path, limit)
    }
}

/// The list says why it is empty, in the list, each state with its way out.
#[test]
fn an_empty_list_says_why_and_offers_a_way_out() {
    let fs: SharedFs = Arc::new(Locked(
        MemoryFs::new()
            .dir("/top")
            .dir("/top/empty")
            .dir("/top/locked")
            .file("/top/a.txt", b"x".to_vec()),
    ));
    let mut h = saving_harness(Some(fs));
    // An empty folder.
    let _p = choose(&mut h, FileRequest::open("Open").directory("/top/empty"));
    assert!(h.query_by_label("Empty folder").is_some());
    assert!(h.query_by_label("Nothing matches.").is_none());
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    settle(&mut h);
    // A filter that matches nothing, and Clear filter.
    let _p = choose(&mut h, FileRequest::open("Open").directory("/top"));
    type_in(&mut h, "zzz");
    assert!(h.query_by_label("No results").is_some());
    assert!(
        h.query_by_label("Nothing in this folder matches “zzz”")
            .is_some()
    );
    h.get_by_role_and_label(Role::Button, "Clear filter")
        .click();
    settle(&mut h);
    assert!(h.query_by_label("a.txt").is_some());
    assert!(h.query_by_label("No results").is_none());
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    settle(&mut h);
    // A folder that cannot be read: why, Retry and Go up.
    let _p = choose(&mut h, FileRequest::open("Open").directory("/top/locked"));
    assert!(h.query_by_label("Cannot be read").is_some());
    assert!(h.query_by_role_and_label(Role::Button, "Retry").is_some());
    h.get_by_role_and_label(Role::Button, "Go up").click();
    settle(&mut h);
    assert!(h.query_by_label("Cannot be read").is_none());
    assert!(h.query_by_label("a.txt").is_some());
}
