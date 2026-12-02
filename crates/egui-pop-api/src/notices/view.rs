//! The Notices panel's content: filters, actions, the list and the notice
//! selected.

use egui::{RichText, Ui};
use egui_pop_core::icon::{Icon, Size, Tone as IconTone};
use egui_pop_core::input::Input;
use egui_pop_core::note::{Note, Severity as NoteSeverity};
use egui_pop_core::state::Slot;
use egui_pop_core::strings;
use egui_pop_core::ui::UiPop as _;
use egui_pop_core::widgets;
use egui_pop_model::ids::CommandId;
use egui_pop_model::notice::{Kept, NoticeId, Origin, Severity};
use serde_json::Value as Json;

use crate::app::AppHandle;
use crate::strings as txt;

/// What the panel lists: the notices that match every part set.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Filter {
    /// Only this severity.
    pub severity: Option<Severity>,
    /// Only this origin.
    pub origin: Option<Origin>,
    /// Only the notices of this node.
    pub node: Option<String>,
    /// Only the notices whose texts hold it (case ignored): headline,
    /// reason, hint, details, node.
    pub search: String,
}

impl Filter {
    /// Whether a notice kept matches it.
    pub fn matches(&self, k: &Kept) -> bool {
        let n = &k.notice;
        if self.severity.is_some_and(|s| s != n.severity)
            || self.origin.is_some_and(|o| o != n.origin)
            || self
                .node
                .as_ref()
                .is_some_and(|node| n.node.as_ref() != Some(node))
        {
            return false;
        }
        let q = self.search.trim().to_lowercase();
        q.is_empty()
            || [
                Some(&n.headline),
                n.reason.as_ref(),
                n.hint.as_ref(),
                n.details.as_ref(),
                n.node.as_ref(),
            ]
            .into_iter()
            .flatten()
            .any(|t| t.to_lowercase().contains(&q))
    }
}

/// The panel's filter.
const FILTER: Slot<Filter> = Slot::new("egui_pop.notices.filter");

/// The notice selected in the panel.
const SELECTED: Slot<NoticeId> = Slot::new("egui_pop.notices.selected");

/// The panel's filter now.
pub(crate) fn filter_of(ctx: &egui::Context) -> Filter {
    FILTER.get(ctx).unwrap_or_default()
}

/// The notices a filter lists, in the panel's order: the unresolved
/// ones first, newest first within each.
pub fn listed(app: &AppHandle, filter: &Filter) -> Vec<Kept> {
    let mut kept: Vec<(usize, Kept)> = app
        .notices()
        .into_iter()
        .enumerate()
        .filter(|(_, k)| filter.matches(k))
        .collect();
    kept.sort_by(|(i, a), (j, b)| {
        a.resolved
            .cmp(&b.resolved)
            .then(b.notice.at_ms.cmp(&a.notice.at_ms))
            .then(j.cmp(i))
    });
    kept.into_iter().map(|(_, k)| k).collect()
}

/// What Copy all puts on the clipboard: each notice listed as its note
/// copies it (headline, reason, hint, details, time), in the panel's
/// order, separated by a line of `=`.
pub fn copy_all_text(kept: &[Kept]) -> String {
    kept.iter()
        .map(|k| Note::from_notice(&k.notice).copy_text())
        .collect::<Vec<_>>()
        .join("\n\n=====\n\n")
}

fn origin_word(ctx: &egui::Context, origin: Origin) -> String {
    strings::tr(
        ctx,
        match origin {
            Origin::User => &txt::NOTICES_ORIGIN_USER,
            Origin::Background => &txt::NOTICES_ORIGIN_BACKGROUND,
            Origin::Node => &txt::NOTICES_ORIGIN_NODE,
            Origin::System => &txt::NOTICES_ORIGIN_SYSTEM,
        },
    )
}

fn severity_word(ctx: &egui::Context, s: Severity) -> String {
    strings::tr(ctx, NoteSeverity::from(s).word())
}

