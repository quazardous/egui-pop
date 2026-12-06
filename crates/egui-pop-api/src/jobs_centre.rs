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
//!
//! The Jobs panel draws the list an upper layer provides
//! ([`JOBS_LIST_VIEW`]): `egui-pop-views`' `ViewsPlugin` gives a data
//! table, a row selecting its job ([`JobsService::selected`], the panel's
//! current item), repeated runs folded ([`fold`]) and columns folding as
//! the panel narrows; [`lines`], [`when_text`], [`duration_text`] and the
//! cell helpers are what it draws with. Without it, the panel shows the
//! rows above.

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
use crate::jobs::{self, JOBS, JobRef, JobsService};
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

/// One of a row's actions, gathered before the row is laid out: drawn
/// as a button when the row has room for them, else as an entry of the
/// row's "…" menu.
struct Act<'a> {
    /// What the button says.
    label: String,
    /// Its accessible name, "action: title".
    name: String,
    /// Whether it can be used now.
    enabled: bool,
    /// What a click does.
    run: Box<dyn FnOnce() + 'a>,
}

impl<'a> Act<'a> {
    /// An action named with its row's title.
    fn new(
        ctx: &egui::Context,
        label: String,
        title: &str,
        enabled: bool,
        run: impl FnOnce() + 'a,
    ) -> Self {
        let name = strings::tr_args(
            ctx,
            &txt::JOB_ACTION_NAME,
            &[("action", &label), ("job", title)],
        );
        Self {
            label,
            name,
            enabled,
            run: Box::new(run),
        }
    }
}

/// An action asking something of the host, named with the job.
fn ask_act<'a>(ctx: &egui::Context, app: &'a AppHandle, job: &'a Job, request: Request) -> Act<'a> {
    let label = strings::tr(
        ctx,
        match request {
            Request::Pause => &txt::JOB_PAUSE,
            Request::Resume => &txt::JOB_RESUME,
            Request::Cancel => &strings::CANCEL,
            Request::Retry => &strings::RETRY,
        },
    );
    let asked = job.requested.is_some() || app.running(&jobs::command_of(request));
    Act::new(ctx, label, &job.title, !asked, move || {
        jobs::ask(app, &job.id, request);
    })
}

/// A button asking something of the host, named with the job.
fn ask_button(ui: &mut Ui, app: &AppHandle, job: &Job, request: Request) {
    let ctx = ui.ctx().clone();
    act_button(ui, ask_act(&ctx, app, job, request));
}

/// An action as a small button.
fn act_button(ui: &mut Ui, act: Act<'_>) {
    let r = ui.add_enabled(act.enabled, egui::Button::new(&act.label).small());
    a11y::name(&r, egui::Role::Button, &act.name);
    if r.clicked() {
        (act.run)();
    }
}

/// The room a row leaves its title and state, below which its actions
/// fold into one "…" menu (VS Code's and the menu bar's overflow).
const MIN_TEXT: f32 = 96.0;

