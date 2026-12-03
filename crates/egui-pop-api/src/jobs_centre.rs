//! The jobs centre: every job the host runs, as a panel (`Jobs`, closed
//! until asked for) and as a popover from the status bar's jobs item,
//! the same list in both.
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! Each job shows its badge (a registry symbol, its tooltip its
//! accessible name), its title, its state, a bar of its estimated overall
//! percentage (stacked with its failed and skipped items), "n of m",
//! the current step and item, the time left, the reason it failed, and
//! buttons that ask the host (pause, resume, cancel, retry) or forget it
//! (dismiss). A batch's children fold under it. Finished jobs go to the
//! history, cleared by hand.
//!
//! An application adds rows of its own as **row sources** (promises it
//! waits on, links to other machines; [`egui_pop_model::job_rows`]),
//! kept on the bus (`pop.jobs.rows`, [`crate::jobs`]): each source's rows
//! show under its title, by group, each with its symbol, state, bar,
//! detail and actions (cancel, retry, open, each a command). Once a
//! source is declared, a filter bar shows or hides each source (egui-pop's
//! own jobs among them) and picks the states shown (all, active, done,
//! failed). Each row is a list item named "title, state", each action a
//! button named "action: title".
//!
//! A small chevron before each job opens its **log console**: the
//! lines of its `job.log` events. The state is remembered per job
//! (`JobsService::expanded`), so the panel, the popover and the toast
//! agree. egui-pop's application layer draws the lines as plain text;
//! `egui-pop-editors` gives a pseudo-terminal console (its `Terminal`
//! over a `Console` source: colours, scrollback, selection, copy) by
//! providing [`JOB_LOG_VIEW`] (`JobConsolesPlugin`, which the facade
//! offers with its `editors` feature). The layering keeps the
//! application API below the editors: the console is a service the
//! upper layer provides, not a dependency.

use egui::{RichText, Ui};
use egui_pop_core::a11y;
use egui_pop_core::icon::{Icon, Size};
use egui_pop_core::kit::{Kit, State};
use egui_pop_core::progress::{ProgressBar, Tone};
use egui_pop_core::strings;
use egui_pop_core::theme::Tokens;
use egui_pop_core::ui::UiPop;
use egui_pop_model::ids::PanelId;
use egui_pop_model::job_rows::{
    JobRow, OWN_SOURCE, RowAction, RowActionKind, RowFilter, RowSource, RowState, StateFilter,
};
use egui_pop_model::jobs::{Job, JobBadge, JobState, Request};

use crate::app::AppHandle;
use crate::jobs::{self, JOBS, JobsService};
use crate::services::ServiceToken;
use crate::strings as txt;

/// The jobs panel.
pub const PANEL_JOBS: PanelId = PanelId::from_static("egui_pop.jobs");

/// Draws a job's log console: `f(ui, app, job)`.
pub type DrawLog = Box<dyn Fn(&mut Ui, &AppHandle, &Job) + Send + Sync>;

/// How a job's log console is drawn.
pub struct JobLogView(DrawLog);

impl JobLogView {
    pub fn new(f: impl Fn(&mut Ui, &AppHandle, &Job) + Send + Sync + 'static) -> Self {
        Self(Box::new(f))
    }

    pub fn show(&self, ui: &mut Ui, app: &AppHandle, job: &Job) {
        (self.0)(ui, app, job);
    }
}

impl std::fmt::Debug for JobLogView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("JobLogView")
    }
}

/// The log console, provided by an upper layer (`egui-pop-editors`'s
/// pseudo-terminal); without it, plain lines.
pub const JOB_LOG_VIEW: ServiceToken<JobLogView> = ServiceToken::new("egui_pop.jobs.log_view");

/// How tall a log console is, in points.
pub const LOG_HEIGHT: f32 = 160.0;