/// A notice's time in the list: its date and minute, in UTC.
fn row_time(k: &Kept) -> String {
    Note::from_notice(&k.notice)
        .time
        .map(|t| t.get(..16).unwrap_or(&t).to_string())
        .unwrap_or_default()
}

pub(super) fn show(ui: &mut Ui, app: &AppHandle, see: bool) {
    let ctx = ui.ctx().clone();
    let mut filter = filter_of(&ctx);
    let all = app.notices();
    filters(ui, &all, &mut filter);
    FILTER.set(&ctx, filter.clone());
    let kept = listed(app, &filter);
    actions(ui, app, &all, &kept);
    ui.separator();
    // What the panel lists is read.
    if see {
        app.see_notices(kept.iter().filter(|k| !k.seen).map(|k| k.notice.id.clone()));
    }
    if all.is_empty() {
        ui.weak(strings::tr(&ctx, &txt::NOTICES_EMPTY));
        return;
    }
    if kept.is_empty() {
        ui.weak(strings::tr(&ctx, &txt::NOTHING_MATCHES));
        return;
    }
    let mut selected = SELECTED.get(&ctx);
    ui.scroll_area(
        egui::ScrollArea::vertical().auto_shrink([false, false]),
        |ui| {
            for k in &kept {
                row(ui, app, k, &mut selected);
            }
        },
    );
    match selected {
        Some(id) => SELECTED.set(&ctx, id),
        None => {
            SELECTED.remove(&ctx);
        }
    }
}

/// The filters: severity, origin, node (when notices come from nodes)
/// and the search.
fn filters(ui: &mut Ui, all: &[Kept], filter: &mut Filter) {
    let ctx = ui.ctx().clone();
    ui.horizontal_wrapped(|ui| {
        let any = strings::tr(&ctx, &txt::NOTICES_ALL_SEVERITIES);
        let shown = filter
            .severity
            .map_or(any.clone(), |s| severity_word(&ctx, s));
        widgets::combo_box_labelled(
            "egui_pop.notices.severity",
            strings::tr(&ctx, &txt::NOTICES_SEVERITY),
        )
        .selected_text(shown)
        .show_ui(ui, |ui| {
            widgets::selectable_value(ui, &mut filter.severity, None, any);
            for s in [
                Severity::Error,
                Severity::Warning,
                Severity::Success,
                Severity::Info,
            ] {
                widgets::selectable_value(
                    ui,
                    &mut filter.severity,
                    Some(s),
                    severity_word(&ctx, s),
                );
            }
        });
        let any = strings::tr(&ctx, &txt::NOTICES_ALL_ORIGINS);
        let shown = filter.origin.map_or(any.clone(), |o| origin_word(&ctx, o));
        widgets::combo_box_labelled(
            "egui_pop.notices.origin",
            strings::tr(&ctx, &txt::NOTICES_ORIGIN),
        )
        .selected_text(shown)
        .show_ui(ui, |ui| {
            widgets::selectable_value(ui, &mut filter.origin, None, any);
            for o in [
                Origin::User,
                Origin::Background,
                Origin::Node,
                Origin::System,
            ] {
                widgets::selectable_value(ui, &mut filter.origin, Some(o), origin_word(&ctx, o));
            }
        });
        let mut nodes: Vec<&String> = all.iter().filter_map(|k| k.notice.node.as_ref()).collect();
        nodes.sort();
        nodes.dedup();
        if !nodes.is_empty() || filter.node.is_some() {
            let any = strings::tr(&ctx, &txt::NOTICES_ALL_NODES);
            let shown = filter.node.clone().unwrap_or_else(|| any.clone());
            widgets::combo_box_labelled(
                "egui_pop.notices.node",
                strings::tr(&ctx, &txt::NOTICES_NODE),
            )
            .selected_text(shown)
            .show_ui(ui, |ui| {
                widgets::selectable_value(ui, &mut filter.node, None, any);
                for n in nodes {
                    widgets::selectable_value(ui, &mut filter.node, Some(n.clone()), n.as_str());
                }
            });
        }
        let label = strings::tr(&ctx, &txt::NOTICES_SEARCH);
        Input::search(&mut filter.search, &label)
            .placeholder(&label)
            .show(ui);
    });
}

