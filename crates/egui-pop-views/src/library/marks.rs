//! An image's marks: a rating (0 to 5 stars), colour labels and a pick
//! or reject flag; the widgets editing them; the culling keys.
//!
//! The application owns the values: each widget takes the current one
//! and says what the user asked for ([`MarkResponse::changed`]); the
//! application applies it to its data (or not), and passes the new
//! value at the next pass.
//!
//! ```
//! use egui_pop_views::library::marks::{ColorLabels, FlagToggle, Flag, Labels, RatingStars};
//!
//! struct Photo { rating: u8, labels: Labels, flag: Flag }
//!
//! fn ui(ui: &mut egui::Ui, p: &mut Photo) {
//!     if let Some(r) = RatingStars::new(p.rating).show(ui).changed {
//!         p.rating = r;
//!     }
//!     if let Some(l) = ColorLabels::new(p.labels).show(ui).changed {
//!         p.labels = l;
//!     }
//!     if let Some(f) = FlagToggle::new(p.flag).show(ui).changed {
//!         p.flag = f;
//!     }
//! }
//! ```

use egui::{Key as EKey, Response, Role, Sense, Ui, WidgetInfo, vec2};
use egui_pop_core::kit::{Kit, KitCx, Part, State};
use egui_pop_core::rating;
use egui_pop_core::strings::{StrKey, tr, tr_args};
use egui_pop_core::theme::Tokens;
use egui_pop_core::tooltip::TooltipExt as _;
use serde::{Deserialize, Serialize};

use super::paint::{self, LibraryTokens};
use crate::strings as s;

pub use egui_pop_core::rating::{EmptyStars, MAX_RATING};

/// Picked, rejected, or neither.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Flag {
    #[default]
    None,
    Pick,
    Reject,
}

impl Flag {
    pub const ALL: [Flag; 3] = [Flag::Pick, Flag::Reject, Flag::None];

    /// As in step arguments: `none`, `pick`, `reject`.
    pub fn name(self) -> &'static str {
        match self {
            Flag::None => "none",
            Flag::Pick => "pick",
            Flag::Reject => "reject",
        }
    }

    pub fn parse(text: &str) -> Option<Flag> {
        Flag::ALL.into_iter().find(|f| f.name() == text)
    }

    /// Its name as shown (translated).
    pub fn title(self, ctx: &egui::Context) -> String {
        tr(
            ctx,
            match self {
                Flag::None => &s::UNFLAGGED,
                Flag::Pick => &s::PICK,
                Flag::Reject => &s::REJECT,
            },
        )
    }
}

/// One of the five colour labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorLabel {
    Red,
    Yellow,
    Green,
    Blue,
    Purple,
}

impl ColorLabel {
    pub const ALL: [ColorLabel; 5] = [
        ColorLabel::Red,
        ColorLabel::Yellow,
        ColorLabel::Green,
        ColorLabel::Blue,
        ColorLabel::Purple,
    ];

    /// As in step arguments: `red`, `yellow`, `green`, `blue`, `purple`.
    pub fn name(self) -> &'static str {
        match self {
            ColorLabel::Red => "red",
            ColorLabel::Yellow => "yellow",
            ColorLabel::Green => "green",
            ColorLabel::Blue => "blue",
            ColorLabel::Purple => "purple",
        }
    }

    pub fn parse(text: &str) -> Option<ColorLabel> {
        ColorLabel::ALL.into_iter().find(|l| l.name() == text)
    }

    pub(crate) fn index(self) -> usize {
        self as usize
    }

    fn key(self) -> &'static StrKey {
        match self {
            ColorLabel::Red => &s::RED,
            ColorLabel::Yellow => &s::YELLOW,
            ColorLabel::Green => &s::GREEN,
            ColorLabel::Blue => &s::BLUE,
            ColorLabel::Purple => &s::PURPLE,
        }
    }

    /// Its name as shown (translated): "Red".
    pub fn title(self, ctx: &egui::Context) -> String {
        tr(ctx, self.key())
    }
}

/// A set of colour labels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Labels(u8);

impl Labels {
    pub const NONE: Labels = Labels(0);

    pub fn has(self, label: ColorLabel) -> bool {
        self.0 & (1 << label.index()) != 0
    }

    /// With `label` on or off.
    #[must_use]
    pub fn with(self, label: ColorLabel, on: bool) -> Labels {
        let bit = 1 << label.index();
        Labels(if on { self.0 | bit } else { self.0 & !bit })
    }