/// The tone a job's bar takes.
pub fn tone(job: &Job) -> Tone {
    match job.state {
        JobState::Running => Tone::Accent,
        JobState::Paused | JobState::Cancelling | JobState::Cancelled => Tone::Muted,
        JobState::Done if job.failed > 0 => Tone::Warning,
        JobState::Done => Tone::Success,
        JobState::Failed => Tone::Danger,
    }
}

/// A job's state as words.
pub fn state_text(ctx: &egui::Context, job: &Job) -> String {
    let key = match job.state {
        JobState::Running => &txt::JOB_RUNNING,
        JobState::Paused => &txt::JOB_PAUSED,
        JobState::Cancelling => &txt::JOB_CANCELLING,
        JobState::Done => &txt::JOB_DONE,
        JobState::Failed => &txt::JOB_FAILED,
        JobState::Cancelled => &txt::JOB_CANCELLED,
    };
    let mut text = strings::tr(ctx, key);
    if job.requested.is_some() {
        text = strings::tr_args(ctx, &txt::JOB_ASKED, &[("state", &text)]);
    }
    // Left by a plugin now disconnected (ADR 0028): it goes on, and
    // nothing may ever end it.
    if let Some(plugin) = &job.orphaned {
        text = strings::tr_args(
            ctx,
            &txt::JOB_ORPHANED,
            &[("state", &text), ("plugin", plugin)],
        );
    }
    text
}

/// Time left as people say it: seconds under a minute (by fives),
/// minutes otherwise.
pub fn eta_text(ctx: &egui::Context, seconds: f64) -> String {
    if seconds < 60.0 {
        let n = ((seconds / 5.0).ceil() * 5.0).max(5.0);
        strings::tr_args(
            ctx,
            &txt::JOB_ETA_SECONDS,
            &[("n", &strings::number(ctx, n, 0))],
        )
    } else {
        strings::tr_args(
            ctx,
            &txt::JOB_ETA_MINUTES,
            &[("n", &strings::number(ctx, (seconds / 60.0).round(), 0))],
        )
    }
}

/// What a job's line under its bar says: n of m, the step, the item,
/// the time left.
pub fn detail_text(ctx: &egui::Context, job: &Job, now: f64) -> String {
    let mut parts = Vec::new();
    if let Some(p) = job.percent() {
        parts.push(format!("{}%", strings::number(ctx, p.round(), 0)));
    }
    if let Some(total) = job.total {
        parts.push(strings::tr_args(
            ctx,
            &txt::JOB_OF,
            &[
                ("done", &strings::number(ctx, job.done as f64, 0)),
                ("total", &strings::number(ctx, total as f64, 0)),
            ],
        ));
    }
    if job.active() {
        if let Some(step) = job
            .step
            .as_ref()
            .and_then(|s| job.steps.iter().find(|x| &x.id == s))
        {
            parts.push(step.title.clone());
        }
        if let Some(item) = &job.item {
            parts.push(item.clone());
        }
        if let Some(eta) = job.eta(now) {
            parts.push(eta_text(ctx, eta));
        }
    }
    parts.join(" · ")
}

/// A button asking something of the host, named with the job.
fn ask_button(ui: &mut Ui, app: &AppHandle, job: &Job, request: Request) {
    let ctx = ui.ctx().clone();
    let label = strings::tr(
        &ctx,
        match request {
            Request::Pause => &txt::JOB_PAUSE,
            Request::Resume => &txt::JOB_RESUME,
            Request::Cancel => &strings::CANCEL,
            Request::Retry => &strings::RETRY,
        },
    );
    let asked = job.requested.is_some() || app.running(&jobs::command_of(request));
    let r = ui.add_enabled(!asked, egui::Button::new(&label).small());
    let name = strings::tr_args(
        &ctx,
        &txt::JOB_ACTION_NAME,
        &[("action", &label), ("job", &job.title)],
    );
    a11y::name(&r, egui::Role::Button, &name);
    if r.clicked() {
        jobs::ask(app, &job.id, request);
    }
}