/// A row's head after its leading symbols: its actions first, at its
/// end, then its title and state in the room they leave, each cut with
/// an ellipsis and whole in its tooltip (and its accessible name). The
/// actions are buttons while the title and state keep [`MIN_TEXT`],
/// else one "…" menu named "Actions: title" holding them. `tip` is a
/// tooltip of the title's own.
fn row_head(
    ui: &mut Ui,
    title: &str,
    tip: Option<&str>,
    state: &str,
    color: egui::Color32,
    acts: Vec<Act<'_>>,
) {
    use egui::{Align, Layout, Rect, UiBuilder, pos2, vec2};
    let ctx = ui.ctx().clone();
    let gap = ui.spacing().item_spacing.x;
    let height = ui.spacing().interact_size.y;
    let row = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width().max(0.0), height));
    // The buttons' width, as the text they hold and their padding make it.
    let font = egui::TextStyle::Body.resolve(ui.style());
    let pad = ui.spacing().button_padding.x * 2.0;
    let buttons: f32 = acts
        .iter()
        .map(|a| {
            ctx.fonts_mut(|f| {
                f.layout_no_wrap(a.label.clone(), font.clone(), egui::Color32::PLACEHOLDER)
                    .size()
                    .x
            }) + pad
        })
        .sum::<f32>()
        + gap * acts.len().saturating_sub(1) as f32;
    let fold = !acts.is_empty() && row.width() - buttons - gap < MIN_TEXT;
    let mut end = row.right();
    if !acts.is_empty() {
        let drawn = ui.scope_builder(
            UiBuilder::new()
                .max_rect(row)
                .layout(Layout::right_to_left(Align::Center)),
            |ui| {
                if fold {
                    more_menu(ui, title, acts);
                } else {
                    // Right to left: the first declared ends up rightmost.
                    for act in acts {
                        act_button(ui, act);
                    }
                }
            },
        );
        end = drawn.response.rect.left() - gap;
    }
    let room = Rect::from_min_max(row.min, pos2(end.max(row.left()), row.bottom()));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(room)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            let state = RichText::new(state).small().color(color);
            let state_width = egui::WidgetText::from(state.clone())
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    egui::TextStyle::Body,
                )
                .size()
                .x;
            // The state keeps its words while the title keeps half the room.
            let width = room.width();
            let for_title = (width - state_width - gap).max(width * 0.5).max(0.0);
            let shown = ui
                .allocate_ui(vec2(for_title, height), |ui| {
                    ui.add(egui::Label::new(RichText::new(title).strong()).truncate())
                })
                .inner;
            if let Some(tip) = tip {
                shown.on_hover_text(tip);
            }
            ui.add(egui::Label::new(state).truncate());
        },
    );
}

/// A row's actions folded into one "…" button, its menu holding them.
fn more_menu(ui: &mut Ui, title: &str, acts: Vec<Act<'_>>) {
    let name = strings::tr_args(ui.ctx(), &txt::JOB_ACTIONS_NAME, &[("job", title)]);
    let r = ui.add(Icon::More.size(Size::Inline).label(&name).sense_click());
    egui::Popup::menu(&r).show(|ui| {
        for act in acts {
            let b = ui.add_enabled(act.enabled, egui::Button::new(&act.label));
            a11y::name(&b, egui::Role::Button, &act.name);
            if b.clicked() {
                (act.run)();
                ui.close();
            }
        }
    });
    egui_pop_core::overlay::follow_menu(&r, "jobs row menu");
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

/// A job's actions, the first declared rightmost: while it goes on,
/// cancel, pause or resume (and dismiss once nothing may end it); once
/// ended, dismiss, retry and its own.
fn job_acts<'a>(
    ctx: &egui::Context,
    app: &'a AppHandle,
    jobs: &'a JobsService,
    job: &'a Job,
) -> Vec<Act<'a>> {
    let mut acts = Vec::new();
    let dismiss = |acts: &mut Vec<Act<'a>>| {
        let label = strings::tr(ctx, &txt::JOB_DISMISS);
        acts.push(Act::new(ctx, label, &job.title, true, move || {
            jobs.dismiss(&job.id);
        }));
    };
    if job.active() {
        if job.cancellable && job.state != JobState::Cancelling {
            acts.push(ask_act(ctx, app, job, Request::Cancel));
        }
        if job.pausable && job.state == JobState::Running {
            acts.push(ask_act(ctx, app, job, Request::Pause));
        }
        if job.state == JobState::Paused {
            acts.push(ask_act(ctx, app, job, Request::Resume));
        }
        if job.orphaned.is_some() {
            // Nothing may ever end it: it can be forgotten.
            dismiss(&mut acts);
        }
    } else {
        dismiss(&mut acts);
        if job.retryable && job.state != JobState::Done {
            acts.push(ask_act(ctx, app, job, Request::Retry));
        }
        for a in &job.actions {
            let command = egui_pop_model::ids::CommandId::new(&a.command).ok();
            let enabled = command.is_some();
            acts.push(Act::new(
                ctx,
                a.title.clone(),
                &job.title,
                enabled,
                move || {
                    if let Some(id) = command {
                        app.run(id, a.args.clone());
                    }
                },
            ));
        }
    }
    acts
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
        let color = match job.state {
            JobState::Failed => t.status.danger,
            JobState::Done if job.failed > 0 => t.status.warning,
            JobState::Done => t.status.success,
            _ => t.text.muted,
        };
        let acts = if job.parent.is_some() {
            Vec::new()
        } else {
            job_acts(&ctx, app, jobs, job)
        };
        row_head(ui, &job.title, None, &state_text(&ctx, job), color, acts);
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

