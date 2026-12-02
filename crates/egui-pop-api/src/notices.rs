//! Notices shown where they happened (`docs/notices.md`).
//!
//! A page or a panel draws a notice site for its place
//! ([`notice_site`]): while it is drawn, the routing policy may send a
//! notice of that place there (by default, the user's own errors and
//! warnings: [`Surface::Inline`]), and the site draws each as a
//! [`Note`], selectable, with Copy and a close
//! button. Raising, routing and reading notices are on
//! [`AppHandle`]: [`AppHandle::report`], [`AppHandle::route_notices`],
//! [`AppHandle::notice_badge`], [`AppHandle::run_reported`].
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>

use egui::Ui;
use egui_pop_core::a11y;
use egui_pop_core::icon::{Icon, Size};
use egui_pop_core::indicator::{Anchor, Indicator, IndicatorExt as _, Tone};
use egui_pop_core::note::Note;
use egui_pop_core::state::Slot;
use egui_pop_core::strings;
use egui_pop_model::ids::{BlockId, CommandId, PanelId, PluginId};
use egui_pop_model::panels::{Area, PanelSpec};
use serde_json::Value as Json;

pub use crate::bus::NoticeBadge;
pub use egui_pop_model::commands::CommandError;
pub use egui_pop_model::notice::route::{
    DefaultRouting, NoticeRouting, Route, RouteCx, Surface, default_route,
};

use crate::app::AppHandle;
use crate::strings as txt;
use crate::zones::{self, Block};
use crate::{Ctx, Plugin, PluginError};

/// How many notices a site shows at once, the newest.
pub const SITE_SHOWN: usize = 3;

/// Draws the notice site of `place` (a page, a panel: `settings/storage/
/// nodes`): registers it, so the routing policy may send it the notices
/// of that place while it is drawn, and draws the notices routed to it
/// that were not put away (nor resolved, for a condition), the newest
/// [`SITE_SHOWN`], newest first. A notice drawn is marked seen; its close
/// button puts it away (`pop.notice.dismissed`); its actions that name a
/// command run it.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn notice_site(ui: &mut Ui, app: &AppHandle, place: &str) {
    let ctx = ui.ctx().clone();
    let hub = &app.0.bus.notices;
    hub.site_drawn(place, ctx.viewport_id(), ctx.cumulative_pass_nr());
    let kept: Vec<_> = hub
        .at(place)
        .into_iter()
        .filter(|k| !k.resolved)
        .rev()
        .take(SITE_SHOWN)
        .collect();
    for k in kept {
        let n = &k.notice;
        if !k.seen {
            app.see_notice(n.id.clone());
        }
        let mut close = false;
        let r = Note::from_notice(n).show_with(ui, |ui| {
            let name = strings::tr_args(&ctx, &txt::NOTICE_CLOSE, &[("text", &n.headline)]);
            close = ui
                .add(Icon::Close.size(Size::Inline).label(&name).sense_click())
                .clicked();
        });
        if let Some(a) = r.action.and_then(|i| n.actions.get(i))
            && let Ok(command) = CommandId::new(&a.id)
        {
            app.run(command, Json::Null);
        }
        if close {
            app.dismiss_notice(n.id.clone());
        }
    }
}

mod view;

pub use view::{Filter, copy_all_text, listed};

/// The plugin's id.
pub const PLUGIN: PluginId = PluginId::from_static("egui_pop.notices");

/// The Notices panel: the history of notices, newest first.
pub const PANEL_NOTICES: PanelId = PanelId::from_static("egui_pop.notices");

/// The status bar's bell.
pub const BELL: BlockId = BlockId::from_static("egui_pop.notices.bell");

/// The bell's count last drawn, to announce it when it rises.
const BELL_COUNT: Slot<usize> = Slot::new("egui_pop.notices.bell_count");

/// The history of notices in view: the status bar's bell, counting the
/// errors and warnings not seen yet ([`AppHandle::notice_badge`]), and
/// the Notices panel ([`PANEL_NOTICES`], closed until the bell or the
/// application opens it) listing every notice kept, with its filters,
/// Copy all, Mark all seen, Clear seen and each notice's details.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
#[derive(Clone, Debug)]
pub struct NoticesPlugin {
    bell: bool,
    panel: bool,
}

