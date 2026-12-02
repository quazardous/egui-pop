//! Notes: a message in sentences shown inside a page, a form or a panel
//! (an error, a warning, a success, a piece of information), where a
//! badge ([`Indicator`](crate::indicator::Indicator)) is too small for it.
//!
//! A note has a severity, shown by a symbol from the icon registry whose
//! tooltip and accessible name say the severity in words; a headline in
//! plain words; an optional reason, hint and technical details (folded,
//! closed at first); its actions; and a Copy button that copies all of
//! it with the time the note was first shown. Every text wraps to the
//! width it is given and can be selected.
//!
//! For screen readers, a note is a group with the `Alert` role (an error
//! or a warning) or the `Status` role (otherwise), holding its text, and
//! it is announced ([`a11y::announce`]) when it appears or its text
//! changes: at once for an error, when the reader is idle otherwise.
//!
//! ```
//! use egui_pop_core::note::{Note, Severity};
//!
//! let note = Note::error("cloudy was not added")
//!     .reason("The network found no route to it.")
//!     .hint("Check that cloudy is on and on the same network.")
//!     .details("cannot enrol with cloudy: connect: No route to host (os error 113)")
//!     .time("2026-12-01 10:42:03 UTC");
//! assert_eq!(note.severity, Severity::Error);
//! assert_eq!(
//!     note.copy_text(),
//!     "cloudy was not added\n\nThe network found no route to it.\n\n\
//!      Check that cloudy is on and on the same network.\n\n---\n\
//!      cannot enrol with cloudy: connect: No route to host (os error 113)\n\
//!      time: 2026-12-01 10:42:03 UTC"
//! );
//! ```
//!
//! A compact note ([`Note::compact`]) is one line of text after its
//! symbol, wrapped and selectable, with no frame, no Copy button and no
//! announcement: a toned title in a list, a reason beside a button.
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>

use egui::accesskit::Role;
use egui::{Align, Id, IdSalt, Layout, Margin, Response, RichText, Stroke, Ui, UiBuilder};
use serde::Serialize;

use crate::a11y::{self, Politeness};
use crate::icon::{Icon, Size, Tone as IconTone};
use crate::kit::Tone;
use crate::state::pass;
use crate::strings::{self, StrKey};
use crate::theme::Tokens;

/// How serious a note is: its symbol, its colour, its role for screen
/// readers and how urgently it is announced.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl From<egui_pop_model::notice::Severity> for Severity {
    fn from(s: egui_pop_model::notice::Severity) -> Self {
        use egui_pop_model::notice::Severity as N;
        match s {
            N::Info => Severity::Info,
            N::Success => Severity::Success,
            N::Warning => Severity::Warning,
            N::Error => Severity::Error,
        }
    }
}

impl Severity {
    /// The severity a kit tone says, if it says one: `Danger` and
    /// `Record` are errors; `Neutral`, `Accent` and `Muted` say none.
    pub fn of_tone(tone: Tone) -> Option<Self> {
        match tone {
            Tone::Danger | Tone::Record => Some(Severity::Error),
            Tone::Warning => Some(Severity::Warning),
            Tone::Success => Some(Severity::Success),
            Tone::Info => Some(Severity::Info),
            Tone::Neutral | Tone::Accent | Tone::Muted => None,
        }
    }

    /// Its symbol in the icon registry.
    pub fn icon(self) -> Icon {
        match self {
            Severity::Info => Icon::Info,
            Severity::Success => Icon::Success,
            Severity::Warning => Icon::Warning,
            Severity::Error => Icon::Error,
        }
    }

    /// The tone its symbol and frame are drawn in.
    pub fn icon_tone(self) -> IconTone {
        match self {
            Severity::Info => IconTone::Info,
            Severity::Success => IconTone::Success,
            Severity::Warning => IconTone::Warning,
            Severity::Error => IconTone::Danger,
        }
    }

    /// The word its symbol is named and tooltipped with.
    pub fn word(self) -> &'static StrKey {
        match self {
            Severity::Info => &strings::NOTE_INFO,
            Severity::Success => &strings::NOTE_SUCCESS,
            Severity::Warning => &strings::NOTE_WARNING,
            Severity::Error => &strings::NOTE_ERROR,
        }
    }

    /// Its role for assistive technologies: `Alert` for an error or a
    /// warning, `Status` otherwise.
    pub fn role(self) -> Role {
        match self {
            Severity::Warning | Severity::Error => Role::Alert,
            Severity::Info | Severity::Success => Role::Status,
        }
    }

    /// How urgently it is announced: at once for an error.
    pub fn politeness(self) -> Politeness {
        match self {
            Severity::Error => Politeness::Assertive,
            _ => Politeness::Polite,
        }
    }
}