/// An application row's action: its label (the kind's, or its own),
/// named with the row; a click runs its command.
fn row_act<'a>(
    ctx: &egui::Context,
    app: &'a AppHandle,
    row: &JobRow,
    action: &'a RowAction,
) -> Act<'a> {
    let label = action.title.clone().unwrap_or_else(|| {
        strings::tr(
            ctx,
            match action.kind {
                RowActionKind::Cancel => &strings::CANCEL,
                RowActionKind::Retry => &strings::RETRY,
                RowActionKind::Open => &txt::JOB_OPEN,
            },
        )
    });
    let command = egui_pop_model::ids::CommandId::new(&action.command).ok();
    let busy = command.as_ref().is_some_and(|c| app.running(c));
    let enabled = command.is_some() && !busy;
    Act::new(ctx, label, &row.title, enabled, move || {
        if let Some(command) = command {
            app.run(command, action.args.clone());
        }
    })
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
            let color = match row.state {
                RowState::Failed => t.status.danger,
                RowState::Done => t.status.success,
                _ => t.text.muted,
            };
            let acts = row
                .actions
                .iter()
                .map(|a| row_act(&ctx, app, row, a))
                .collect();
            row_head(ui, &row.title, row.detail.as_deref(), &state, color, acts);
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

/// Draws the jobs panel's content: `f(ui, app)`.
pub type DrawList = Box<dyn Fn(&mut Ui, &AppHandle) + Send + Sync>;

/// How the jobs panel draws its list, provided by an upper layer
/// (`egui-pop-views`' jobs table, [`JOBS_LIST_VIEW`]).
pub struct JobsListView(DrawList);

impl JobsListView {
    pub fn new(f: impl Fn(&mut Ui, &AppHandle) + Send + Sync + 'static) -> Self {
        Self(Box::new(f))
    }

    pub fn show(&self, ui: &mut Ui, app: &AppHandle) {
        (self.0)(ui, app);
    }
}

impl std::fmt::Debug for JobsListView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("JobsListView")
    }
}

/// The jobs panel's list, provided by an upper layer: `egui-pop-views`'
/// `ViewsPlugin` gives a table (a row selects, sorting, columns folding
/// as the panel narrows); without it, the free rows of [`show`].
pub const JOBS_LIST_VIEW: ServiceToken<JobsListView> = ServiceToken::new("egui_pop.jobs.list_view");

/// The jobs panel: the table an upper layer provides, else the rows of
/// [`show`] in a scroll area.
pub fn panel(ui: &mut Ui, app: &AppHandle) {
    match app.service(&JOBS_LIST_VIEW) {
        Some(view) => view.show(ui, app),
        None => {
            ui.scroll_area(
                egui::ScrollArea::vertical().auto_shrink([false, false]),
                |ui| show(ui, app),
            );
        }
    }
}

/// The wall clock, in seconds since the Unix epoch.
pub fn wall_now() -> f64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

/// What a line of the jobs table stands for.
#[derive(Clone, Debug)]
pub enum LineOf {
    /// One of egui-pop's own jobs.
    Job(Box<Job>),
    /// A row of an application's source.
    Row(Box<JobRow>),
}

/// A line of the jobs table: a job, or a source's row, with what its
/// columns show.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Line {
    /// Which job: its source and id (the table's key, the selection).
    pub at: JobRef,
    pub of: LineOf,
    pub title: String,
    pub state: RowState,
    /// The state in words (the status symbol's tooltip).
    pub state_text: String,
    /// How far it is, 0 to 1, when it says.
    pub progress: Option<f64>,
    pub tone: Tone,
    pub badge: Option<JobBadge>,
    /// Its detail and group, the title's tooltip with the title.
    pub tip: String,
    /// When it started and ended, in seconds since the Unix epoch.
    pub started: Option<f64>,
    pub ended: Option<f64>,
    /// The key its finished runs fold under.
    pub fold: Option<String>,
    /// How deep it sits: a batch's child, a folded run.
    pub depth: usize,
    /// A batch's children, shown under it.
    pub children: Vec<Line>,
    /// The older runs folded under it (newest first), when it heads a
    /// fold.
    pub runs: Vec<Line>,
}

