//! An application's row sources in the jobs list: declared on the bus
//! (`pop.jobs.rows`), shown beside the jobs with their actions, filtered
//! by source and state, and gone when dropped or when their plugin is.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_pop_api::bus::{JobRowsAsk, JobRowsSet, JobSourceAsk};
use egui_pop_api::jobs::{JOBS, JobsPlugin};
use egui_pop_api::jobs_centre;
use egui_pop_api::{App, Ctx, Plugin, PluginError};
use egui_pop_model::commands::CommandSpec;
use egui_pop_model::ids::{CommandId, PluginId};
use egui_pop_model::job_rows::{JobRow, OWN_SOURCE, RowAction, RowActionKind, RowState};
use egui_pop_model::jobs::{JobBadge, JobEventKind};
use serde_json::{Value as Json, json};

const WAKE: CommandId = CommandId::from_static("nodes.wake");

/// A plugin owning the `nodes` source: its command wakes a node.
struct Nodes(Arc<AtomicUsize>, Arc<std::sync::Mutex<Json>>);

impl Plugin for Nodes {
    fn id(&self) -> PluginId {
        PluginId::from_static("nodes")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let (count, args) = (self.0.clone(), self.1.clone());
        ctx.command(
            CommandSpec::new(WAKE, "Wake a node", "Nodes"),
            move |call| {
                count.fetch_add(1, Ordering::SeqCst);
                *args.lock().unwrap() = call.args.clone();
                Ok(Json::Null)
            },
        )?;
        Ok(())
    }
}

fn rows() -> Vec<JobRow> {
    vec![
        JobRow::new("nas", "Sync with the NAS", RowState::Waiting)
            .detail("The NAS is asleep")
            .badge(JobBadge::new("phosphor:hard-drives", "On the NAS"))
            .group("Nodes")
            .action(
                RowAction::new(RowActionKind::Retry, "nodes.wake").args(json!({ "node": "nas" })),
            ),
        JobRow::new("laptop", "Copy to the laptop", RowState::Running)
            .progress(0.4)
            .group("Nodes"),
        JobRow::new("promise", "Thumbnails of 12 photos", RowState::Failed).detail("disk full"),
    ]
}

