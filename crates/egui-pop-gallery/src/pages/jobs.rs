//! The jobs page: a pretend host running five demo jobs (an export with
//! a failed item, a render in weighted steps, a scan of unknown size, a
//! batch of child imports, an upload that fails), stepped by hand so
//! every state is reproducible, and the model they fold into.

use std::cell::RefCell;
use std::rc::Rc;

use egui::Ui;
use egui_pop::api::bus::JobEventKind;
use egui_pop::api::bus::{JobRowsAsk, JobSourceAsk};
use egui_pop::api::jobs::{JOBS, STEP_ESTIMATE};
use egui_pop::api::jobs_centre::PANEL_JOBS;
use egui_pop::api::stories::Story;
use egui_pop::api::toasts::{TOASTS, Toast};
use egui_pop::api::{AppHandle, Ctx, Plugin, PluginError};
use egui_pop::core::widgets;
use egui_pop::model::ids::{PluginId, StoryId};
use egui_pop::model::job_rows::{JobRow, RowAction, RowActionKind, RowState};
use egui_pop::model::jobs::{Job, JobBadge, Request};
use serde_json::{Value as Json, json};

use super::dialogs::CMD_DONE;
use super::section;
use crate::shell::SHELL;

pub const JOBS_PAGE: PluginId = PluginId::from_static("gallery.jobs");

/// The context key the `jobs.estimate` hook reads.
const REFINE: &str = "galleryJobsRefine";

/// The list's width when drawn as a side navigator.
const NARROW: f32 = 220.0;

/// The table's height in the page.
const TABLE_HEIGHT: f32 = 300.0;

/// Seconds between two steps when the demo runs by itself.
const AUTO_STEP: f64 = 0.4;

const EXPORT: &str = "gallery-export";
const RENDER: &str = "gallery-render";
const SCAN: &str = "gallery-scan";
const IMPORT: &str = "gallery-import";
const UPLOAD: &str = "gallery-upload";
const IMPORTS: [&str; 3] = ["gallery-import-a", "gallery-import-b", "gallery-import-c"];

/// Where a demo job is, as the pretend host sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    Running,
    Paused,
    Ended,
}

#[derive(Debug)]
struct SimJob {
    id: &'static str,
    tick: u32,
    run: Run,
}

#[derive(Debug, Default)]
struct SimState {
    jobs: Vec<SimJob>,
    auto: bool,
    /// The list drawn as narrow as a side navigator.
    narrow: bool,
    /// The list drawn as the Jobs panel's table.
    table: bool,
    last: f64,
}

/// The pretend host: it publishes the demo jobs' events, one step at a
/// time, and answers cancel, pause, resume and retry.
#[derive(Clone, Debug, Default)]
pub struct Sim(Rc<RefCell<SimState>>);

/// A demo job's `job.started` data.
fn started(id: &str) -> Json {
    match id {
        EXPORT => json!({
            "id": id, "title": "Export 12 images", "kind": "export", "total": 12,
            "pausable": true,
        }),
        RENDER => json!({
            "id": id, "title": "Render the panorama", "kind": "render",
            "steps": [
                { "id": "decode", "title": "Decode", "weight": 1 },
                { "id": "process", "title": "Process", "weight": 3 },
                { "id": "write", "title": "Write", "weight": 1 },
            ],
        }),
        SCAN => json!({ "id": id, "title": "Scan the library", "kind": "scan" }),
        IMPORT => json!({
            "id": id, "title": "Import 3 folders", "kind": "import", "total": 3,
        }),
        UPLOAD => json!({
            "id": id, "title": "Upload to the server", "kind": "upload", "total": 10,
        }),
        child => json!({
            "id": child, "title": format!("Import {}", child.trim_start_matches("gallery-import-")),
            "kind": "import", "parent": IMPORT, "total": 4,
        }),
    }
}

/// Says a job event on `pop.job.event`, as a host would.
fn publish(app: &AppHandle, kind: JobEventKind, data: Json) {
    app.publish_job("gallery", kind, data);
}

impl Sim {
    /// Starts (or starts again) the five demo jobs.
    pub fn start(&self, app: &AppHandle) {
        let mut s = self.0.borrow_mut();
        s.jobs.clear();
        for id in [EXPORT, RENDER, SCAN, IMPORT, UPLOAD, IMPORTS[0]] {
            publish(app, JobEventKind::Started, started(id));
            s.jobs.push(SimJob {
                id,
                tick: 0,
                run: Run::Running,
            });
        }
    }