impl Line {
    /// Its "When": its end once finished, else its start.
    pub fn when(&self) -> Option<f64> {
        if self.state.active() {
            self.started
        } else {
            self.ended.or(self.started)
        }
    }

    /// How long it ran (so far, while active), in seconds.
    pub fn duration(&self, now: f64) -> Option<f64> {
        let start = self.started?;
        let end = if self.state.active() {
            now
        } else {
            self.ended?
        };
        Some((end - start).max(0.0))
    }

    /// The table's key: `source/id`.
    pub fn key(&self) -> String {
        line_key(&self.at)
    }

    /// Whether it may fold with others of its key: finished well.
    fn foldable(&self) -> bool {
        self.fold.is_some() && self.state == RowState::Done && self.depth == 0
    }
}

/// A row's key in the jobs table: `source/id`.
pub fn line_key(at: &JobRef) -> String {
    format!("{}/{}", at.source, at.id)
}

/// The row a jobs table key names.
pub fn key_ref(key: &str) -> Option<JobRef> {
    let (source, id) = key.split_once('/')?;
    Some(JobRef::new(source, id))
}

/// The lines of the jobs table, as the filter admits them: egui-pop's
/// own jobs (a batch's children under it), then each source's rows, in
/// their order; `now` is the wall clock ([`wall_now`]).
pub fn lines(ctx: &egui::Context, jobs: &JobsService, now: f64) -> Vec<Line> {
    let filter = jobs.filter();
    let motion = jobs.now();
    // A job's times are the motion clock's: on the wall clock, as far
    // back as they are from now.
    let wall = |t: f64| now - (motion - t).max(0.0);
    fn job_line(
        ctx: &egui::Context,
        jobs: &JobsService,
        job: &Job,
        depth: usize,
        wall: &dyn Fn(f64) -> f64,
    ) -> Line {
        let children = jobs
            .children(&job.id)
            .iter()
            .map(|c| job_line(ctx, jobs, c, depth + 1, wall))
            .collect();
        let tip = [job.title.clone(), detail_text(ctx, job, jobs.now())]
            .into_iter()
            .chain(job.error.clone())
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        Line {
            at: JobRef::own(&job.id),
            of: LineOf::Job(Box::new(job.clone())),
            title: job.title.clone(),
            state: RowState::of_job(job.state),
            state_text: state_text(ctx, job),
            progress: job.fraction,
            tone: tone(job),
            badge: job.badge.clone(),
            tip,
            started: Some(wall(job.started_at)),
            ended: job.ended_at.map(wall),
            fold: (!job.kind.is_empty()).then(|| format!("{}\u{1f}{}", job.kind, job.title)),
            depth,
            children,
            runs: Vec::new(),
        }
    }
    let mut out: Vec<Line> = jobs
        .roots()
        .iter()
        .filter(|j| filter.admits_job(j))
        .map(|j| job_line(ctx, jobs, j, 0, &wall))
        .collect();
    for source in jobs.sources() {
        for row in source
            .rows
            .iter()
            .filter(|r| filter.admits(&source.id, r.state))
        {
            let tip = [
                Some(row.title.clone()),
                row.group.clone(),
                row.detail.clone(),
            ]
            .into_iter()
            .flatten()
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
            out.push(Line {
                at: JobRef::new(&source.id, &row.id),
                of: LineOf::Row(Box::new(row.clone())),
                title: row.title.clone(),
                state: row.state,
                state_text: row_state_text(ctx, row.state),
                progress: row.progress,
                tone: row_tone(row.state),
                badge: row.badge.clone(),
                tip,
                started: row.started,
                ended: row.ended,
                fold: row.fold.clone(),
                depth: 0,
                children: Vec::new(),
                runs: Vec::new(),
            });
        }
    }
    out
}