    #[must_use]
    pub fn toggled(self, label: ColorLabel) -> Labels {
        self.with(label, !self.has(label))
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The labels set, red first.
    pub fn iter(self) -> impl Iterator<Item = ColorLabel> {
        ColorLabel::ALL.into_iter().filter(move |l| self.has(*l))
    }
}

impl FromIterator<ColorLabel> for Labels {
    fn from_iter<T: IntoIterator<Item = ColorLabel>>(iter: T) -> Self {
        iter.into_iter().fold(Labels::NONE, |l, c| l.with(c, true))
    }
}

/// An image's marks, as the application gives them to the grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Marks {
    /// 0 (none) to [`MAX_RATING`].
    pub rating: u8,
    pub labels: Labels,
    pub flag: Flag,
}

/// What a culling key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CullAction {
    /// Sets the rating (0 clears it).
    Rate(u8),
    /// Sets the flag.
    Flag(Flag),
    /// Toggles a colour label.
    Label(ColorLabel),
    /// Expands or collapses the stack under the cursor.
    ToggleStack,
    /// Larger or smaller thumbnails (the grid only).
    ZoomIn,
    ZoomOut,
}

/// The keys a focused grid or filmstrip reads for marks, and whether
/// marking moves to the next image (auto-advance).
///
/// Keys go through the key dispatcher first: a key the application
/// binds to a command never reaches the view.
#[derive(Clone, Debug, PartialEq)]
pub struct CullKeymap {
    pub bindings: Vec<(EKey, CullAction)>,
    /// After a rating, a flag or a label, the cursor moves to the next
    /// image (Lightroom's Caps Lock mode).
    pub auto_advance: bool,
}

impl Default for CullKeymap {
    fn default() -> Self {
        CullKeymap::lightroom()
    }
}

impl CullKeymap {
    /// The culling keys of Lightroom Classic, which Capture One's
    /// culling also uses for ratings: 0 to 5 rate, P picks, X rejects,
    /// U unflags, 6 to 9 toggle red, yellow, green and blue; S expands
    /// or collapses a stack, + and - change the thumbnails' size.
    pub fn lightroom() -> CullKeymap {
        use CullAction as A;
        CullKeymap {
            bindings: vec![
                (EKey::Num0, A::Rate(0)),
                (EKey::Num1, A::Rate(1)),
                (EKey::Num2, A::Rate(2)),
                (EKey::Num3, A::Rate(3)),
                (EKey::Num4, A::Rate(4)),
                (EKey::Num5, A::Rate(5)),
                (EKey::P, A::Flag(Flag::Pick)),
                (EKey::X, A::Flag(Flag::Reject)),
                (EKey::U, A::Flag(Flag::None)),
                (EKey::Num6, A::Label(ColorLabel::Red)),
                (EKey::Num7, A::Label(ColorLabel::Yellow)),
                (EKey::Num8, A::Label(ColorLabel::Green)),
                (EKey::Num9, A::Label(ColorLabel::Blue)),
                (EKey::S, A::ToggleStack),
                (EKey::Plus, A::ZoomIn),
                (EKey::Equals, A::ZoomIn),
                (EKey::Minus, A::ZoomOut),
            ],
            auto_advance: false,
        }
    }

    /// No culling keys (navigation and selection keys only).
    pub fn none() -> CullKeymap {
        CullKeymap {
            bindings: Vec::new(),
            auto_advance: false,
        }
    }

    #[must_use]
    pub fn auto_advance(mut self, on: bool) -> CullKeymap {
        self.auto_advance = on;
        self
    }

    /// Binds a key (replacing its binding).
    #[must_use]
    pub fn bind(mut self, key: EKey, action: CullAction) -> CullKeymap {
        self.bindings.retain(|(k, _)| *k != key);
        self.bindings.push((key, action));
        self
    }

    /// What `key` does.
    pub fn action(&self, key: EKey) -> Option<CullAction> {
        self.bindings
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, a)| *a)
    }
}

/// What a mark widget returns: its response and the value the user
/// asked for.
#[derive(Debug)]
pub struct MarkResponse<T> {
    pub response: Response,
    pub changed: Option<T>,
}

/// Five stars: a click on a star gives that rating (on the current one,
/// none); focused, 0 to 5 set it, arrows step it, Home and End go to
/// the ends. A slider for assistive technologies. Under the pointer, the
/// stars up to it preview the value a click gives and the current value
/// stays as a ghost; each star's tooltip says what a click does.
///
/// The shared widget is [`egui_pop_core::rating::RatingStars`] (the
/// grid's stars, the file dialog's preview and a table's column use it
/// too); this one returns a [`MarkResponse`] like the other marks.
#[derive(Clone, Debug)]
#[must_use = "show it with `show`"]
pub struct RatingStars {
    inner: rating::RatingStars,
}

impl RatingStars {
    pub fn new(value: u8) -> RatingStars {
        RatingStars {
            inner: rating::RatingStars::new(value),
        }
    }

