//! The jobs panel as a table: [`show`], the panel's list when
//! [`ViewsPlugin`](crate::ViewsPlugin) is connected
//! (`egui_pop_api::jobs_centre::JOBS_LIST_VIEW`).
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! Every job the jobs centre knows (egui-pop's own and the application's
//! row sources) is a row of a [`DataTable`]: a click anywhere on a row
//! selects it, Up and Down move the selection, Enter or a double click
//! opens it (a row's "open" action, a job's log console). The selection
//! is the panel's current item, kept by the jobs service
//! ([`JobsService::selected`], said on the journal as `jobs.selected`):
//! a detail panel follows it, and the application selects a row there
//! (`JobsService::select`) to show it here.
//!
//! The columns: the state as a symbol (its words in the tooltip), the
//! job (its kind's symbol, its title elided, whole in the tooltip with
//! its detail), its progress, **When** (its start, or its end once
//! finished: "5 min ago" under an hour, else the time of day), its
//! duration and its actions (cancel, retry; folded into one "…" menu
//! when the title would keep less than 96 points). As the panel narrows,
//! the duration goes first, then the progress, then the actions fold,
//! then When goes. Sorted by When, newest first, until a header says
//! otherwise.
//!
//! Repeated runs of the same work on the same target (a row's
//! [`fold`](egui_pop_model::job_rows::JobRow::fold) key; a job's kind and
//! title) fold into one row once finished, with their count ("×4"); the
//! count opens it to show each run. A failed run never folds.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use egui::{Id, Ui};
use egui_pop_api::AppHandle;
use egui_pop_api::jobs::{JOBS, JobsService};
use egui_pop_api::jobs_centre::{self, Line};
use egui_pop_api::strings as txt;
use egui_pop_core::strings;
use egui_pop_core::theme::Tokens;

use crate::list::Signal;
use crate::table::{Column, DataTable, Sort, TableRows, TableState};

/// The table's id in steps and signals.
pub const TABLE: &str = "egui_pop.jobs";

/// The columns' ids.
pub const STATE: &str = "state";
pub const JOB: &str = "job";
pub const PROGRESS: &str = "progress";
pub const WHEN: &str = "when";
pub const DURATION: &str = "duration";
pub const ACTIONS: &str = "actions";

/// The room the title keeps, below which the actions fold into one "…"
/// menu (the jobs centre's rows do the same).
pub const MIN_TITLE: f32 = 96.0;

const PROGRESS_WIDTH: f32 = 80.0;
const WHEN_WIDTH: f32 = 84.0;
const DURATION_WIDTH: f32 = 72.0;

/// The columns shown at a width, and whether the actions fold.
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    /// The columns' ids and widths, in order.
    pub columns: Vec<(&'static str, f32)>,
    /// The actions are one "…" menu.
    pub folded: bool,
}

/// What fits in `width`: the state and the job always, then When,
/// the progress and the duration, and the actions as buttons (`actions`
/// wide) or as one "…" (`more` wide), while the title keeps
/// [`MIN_TITLE`]. As room runs out, the duration goes first, then the
/// progress, then the actions fold into their "…" (still all there),
/// then When goes (what it says is lost). The job takes what is left.
pub fn fit(width: f32, state: f32, actions: f32, more: f32) -> Fit {
    let optional = [
        (WHEN, WHEN_WIDTH),
        (PROGRESS, PROGRESS_WIDTH),
        (DURATION, DURATION_WIDTH),
    ];
    let mut shown = optional.len();
    let used = |shown: usize, actions: f32| {
        state + actions + optional[..shown].iter().map(|(_, w)| w).sum::<f32>()
    };
    let fits = |shown: usize, actions: f32| width - used(shown, actions) >= MIN_TITLE;
    // The duration, then the progress.
    while shown > 1 && !fits(shown, actions) {
        shown -= 1;
    }
    // Then When, once even the folded actions leave the title too little.
    if !fits(shown, actions) && !fits(shown, more.min(actions)) {
        shown = 0;
    }
    let folded = actions > 0.0 && !fits(shown, actions);
    let actions = if folded { more } else { actions };
    let job = (width - used(shown, actions)).max(0.0);
    let mut columns = vec![(STATE, state), (JOB, job)];
    // In the table's order: progress, When, duration.
    for id in [PROGRESS, WHEN, DURATION] {
        if let Some(c) = optional[..shown].iter().find(|(c, _)| *c == id) {
            columns.push(*c);
        }
    }
    if actions > 0.0 {
        columns.push((ACTIONS, actions));
    }
    Fit { columns, folded }
}

/// The table's state between passes, kept in egui's memory.
#[derive(Debug)]
struct View {
    table: TableState<String>,
    /// The fold keys opened.
    open: BTreeSet<String>,
    /// The selection as last seen: a new one opens the fold it is in.
    seen: Option<String>,
}

impl Default for View {
    fn default() -> Self {
        let mut table = TableState::new();
        table.set_sort(Some(Sort {
            column: WHEN.into(),
            descending: true,
        }));
        Self {
            table,
            open: BTreeSet::new(),
            seen: None,
        }
    }
}

/// Sorts lines as the table's sort says (a batch's children and a
/// fold's runs stay under theirs); unsorted, as the jobs centre gives
/// them.
pub fn sort(lines: &mut [Line], sort: Option<&Sort>, now: f64) {
    let Some(sort) = sort else {
        return;
    };
    let key = |l: &Line| -> f64 {
        match sort.column.as_str() {
            WHEN => l.when().unwrap_or(f64::NEG_INFINITY),
            DURATION => l.duration(now).unwrap_or(f64::NEG_INFINITY),
            PROGRESS => l.progress.unwrap_or(f64::NEG_INFINITY),
            _ => 0.0,
        }
    };
    lines.sort_by(|a, b| {
        let o = if sort.column == JOB {
            a.title.to_lowercase().cmp(&b.title.to_lowercase())
        } else {
            key(a).total_cmp(&key(b))
        };
        if sort.descending { o.reverse() } else { o }
    });
}

/// The rows shown: each line, its children, and its runs when its fold
/// is open.
fn flatten(lines: Vec<Line>, open: &BTreeSet<String>, out: &mut Vec<Line>) {
    for mut line in lines {
        let children = std::mem::take(&mut line.children);
        let runs = if line.fold.as_ref().is_some_and(|k| open.contains(k)) {
            line.runs.clone()
        } else {
            Vec::new()
        };
        out.push(line);
        flatten(children, open, out);
        out.extend(runs);
    }
}

/// The machine's offset from UTC at `at`, in seconds.
fn local_offset(at: f64) -> i64 {
    jiff::Timestamp::from_second(at.floor() as i64).map_or(0, |t| {
        i64::from(jiff::tz::TimeZone::system().to_offset(t).seconds())
    })
}

struct Rows<'a> {
    lines: &'a [Line],
    app: &'a AppHandle,
    jobs: &'a JobsService,
    now: f64,
    columns: &'a [Column],
    folded: bool,
    open: &'a BTreeSet<String>,
    /// The fold keys whose count was clicked this pass.
    toggled: Vec<String>,
}