/// Folds repeated runs: the finished-well lines of one fold key (the
/// same kind of work on the same target) become one line, the newest,
/// holding the others in [`Line::runs`], newest first, where the newest
/// stood. Failed, cancelled-with-failures and active lines never fold.
pub fn fold(lines: Vec<Line>) -> Vec<Line> {
    use std::collections::BTreeMap;
    let mut groups: BTreeMap<String, Vec<Line>> = BTreeMap::new();
    let mut out: Vec<Option<Line>> = Vec::new();
    let mut slots: BTreeMap<String, usize> = BTreeMap::new();
    for line in lines {
        match line.fold.clone().filter(|_| line.foldable()) {
            Some(key) => {
                slots.entry(key.clone()).or_insert_with(|| {
                    out.push(None);
                    out.len() - 1
                });
                groups.entry(key).or_default().push(line);
            }
            None => out.push(Some(line)),
        }
    }
    for (key, mut runs) in groups {
        runs.sort_by(|a, b| b.when().unwrap_or(0.0).total_cmp(&a.when().unwrap_or(0.0)));
        let mut head = runs.remove(0);
        for r in &mut runs {
            r.depth = head.depth + 1;
        }
        head.runs = runs;
        out[slots[&key]] = Some(head);
    }
    out.into_iter().flatten().collect()
}

/// When, as people say it: "just now" under a minute, "n min ago" under
/// an hour, else the time of day (with the date when not today) in the
/// zone `zone` gives (its offset east of UTC, in seconds, at `at`).
pub fn when_text(ctx: &egui::Context, at: f64, now: f64, zone: impl Fn(f64) -> i64) -> String {
    let ago = (now - at).max(0.0);
    if ago < 60.0 {
        return strings::tr(ctx, &txt::JOBS_WHEN_NOW);
    }
    if ago < 3600.0 {
        return strings::tr_args(
            ctx,
            &txt::JOBS_WHEN_MINUTES,
            &[("n", &strings::number(ctx, (ago / 60.0).floor(), 0))],
        );
    }
    let local = |t: f64| t.floor() as i64 + zone(t);
    let (day, secs) = (local(at).div_euclid(86_400), local(at).rem_euclid(86_400));
    let time = format!("{:02}:{:02}", secs / 3600, (secs % 3600) / 60);
    if day == local(now).div_euclid(86_400) {
        time
    } else {
        let (y, m, d) = civil(day);
        format!("{y:04}-{m:02}-{d:02} {time}")
    }
}

/// A day since the Unix epoch as its year, month and day (the proleptic
/// Gregorian calendar; Howard Hinnant's `civil_from_days`).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// How long, as people say it: "12 s", "3 min 20 s", "1 h 05 min".
pub fn duration_text(ctx: &egui::Context, seconds: f64) -> String {
    let total = seconds.max(0.0).round() as u64;
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        strings::tr_args(
            ctx,
            &txt::JOBS_DURATION_HOURS,
            &[("h", &h.to_string()), ("m", &format!("{m:02}"))],
        )
    } else if m > 0 {
        strings::tr_args(
            ctx,
            &txt::JOBS_DURATION_MINUTES,
            &[("m", &m.to_string()), ("s", &format!("{s:02}"))],
        )
    } else {
        strings::tr_args(ctx, &txt::JOBS_DURATION_SECONDS, &[("s", &s.to_string())])
    }
}

/// A line's status symbol, in its tone; the state in words is its
/// tooltip and accessible name.
pub fn status_icon(ui: &mut Ui, line: &Line) -> egui::Response {
    use egui_pop_core::icon::Tone as IconTone;
    let (icon, tone) = match line.state {
        RowState::Queued => (Icon::History, IconTone::Muted),
        RowState::Running => (Icon::TriangleRight, IconTone::Accent),
        RowState::Waiting => (Icon::Minus, IconTone::Muted),
        RowState::Done if line.tone == Tone::Warning => (Icon::Warning, IconTone::Warning),
        RowState::Done => (Icon::Success, IconTone::Success),
        RowState::Failed => (Icon::Error, IconTone::Danger),
    };
    ui.add(icon.size(Size::Inline).tone(tone).label(&line.state_text))
        .on_hover_text(&line.state_text)
}

