//! The jobs panel as a table (`ViewsPlugin`'s list): a click anywhere on
//! a row selects its job, the arrows move the selection and Enter opens
//! it; the selection is the jobs service's, said on the journal; repeated
//! runs fold (a failed run never does); When sorts newest first; the
//! columns fold as the panel narrows and never cover each other; a row's
//! "open" action is Enter, not a button.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use egui::accesskit::{Rect, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_pop_api::bus::JobRowsAsk;
use egui_pop_api::jobs::{EVENT_SELECTED, JOBS, JobRef, JobsPlugin};
use egui_pop_api::jobs_centre;
use egui_pop_api::wait::WaitFor;
use egui_pop_api::{App, Ctx, Plugin, PluginError};
use egui_pop_model::commands::CommandSpec;
use egui_pop_model::ids::{CommandId, PluginId};
use egui_pop_model::job_rows::{JobRow, RowAction, RowActionKind, RowState};
use egui_pop_model::jobs::JobEventKind;
use egui_pop_test::wait::{Deadline, wait_until};
use egui_pop_views::ViewsPlugin;
use serde_json::{Value as Json, json};

const SHOW: CommandId = CommandId::from_static("imports.show");
const SOURCE: &str = "imports";
const NAS: &str = "Sync with the NAS";
const EXPORT: &str = "Export the album";
const BACKUP: &str = "Back up the library";

/// A plugin owning the command the rows' actions run, counting its runs.
struct Imports(Arc<AtomicUsize>);

impl Plugin for Imports {
    fn id(&self) -> PluginId {
        PluginId::from_static("imports")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let runs = self.0.clone();
        ctx.command(
            CommandSpec::new(SHOW, "Show an import", "Imports"),
            move |_| {
                runs.fetch_add(1, Ordering::SeqCst);
                Ok(Json::Null)
            },
        )?;
        Ok(())
    }
}

/// The rows: a waiting sync (retry, open), four exports of the same
/// album done and one failed, a backup done half an hour ago.
fn rows() -> Vec<JobRow> {
    let now = jobs_centre::wall_now();
    let open = |id: &str| {
        RowAction::new(RowActionKind::Open, SHOW.as_str())
            .args(json!({ "id": id }))
            .title("Details")
    };
    let mut rows = vec![
        JobRow::new("nas", NAS, RowState::Waiting)
            .started(now - 600.0)
            .action(RowAction::new(RowActionKind::Retry, SHOW.as_str()))
            .action(open("nas")),
    ];
    for k in 1..=4 {
        let end = now - 120.0 * f64::from(k);
        rows.push(
            JobRow::new(format!("export-{k}"), EXPORT, RowState::Done)
                .started(end - 30.0)
                .ended(end)
                .fold("export:album-12")
                .action(open("export")),
        );
    }
    rows.push(
        JobRow::new("export-failed", EXPORT, RowState::Failed)
            .started(now - 1300.0)
            .ended(now - 1290.0)
            .fold("export:album-12")
            .action(RowAction::new(RowActionKind::Retry, SHOW.as_str())),
    );
    rows.push(
        JobRow::new("backup", BACKUP, RowState::Done)
            .started(now - 1900.0)
            .ended(now - 1800.0)
            .fold("backup:library"),
    );
    rows
}

fn harness(width: f32, runs: Arc<AtomicUsize>) -> Harness<'static, App> {
    let app = App::builder()
        .plugin(JobsPlugin::default())
        .plugin(ViewsPlugin)
        .plugin(Imports(runs))
        .build(&egui::Context::default())
        .unwrap();
    let h = app.handle().clone();
    h.publish_job(
        "host",
        JobEventKind::Started,
        json!({ "id": "card", "title": "Import 412 photos from the card", "kind": "import", "total": 412, "pausable": true }),
    );
    h.request_job_rows(JobRowsAsk::new(SOURCE, "Network", "imports", rows()));
    let mut harness = Harness::builder()
        .with_size(egui::vec2(width, 480.0))
        .build_ui_state(
            |ui, app: &mut App| {
                app.logic(&ui.ctx().clone());
                let h = app.handle().clone();
                jobs_centre::panel(ui, &h);
            },
            app,
        );
    harness.run();
    harness
}