impl TableRows<String> for Rows<'_> {
    fn len(&self) -> usize {
        self.lines.len()
    }

    fn key(&self, row: usize) -> String {
        self.lines[row].key()
    }

    fn label(&self, row: usize) -> String {
        let l = &self.lines[row];
        let ctx = self.app.egui();
        strings::tr_args(
            &ctx,
            &txt::JOB_ROW_NAME,
            &[("job", &l.title), ("state", &l.state_text)],
        )
    }

    fn cell(&mut self, ui: &mut Ui, row: usize, column: usize, _selected: bool) {
        let line = &self.lines[row];
        let Some(c) = self.columns.get(column) else {
            return;
        };
        let ctx = ui.ctx().clone();
        ui.horizontal_centered(|ui| match c.id.as_str() {
            STATE => {
                jobs_centre::status_icon(ui, line);
            }
            JOB => {
                let t = Tokens::of(&ctx);
                ui.add_space(t.space.l * line.depth as f32);
                jobs_centre::line_badge(ui, line);
                if !line.runs.is_empty() {
                    let open = line.fold.as_ref().is_some_and(|k| self.open.contains(k));
                    let count = (line.runs.len() + 1).to_string();
                    let text = strings::tr_args(&ctx, &txt::JOBS_RUNS, &[("count", &count)]);
                    let name = if open {
                        strings::tr_args(&ctx, &txt::JOBS_RUNS_HIDE, &[("job", &line.title)])
                    } else {
                        strings::tr_args(
                            &ctx,
                            &txt::JOBS_RUNS_SHOW,
                            &[("count", &count), ("job", &line.title)],
                        )
                    };
                    let r = ui.add(egui::Button::selectable(open, text).small());
                    egui_pop_core::a11y::name(&r, egui::Role::Button, &name);
                    if r.on_hover_text(&name).clicked()
                        && let Some(k) = &line.fold
                    {
                        self.toggled.push(k.clone());
                    }
                }
                ui.add(egui::Label::new(egui::RichText::new(&line.title).strong()).truncate())
                    .on_hover_text(&line.tip);
            }
            PROGRESS => jobs_centre::line_progress(ui, line),
            WHEN => {
                if let Some(at) = line.when() {
                    ui.label(jobs_centre::when_text(&ctx, at, self.now, local_offset));
                }
            }
            DURATION => {
                if let Some(d) = line.duration(self.now) {
                    ui.label(jobs_centre::duration_text(&ctx, d));
                }
            }
            ACTIONS => jobs_centre::line_actions(ui, self.app, self.jobs, line, self.folded),
            _ => {}
        });
    }
}