/// A line's kind symbol ([`JobBadge`]), when it has one.
pub fn line_badge(ui: &mut Ui, line: &Line) {
    if let Some(badge) = &line.badge {
        badge_icon(ui, badge);
    }
}

/// A line's progress bar, in its tone, when it says how far it is.
pub fn line_progress(ui: &mut Ui, line: &Line) {
    if line.progress.is_none() && !line.state.active() {
        return;
    }
    ui.add(
        ProgressBar::new(line.progress.map(|f| f as f32))
            .tone(line.tone)
            .label(&line.title),
    );
}

/// A line's actions, the first declared rightmost: a job's (cancel,
/// pause or resume, dismiss, retry, its own), a row's but its "open"
/// (the table's Enter and double click).
fn line_acts<'a>(
    ctx: &egui::Context,
    app: &'a AppHandle,
    jobs: &'a JobsService,
    line: &'a Line,
) -> Vec<Act<'a>> {
    match &line.of {
        LineOf::Job(job) if job.parent.is_none() => job_acts(ctx, app, jobs, job),
        LineOf::Job(_) => Vec::new(),
        LineOf::Row(row) => row
            .actions
            .iter()
            .filter(|a| a.kind != RowActionKind::Open)
            .map(|a| row_act(ctx, app, row, a))
            .collect(),
    }
}

/// The width a line's actions take as buttons, side by side.
pub fn actions_width(ui: &Ui, app: &AppHandle, jobs: &JobsService, line: &Line) -> f32 {
    let ctx = ui.ctx().clone();
    let acts = line_acts(&ctx, app, jobs, line);
    let gap = ui.spacing().item_spacing.x;
    let font = egui::TextStyle::Body.resolve(ui.style());
    let pad = ui.spacing().button_padding.x * 2.0;
    acts.iter()
        .map(|a| {
            ctx.fonts_mut(|f| {
                f.layout_no_wrap(a.label.clone(), font.clone(), egui::Color32::PLACEHOLDER)
                    .size()
                    .x
            }) + pad
        })
        .sum::<f32>()
        + gap * acts.len().saturating_sub(1) as f32
}

/// A line's actions, right-aligned: buttons, or with `folded` one "…"
/// menu named "Actions: title" holding them (as a narrow row's).
pub fn line_actions(ui: &mut Ui, app: &AppHandle, jobs: &JobsService, line: &Line, folded: bool) {
    let ctx = ui.ctx().clone();
    let acts = line_acts(&ctx, app, jobs, line);
    if acts.is_empty() {
        return;
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if folded {
            more_menu(ui, &line.title, acts);
        } else {
            for act in acts {
                act_button(ui, act);
            }
        }
    });
}

/// Opens a line (the table's Enter, a double click): a row's "open"
/// action runs; a job's log console opens or closes. Whether anything
/// happened.
pub fn open_line(app: &AppHandle, jobs: &JobsService, line: &Line) -> bool {
    match &line.of {
        LineOf::Job(job) => {
            jobs.set_expanded(&job.id, !jobs.expanded(&job.id));
            true
        }
        LineOf::Row(row) => {
            let Some(action) = row.actions.iter().find(|a| a.kind == RowActionKind::Open) else {
                return false;
            };
            match egui_pop_model::ids::CommandId::new(&action.command) {
                Ok(command) => {
                    app.run(command, action.args.clone());
                    true
                }
                Err(_) => false,
            }
        }
    }
}

/// The filter bar over the jobs table, when an application declared a
/// row source.
pub fn filters(ui: &mut Ui, jobs: &JobsService) {
    let sources = jobs.sources();
    if !sources.is_empty() {
        filter_bar(ui, jobs, &sources);
    }
}

/// The selected job's log console, under the table, when it is open.
pub fn selected_log(ui: &mut Ui, app: &AppHandle, jobs: &JobsService) {
    let Some(at) = jobs.selected().filter(|at| at.source == OWN_SOURCE) else {
        return;
    };
    let Some(job) = jobs.job(&at.id).filter(|j| jobs.expanded(&j.id)) else {
        return;
    };
    match app.service(&JOB_LOG_VIEW) {
        Some(view) => view.show(ui, app, &job),
        None => plain_log(ui, jobs, &job),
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