/// Lines without their ANSI escapes, for the plain console.
fn plain(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for d in chars.by_ref() {
                    if ('@'..='~').contains(&d) {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// The log console as plain lines (no pseudo-terminal provided).
fn plain_log(ui: &mut Ui, jobs: &JobsService, job: &Job) {
    let ctx = ui.ctx().clone();
    let lines = jobs.log_from(&job.id, 0);
    Kit::of(&ctx)
        .job_log
        .show(ui, State::REST, egui::Shadow::NONE, |ui| {
            ui.scroll_area(
                egui::ScrollArea::vertical()
                    .id_salt(("egui_pop_job_log", &job.id))
                    .max_height(LOG_HEIGHT)
                    .stick_to_bottom(true)
                    .auto_shrink([false, true]),
                |ui| {
                    if lines.is_empty() {
                        ui.weak(strings::tr(&ctx, &txt::JOB_NO_LOG));
                    }
                    for l in &lines {
                        ui.label(RichText::new(plain(l)).monospace());
                    }
                },
            );
        });
}

/// A job's badge ([`JobBadge`]): its registry icon in its tone, its tip
/// in a tooltip and as its accessible name. A name the registry does not
/// know draws the placeholder and is logged once
/// ([`registry::resolve`](egui_pop_core::icon::registry::resolve)).
fn badge_icon(ui: &mut Ui, badge: &JobBadge) {
    use egui_pop_core::icon::{IconWidget, Source, Tone as IconTone, registry};
    use egui_pop_model::admin::Tone as BadgeTone;
    const SURFACE: &str = "jobs centre badge";
    registry::record(ui.ctx(), SURFACE, &badge.tip, &badge.icon);
    let tone = match badge.tone {
        Some(BadgeTone::Info) => IconTone::Info,
        Some(BadgeTone::Success) => IconTone::Success,
        Some(BadgeTone::Warning) => IconTone::Warning,
        Some(BadgeTone::Danger) => IconTone::Danger,
        Some(BadgeTone::Muted) => IconTone::Muted,
        None => IconTone::Default,
    };
    let r = ui.add(
        IconWidget::new(Source::named(&badge.icon, SURFACE))
            .size(Size::Inline)
            .tone(tone)
            .label(&badge.tip),
    );
    if !badge.tip.is_empty() {
        r.on_hover_text(&badge.tip);
    }
}

/// Draws one job, its log console when open, and its children.
pub fn job_row(ui: &mut Ui, app: &AppHandle, jobs: &JobsService, job: &Job, depth: usize) {
    let ctx = ui.ctx().clone();
    let t = Tokens::of(&ctx);
    let now = jobs.now();
    let indent = t.space.l * depth as f32;
    let open = jobs.expanded(&job.id);
    ui.horizontal(|ui| {
        ui.add_space(indent);
        let (icon, key) = if open {
            (Icon::ChevronDown, &txt::JOB_HIDE_LOG)
        } else {
            (Icon::ChevronRight, &txt::JOB_SHOW_LOG)
        };
        let name = strings::tr_args(&ctx, key, &[("job", &job.title)]);
        let chevron = ui.add(icon.size(Size::Inline).label(&name).sense_click());
        if chevron.clicked() {
            jobs.set_expanded(&job.id, !open);
        }
        if let Some(badge) = &job.badge {
            badge_icon(ui, badge);
        }
        ui.label(RichText::new(&job.title).strong());
        let color = match job.state {
            JobState::Failed => t.status.danger,
            JobState::Done if job.failed > 0 => t.status.warning,
            JobState::Done => t.status.success,
            _ => t.text.muted,
        };
        ui.label(RichText::new(state_text(&ctx, job)).small().color(color));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if job.parent.is_some() {
                return;
            }
            if job.active() {
                if job.cancellable && job.state != JobState::Cancelling {
                    ask_button(ui, app, job, Request::Cancel);
                }
                if job.pausable && job.state == JobState::Running {
                    ask_button(ui, app, job, Request::Pause);
                }
                if job.state == JobState::Paused {
                    ask_button(ui, app, job, Request::Resume);
                }
                if job.orphaned.is_some() {
                    // Nothing may ever end it: it can be forgotten.
                    let label = strings::tr(&ctx, &txt::JOB_DISMISS);
                    let r = ui.small_button(&label);
                    a11y::name(
                        &r,
                        egui::Role::Button,
                        &strings::tr_args(
                            &ctx,
                            &txt::JOB_ACTION_NAME,
                            &[("action", &label), ("job", &job.title)],
                        ),
                    );
                    if r.clicked() {
                        jobs.dismiss(&job.id);
                    }
                }
            } else {
                let label = strings::tr(&ctx, &txt::JOB_DISMISS);
                let r = ui.small_button(&label);
                a11y::name(
                    &r,
                    egui::Role::Button,
                    &strings::tr_args(
                        &ctx,
                        &txt::JOB_ACTION_NAME,
                        &[("action", &label), ("job", &job.title)],
                    ),
                );
                if r.clicked() {
                    jobs.dismiss(&job.id);
                }
                if job.retryable && job.state != JobState::Done {
                    ask_button(ui, app, job, Request::Retry);
                }
                for a in &job.actions {
                    if ui.small_button(&a.title).clicked()
                        && let Ok(id) = egui_pop_model::ids::CommandId::new(&a.command)
                    {
                        app.run(id, a.args.clone());
                    }
                }
            }
        });
    });
    let inset = indent + t.size.icon_inline + t.space.s;
    ui.horizontal(|ui| {
        ui.add_space(inset);
        ui.vertical(|ui| {
            let mut bar = ProgressBar::new(job.fraction.map(|f| f as f32))
                .tone(tone(job))
                .label(&job.title);
            if let Some(total) = job.total.filter(|t| *t > 0) {
                let share = |n: u64| (n as f64 / total as f64) as f32;
                if job.failed > 0 {
                    bar = bar.section(share(job.failed), Tone::Danger, "failed");
                }
                if job.skipped > 0 {
                    bar = bar.section(share(job.skipped), Tone::Muted, "skipped");
                }
            }
            let detail = detail_text(&ctx, job, now);
            if !detail.is_empty() {
                bar = bar.text(&detail);
            }
            ui.add(bar);
            if !detail.is_empty() {
                ui.meta(&detail);
            }
            if let Some(e) = &job.error
                && !e.is_empty()
            {
                ui.label(RichText::new(e).small().color(t.status.danger));
            }
            if job.failed > 0 && !job.errors.is_empty() {
                let failed =
                    strings::tr_with(&ctx, &txt::JOBS_FAILED, &[("count", job.failed.into())]);
                egui::CollapsingHeader::new(RichText::new(failed).small().color(t.status.warning))
                    .id_salt(("egui_pop_job_errors", &job.id))
                    .show(ui, |ui| {
                        for e in job.errors.iter().rev().take(20) {
                            ui.label(RichText::new(format!("{}: {}", e.item, e.error)).small());
                        }
                    });
            }
            if let Some(e) = &job.request_error {
                ui.label(
                    RichText::new(strings::tr_args(&ctx, &txt::JOB_REFUSED, &[("error", e)]))
                        .small()
                        .color(t.status.danger),
                );
            }
            if open {
                match app.service(&JOB_LOG_VIEW) {
                    Some(view) => view.show(ui, app, job),
                    None => plain_log(ui, jobs, job),
                }
            }
        });
    });
    for child in jobs.children(&job.id) {
        job_row(ui, app, jobs, &child, depth + 1);
    }
}

/// An application row's state as words.
pub fn row_state_text(ctx: &egui::Context, state: RowState) -> String {
    strings::tr(
        ctx,
        match state {
            RowState::Queued => &txt::JOB_QUEUED,
            RowState::Running => &txt::JOB_RUNNING,
            RowState::Waiting => &txt::JOB_WAITING,
            RowState::Done => &txt::JOB_DONE,
            RowState::Failed => &txt::JOB_FAILED,
        },
    )
}

/// The tone an application row's bar takes.
fn row_tone(state: RowState) -> Tone {
    match state {
        RowState::Running => Tone::Accent,
        RowState::Queued | RowState::Waiting => Tone::Muted,
        RowState::Done => Tone::Success,
        RowState::Failed => Tone::Danger,
    }
}

/// An application row's action as a button: its label (the kind's, or
/// its own), named with the row; a click runs its command.
fn row_action(ui: &mut Ui, app: &AppHandle, row: &JobRow, action: &RowAction) {
    let ctx = ui.ctx().clone();
    let label = action.title.clone().unwrap_or_else(|| {
        strings::tr(
            &ctx,
            match action.kind {
                RowActionKind::Cancel => &strings::CANCEL,
                RowActionKind::Retry => &strings::RETRY,
                RowActionKind::Open => &txt::JOB_OPEN,
            },
        )
    });
    let command = egui_pop_model::ids::CommandId::new(&action.command).ok();
    let busy = command.as_ref().is_some_and(|c| app.running(c));
    let r = ui.add_enabled(
        command.is_some() && !busy,
        egui::Button::new(&label).small(),
    );
    a11y::name(
        &r,
        egui::Role::Button,
        &strings::tr_args(
            &ctx,
            &txt::JOB_ACTION_NAME,
            &[("action", &label), ("job", &row.title)],
        ),
    );
    if r.clicked()
        && let Some(command) = command
    {
        app.run(command, action.args.clone());
    }
}

/// Draws one row of an application's source: its symbol, title, state
/// and actions, then its bar (when it knows its progress) and its
/// detail, also its tooltip. A list item named "title, state".
pub fn source_row(ui: &mut Ui, app: &AppHandle, row: &JobRow) {
    let ctx = ui.ctx().clone();
    let t = Tokens::of(&ctx);
    let state = row_state_text(&ctx, row.state);
    let item = ui.vertical(|ui| {
        ui.horizontal(|ui| {
            if let Some(badge) = &row.badge {
                badge_icon(ui, badge);
            }
            let title = ui.label(RichText::new(&row.title).strong());
            if let Some(detail) = &row.detail {
                title.on_hover_text(detail);
            }
            let color = match row.state {
                RowState::Failed => t.status.danger,
                RowState::Done => t.status.success,
                _ => t.text.muted,
            };
            ui.label(RichText::new(&state).small().color(color));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Right to left: the first declared ends up rightmost.
                for action in &row.actions {
                    row_action(ui, app, row, action);
                }
            });
        });
        let inset = if row.badge.is_some() {
            t.size.icon_inline + t.space.s
        } else {
            0.0
        };
        ui.horizontal(|ui| {
            ui.add_space(inset);
            ui.vertical(|ui| {
                if let Some(p) = row.progress {
                    let mut bar = ProgressBar::new(Some(p as f32))
                        .tone(row_tone(row.state))
                        .label(&row.title);
                    if let Some(detail) = &row.detail {
                        bar = bar.text(detail);
                    }
                    ui.add(bar);
                }
                if let Some(detail) = row.detail.as_ref().filter(|d| !d.is_empty()) {
                    ui.meta(detail);
                }
            });
        });
    });
    a11y::name(
        &item.response,
        egui::Role::ListItem,
        &strings::tr_args(
            &ctx,
            &txt::JOB_ROW_NAME,
            &[("job", &row.title), ("state", &state)],
        ),
    );
}