/// Whether a node of that name is drawn (a job's title names its row
/// and its bar).
fn has(h: &Harness<'static, App>, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

struct Setup {
    harness: Harness<'static, App>,
    woke: Arc<AtomicUsize>,
    args: Arc<std::sync::Mutex<Json>>,
}

fn setup() -> Setup {
    let woke = Arc::new(AtomicUsize::new(0));
    let args = Arc::new(std::sync::Mutex::new(Json::Null));
    let app = App::builder()
        .plugin(JobsPlugin::default())
        .plugin(Nodes(woke.clone(), args.clone()))
        .build(&egui::Context::default())
        .unwrap();
    let h = app.handle().clone();
    h.publish_job(
        "host",
        JobEventKind::Started,
        json!({ "id": "export", "title": "Export 4 images", "total": 4 }),
    );
    let did = h.request_job_rows(JobRowsAsk::new("nodes", "Network", "nodes", rows()));
    assert_eq!(did, ["pop.jobs.sources: `nodes` has 3 row(s)"]);
    let harness = Harness::builder()
        .with_size(egui::vec2(720.0, 520.0))
        .build_ui_state(
            |ui, app: &mut App| {
                app.logic(&ui.ctx().clone());
                let h = app.handle().clone();
                jobs_centre::show(ui, &h);
            },
            app,
        );
    Setup {
        harness,
        woke,
        args,
    }
}

#[test]
fn an_app_source_shows_its_rows_beside_the_jobs() {
    let Setup { mut harness, .. } = setup();
    harness.run();
    let h = &harness;
    // egui-pop's own job and the source's rows, under its title.
    assert!(has(h, "Export 4 images"));
    assert!(
        h.query_all_by_label("Network")
            .any(|n| n.accesskit_node().role() == Role::List)
    );
    let row = h.get_by_label("Sync with the NAS, waiting");
    assert_eq!(row.accesskit_node().role(), Role::ListItem);
    assert!(has(h, "Copy to the laptop, running"));
    assert!(has(h, "Thumbnails of 12 photos, failed"));
    // Its symbol is named by its tip, its detail is drawn.
    assert!(has(h, "On the NAS"));
    assert!(has(h, "The NAS is asleep"));
    // The filter bar is there once a source is.
    assert_eq!(
        h.get_by_label("Filter the jobs").accesskit_node().role(),
        Role::Toolbar
    );
}

#[test]
fn a_rows_action_runs_its_command_with_its_arguments() {
    let Setup {
        mut harness,
        woke,
        args,
    } = setup();
    harness.run();
    let retry = harness.get_by_label("Retry: Sync with the NAS");
    assert_eq!(retry.accesskit_node().role(), Role::Button);
    retry.click_accesskit();
    harness.run();
    assert_eq!(woke.load(Ordering::SeqCst), 1);
    assert_eq!(*args.lock().unwrap(), json!({ "node": "nas" }));
}

#[test]
fn the_filter_shows_some_sources_and_some_states() {
    let Setup { mut harness, .. } = setup();
    harness.run();
    // The source hidden: its rows go, the jobs stay.
    harness.get_by_label("Show Network").click_accesskit();
    harness.run();
    assert!(!has(&harness, "Network"));
    assert!(has(&harness, "Export 4 images"));
    let app = harness.state().handle().clone();
    let jobs = app.service(&JOBS).unwrap();
    assert!(!jobs.filter().shows("nodes"));
    // Back, and egui-pop's own jobs hidden instead.
    harness.get_by_label("Show Network").click_accesskit();
    harness.get_by_label("Show Jobs").click_accesskit();
    harness.run();
    assert!(!has(&harness, "Export 4 images"));
    assert!(!jobs.filter().shows(OWN_SOURCE));
    assert!(has(&harness, "Network"));
    // Failed only: the failed row alone.
    harness.get_by_label("Show: Failed").click_accesskit();
    harness.run();
    assert!(has(&harness, "Thumbnails of 12 photos, failed"));
    assert!(!has(&harness, "Sync with the NAS, waiting"));
    // Active only: the waiting and running rows.
    harness.get_by_label("Show: Active").click_accesskit();
    harness.run();
    assert!(has(&harness, "Sync with the NAS, waiting"));
    assert!(has(&harness, "Copy to the laptop, running"));
    assert!(!has(&harness, "Thumbnails of 12 photos, failed"));
}

#[test]
fn a_source_dropped_goes_and_the_list_works_without_one() {
    let Setup { mut harness, .. } = setup();
    harness.run();
    let app = harness.state().handle().clone();
    // Replaced from another thread, on the bus the application holds.
    let bus = app.bus();
    std::thread::spawn(move || {
        let ask = JobRowsAsk::new("nodes", "Network", "nodes", rows()[..1].to_vec());
        let out = bus.alter::<JobRowsSet>(ask, Vec::new());
        assert!(out.failures.is_empty());
    })
    .join()
    .unwrap();
    harness.run();
    assert!(has(&harness, "Sync with the NAS, waiting"));
    assert!(!has(&harness, "Copy to the laptop, running"));
    let did = app.request_job_source_drop(JobSourceAsk::new("nodes", "nodes"));
    assert_eq!(did, ["pop.jobs.sources: `nodes` dropped"]);
    harness.run();
    assert!(!has(&harness, "Network"));
    assert!(!has(&harness, "Filter the jobs"));
    assert!(has(&harness, "Export 4 images"));
    assert!(app.service(&JOBS).unwrap().sources().is_empty());
}

#[test]
fn a_plugin_disconnected_takes_its_sources_with_it() {
    let Setup { mut harness, .. } = setup();
    harness.run();
    let app = harness.state().handle().clone();
    let before = app.last_event();
    harness
        .state_mut()
        .disconnect(&PluginId::from_static("nodes"));
    harness.run();
    assert!(app.service(&JOBS).unwrap().sources().is_empty());
    assert!(!has(&harness, "Network"));
    let gone = app
        .events_since(before)
        .into_iter()
        .find(|e| e.name == "plugin.disconnected")
        .unwrap();
    assert_eq!(gone.data["removed"]["job_sources_dropped"], 1, "{gone:?}");
}
