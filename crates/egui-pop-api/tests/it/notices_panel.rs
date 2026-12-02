//! The history of notices in view: the status bar's bell counts a
//! background error and clears when the Notices panel opens; the panel
//! lists newest first, filters, copies all, shows a row's note with its
//! details, marks all seen; the notices outlive the session.

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_pop_api::App;
use egui_pop_api::notices::{self, NoticesPlugin, PANEL_NOTICES};
use egui_pop_core::note::Note;
use egui_pop_model::notice::{Notice, Origin};

const MIN: u64 = 60_000;

/// An hour ago, to the minute (the store keeps 30 days).
fn t0() -> u64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    now / MIN * MIN - 60 * MIN
}

/// A time as a note writes it.
fn time(at_ms: u64) -> String {
    Note::from_notice(&Notice::info("").at_ms(at_ms))
        .time
        .unwrap()
}

fn app() -> App {
    App::builder()
        .plugin(NoticesPlugin::default())
        .build(&egui::Context::default())
        .unwrap()
}

fn harness_of(app: App) -> Harness<'static, App> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 700.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    h.run();
    h
}

/// The bell's button: its accessible name, "Notices" and its count.
fn bell_name(h: &Harness<'_, App>) -> String {
    h.query_all_by_role(Role::Button)
        .filter_map(|n| n.accesskit_node().label())
        .find(|l| l.starts_with("Notices"))
        .expect("the bell")
}

/// Three notices: a background error from cloudy, a user's warning, a
/// system information; oldest first.
fn three(app: &egui_pop_api::AppHandle) {
    let t0 = t0();
    app.report(
        Notice::error("The backup could not reach cloudy")
            .origin(Origin::Background)
            .node("cloudy")
            .reason("The network found no route to it.")
            .details("connect 192.168.1.12:7443: No route to host (os error 113)")
            .at_ms(t0),
    );
    app.report(Notice::warning("3 files skipped").at_ms(t0 + MIN));
    app.report(
        Notice::info("Catalogue re-indexed")
            .origin(Origin::System)
            .at_ms(t0 + 2 * MIN),
    );
}

fn open_panel(h: &mut Harness<'_, App>) {
    let name = bell_name(h);
    h.get_by_role_and_label(Role::Button, &name).click();
    h.run();
    h.run();
}

#[test]
fn the_bell_counts_a_background_error_and_clears_when_the_panel_opens() {
    let mut h = harness_of(app());
    let app = h.state().handle().clone();
    assert!(!app.panel_visible(&PANEL_NOTICES), "closed by default");
    assert_eq!(bell_name(&h), "Notices");
    app.report(Notice::error("The backup could not reach cloudy").origin(Origin::Background));
    app.report(Notice::warning("3 files skipped").origin(Origin::Background));
    h.run();
    let name = bell_name(&h);
    assert!(name.contains('2'), "{name:?}");
    // Its tooltip's words, announced politely as the count rose.
    assert_eq!(
        notices::bell_text(&h.ctx, &app.notice_badge()),
        "1 error, 1 warning not yet seen"
    );
    let said = egui_pop_core::a11y::announcements(&h.ctx);
    assert!(
        said.iter().any(|a| a.text.contains("not yet seen")),
        "{said:?}"
    );
    open_panel(&mut h);
    assert!(app.panel_visible(&PANEL_NOTICES));
    assert_eq!(app.notice_badge().count(), 0, "opening the panel sees them");
    h.run();
    assert_eq!(bell_name(&h), "Notices");
}

