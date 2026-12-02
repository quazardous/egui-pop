//! Notices shown where they happened (`docs/notices.md`).
//!
//! A page or a panel draws a notice site for its place
//! ([`notice_site`]): while it is drawn, the routing policy may send a
//! notice of that place there (by default, the user's own errors and
//! warnings: [`Surface::Inline`]), and the site draws each as a
//! [`Note`](egui_pop_core::note::Note), selectable, with Copy and a close
//! button. Raising, routing and reading notices are on
//! [`AppHandle`]: [`AppHandle::report`], [`AppHandle::route_notices`],
//! [`AppHandle::notice_badge`], [`AppHandle::run_reported`].
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>

use egui::Ui;
use egui_pop_core::icon::{Icon, Size};
use egui_pop_core::note::Note;
use egui_pop_core::strings;
use egui_pop_model::ids::CommandId;
use serde_json::Value as Json;

pub use crate::bus::NoticeBadge;
pub use egui_pop_model::commands::CommandError;
pub use egui_pop_model::notice::route::{
    DefaultRouting, NoticeRouting, Route, RouteCx, Surface, default_route,
};

use crate::app::AppHandle;
use crate::strings as txt;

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
