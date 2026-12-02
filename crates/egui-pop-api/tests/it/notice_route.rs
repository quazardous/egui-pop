//! Routing notices: a user's command failing in an admin form shows a
//! note in its page, with Copy, and lands in the store (never silent);
//! a technical failure gets a generic headline and its text as details;
//! a background error shows no toast and raises the badge; a user's
//! failure with no notice site shows a toast with Copy, closing it marks
//! the notice seen; an application's policy replaces egui-pop's; a
//! handler's failure reaches the code that ran its command, reason and
//! hint included; an action's arguments reach its command from a toast
//! and from the Notices panel.

use std::sync::{Arc, Mutex};

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use egui_pop_api::admin::model::{Action, FORMAT, Manifest};
use egui_pop_api::admin::{ADMIN, AdminPlugin, CMD_OPEN};
use egui_pop_api::bus::NOTICE_ROUTE;
use egui_pop_api::notices::{CommandError, Route, RouteCx, Surface};
use egui_pop_api::toasts::TOASTS;
use egui_pop_api::{App, Ctx, DefaultPlugins, Plugin, PluginError};
use egui_pop_model::commands::{CommandSpec, Origin as By};
use egui_pop_model::ids::{CommandId, PluginId};
use egui_pop_model::notice::{Notice, Origin, Severity};
use serde_json::json;

const ADD: CommandId = CommandId::from_static("nodes.add");
const CHECK: CommandId = CommandId::from_static("nodes.check");
const UNDO: CommandId = CommandId::from_static("nodes.undo");
const PLACE: &str = "settings/storage/nodes";

/// The arguments `nodes.undo` ran with, in order (tests run side by
/// side: each looks for its own).
static UNDONE: Mutex<Vec<serde_json::Value>> = Mutex::new(Vec::new());

fn undone(args: &serde_json::Value) -> bool {
    UNDONE.lock().unwrap().contains(args)
}

struct Nodes;

impl Plugin for Nodes {
    fn id(&self) -> PluginId {
        PluginId::from_static("nodes")
    }

    fn title(&self) -> String {
        "Nodes".into()
    }

    fn requires(&self) -> Vec<PluginId> {
        vec![PluginId::from_static("egui_pop.admin")]
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        ctx.command(CommandSpec::new(ADD, "Add a node", "Nodes"), |call| {
            Err(call.fail(
                CommandError::new("cloudy was not added")
                    .reason("The network found no route to it.")
                    .hint("Check that cloudy is on and on the same network.")
                    .details("connect 192.168.1.12:7443: No route to host (os error 113)"),
            ))
        })?;
        ctx.command(CommandSpec::new(UNDO, "Undo a restore", "Nodes"), |call| {
            UNDONE.lock().unwrap().push(call.args.clone());
            Ok(serde_json::Value::Null)
        })?;
        ctx.command(CommandSpec::new(CHECK, "Check the nodes", "Nodes"), |_| {
            Err("ssh: connection refused".to_string())
        })?;
        let admin = ctx.app().service(&ADMIN).expect("the admin service");
        admin.manifest(
            Manifest::new(FORMAT)
                .scope("storage", "Storage", "disk")
                .section("storage/nodes", "Nodes", |s| {
                    s.description("The machines that keep copies.")
                        .group("nodes", "Nodes")
                        .action(Action::command("nodes.add").title("Add cloudy"))
                        .action(Action::command("nodes.check").title("Check"));
                }),
        );
        Ok(())
    }
}

fn app() -> App {
    App::builder()
        .plugins(DefaultPlugins)
        .plugin(AdminPlugin)
        .plugin(Nodes)
        .build(&egui::Context::default())
        .unwrap()
}

fn harness_of(app: App) -> Harness<'static, App> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    h.run();
    h
}

/// The admin page of the nodes, open.
fn nodes_page() -> Harness<'static, App> {
    let mut h = harness_of(app());
    h.state_mut()
        .run(&CMD_OPEN, json!({ "path": "storage/nodes" }), By::User)
        .now()
        .unwrap()
        .unwrap();
    h.run();
    h.run();
    h
}

/// The text the last pass put on the clipboard, if any.
fn copied(h: &Harness<'_, App>) -> Option<String> {
    h.output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
}

/// What the next passes put on the clipboard, if any.
fn copy_after_click(h: &mut Harness<'_, App>) -> Option<String> {
    for _ in 0..4 {
        h.step();
        if let Some(t) = copied(h) {
            return Some(t);
        }
    }
    None
}

/// The alert holding `headline`, if one does (the page has others: its
/// session-only warning).
fn alert_of<'h>(h: &'h Harness<'_, App>, headline: &str) -> Option<egui_kittest::Node<'h>> {
    h.query_all_by_role(Role::Alert)
        .find(|a| a.query_by_label(headline).is_some())
}