/// An inline message in sentences: see the [module](self).
///
/// Need (help): an inline message (an error, a warning, a success) in sentences, selectable and copyable.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct Note {
    pub severity: Severity,
    /// What happened, in plain words.
    pub headline: String,
    /// Why, in plain words.
    pub reason: Option<String>,
    /// What the user can do about it.
    pub hint: Option<String>,
    /// The technical chain (an error's sources), folded at first.
    pub details: Option<String>,
    /// When it happened, as copied; when not given, the time the note
    /// was first shown.
    pub time: Option<String>,
    /// The labels of its buttons, in order.
    pub actions: Vec<String>,
    /// The Copy button (on by default).
    pub copy: bool,
    /// Announced when it appears or changes (on by default).
    pub announce: bool,
    /// One line after its symbol, nothing else ([`Note::compact`]).
    pub compact: bool,
    id_salt: Option<IdSalt>,
}

/// What happened to a note this pass.
#[derive(Debug)]
pub struct NoteResponse {
    /// The whole note's.
    pub response: Response,
    /// The index of the action clicked, in [`Note::actions`].
    pub action: Option<usize>,
    /// Its Copy button was clicked.
    pub copied: bool,
}

/// How long the "Copied." note stays, in seconds.
const COPIED_FOR: f64 = 2.0;

impl Note {
    pub fn new(severity: Severity, headline: impl Into<String>) -> Self {
        Self {
            severity,
            headline: headline.into(),
            reason: None,
            hint: None,
            details: None,
            time: None,
            actions: Vec::new(),
            copy: true,
            announce: true,
            compact: false,
            id_salt: None,
        }
    }

    pub fn info(headline: impl Into<String>) -> Self {
        Self::new(Severity::Info, headline)
    }

    /// The note of a notice ([`egui_pop_model::notice::Notice`]): its
    /// severity, headline, reason, hint, details, time (when it has one)
    /// and its actions' labels, in order; its id keeps the note's state
    /// (folded details, announcement) while its text changes.
    pub fn from_notice(notice: &egui_pop_model::notice::Notice) -> Self {
        let mut note = Self::new(notice.severity.into(), notice.headline.clone());
        note.reason = notice.reason.clone().filter(|t| !t.trim().is_empty());
        note.hint = notice.hint.clone().filter(|t| !t.trim().is_empty());
        note.details = notice.details.clone().filter(|t| !t.trim().is_empty());
        if notice.at_ms > 0 {
            note.time = Some(utc(notice.at_ms / 1_000));
        }
        note.actions = notice.actions.iter().map(|a| a.label.clone()).collect();
        if !notice.id.is_empty() {
            note = note.id_salt(("egui_pop.notice", notice.id.as_str()));
        }
        note
    }

    pub fn success(headline: impl Into<String>) -> Self {
        Self::new(Severity::Success, headline)
    }

    pub fn warning(headline: impl Into<String>) -> Self {
        Self::new(Severity::Warning, headline)
    }

    pub fn error(headline: impl Into<String>) -> Self {
        Self::new(Severity::Error, headline)
    }