    /// Its accessible name ("Rating" by default).
    pub fn label(mut self, label: impl Into<String>) -> RatingStars {
        self.inner = self.inner.label(label);
        self
    }

    /// One star's size in points (default: the inline icon size).
    pub fn size(mut self, size: f32) -> RatingStars {
        self.inner = self.inner.size(size);
        self
    }

    /// Shown, not edited ([`rating::RatingStars::read_only`]).
    pub fn read_only(mut self, read_only: bool) -> RatingStars {
        self.inner = self.inner.read_only(read_only);
        self
    }

    /// When empty stars show ([`EmptyStars::Always`] by default).
    pub fn empty(mut self, empty: EmptyStars) -> RatingStars {
        self.inner = self.inner.empty(empty);
        self
    }

    pub fn show(self, ui: &mut Ui) -> MarkResponse<u8> {
        let out = self.inner.show(ui);
        MarkResponse {
            response: out.response,
            changed: out.changed,
        }
    }
}

/// A toggle button per colour label, each drawn in its colour (in the
/// [`LabelStyle`](super::LabelStyle) in force). Each button's tooltip
/// says what it is ("Red label"), with its key when given
/// ([`ColorLabels::keys`]: "Red label (6)"), or the application's own
/// text ([`ColorLabels::tooltip`]).
#[derive(Clone, Debug)]
#[must_use = "show it with `show`"]
pub struct ColorLabels {
    value: Labels,
    size: Option<f32>,
    keys: Option<CullKeymap>,
    tips: Vec<(ColorLabel, String)>,
}

impl ColorLabels {
    pub fn new(value: Labels) -> ColorLabels {
        ColorLabels {
            value,
            size: None,
            keys: None,
            tips: Vec::new(),
        }
    }

    /// One button's size in points.
    pub fn size(mut self, size: f32) -> ColorLabels {
        self.size = Some(size);
        self
    }

    /// Names in each tooltip the key `keys` binds to toggling that label.
    pub fn keys(mut self, keys: &CullKeymap) -> ColorLabels {
        self.keys = Some(keys.clone());
        self
    }

    /// `label`'s tooltip, instead of its name (and key).
    pub fn tooltip(mut self, label: ColorLabel, text: impl Into<String>) -> ColorLabels {
        self.tips.retain(|(l, _)| *l != label);
        self.tips.push((label, text.into()));
        self
    }

    pub fn show(self, ui: &mut Ui) -> MarkResponse<Labels> {
        let t = Tokens::of(ui.ctx());
        let lt = LibraryTokens::of(ui.ctx());
        let side = self.size.unwrap_or(t.size.control_height);
        let mut changed = None;
        let inner = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = t.space.xs;
            for label in ColorLabel::ALL {
                let on = self.value.has(label);
                let r = toggle(ui, side, on, |painter, rect| {
                    let color = lt.label(label);
                    let color = if on {
                        color
                    } else {
                        color.gamma_multiply(0.45)
                    };
                    paint::label(painter, label, rect.center(), rect.height() * 0.28, color);
                });
                let name = tr_args(
                    ui.ctx(),
                    &s::LABEL_TOGGLE,
                    &[("label", &label.title(ui.ctx()))],
                );
                let tip = tip_text(
                    ui.ctx(),
                    &name,
                    &self.tips,
                    label,
                    self.keys.as_ref(),
                    CullAction::Label(label),
                );
                r.widget_info(move || WidgetInfo::selected(Role::CheckBox, true, on, &name));
                let r = r.tip(tip);
                if r.clicked() {
                    changed = Some(self.value.toggled(label));
                }
            }
        });
        MarkResponse {
            response: inner.response,
            changed,
        }
    }
}

/// Two toggle buttons: pick and reject (a click on the one set unflags).
/// Each button's tooltip says what it is ("Pick"), with its key when
/// given ([`FlagToggle::keys`]: "Pick (P)"), or the application's own
/// text ([`FlagToggle::tooltip`]).
#[derive(Clone, Debug)]
#[must_use = "show it with `show`"]
pub struct FlagToggle {
    value: Flag,
    size: Option<f32>,
    keys: Option<CullKeymap>,
    tips: Vec<(Flag, String)>,
}

impl FlagToggle {
    pub fn new(value: Flag) -> FlagToggle {
        FlagToggle {
            value,
            size: None,
            keys: None,
            tips: Vec::new(),
        }
    }

    /// One button's size in points.
    pub fn size(mut self, size: f32) -> FlagToggle {
        self.size = Some(size);
        self
    }

    /// Names in each tooltip the key `keys` binds to that flag.
    pub fn keys(mut self, keys: &CullKeymap) -> FlagToggle {
        self.keys = Some(keys.clone());
        self
    }