/// A source's rows that the filter admits, under its title, by group
/// (rows without a group first). Whether it drew any.
fn source_rows(ui: &mut Ui, app: &AppHandle, source: &RowSource, filter: &RowFilter) -> bool {
    let rows: Vec<&JobRow> = source
        .rows
        .iter()
        .filter(|r| filter.admits(&source.id, r.state))
        .collect();
    if rows.is_empty() {
        return false;
    }
    let t = Tokens::of(ui.ctx());
    let mut groups: Vec<Option<&str>> = Vec::new();
    for r in &rows {
        let g = r.group.as_deref();
        if !groups.contains(&g) {
            groups.push(g);
        }
    }
    groups.sort_by_key(Option::is_some);
    ui.section_title(&source.title);
    let list = ui.vertical(|ui| {
        for group in groups {
            if let Some(g) = group {
                ui.weak(g);
            }
            for row in rows.iter().filter(|r| r.group.as_deref() == group) {
                source_row(ui, app, row);
                ui.add_space(t.space.s);
            }
        }
    });
    a11y::name(&list.response, egui::Role::List, &source.title);
    true
}

/// The filter bar, when an application declared a source: a toggle per
/// source (egui-pop's jobs first), then the states shown.
fn filter_bar(ui: &mut Ui, jobs: &JobsService, sources: &[RowSource]) {
    let ctx = ui.ctx().clone();
    let mut filter = jobs.filter();
    let before = filter.clone();
    let bar = ui.horizontal_wrapped(|ui| {
        let own = strings::tr(&ctx, &txt::JOBS_TITLE);
        let all = std::iter::once((OWN_SOURCE, own.as_str()))
            .chain(sources.iter().map(|s| (s.id.as_str(), s.title.as_str())));
        for (id, title) in all {
            let shown = filter.shows(id);
            let r = ui.selectable_label(shown, title);
            let name = strings::tr_args(&ctx, &txt::JOBS_FILTER_SOURCE, &[("source", title)]);
            r.widget_info(move || {
                egui::WidgetInfo::selected(egui::Role::CheckBox, true, shown, &name)
            });
            if r.clicked() {
                filter.set_shown(id, !shown);
            }
        }
        ui.separator();
        for state in StateFilter::ALL {
            let label = strings::tr(
                &ctx,
                match state {
                    StateFilter::All => &txt::JOBS_STATE_ALL,
                    StateFilter::Active => &txt::JOBS_STATE_ACTIVE,
                    StateFilter::Done => &txt::JOBS_STATE_DONE,
                    StateFilter::Failed => &txt::JOBS_STATE_FAILED,
                },
            );
            let on = filter.state == state;
            let r = ui.selectable_label(on, &label);
            let name = strings::tr_args(&ctx, &txt::JOBS_FILTER_STATE, &[("state", &label)]);
            r.widget_info(move || {
                egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, &name)
            });
            if r.clicked() {
                filter.state = state;
            }
        }
    });
    a11y::name(
        &bar.response,
        egui::Role::Toolbar,
        &strings::tr(&ctx, &txt::JOBS_FILTER),
    );
    if filter != before {
        jobs.set_filter(filter);
    }
}