    /// Why, in plain words (left out when blank).
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into()).filter(|r| !r.trim().is_empty());
        self
    }

    /// What the user can do about it (left out when blank).
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into()).filter(|h| !h.trim().is_empty());
        self
    }

    /// The technical chain, folded under "Details" (left out when blank).
    pub fn details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into()).filter(|d| !d.trim().is_empty());
        self
    }

    /// When it happened, as the Copy button writes it.
    pub fn time(mut self, time: impl Into<String>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// A button, after the others; [`NoteResponse::action`] says which
    /// one was clicked.
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.actions.push(label.into());
        self
    }

    /// With or without the Copy button.
    pub fn copyable(mut self, copy: bool) -> Self {
        self.copy = copy;
        self
    }

    /// Announced to screen readers when it appears or changes, or not.
    pub fn announced(mut self, announce: bool) -> Self {
        self.announce = announce;
        self
    }

    /// One line of text after its symbol: no frame, no Copy button, no
    /// details, no announcement.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Its id among its siblings (by default its severity and headline):
    /// give one to keep its folded details and its announcement when its
    /// text changes.
    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(IdSalt::new(salt));
        self
    }

    /// What its Copy button puts on the clipboard: the headline, the
    /// reason and the hint, each a paragraph, then under a `---` line
    /// the details and the time (`time: …`).
    pub fn copy_text(&self) -> String {
        let mut text = self.headline.clone();
        for part in [&self.reason, &self.hint].into_iter().flatten() {
            text.push_str("\n\n");
            text.push_str(part);
        }
        if self.details.is_some() || self.time.is_some() {
            text.push_str("\n\n---");
        }
        if let Some(d) = &self.details {
            text.push('\n');
            text.push_str(d.trim_end());
        }
        if let Some(t) = &self.time {
            text.push_str("\ntime: ");
            text.push_str(t);
        }
        text
    }

    /// Draws it, as wide as the room left.
    pub fn show(self, ui: &mut Ui) -> NoteResponse {
        self.show_with(ui, |_| {})
    }

    /// Draws it with widgets of the caller's after its actions (a
    /// button running a command, for instance).
    pub fn show_with(mut self, ui: &mut Ui, extra: impl FnOnce(&mut Ui)) -> NoteResponse {
        let ctx = ui.ctx().clone();
        let t = Tokens::of(&ctx);
        let salt = self
            .id_salt
            .unwrap_or_else(|| IdSalt::new((self.severity, &self.headline)));
        let id = ui.scope_id().with(("egui_pop.note", salt));
        let first_shown = seen(ui, id, &self);
        if self.time.is_none() {
            self.time = Some(first_shown);
        }
        let word = strings::tr(&ctx, self.severity.word());
        let icon = self
            .severity
            .icon()
            .size(Size::Inline)
            .tone(self.severity.icon_tone())
            .label(&word);
        if self.compact {
            let inner = ui.scope_builder(UiBuilder::new().id_salt(salt), |ui| {
                ui.horizontal_top(|ui| {
                    ui.add(icon);
                    let width = ui.available_width();
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_max_width(width);
                            ui.add(egui::Label::new(&self.headline).wrap().selectable(true));
                        },
                    );
                });
            });
            return NoteResponse {
                response: inner.response,
                action: None,
                copied: false,
            };
        }
        let color = self.severity.icon_tone().color(&t);
        let stroke = 1.0;
        let margin = t.space.s;
        let frame = egui::Frame::new()
            .fill(color.gamma_multiply(0.12))
            .stroke(Stroke::new(stroke, color.gamma_multiply(0.6)))
            .corner_radius(t.radius.widget)
            .inner_margin(Margin::same(margin.round() as i8));
        let width = ui.available_width();
        let mut action = None;
        let mut copied = false;
        let role = self.severity.role();
        let inner = ui.scope_builder(UiBuilder::new().id_salt(salt), |ui| {
            // The group node first, so what is drawn inside is its child.
            ctx.accesskit_node_builder(ui.unique_id(), |n| n.set_role(role));
            frame.show(ui, |ui| {
                ui.set_width((width - 2.0 * (margin + stroke)).max(0.0));
                ui.horizontal_top(|ui| {
                    ui.add(icon);
                    let width = ui.available_width();
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_max_width(width);
                            self.body(ui, id, &mut action, &mut copied, extra);
                        },
                    );
                });
            });
        });
        NoteResponse {
            response: inner.response,
            action,
            copied,
        }
    }

    /// The texts, the details, the buttons.
    fn body(
        &self,
        ui: &mut Ui,
        id: Id,
        action: &mut Option<usize>,
        copied: &mut bool,
        extra: impl FnOnce(&mut Ui),
    ) {
        let ctx = ui.ctx().clone();
        let t = Tokens::of(&ctx);
        ui.add(
            egui::Label::new(RichText::new(&self.headline).strong())
                .wrap()
                .selectable(true),
        );
        if let Some(reason) = &self.reason {
            ui.add(egui::Label::new(reason).wrap().selectable(true));
        }
        if let Some(hint) = &self.hint {
            ui.add(
                egui::Label::new(RichText::new(hint).color(t.text.muted))
                    .wrap()
                    .selectable(true),
            );
        }
        if let Some(details) = &self.details {
            let title = strings::tr(&ctx, &strings::NOTE_DETAILS);
            egui::CollapsingHeader::new(&title)
                .id_salt(id.with("details"))
                .default_open(false)
                .show(ui, |ui| {
                    let mut shown = details.as_str();
                    let r = ui.add(
                        egui::TextEdit::multiline(&mut shown)
                            .font(egui::TextStyle::Monospace)
                            .desired_width(f32::INFINITY)
                            .desired_rows(details.lines().count().clamp(1, 8)),
                    );
                    ctx.accesskit_node_builder(r.id, |n| n.set_label(title.as_str()));
                });
        }
        let copy = self.copy;
        if self.actions.is_empty() && !copy {
            extra(ui);
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for (i, label) in self.actions.iter().enumerate() {
                if ui.button(label).clicked() {
                    *action = Some(i);
                }
            }
            extra(ui);
            if copy {
                *copied = copy_button(ui, id, &self.copy_text());
            }
        });
    }
}