#[test]
fn a_failing_admin_action_shows_a_note_in_its_page_with_copy_and_is_kept() {
    let mut h = nodes_page();
    h.get_by_role_and_label(Role::Button, "Add cloudy").click();
    h.run();
    h.run();
    // In the page, as an alert holding its words and its Copy button.
    let alert = alert_of(&h, "cloudy was not added").expect("the note in the page");
    alert.get_by_label("The network found no route to it.");
    alert.get_by_label("Check that cloudy is on and on the same network.");
    alert.get_by_role_and_label(Role::Button, "Copy").click();
    let text = copy_after_click(&mut h).expect("Copy put the note on the clipboard");
    assert!(
        text.starts_with("cloudy was not added")
            && text.contains("No route to host (os error 113)"),
        "{text:?}"
    );
    // Kept, from the user, at the page's place, routed inline; no toast.
    let app = h.state().handle().clone();
    let kept = app.notices();
    assert_eq!(kept.len(), 1, "{kept:?}");
    let n = &kept[0].notice;
    assert_eq!(n.severity, Severity::Error);
    assert_eq!(n.origin, Origin::User);
    assert_eq!(n.place.as_deref(), Some(PLACE));
    assert_eq!(n.subject.as_deref(), Some("command:nodes.add"));
    assert_eq!(
        app.notice_route(&n.id).unwrap().surfaces,
        [Surface::Inline(PLACE.into()), Surface::History]
    );
    assert!(kept[0].seen, "drawn in its page: seen");
    assert!(app.service(&TOASTS).unwrap().shown().is_empty());
    // Its close button puts it away.
    h.get_by_role_and_label(Role::Button, "Close: cloudy was not added")
        .click();
    h.run();
    assert!(h.state().handle().notices().is_empty());
    assert!(alert_of(&h, "cloudy was not added").is_none());
}

#[test]
fn a_technical_failure_gets_a_generic_headline_and_its_text_as_details() {
    let mut h = nodes_page();
    h.get_by_role_and_label(Role::Button, "Check").click();
    h.run();
    h.run();
    assert!(alert_of(&h, "Check the nodes did not work").is_some());
    let kept = h.state().handle().notices();
    assert_eq!(
        kept[0].notice.details.as_deref(),
        Some("ssh: connection refused")
    );
}

#[test]
fn a_user_failure_without_a_site_toasts_with_copy_and_closing_it_sees_it() {
    let mut h = harness_of(app());
    let app = h.state().handle().clone();
    app.run_reported(ADD, json!({}), PLACE);
    h.run();
    h.run();
    let toasts = app.service(&TOASTS).unwrap();
    let shown = toasts.shown();
    assert_eq!(shown.len(), 1);
    assert!(
        shown[0].toast.text.starts_with("cloudy was not added"),
        "{:?}",
        shown[0].toast.text
    );
    let n = app.notices()[0].notice.clone();
    assert_eq!(
        app.notice_route(&n.id).unwrap().surfaces,
        [Surface::Toast, Surface::History]
    );
    let name = format!("Copy: {}", shown[0].toast.text);
    h.get_by_role_and_label(Role::Button, &name).click();
    let text = copy_after_click(&mut h).expect("the toast's Copy");
    assert!(text.contains("No route to host"), "{text:?}");
    let close = format!("Close: {}", shown[0].toast.text);
    h.get_by_role_and_label(Role::Button, &close).click();
    h.run();
    assert!(app.notices()[0].seen);
}

#[test]
fn a_background_error_shows_no_toast_and_raises_the_badge() {
    let mut h = harness_of(app());
    let app = h.state().handle().clone();
    assert_eq!(app.notice_badge().count(), 0);
    let id = app.report(
        Notice::error("The backup could not reach cloudy")
            .origin(Origin::Background)
            .subject("job:backup-7"),
    );
    app.report(Notice::warning("3 files skipped").origin(Origin::Background));
    // Information from the background: history only.
    app.report(Notice::info("Catalogue re-indexed").origin(Origin::Background));
    h.run();
    assert!(app.service(&TOASTS).unwrap().shown().is_empty());
    let badge = app.notice_badge();
    assert_eq!((badge.errors, badge.warnings, badge.count()), (1, 1, 2));
    assert_eq!(badge.unseen[0].notice.id, id);
    assert_eq!(
        app.notice_route(&id).unwrap().surfaces,
        [Surface::StatusBadge, Surface::History]
    );
    // Seen: the badge goes down.
    app.see_notice(id);
    assert_eq!(app.notice_badge().count(), 1);
    // A user's success toasts.
    app.report(Notice::success("Exported 3 images"));
    h.run();
    assert_eq!(app.service(&TOASTS).unwrap().shown().len(), 1);
}