/// Draws the jobs panel's table: the filter bar (when an application
/// declared a source), the table, and the selected job's log console
/// when it is open.
pub fn show(ui: &mut Ui, app: &AppHandle) {
    let Some(jobs) = app.service(&JOBS) else {
        return;
    };
    let ctx = ui.ctx().clone();
    let t = Tokens::of(&ctx);
    let memory = Id::unique("egui_pop_views::jobs").with(ui.scope_id());
    let view: Arc<Mutex<View>> = ui.data_mut(|d| {
        d.get_temp_mut_or_default::<Arc<Mutex<View>>>(memory)
            .clone()
    });
    let mut view = egui_pop_core::lock(&view);
    let View { table, open, seen } = &mut *view;

    jobs_centre::filters(ui, &jobs);
    let now = jobs_centre::wall_now();
    let mut lines = jobs_centre::fold(jobs_centre::lines(&ctx, &jobs, now));
    if lines.is_empty() {
        ui.weak(strings::tr(&ctx, &txt::JOBS_NONE));
        return;
    }
    sort(&mut lines, table.sort(), now);
    // A job newly selected, here or elsewhere: its folded run shows.
    let selected = jobs.selected().map(|at| jobs_centre::line_key(&at));
    if let Some(key) = selected.as_ref().filter(|k| seen.as_ref() != Some(*k)) {
        for l in &lines {
            if l.runs.iter().any(|r| &r.key() == key)
                && let Some(k) = &l.fold
            {
                open.insert(k.clone());
            }
        }
    }
    seen.clone_from(&selected);
    let mut rows = Vec::new();
    flatten(lines, open, &mut rows);

    // The columns that fit.
    let pad = ui.spacing().item_spacing.x * 2.0;
    let state_w = t.size.icon_inline + pad + 4.0;
    let actions_w = rows
        .iter()
        .map(|l| jobs_centre::actions_width(ui, app, &jobs, l))
        .fold(0.0, f32::max);
    let actions_w = if actions_w > 0.0 {
        actions_w + pad
    } else {
        0.0
    };
    let more_w = t.size.icon_inline + pad + 4.0;
    let width = (ui.available_width() - 1.0).max(0.0);
    let fit = fit(width, state_w, actions_w, more_w);
    let title = |id: &str| {
        strings::tr(
            &ctx,
            match id {
                STATE => &txt::JOBS_COLUMN_STATE,
                JOB => &txt::JOBS_COLUMN_JOB,
                PROGRESS => &txt::JOBS_COLUMN_PROGRESS,
                WHEN => &txt::JOBS_COLUMN_WHEN,
                DURATION => &txt::JOBS_COLUMN_DURATION,
                _ => &txt::JOBS_COLUMN_ACTIONS,
            },
        )
    };
    let columns: Vec<Column> = fit
        .columns
        .iter()
        .map(|(id, w)| {
            Column::new(*id, title(id))
                .width(*w)
                .min_width(0.0)
                .resizable(false)
                .sortable(matches!(*id, JOB | PROGRESS | WHEN | DURATION))
        })
        .collect();
    table.set_widths(fit.columns.iter().map(|(_, w)| *w).collect());

    // The selection the service holds shows here.
    let current = table.selection().cursor().cloned();
    if selected != current {
        match &selected {
            Some(key) => {
                table.set_selection([key.clone()], Some(key.clone()));
                if let Some(i) = rows.iter().position(|l| &l.key() == key) {
                    table.reveal(i);
                }
            }
            None => table.set_selection([], None),
        }
    }

    let log_open = jobs.selected().is_some_and(|at| {
        at.source == egui_pop_model::job_rows::OWN_SOURCE && jobs.expanded(&at.id)
    });
    let reserve = if log_open {
        jobs_centre::LOG_HEIGHT + t.space.l * 2.0
    } else {
        0.0
    };
    let height = (ui.available_height() - reserve).max(t.size.control_height * 3.0);
    let mut source = Rows {
        lines: &rows,
        app,
        jobs: &jobs,
        now,
        columns: &columns,
        folded: fit.folded,
        open,
        toggled: Vec::new(),
    };
    let out = DataTable::new(TABLE, &columns)
        .label(strings::tr(&ctx, &txt::JOBS_TITLE))
        .app(app)
        .height(height)
        .show(ui, table, &mut source);
    let toggled = std::mem::take(&mut source.toggled);
    for k in toggled {
        if !open.remove(&k) {
            open.insert(k);
        }
    }
    for signal in out.signals {
        match signal {
            Signal::Select { keys, cursor } => {
                let key = cursor.or_else(|| keys.first().cloned());
                jobs.select(key.as_deref().and_then(jobs_centre::key_ref));
            }
            Signal::Activate { key } => {
                if let Some(line) = rows.iter().find(|l| l.key() == key) {
                    match line.fold.as_ref().filter(|_| !line.runs.is_empty()) {
                        Some(k) => {
                            if !open.remove(k) {
                                open.insert(k.clone());
                            }
                        }
                        None => {
                            jobs_centre::open_line(app, &jobs, line);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.sorted {
        ctx.request_repaint();
    }
    if log_open {
        ui.add_space(t.space.s);
        jobs_centre::selected_log(ui, app, &jobs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_fold_by_priority_and_the_actions_last() {
        let ids = |f: &Fit| f.columns.iter().map(|(c, _)| *c).collect::<Vec<_>>();
        let wide = fit(720.0, 28.0, 120.0, 28.0);
        assert_eq!(ids(&wide), [STATE, JOB, PROGRESS, WHEN, DURATION, ACTIONS]);
        assert!(!wide.folded);
        let mid = fit(360.0, 28.0, 120.0, 28.0);
        assert_eq!(ids(&mid), [STATE, JOB, WHEN, ACTIONS]);
        assert!(!mid.folded);
        let narrow = fit(200.0, 28.0, 120.0, 28.0);
        assert_eq!(ids(&narrow), [STATE, JOB, ACTIONS]);
        assert!(narrow.folded);
        // Wider actions (another font, another language): they fold
        // before When goes.
        let crowded = fit(343.0, 36.0, 140.0, 36.0);
        assert_eq!(ids(&crowded), [STATE, JOB, WHEN, ACTIONS]);
        assert!(crowded.folded);
        // Without room for When even beside a "…", the buttons come back.
        let tight = fit(230.0, 28.0, 100.0, 28.0);
        assert_eq!(ids(&tight), [STATE, JOB, ACTIONS]);
        assert!(!tight.folded);
        // No actions at all: When goes when the title needs its room.
        assert_eq!(ids(&fit(200.0, 28.0, 0.0, 28.0)), [STATE, JOB]);
        for f in [&wide, &mid, &narrow, &crowded, &tight] {
            let total: f32 = f.columns.iter().map(|(_, w)| w).sum();
            assert!(total <= 720.0 + 0.01);
            let job = f.columns.iter().find(|(c, _)| *c == JOB).unwrap().1;
            assert!(job >= MIN_TITLE, "{f:?}");
        }
        assert!(
            (fit(360.0, 28.0, 120.0, 28.0)
                .columns
                .iter()
                .map(|(_, w)| w)
                .sum::<f32>()
                - 360.0)
                .abs()
                < 0.01
        );
    }
}