    /// Moves every running job one step on.
    pub fn step(&self, app: &AppHandle) {
        let mut s = self.0.borrow_mut();
        let mut next_import = None;
        for j in s.jobs.iter_mut().filter(|j| j.run == Run::Running) {
            j.tick += 1;
            let n = j.tick;
            let id = j.id;
            match id {
                EXPORT => {
                    let file = format!("IMG_{n:04}.raw");
                    publish(
                        app,
                        JobEventKind::Log,
                        json!({ "id": id, "text": format!("\x1b[32mexported\x1b[0m {file} \x1b[2m-> out/IMG_{n:04}.jpg\x1b[0m") }),
                    );
                    if n == 6 {
                        publish(
                            app,
                            JobEventKind::ItemFailed,
                            json!({ "id": id, "item": file, "error": "unreadable" }),
                        );
                        publish(
                            app,
                            JobEventKind::Log,
                            json!({ "id": id, "text": format!("\x1b[31merror\x1b[0m {file}: unreadable") }),
                        );
                    }
                    if n >= 12 {
                        publish(
                            app,
                            JobEventKind::Finished,
                            json!({ "id": id, "actions": [
                            { "title": "Show", "command": CMD_DONE.as_str(), "args": { "what": "show the export" } },
                        ] }),
                        );
                        j.run = Run::Ended;
                    } else {
                        publish(
                            app,
                            JobEventKind::Progress,
                            json!({ "id": id, "done": n, "item": format!("IMG_{:04}.raw", n + 1) }),
                        );
                    }
                }
                RENDER => {
                    let data = match n {
                        1 => json!({ "id": id, "step": "decode", "phase": "decode" }),
                        2..=5 => {
                            json!({ "id": id, "step": "process", "step_done": n - 2, "step_total": 4, "phase": "process" })
                        }
                        6 => json!({ "id": id, "step": "write", "phase": "write" }),
                        _ => {
                            publish(app, JobEventKind::Finished, json!({ "id": id }));
                            j.run = Run::Ended;
                            continue;
                        }
                    };
                    publish(app, JobEventKind::Progress, data);
                }
                SCAN => {
                    if n <= 3 {
                        publish(
                            app,
                            JobEventKind::Progress,
                            json!({ "id": id, "done": 30 * n, "item": format!("folder {n}") }),
                        );
                    } else if n < 8 {
                        publish(
                            app,
                            JobEventKind::Progress,
                            json!({ "id": id, "done": 80 * (n - 3), "total": 400 }),
                        );
                    } else {
                        publish(app, JobEventKind::Finished, json!({ "id": id }));
                        j.run = Run::Ended;
                    }
                }
                UPLOAD => {
                    if n < 3 {
                        publish(
                            app,
                            JobEventKind::Progress,
                            json!({ "id": id, "done": n * 2 }),
                        );
                    } else {
                        publish(
                            app,
                            JobEventKind::Log,
                            json!({ "id": id, "text": "\x1b[31mconnection reset by peer\x1b[0m" }),
                        );
                        publish(
                            app,
                            JobEventKind::Failed,
                            json!({ "id": id, "error": "connection reset by peer" }),
                        );
                        j.run = Run::Ended;
                    }
                }
                IMPORT => {}
                child => {
                    if n < 4 {
                        publish(
                            app,
                            JobEventKind::Progress,
                            json!({ "id": child, "done": n }),
                        );
                    } else {
                        publish(app, JobEventKind::Finished, json!({ "id": child }));
                        j.run = Run::Ended;
                        next_import =
                            Some(IMPORTS.iter().position(|c| *c == child).unwrap_or(2) + 1);
                    }
                }
            }
        }
        if let Some(i) = next_import {
            match IMPORTS.get(i) {
                Some(child) => {
                    publish(app, JobEventKind::Started, started(child));
                    s.jobs.push(SimJob {
                        id: child,
                        tick: 0,
                        run: Run::Running,
                    });
                }
                None => {
                    publish(app, JobEventKind::Finished, json!({ "id": IMPORT }));
                    if let Some(j) = s.jobs.iter_mut().find(|j| j.id == IMPORT) {
                        j.run = Run::Ended;
                    }
                }
            }
        }
    }