#[test]
fn an_application_policy_replaces_the_default_and_gets_the_asks() {
    struct Quiet(Arc<Mutex<Vec<String>>>);
    impl egui_pop_api::notices::NoticeRouting for Quiet {
        fn route(&self, n: &Notice, _: &RouteCx) -> Route {
            match n.kind {
                egui_pop_model::notice::Kind::Ask => Route::none().decisions(),
                _ => Route::none().badge().history(),
            }
        }
        fn ask(&self, n: &Notice) {
            self.0.lock().unwrap().push(n.headline.clone());
        }
    }
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut h = nodes_page();
    let app = h.state().handle().clone();
    app.route_notices(Quiet(asked.clone()));
    h.get_by_role_and_label(Role::Button, "Add cloudy").click();
    h.run();
    h.run();
    // No note in the page, no toast: the badge.
    assert!(alert_of(&h, "cloudy was not added").is_none());
    assert!(app.service(&TOASTS).unwrap().shown().is_empty());
    assert_eq!(app.notice_badge().errors, 1);
    app.report(Notice::warning("Delete the only copy?").ask());
    assert_eq!(*asked.lock().unwrap(), ["Delete the only copy?"]);
    // A closure is a policy too.
    app.route_notices(|_: &Notice, _: &RouteCx| Route::none().toast());
    app.report(Notice::error("x").origin(Origin::Background));
    h.run();
    assert_eq!(app.service(&TOASTS).unwrap().shown().len(), 1);
}

#[test]
fn routing_listens_after_the_store() {
    let app = app();
    let dump = app.handle().bus_order_of(&["pop.notice.raised"]);
    let store = dump.find("pop.notices.store").unwrap();
    let route = dump.find(NOTICE_ROUTE).unwrap();
    assert!(store < route, "{dump}");
}

#[test]
fn a_handlers_failure_reaches_the_code_that_ran_it_with_its_reason_and_hint() {
    let mut app = app();
    // Run now: the result says the text, `take_failure` the rest.
    let reply = app.run(&ADD, json!({}), By::User).now().unwrap();
    assert_eq!(
        reply.unwrap_err(),
        "cloudy was not added: The network found no route to it."
    );
    let err = app.handle().take_failure(&ADD).expect("the failure told");
    assert_eq!(err.headline, "cloudy was not added");
    assert_eq!(
        err.reason.as_deref(),
        Some("The network found no route to it.")
    );
    assert_eq!(
        err.hint.as_deref(),
        Some("Check that cloudy is on and on the same network.")
    );
    assert_eq!(
        err.details.as_deref(),
        Some("connect 192.168.1.12:7443: No route to host (os error 113)")
    );
    assert!(err.user);
    // Taken once; no notice was raised for it (the caller reports it).
    assert!(app.handle().take_failure(&ADD).is_none());
    assert!(app.handle().notices().is_empty());
    // A failure told as text comes back as one, not in the user's words.
    let _ = app.run(&CHECK, json!({}), By::User);
    let err = app.handle().take_failure(&CHECK).unwrap();
    assert_eq!(err.headline, "ssh: connection refused");
    assert!(!err.user);
    // A success clears a failure not taken.
    let _ = app.run(&CHECK, json!({}), By::User);
    let _ = app.run(&UNDO, json!({}), By::User);
    assert!(app.handle().take_failure(&UNDO).is_none());
    // Asked through the handle (run before the next frame): the same.
    let mut h = harness_of(app);
    let handle = h.state().handle().clone();
    handle.run(ADD, json!({}));
    h.run();
    let err = handle.take_failure(&ADD).expect("the failure told");
    assert_eq!(
        err.hint.as_deref(),
        Some("Check that cloudy is on and on the same network.")
    );
}

#[test]
fn a_toasts_action_runs_its_command_with_the_notices_arguments() {
    let mut h = harness_of(app());
    let app = h.state().handle().clone();
    let args = json!({ "restore": 7, "from": "toast" });
    // A user's information: a toast by default.
    app.report(Notice::success("3 photos restored").action_with(
        "nodes.undo",
        "Undo",
        args.clone(),
    ));
    h.run();
    h.run();
    let shown = app.service(&TOASTS).unwrap().shown();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].toast.action.as_ref().unwrap().args, args);
    h.get_by_role_and_label(Role::Button, "Undo").click();
    h.run();
    h.run();
    assert!(undone(&args), "{:?}", UNDONE.lock().unwrap());
}

#[test]
fn a_notices_panel_action_runs_its_command_with_the_notices_arguments() {
    use egui_pop_api::notices::NoticesPlugin;
    let app = App::builder()
        .plugins(DefaultPlugins)
        .plugin(AdminPlugin)
        .plugin(Nodes)
        .plugin(NoticesPlugin::default())
        .build(&egui::Context::default())
        .unwrap();
    let mut h = harness_of(app);
    let app = h.state().handle().clone();
    let args = json!({ "restore": 8, "from": "panel" });
    // A background warning: no toast, the badge and the history.
    app.report(
        Notice::warning("A restore left 2 photos behind")
            .origin(Origin::Background)
            .action_with("nodes.undo", "Undo this restore", args.clone()),
    );
    h.run();
    assert!(app.service(&TOASTS).unwrap().shown().is_empty());
    app.set_panel_visible(&egui_pop_api::notices::PANEL_NOTICES, true);
    h.run();
    h.run();
    h.get_by_label("A restore left 2 photos behind").click();
    h.run();
    h.run();
    h.get_by_role_and_label(Role::Button, "Undo this restore")
        .click();
    h.run();
    h.run();
    assert!(undone(&args), "{:?}", UNDONE.lock().unwrap());
}