#[test]
fn the_panel_lists_newest_first_and_its_filters_narrow() {
    let mut h = harness_of(app());
    let app = h.state().handle().clone();
    three(&app);
    open_panel(&mut h);
    let all = notices::listed(&app, &notices::Filter::default());
    let heads: Vec<&str> = all.iter().map(|k| k.notice.headline.as_str()).collect();
    assert_eq!(
        heads,
        [
            "Catalogue re-indexed",
            "3 files skipped",
            "The backup could not reach cloudy"
        ]
    );
    // On screen in that order.
    let y = |label: &str| h.get_by_label(label).rect().min.y;
    assert!(y("Catalogue re-indexed") < y("3 files skipped"));
    assert!(y("3 files skipped") < y("The backup could not reach cloudy"));
    // The origin: the node's name for a remote one.
    assert!(h.query_by_label("cloudy").is_some());
    // The search narrows.
    search(&mut h, "route");
    h.run();
    h.run();
    assert!(
        h.query_by_label("The backup could not reach cloudy")
            .is_some()
    );
    assert!(h.query_by_label("3 files skipped").is_none());
    // A severity, an origin, a node.
    let only = |f: notices::Filter| {
        notices::listed(&app, &f)
            .into_iter()
            .map(|k| k.notice.headline)
            .collect::<Vec<_>>()
    };
    let mut f = notices::Filter::default();
    f.severity = Some(egui_pop_model::notice::Severity::Warning);
    assert_eq!(only(f), ["3 files skipped"]);
    let mut f = notices::Filter::default();
    f.origin = Some(Origin::System);
    assert_eq!(only(f), ["Catalogue re-indexed"]);
    let mut f = notices::Filter::default();
    f.node = Some("cloudy".into());
    assert_eq!(only(f), ["The backup could not reach cloudy"]);
}

#[test]
fn a_resolved_condition_goes_under_the_unresolved_ones() {
    let mut h = harness_of(app());
    let app = h.state().handle().clone();
    let id = app.report(
        Notice::error("cloudy is offline")
            .condition()
            .node("cloudy")
            .at_ms(t0() + 5 * MIN),
    );
    app.report(Notice::warning("3 files skipped").at_ms(t0()));
    app.resolve_notice(id);
    open_panel(&mut h);
    let heads: Vec<String> = notices::listed(&app, &notices::Filter::default())
        .into_iter()
        .map(|k| k.notice.headline)
        .collect();
    assert_eq!(heads, ["3 files skipped", "cloudy is offline"]);
    assert!(h.query_by_label("Resolved").is_some(), "its symbol");
}

#[test]
fn copy_all_puts_the_listed_notices_on_the_clipboard() {
    let mut h = harness_of(app());
    let app = h.state().handle().clone();
    three(&app);
    open_panel(&mut h);
    h.get_by_role_and_label(Role::Button, "Copy all").click();
    let text = copied_after(&mut h).expect("Copy all copied");
    let t0 = t0();
    let expected = format!(
        "Catalogue re-indexed\n\n---\ntime: {}\
        \n\n=====\n\n\
        3 files skipped\n\n---\ntime: {}\
        \n\n=====\n\n\
        The backup could not reach cloudy\n\nThe network found no route to it.\
        \n\n---\nconnect 192.168.1.12:7443: No route to host (os error 113)\
        \ntime: {}",
        time(t0 + 2 * MIN),
        time(t0 + MIN),
        time(t0)
    );
    assert_eq!(text, expected);
    assert_eq!(
        notices::copy_all_text(&notices::listed(&app, &notices::Filter::default())),
        expected
    );
}

#[test]
fn a_row_shows_its_note_with_details_and_can_be_dismissed() {
    let mut h = harness_of(app());
    let app = h.state().handle().clone();
    three(&app);
    open_panel(&mut h);
    assert!(
        h.query_by_label("The network found no route to it.")
            .is_none()
    );
    h.get_by_label("The backup could not reach cloudy").click();
    h.run();
    h.run();
    h.get_by_label("The network found no route to it.");
    // Its details, folded under "Details", and its Copy.
    h.get_by_label("Details").click();
    h.run();
    let area = h.get_by_role(Role::MultilineTextInput);
    assert_eq!(
        area.value().as_deref(),
        Some("connect 192.168.1.12:7443: No route to host (os error 113)")
    );
    assert!(h.query_by_role_and_label(Role::Button, "Copy").is_some());
    // Dismissed, it leaves the store and the list.
    h.get_by_role_and_label(Role::Button, "Dismiss: The backup could not reach cloudy")
        .click();
    h.run();
    assert_eq!(app.notices().len(), 2);
    h.run();
    assert!(
        h.query_by_label("The backup could not reach cloudy")
            .is_none()
    );
}