    /// Answers a job command, as a host would.
    pub fn answer(&self, app: &AppHandle, request: Request, id: &str) -> Result<Json, String> {
        let mut s = self.0.borrow_mut();
        let ids: Vec<&'static str> = s
            .jobs
            .iter()
            .filter(|j| j.id == id || (id == IMPORT && IMPORTS.contains(&j.id)))
            .map(|j| j.id)
            .collect();
        if ids.is_empty() {
            return Err(format!("no job `{id}` in the demo"));
        }
        if request == Request::Retry && id == IMPORT {
            // The batch starts again from its first folder.
            s.jobs.retain(|j| !IMPORTS.contains(&j.id));
            if let Some(j) = s.jobs.iter_mut().find(|j| j.id == IMPORT) {
                j.run = Run::Running;
                j.tick = 0;
            }
            publish(app, JobEventKind::Started, started(IMPORT));
            publish(app, JobEventKind::Started, started(IMPORTS[0]));
            s.jobs.push(SimJob {
                id: IMPORTS[0],
                tick: 0,
                run: Run::Running,
            });
            return Ok(json!({ "id": id }));
        }
        for j in s.jobs.iter_mut().filter(|j| ids.contains(&j.id)) {
            match request {
                Request::Cancel if j.run != Run::Ended => {
                    j.run = Run::Ended;
                    publish(app, JobEventKind::Cancelled, json!({ "id": j.id }));
                }
                Request::Pause if j.run == Run::Running => {
                    j.run = Run::Paused;
                    publish(app, JobEventKind::Paused, json!({ "id": j.id }));
                }
                Request::Resume if j.run == Run::Paused => {
                    j.run = Run::Running;
                    publish(app, JobEventKind::Resumed, json!({ "id": j.id }));
                }
                Request::Retry if j.run == Run::Ended => {
                    j.run = Run::Running;
                    j.tick = 0;
                    publish(app, JobEventKind::Started, started(j.id));
                }
                _ => {}
            }
        }
        Ok(json!({ "id": id }))
    }
}

/// The jobs page and its pretend host.
#[derive(Debug, Default)]
pub struct JobsPage {
    pub sim: Sim,
}

impl Plugin for JobsPage {
    fn id(&self) -> PluginId {
        JOBS_PAGE
    }

    fn title(&self) -> String {
        "Jobs".into()
    }

    fn requires(&self) -> Vec<PluginId> {
        vec![SHELL, super::dialogs::DIALOGS_PAGE]
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        // The scan cannot count what is left; the application knows a
        // library holds about 500 folders.
        ctx.replace(STEP_ESTIMATE, |app, args| {
            let own = args["fraction"].clone();
            if app.context().get(REFINE) != "true" || args["id"] != SCAN || !own.is_null() {
                return Ok(json!({ "fraction": own }));
            }
            let done = args["done"].as_f64().unwrap_or(0.0);
            Ok(json!({ "fraction": (done / 500.0).min(0.95) }))
        });
        let sim = self.sim.clone();
        ctx.story(
            Story::new(StoryId::from_static("jobs"), "Jobs", move |ui, app| {
                show(ui, app, &sim)
            })
            .description("Background jobs followed from the host's journal: every job with an estimated overall percentage (steps and child jobs rolled up), cancel, pause, resume and retry as commands.")
            .group("Progress and jobs", 130),
        )?;
        Ok(())
    }
}

/// The demo row source's id.
pub const DEMO_SOURCE: &str = "gallery.network";

/// The demo row source: what an application keeps an eye on that is not
/// one of the host's jobs (a machine asleep, a copy going on, a promise
/// that failed), each row's actions running the dialogs page's command.
fn demo_rows() -> Vec<JobRow> {
    let done = |what: &str| json!({ "what": what });
    let now = egui_pop::api::jobs_centre::wall_now();
    // The library backed up three times this hour, and once it failed:
    // the table folds the three, never the failed one.
    let backup = |id: &str, ago: f64, state: RowState| {
        JobRow::new(id, "Back up the library", state)
            .badge(JobBadge::new("phosphor:hard-drives", "Backup"))
            .started(now - ago - 95.0)
            .ended(now - ago)
            .fold("backup:library")
    };
    let mut rows = vec![
        JobRow::new("nas", "Sync with the NAS", RowState::Waiting)
            .detail("The NAS is asleep")
            .badge(JobBadge::new("phosphor:hard-drives", "On the NAS"))
            .group("Machines")
            .action(
                RowAction::new(RowActionKind::Retry, CMD_DONE.as_str()).args(done("wake the NAS")),
            )
            .action(
                RowAction::new(RowActionKind::Cancel, CMD_DONE.as_str())
                    .args(done("stop the sync")),
            )
            .started(now - 600.0),
        JobRow::new("laptop", "Copy to the laptop", RowState::Running)
            .progress(0.4)
            .started(now - 125.0)
            .detail("120 of 300 photos")
            .badge(JobBadge::new("phosphor:laptop", "On the laptop"))
            .group("Machines"),
        JobRow::new("thumbs", "Thumbnails of 12 photos", RowState::Failed)
            .detail("The disk is full")
            .started(now - 1500.0)
            .ended(now - 1490.0)
            .action(
                RowAction::new(RowActionKind::Open, CMD_DONE.as_str())
                    .args(done("open the disk"))
                    .title("Show the disk"),
            ),
        JobRow::new("index", "Index the new folder", RowState::Queued),
    ];
    rows.extend([
        backup("backup-1", 300.0, RowState::Done),
        backup("backup-2", 1200.0, RowState::Done),
        backup("backup-3", 2400.0, RowState::Done),
        backup("backup-failed", 1800.0, RowState::Failed).action(
            RowAction::new(RowActionKind::Retry, CMD_DONE.as_str()).args(done("back up again")),
        ),
    ]);
    rows
}