/// The list: the filter bar (when an application declared a row
/// source), the jobs going on, each source's rows, then the history.
/// Without a source it is the jobs alone, unfiltered.
pub fn show(ui: &mut Ui, app: &AppHandle) {
    let ctx = ui.ctx().clone();
    let t = Tokens::of(&ctx);
    let Some(jobs) = app.service(&JOBS) else {
        return;
    };
    let sources = jobs.sources();
    let filter = if sources.is_empty() {
        RowFilter::default()
    } else {
        filter_bar(ui, &jobs, &sources);
        ui.add_space(t.space.s);
        jobs.filter()
    };
    let roots: Vec<Job> = jobs
        .roots()
        .into_iter()
        .filter(|j| filter.admits_job(j))
        .collect();
    let (active, ended): (Vec<&Job>, Vec<&Job>) = roots.iter().partition(|j| j.active());
    for job in &active {
        job_row(ui, app, &jobs, job, 0);
        ui.add_space(t.space.s);
    }
    let mut drawn = !roots.is_empty();
    for source in &sources {
        drawn |= source_rows(ui, app, source, &filter);
    }
    if !drawn {
        ui.weak(strings::tr(&ctx, &txt::JOBS_NONE));
        return;
    }
    if !ended.is_empty() {
        ui.add_space(t.space.s);
        ui.horizontal(|ui| {
            ui.section_title(strings::tr(&ctx, &txt::JOBS_HISTORY));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button(strings::tr(&ctx, &txt::JOBS_CLEAR))
                    .clicked()
                {
                    jobs.clear_finished();
                }
            });
        });
        for job in ended.iter().rev() {
            job_row(ui, app, &jobs, job, 0);
            ui.add_space(t.space.s);
        }
    }
}