#[test]
fn mark_all_seen_and_clear_seen() {
    let mut h = harness_of(app());
    let app = h.state().handle().clone();
    three(&app);
    open_panel(&mut h);
    assert!(app.notices().iter().all(|k| k.seen), "listed, seen");
    app.report(Notice::error("Late").origin(Origin::Background));
    app.set_panel_visible(&PANEL_NOTICES, false);
    h.run();
    assert_eq!(app.notice_badge().count(), 1);
    app.set_panel_visible(&PANEL_NOTICES, true);
    h.run();
    h.run();
    h.get_by_role_and_label(Role::Button, "Mark all seen");
    assert_eq!(app.notice_badge().count(), 0);
    h.get_by_role_and_label(Role::Button, "Clear seen").click();
    h.run();
    h.run();
    assert!(app.notices().is_empty());
    assert!(h.query_by_label("No notices.").is_some());
}

#[test]
fn mark_all_seen_sees_what_the_filter_hides() {
    let mut h = harness_of(app());
    let app = h.state().handle().clone();
    three(&app);
    open_panel(&mut h);
    search(&mut h, "cloudy");
    h.run();
    h.run();
    app.report(Notice::error("Hidden by the search").origin(Origin::Background));
    h.run();
    h.run();
    assert_eq!(app.notice_badge().count(), 1, "not listed: not seen");
    h.get_by_role_and_label(Role::Button, "Mark all seen")
        .click();
    h.run();
    assert_eq!(app.notice_badge().count(), 0);
}

#[test]
fn the_notices_outlive_the_session() {
    let dir = std::env::temp_dir().join(format!("egui-pop-notices-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let build = || {
        App::builder()
            .plugin(NoticesPlugin::default())
            .persist(&dir)
            .build(&egui::Context::default())
            .unwrap()
    };
    let app = build();
    let h = app.handle().clone();
    three(&h);
    let seen = h.notices()[1].notice.id.clone();
    h.see_notice(seen.clone());
    app.save().unwrap();
    assert!(dir.join("notices.json").exists());
    drop(app);
    let app = build();
    let back = app.handle().notices();
    assert_eq!(back.len(), 3);
    assert!(back[1].seen && back[1].notice.id == seen);
    // The unseen background error still rings the bell.
    assert_eq!(app.handle().notice_badge().errors, 1);
    // A new notice does not take a saved one's id.
    let id = app.handle().report(Notice::info("next"));
    assert_eq!(id.as_str(), "n4");
    drop(app);
    // Files that are not a notices document (the main one and its
    // backup): the application starts empty.
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        if p.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("notices")
        {
            std::fs::write(&p, "{ not json").unwrap();
        }
    }
    let app = build();
    assert!(app.handle().notices().is_empty());
    drop(app);
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the next passes put on the clipboard, if any.
fn copied_after(h: &mut Harness<'_, App>) -> Option<String> {
    for _ in 0..4 {
        h.step();
        let t = h
            .output()
            .platform_output
            .commands
            .iter()
            .find_map(|c| match c {
                egui::OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            });
        if t.is_some() {
            return t;
        }
    }
    None
}

/// Types `text` into the panel's search.
fn search(h: &mut Harness<'_, App>, text: &str) {
    h.get_by_role_and_label(Role::TextInput, "Search notices")
        .click();
    h.run();
    h.get_by_role_and_label(Role::TextInput, "Search notices")
        .type_text(text);
    h.run();
}