/// The Copy button, with a short "Copied." after a click; whether it
/// was clicked.
fn copy_button(ui: &mut Ui, id: Id, text: &str) -> bool {
    let ctx = ui.ctx().clone();
    let name = strings::tr(&ctx, &strings::NOTE_COPY);
    let button = ui.add(Icon::Copy.size(Size::Inline).label(&name).sense_click());
    let now = ctx.input(|i| i.time);
    let at_id = id.with("copied_at");
    let clicked = button.clicked();
    if clicked {
        ctx.copy_text(text.to_string());
        ctx.data_mut(|d| d.insert_temp(at_id, now));
    }
    if let Some(when) = ctx.data(|d| d.get_temp::<f64>(at_id)) {
        let left = COPIED_FOR - (now - when);
        if left > 0.0 {
            ui.weak(strings::tr(&ctx, &strings::NOTE_COPIED));
            ctx.request_repaint_after_secs(left as f32);
        } else {
            ctx.data_mut(|d| d.remove::<f64>(at_id));
        }
    }
    clicked
}

/// A note's memory: the last pass it was drawn in, a digest of its text,
/// the time it was first shown.
#[derive(Clone, Debug)]
struct Seen {
    pass: u64,
    digest: u64,
    since: String,
}

/// Remembers the note drawn this pass, and announces it when it was not
/// drawn in the pass before or its text changed; the time it was first
/// shown (as it is now).
fn seen(ui: &Ui, id: Id, note: &Note) -> String {
    let ctx = ui.ctx();
    let now = pass(ctx);
    let digest = {
        use std::hash::{Hash as _, Hasher as _};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (
            note.severity,
            &note.headline,
            &note.reason,
            &note.hint,
            &note.details,
        )
            .hash(&mut h);
        h.finish()
    };
    let key = id.with("seen");
    let before: Option<Seen> = ctx.data(|d| d.get_temp(key));
    let fresh = match &before {
        Some(s) => s.digest != digest || s.pass + 1 < now,
        None => true,
    };
    let since = match before {
        Some(s) if !fresh => s.since,
        _ => utc_now(),
    };
    if fresh && note.announce && !note.compact && ui.is_visible() {
        let mut said = format!(
            "{}: {}",
            strings::tr(ctx, note.severity.word()),
            note.headline
        );
        for part in [&note.reason, &note.hint].into_iter().flatten() {
            said.push_str(". ");
            said.push_str(part);
        }
        a11y::announce(ctx, said, note.severity.politeness());
    }
    ctx.data_mut(|d| {
        d.insert_temp(
            key,
            Seen {
                pass: now,
                digest,
                since: since.clone(),
            },
        );
    });
    since
}

/// The wall clock in UTC, `2026-12-01 10:42:03 UTC`.
fn utc_now() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    use std::time::{SystemTime, UNIX_EPOCH};
    #[cfg(target_arch = "wasm32")]
    use web_time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    utc(secs)
}

/// Seconds since 1970 in UTC, as [`utc_now`] writes them (the civil
/// calendar from a count of days, after Howard Hinnant's public
/// `civil_from_days`).
fn utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_writes_utc_dates() {
        assert_eq!(utc(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(utc(951_782_400), "2000-02-29 00:00:00 UTC");
        assert_eq!(utc(1_796_121_723), "2026-12-01 10:42:03 UTC");
    }

    #[test]
    fn the_copied_text_leaves_out_what_is_missing() {
        assert_eq!(Note::warning("Low disk").copy_text(), "Low disk");
        assert_eq!(
            Note::error("Not saved")
                .reason(" ")
                .details("io: full\n")
                .copy_text(),
            "Not saved\n\n---\nio: full"
        );
    }

    #[test]
    fn a_notice_gives_its_note() {
        use egui_pop_model::notice::Notice;
        let n = Notice::warning("Backup late")
            .reason("The NAS was off.")
            .details("ssh: timeout")
            .at_ms(1_796_121_723_456)
            .action("backup.run", "Back up now")
            .id("n7");
        let note = Note::from_notice(&n);
        assert_eq!(note.severity, Severity::Warning);
        assert_eq!(note.headline, "Backup late");
        assert_eq!(note.hint, None);
        assert_eq!(note.time.as_deref(), Some("2026-12-01 10:42:03 UTC"));
        assert_eq!(note.actions, ["Back up now"]);
        assert!(note.id_salt.is_some());
        assert_eq!(Note::from_notice(&Notice::info("Hi")).time, None);
    }

    #[test]
    fn tones_say_a_severity_or_none() {
        assert_eq!(Severity::of_tone(Tone::Danger), Some(Severity::Error));
        assert_eq!(Severity::of_tone(Tone::Accent), None);
        assert_eq!(Severity::Error.role(), Role::Alert);
        assert_eq!(Severity::Success.role(), Role::Status);
    }
}