/// The popover from the status bar's jobs item: the list, and a way to
/// the panel.
pub(crate) fn popover(ui: &mut Ui, app: &AppHandle, response: &egui::Response) {
    let ctx = ui.ctx().clone();
    let t = Tokens::of(&ctx);
    egui::Popup::from_toggle_button_response(response)
        .id(popover_id())
        .kind(egui::PopupKind::Popup)
        .align(egui::RectAlign::TOP_START)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(t.size.dialog_width.min(420.0));
            ui.horizontal(|ui| {
                ui.section_title(strings::tr(&ctx, &txt::JOBS_TITLE));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.panels().iter().any(|p| p.id == PANEL_JOBS)
                        && ui
                            .small_button(strings::tr(&ctx, &txt::JOBS_OPEN_PANEL))
                            .clicked()
                    {
                        app.focus_panel(&PANEL_JOBS);
                        egui::Popup::close_id(&ctx, popover_id());
                    }
                });
            });
            ui.separator();
            ui.scroll_area(
                egui::ScrollArea::vertical()
                    .max_height(360.0)
                    .auto_shrink([false, true]),
                |ui| show(ui, app),
            );
            egui_pop_core::focus::keep_tab(ui);
        });
    // On the bus (ADR 0029): opened, closed and how.
    egui_pop_core::overlay::follow_popup(
        &ctx,
        popover_id(),
        "jobs popover",
        popover_open(&ctx),
        None,
    );
}