/// A job's estimate as text.
pub fn estimate(job: &Job) -> String {
    match job.percent() {
        Some(p) => format!("{p:.0}%"),
        None => "indeterminate".into(),
    }
}

fn show(ui: &mut Ui, app: &AppHandle, sim: &Sim) {
    if app.service(&JOBS).is_none() {
        ui.weak("The jobs plugin is not connected.");
        return;
    }
    ui.label("A pretend host publishes job.* events on the journal; the model folds them, nothing polls. Step the demo by hand, or let it run.");
    section(ui, "The demo host");
    ui.horizontal_wrapped(|ui| {
        if ui.button("Start the demo jobs").clicked() {
            sim.start(app);
        }
        if ui.button("Advance one step").clicked() {
            sim.step(app);
        }
        if ui.button("Advance five steps").clicked() {
            for _ in 0..5 {
                sim.step(app);
            }
        }
        let mut auto = sim.0.borrow().auto;
        if widgets::checkbox(ui, &mut auto, "Advance by itself").changed() {
            sim.0.borrow_mut().auto = auto;
        }
        let mut refine = app.context().get(REFINE) == "true";
        if widgets::checkbox(
            ui,
            &mut refine,
            "Estimate the scan (a hook on jobs.estimate)",
        )
        .changed()
        {
            app.set_context(REFINE, if refine { "true" } else { "false" });
        }
    });
    if sim.0.borrow().auto {
        let now = ui.input(|i| i.time);
        let due = {
            let mut s = sim.0.borrow_mut();
            let due = now - s.last >= AUTO_STEP;
            if due {
                s.last = now;
            }
            due
        };
        if due {
            sim.step(app);
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(AUTO_STEP));
    }
    section(ui, "The jobs centre");
    ui.horizontal_wrapped(|ui| {
        if ui.button("Show the export as a toast").clicked()
            && let Some(toasts) = app.service(&TOASTS)
        {
            toasts.notify(Toast::info("Exporting 12 images").job(EXPORT));
        }
        if ui.button("Open the Jobs panel").clicked() {
            app.focus_panel(&PANEL_JOBS);
        }
        let mut narrow = sim.0.borrow().narrow;
        if widgets::checkbox(ui, &mut narrow, "Narrow, as a side navigator").changed() {
            sim.0.borrow_mut().narrow = narrow;
        }
        let mut table = sim.0.borrow().table;
        if widgets::checkbox(ui, &mut table, "As the Jobs panel's table").changed() {
            sim.0.borrow_mut().table = table;
        }
    });
    ui.horizontal_wrapped(|ui| {
        if ui.button("Add a row source").clicked() {
            app.request_job_rows(JobRowsAsk::new(
                DEMO_SOURCE,
                "Network",
                JOBS_PAGE.as_str(),
                demo_rows(),
            ));
        }
        if ui.button("Drop the row source").clicked() {
            app.request_job_source_drop(JobSourceAsk::new(DEMO_SOURCE, JOBS_PAGE.as_str()));
        }
    });
    let (narrow, table) = {
        let s = sim.0.borrow();
        (s.narrow, s.table)
    };
    if table {
        ui.weak("As the Jobs panel's table (egui-pop-views): a click anywhere on a row selects its job, the arrows move the selection, Enter opens it. When is sortable, newest first; the backups done fold into one row with their count, the failed one apart; the duration, progress and When columns fold as the panel narrows.");
    } else {
        ui.weak("The same list as the status bar's popover and the Jobs panel. The chevron before a job opens its log console, remembered per job. A row source is what an application adds on the bus (pop.jobs.rows): its rows show under its title, and a filter bar picks the sources and states shown. Narrow, a row's title and state are cut with an ellipsis, and its actions fold into one … menu.");
    }
    let draw = |ui: &mut Ui| {
        if table {
            ui.allocate_ui(egui::vec2(ui.available_width(), TABLE_HEIGHT), |ui| {
                ui.set_min_height(TABLE_HEIGHT);
                egui_pop::views::jobs::show(ui, app);
            });
        } else {
            egui_pop::api::jobs_centre::show(ui, app);
        }
    };
    if narrow {
        ui.scope(|ui| {
            ui.set_max_width(NARROW);
            draw(ui);
        });
    } else {
        draw(ui);
    }
}