fn selected(h: &Harness<'static, App>) -> Option<JobRef> {
    h.state().handle().service(&JOBS).unwrap().selected()
}

/// Steps until the selection is said on the journal, within a deadline.
fn wait_selected(h: &mut Harness<'static, App>, since: u64) {
    let done = wait_until(
        h,
        &WaitFor::event(EVENT_SELECTED),
        since,
        Deadline::default(),
    );
    assert!(done.is_ok(), "{done:?}");
}

/// A row's title text (a label: its tooltip, when shown, is another).
fn title<'a>(h: &'a Harness<'static, App>, text: &'a str) -> egui_kittest::Node<'a> {
    h.get_all_by_label(text)
        .find(|n| n.accesskit_node().role() == Role::Label)
        .unwrap_or_else(|| panic!("no {text}"))
}

/// A row by its accessible name ("title, state"): its box.
fn row_box(h: &Harness<'static, App>, name: &str) -> Rect {
    h.get_by_label(name)
        .accesskit_node()
        .bounding_box()
        .unwrap()
}

#[test]
fn a_click_anywhere_on_a_row_selects_its_job_and_says_it() {
    for width in [200.0, 360.0, 720.0] {
        let mut h = harness(width, Arc::default());
        assert_eq!(selected(&h), None);
        let since = h.state().handle().last_event();
        // On its title's text, not on a button.
        title(&h, NAS).click();
        wait_selected(&mut h, since);
        assert_eq!(selected(&h), Some(JobRef::new(SOURCE, "nas")), "{width}");
        let said = h
            .state()
            .handle()
            .events_since(since)
            .into_iter()
            .rfind(|e| e.name == EVENT_SELECTED)
            .unwrap();
        assert_eq!(said.data, json!({ "source": SOURCE, "id": "nas" }));
        // The row shows it.
        let name = format!("{NAS}, waiting");
        let row = h.get_by_label(&name);
        assert!(row.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True));
    }
}

#[test]
fn the_arrows_move_the_selection_and_enter_opens_the_row() {
    let runs = Arc::new(AtomicUsize::new(0));
    let mut h = harness(720.0, runs.clone());
    let since = h.state().handle().last_event();
    title(&h, NAS).click();
    wait_selected(&mut h, since);
    let since = h.state().handle().last_event();
    h.key_press(egui::Key::ArrowDown);
    wait_selected(&mut h, since);
    let below = selected(&h).unwrap();
    assert_ne!(below.id, "nas");
    let since = h.state().handle().last_event();
    h.key_press(egui::Key::ArrowUp);
    wait_selected(&mut h, since);
    assert_eq!(selected(&h), Some(JobRef::new(SOURCE, "nas")));
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(
        runs.load(Ordering::SeqCst),
        1,
        "Enter runs the row's open action"
    );
}

#[test]
fn the_application_selects_a_row_and_the_table_shows_it() {
    let mut h = harness(720.0, Arc::default());
    let jobs = h.state().handle().service(&JOBS).unwrap();
    // A folded run: its fold opens to show it.
    jobs.select(Some(JobRef::new(SOURCE, "export-3")));
    h.run();
    let done = format!("{EXPORT}, done");
    assert_eq!(h.query_all_by_label(&done).count(), 4);
    assert!(
        h.query_all_by_label(&done)
            .any(|n| n.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True))
    );
}

#[test]
fn repeated_runs_fold_with_their_count_and_a_failed_one_never_does() {
    let mut h = harness(720.0, Arc::default());
    let done = format!("{EXPORT}, done");
    let failed = format!("{EXPORT}, failed");
    assert_eq!(h.query_all_by_label(&done).count(), 1);
    assert_eq!(h.query_all_by_label(&failed).count(), 1);
    // A single run has no count.
    assert!(h.query_by_label_contains("runs of Back up").is_none());
    h.get_by_label(&format!("Show the 4 runs of {EXPORT}"))
        .click_accesskit();
    h.run();
    assert_eq!(h.query_all_by_label(&done).count(), 4);
    assert_eq!(h.query_all_by_label(&failed).count(), 1);
    h.get_by_label(&format!("Hide the runs of {EXPORT}"))
        .click_accesskit();
    h.run();
    assert_eq!(h.query_all_by_label(&done).count(), 1);
}