/// The popover's id.
pub fn popover_id() -> egui::Id {
    egui::Id::unique("egui_pop.jobs.popover")
}

/// Whether the jobs popover is open.
pub fn popover_open(ctx: &egui::Context) -> bool {
    egui::Popup::is_id_open(ctx, popover_id())
}

/// Opens or closes the jobs popover.
pub fn toggle_popover(ctx: &egui::Context) {
    egui::Popup::toggle_id(ctx, popover_id());
}

/// A job's progress as a toast draws it: its bar and, while it goes
/// on, a button to cancel it; once ended, its first action.
pub(crate) fn toast_part(ui: &mut Ui, app: &AppHandle, id: &str) -> Option<bool> {
    let jobs = app.service(&JOBS)?;
    let job = jobs.job(id)?;
    let ctx = ui.ctx().clone();
    ui.add(
        ProgressBar::new(job.fraction.map(|f| f as f32))
            .tone(tone(&job))
            .label(&job.title)
            .text(detail_text(&ctx, &job, jobs.now())),
    );
    ui.horizontal(|ui| {
        ui.label(RichText::new(state_text(&ctx, &job)).small());
        if job.active() && job.cancellable && job.state != JobState::Cancelling {
            ask_button(ui, app, &job, Request::Cancel);
        } else if let Some(a) = job.actions.first()
            && ui.small_button(&a.title).clicked()
            && let Ok(command) = egui_pop_model::ids::CommandId::new(&a.command)
        {
            app.run(command, a.args.clone());
        }
    });
    Some(job.active())
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn the_plain_console_drops_ansi_escapes() {
        assert_eq!(plain("\x1b[1;32mok\x1b[0m done"), "ok done");
    }
}