/// Mark all seen, Copy all (what is listed), Clear seen.
fn actions(ui: &mut Ui, app: &AppHandle, all: &[Kept], kept: &[Kept]) {
    let ctx = ui.ctx().clone();
    ui.horizontal_wrapped(|ui| {
        let unseen: Vec<NoticeId> = all
            .iter()
            .filter(|k| !k.seen)
            .map(|k| k.notice.id.clone())
            .collect();
        if ui
            .add_enabled(
                !unseen.is_empty(),
                egui::Button::new(strings::tr(&ctx, &txt::NOTICES_MARK_SEEN)),
            )
            .clicked()
        {
            app.see_notices(unseen);
        }
        if ui
            .add_enabled(
                !kept.is_empty(),
                egui::Button::new(strings::tr(&ctx, &txt::NOTICES_COPY_ALL)),
            )
            .clicked()
        {
            ctx.copy_text(copy_all_text(kept));
        }
        // A condition still going on stays: it is not over.
        let seen: Vec<NoticeId> = all
            .iter()
            .filter(|k| {
                k.seen && (k.resolved || k.notice.kind != egui_pop_model::notice::Kind::Condition)
            })
            .map(|k| k.notice.id.clone())
            .collect();
        if ui
            .add_enabled(
                !seen.is_empty(),
                egui::Button::new(strings::tr(&ctx, &txt::NOTICES_CLEAR_SEEN)),
            )
            .clicked()
        {
            app.dismiss_notices(seen);
        }
    });
}

/// A notice's row: its severity's symbol, time, origin (the node's name
/// for a remote one) and headline, a resolved condition dimmed with its
/// symbol, and a dismiss button; selected, its note in full under it.
fn row(ui: &mut Ui, app: &AppHandle, k: &Kept, selected: &mut Option<NoticeId>) {
    let ctx = ui.ctx().clone();
    let n = &k.notice;
    let sev = NoteSeverity::from(n.severity);
    let is_selected = selected.as_ref() == Some(&n.id);
    let mut dismiss = false;
    ui.horizontal(|ui| {
        if k.resolved {
            ui.multiply_opacity(0.6);
        }
        ui.add(
            sev.icon()
                .size(Size::Inline)
                .tone(sev.icon_tone())
                .label(&strings::tr(&ctx, sev.word())),
        );
        ui.weak(row_time(k));
        let origin = match &n.node {
            Some(node) => node.clone(),
            None => origin_word(&ctx, n.origin),
        };
        ui.weak(origin);
        if k.resolved {
            ui.add(
                Icon::Success
                    .size(Size::Inline)
                    .tone(IconTone::Muted)
                    .label(&strings::tr(&ctx, &txt::NOTICES_RESOLVED)),
            );
        }
        let text = if k.seen {
            RichText::new(&n.headline)
        } else {
            RichText::new(&n.headline).strong()
        };
        if widgets::selectable_label(ui, is_selected, text).clicked() {
            *selected = if is_selected {
                None
            } else {
                Some(n.id.clone())
            };
        }
        let name = strings::tr_args(&ctx, &txt::NOTICES_DISMISS, &[("text", &n.headline)]);
        dismiss = ui
            .add(Icon::Close.size(Size::Inline).label(&name).sense_click())
            .clicked();
    });
    if selected.as_ref() == Some(&n.id) {
        let r = Note::from_notice(n).announced(false).show(ui);
        if let Some(a) = r.action.and_then(|i| n.actions.get(i))
            && let Ok(command) = CommandId::new(&a.id)
        {
            app.run(command, Json::Null);
        }
    }
    if dismiss {
        if selected.as_ref() == Some(&n.id) {
            *selected = None;
        }
        app.dismiss_notice(n.id.clone());
    }
}