impl Default for NoticesPlugin {
    fn default() -> Self {
        Self {
            bell: true,
            panel: true,
        }
    }
}

impl NoticesPlugin {
    /// Without the status bar's bell (an application drawing [`bell`]
    /// where it wants).
    pub fn without_bell(mut self) -> Self {
        self.bell = false;
        self
    }

    /// Without the panel (an application drawing [`panel`] where it
    /// wants); the bell then opens nothing.
    pub fn without_panel(mut self) -> Self {
        self.panel = false;
        self
    }
}

impl Plugin for NoticesPlugin {
    fn id(&self) -> PluginId {
        PLUGIN
    }

    fn title(&self) -> String {
        "Notices".into()
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        if self.bell {
            ctx.block(zones::STATUS_BAR, Block::add(BELL, 1100, bell));
        }
        if self.panel {
            ctx.panel(
                PanelSpec::new(PANEL_NOTICES, "Notices", Area::Bottom)
                    .min_size(120.0)
                    .default_size(260.0)
                    .icon("notification")
                    .closed(),
                panel,
            )?;
        }
        Ok(())
    }
}

/// The bell's tooltip: "3 errors, 1 warning not yet seen", or that
/// nothing is new.
pub fn bell_text(ctx: &egui::Context, badge: &NoticeBadge) -> String {
    let count = |n: usize, one: &strings::StrKey, many: &strings::StrKey| match n {
        0 => None,
        1 => Some(strings::tr(ctx, one)),
        n => Some(strings::tr_with(ctx, many, &[("count", n.into())])),
    };
    let parts: Vec<String> = [
        count(badge.errors, &txt::NOTICES_ERRORS_ONE, &txt::NOTICES_ERRORS),
        count(
            badge.warnings,
            &txt::NOTICES_WARNINGS_ONE,
            &txt::NOTICES_WARNINGS,
        ),
    ]
    .into_iter()
    .flatten()
    .collect();
    if parts.is_empty() {
        return strings::tr(ctx, &txt::NOTICES_NONE_UNSEEN);
    }
    strings::tr_args(ctx, &txt::NOTICES_UNSEEN, &[("counts", &parts.join(", "))])
}

/// The status bar's bell: the notification symbol, a count of the errors
/// and warnings not seen yet coloured by the worst, a tooltip saying
/// them. A click opens the Notices panel, or gives it the keyboard. For
/// screen readers, a button named "Notices" with its count, announced
/// politely when it rises.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn bell(ui: &mut Ui, app: &AppHandle) {
    let ctx = ui.ctx().clone();
    let badge = app.notice_badge();
    let count = badge.errors + badge.warnings;
    let tip = bell_text(&ctx, &badge);
    if count > BELL_COUNT.get(&ctx).unwrap_or(0) {
        a11y::announce(&ctx, tip.clone(), a11y::Politeness::Polite);
    }
    BELL_COUNT.set(&ctx, count);
    let tone = if badge.errors > 0 {
        Tone::Danger
    } else {
        Tone::Warning
    };
    let name = strings::tr(&ctx, &txt::NOTICES_TITLE);
    let r = ui
        .add(Icon::Notification.label(&name).sense_click())
        .with_indicator(
            ui,
            Indicator::count(count as u64).tone(tone).id("notices.bell"),
            Anchor::TopEnd,
        )
        .on_hover_text(&tip);
    if r.clicked() && app.panels().iter().any(|p| p.id == PANEL_NOTICES) {
        app.focus_panel(&PANEL_NOTICES);
    }
}

/// Draws the Notices panel's content (the panel [`PANEL_NOTICES`] calls
/// it; an application may draw it anywhere): its filters and actions,
/// then the notices kept, unresolved first, newest first; a click on a
/// row shows its notice in full. The notices it lists are marked seen.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn panel(ui: &mut Ui, app: &AppHandle) {
    view::show(ui, app, true);
}

/// Draws the Notices panel's content as [`panel`] does, without marking
/// the notices it lists seen: a preview (a gallery, a help page) that
/// leaves the bell's count as it is.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn panel_preview(ui: &mut Ui, app: &AppHandle) {
    view::show(ui, app, false);
}