    /// `flag`'s button tooltip (`Flag::Pick` or `Flag::Reject`), instead
    /// of its name (and key).
    pub fn tooltip(mut self, flag: Flag, text: impl Into<String>) -> FlagToggle {
        self.tips.retain(|(f, _)| *f != flag);
        self.tips.push((flag, text.into()));
        self
    }

    pub fn show(self, ui: &mut Ui) -> MarkResponse<Flag> {
        let t = Tokens::of(ui.ctx());
        let lt = LibraryTokens::of(ui.ctx());
        let side = self.size.unwrap_or(t.size.control_height);
        let mut changed = None;
        let inner = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = t.space.xs;
            for flag in [Flag::Pick, Flag::Reject] {
                let on = self.value == flag;
                let r = toggle(ui, side, on, |painter, rect| {
                    let icon = rect.shrink(rect.width() * 0.22);
                    match flag {
                        Flag::Pick => {
                            paint::flag(painter, icon, if on { lt.pick } else { lt.star_empty })
                        }
                        _ => {
                            paint::cross(painter, icon, if on { lt.reject } else { lt.star_empty })
                        }
                    }
                });
                let name = flag.title(ui.ctx());
                let tip = tip_text(
                    ui.ctx(),
                    &name,
                    &self.tips,
                    flag,
                    self.keys.as_ref(),
                    CullAction::Flag(flag),
                );
                r.widget_info(move || WidgetInfo::selected(Role::CheckBox, true, on, &name));
                let r = r.tip(tip);
                if r.clicked() {
                    changed = Some(if on { Flag::None } else { flag });
                }
            }
        });
        MarkResponse {
            response: inner.response,
            changed,
        }
    }
}

/// A mark button's tooltip: the application's text for `which`, else
/// its name, with the first key `keys` binds to `action`.
fn tip_text<T: PartialEq>(
    ctx: &egui::Context,
    name: &str,
    tips: &[(T, String)],
    which: T,
    keys: Option<&CullKeymap>,
    action: CullAction,
) -> String {
    if let Some((_, text)) = tips.iter().find(|(w, _)| *w == which) {
        return text.clone();
    }
    let key = keys.and_then(|k| {
        k.bindings
            .iter()
            .find(|(_, a)| *a == action)
            .map(|(key, _)| key.symbol_or_name())
    });
    match key {
        Some(key) => tr_args(ctx, &s::MARK_WITH_KEY, &[("mark", name), ("key", key)]),
        None => name.to_string(),
    }
}

/// A square toggle button (the kit's `mark-toggle`), its mark drawn by
/// `paint`.
fn toggle(
    ui: &mut Ui,
    side: f32,
    on: bool,
    paint: impl FnOnce(&egui::Painter, egui::Rect),
) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(side, side), Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        // On wins over the pointer: its fill stays under it.
        let state = State::REST
            .with(State::SELECTED, on)
            .with(State::HOVER, r.hovered() && !on)
            .with(State::FOCUS, egui_pop_core::focus::shows_ring(&r));
        if r.has_focus() {
            egui_pop_core::focus::own_ring(ui.ctx(), r.id);
        }
        Kit::of(ui.ctx()).mark_toggle.paint(
            &KitCx {
                painter,
                ppp: ui.ctx().pixels_per_point(),
            },
            &Part {
                rect,
                room: rect,
                state,
                label: None,
            },
        );
        paint(painter, rect);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_toggle_and_names_round_trip() {
        let l = Labels::NONE
            .toggled(ColorLabel::Red)
            .toggled(ColorLabel::Blue);
        assert_eq!(
            l.iter().collect::<Vec<_>>(),
            [ColorLabel::Red, ColorLabel::Blue]
        );
        assert!(l.toggled(ColorLabel::Red).has(ColorLabel::Blue));
        assert!(!l.toggled(ColorLabel::Red).has(ColorLabel::Red));
        for c in ColorLabel::ALL {
            assert_eq!(ColorLabel::parse(c.name()), Some(c));
        }
        for f in Flag::ALL {
            assert_eq!(Flag::parse(f.name()), Some(f));
        }
    }

    #[test]
    fn the_lightroom_keys_rate_flag_and_label() {
        let k = CullKeymap::lightroom();
        assert_eq!(k.action(EKey::Num3), Some(CullAction::Rate(3)));
        assert_eq!(k.action(EKey::X), Some(CullAction::Flag(Flag::Reject)));
        assert_eq!(
            k.action(EKey::Num8),
            Some(CullAction::Label(ColorLabel::Green))
        );
        assert_eq!(k.action(EKey::Q), None);
        let k = k.bind(EKey::Num9, CullAction::Label(ColorLabel::Purple));
        assert_eq!(
            k.action(EKey::Num9),
            Some(CullAction::Label(ColorLabel::Purple))
        );
    }
}