#[test]
fn when_sorts_newest_first_until_its_header_says_otherwise() {
    let mut h = harness(720.0, Arc::default());
    let order = |h: &Harness<'static, App>| {
        let export = row_box(h, &format!("{EXPORT}, done")).y0;
        let backup = row_box(h, &format!("{BACKUP}, done")).y0;
        let nas = row_box(h, &format!("{NAS}, waiting")).y0;
        (export, nas, backup)
    };
    // Ended 2 min ago, started 10 min ago, ended 30 min ago.
    let (export, nas, backup) = order(&h);
    assert!(export < nas && nas < backup, "{export} {nas} {backup}");
    // Up, down, then unsorted: from newest first, twice to oldest first.
    h.get_by_label("When, sorted descending").click();
    h.run();
    h.get_by_label("When").click();
    h.run();
    let (export, nas, backup) = order(&h);
    assert!(backup < nas && nas < export, "{export} {nas} {backup}");
    assert!(h.query_by_label("When, sorted ascending").is_some());
    // When says how long ago.
    assert!(h.query_by_label("2 min ago").is_some());
    assert!(h.query_by_label("30 min ago").is_some());
}

/// Whether two boxes share more than a hairline.
fn overlap(a: &Rect, b: &Rect) -> bool {
    let w = a.x1.min(b.x1) - a.x0.max(b.x0);
    let h = a.y1.min(b.y1) - a.y0.max(b.y0);
    w > 0.5 && h > 0.5
}

#[test]
fn columns_fold_as_the_panel_narrows_and_never_cover_each_other() {
    let headers = |h: &Harness<'static, App>| {
        ["Progress", "When", "Duration"]
            .into_iter()
            .filter(|c| {
                h.query_by_label(c).is_some()
                    || h.query_by_label_contains(&format!("{c}, sorted")).is_some()
            })
            .collect::<Vec<_>>()
    };
    let wide = harness(720.0, Arc::default());
    assert_eq!(headers(&wide), ["Progress", "When", "Duration"]);
    assert!(wide.query_by_label(&format!("Retry: {NAS}")).is_some());
    let mid = harness(360.0, Arc::default());
    assert_eq!(headers(&mid), ["When"]);
    let narrow = harness(200.0, Arc::default());
    assert_eq!(headers(&narrow), Vec::<&str>::new());
    // Below 96 points of title, the actions are one menu.
    assert!(narrow.query_by_label(&format!("Actions: {NAS}")).is_some());
    assert!(narrow.query_by_label(&format!("Retry: {NAS}")).is_none());
    for (width, h) in [(720.0, &wide), (360.0, &mid), (200.0, &narrow)] {
        let boxes = |role: Role| -> Vec<(String, Rect)> {
            h.query_all_by_role(role)
                .filter_map(|n| {
                    let node = n.accesskit_node();
                    Some((node.label().unwrap_or_default(), node.bounding_box()?))
                })
                .collect()
        };
        let texts = boxes(Role::Label);
        // The buttons in the rows: a row's own box is a button too.
        let buttons: Vec<_> = boxes(Role::Button)
            .into_iter()
            .filter(|(name, _)| name.contains(": ") || name.contains("runs of"))
            .collect();
        assert!(!texts.is_empty() && !buttons.is_empty());
        for (text, t) in &texts {
            for (button, b) in &buttons {
                assert!(
                    !overlap(t, b),
                    "at {width} points, the text {text:?} {t:?} is under the button {button:?} {b:?}"
                );
            }
        }
    }
}

#[test]
fn a_row_s_open_action_is_not_a_button() {
    for width in [200.0, 360.0, 720.0] {
        let mut h = harness(width, Arc::default());
        assert!(h.query_by_label(&format!("Details: {NAS}")).is_none());
        if let Some(more) = h.query_by_label(&format!("Actions: {NAS}")) {
            more.click_accesskit();
            h.run();
            assert!(h.query_by_label(&format!("Retry: {NAS}")).is_some());
            assert!(h.query_by_label(&format!("Details: {NAS}")).is_none());
        }
    }
}
