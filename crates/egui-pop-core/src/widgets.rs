//! egui's small widgets drawn through the kit (`docs/kit.md`): a
//! checkbox, a radio button, a selectable row, a toggle chip, and the
//! arrow of a combo box; and an on/off [`Switch`], which egui lacks.
//!
//! Each keeps egui's layout (egui's atoms, sizes and spacing), its
//! interaction and what it tells assistive technology; the kit paints
//! the box (the `checkbox`, `radio`, `selectable-row`, `toggle-chip` and
//! `combo-arrow` components) and the marks are glyph roles (`check`,
//! `indeterminate`, `radio`, `dropdown`). A role's default icon is drawn
//! with egui's own geometry, so the default kit looks like egui; a kit
//! naming another icon gets that icon. They replace egui's own:
//!
//! | egui | egui-pop |
//! |---|---|
//! | `ui.checkbox(&mut on, text)` | [`checkbox`]`(ui, &mut on, text)`, or [`Checkbox`] |
//! | `ui.radio(on, text)` | [`radio`]`(ui, on, text)`, or [`RadioButton`] |
//! | `ui.radio_value(&mut v, x, text)` | [`radio_value`]`(ui, &mut v, x, text)` |
//! | `ui.selectable_label(on, text)` | [`selectable_label`]`(ui, on, text)`, or [`SelectableRow`] |
//! | `ui.selectable_value(&mut v, x, text)` | [`selectable_value`]`(ui, &mut v, x, text)` |
//! | `ComboBox::from_id_salt(id)` | [`combo_box`]`(id)` |
//! | `ComboBox::new(id, label)` | [`combo_box_labelled`]`(id, label)` |
//! | a selectable label used as a toggle | [`ToggleChip`] |
//! | a checkbox drawn as a switch (egui's demo `toggle_switch`) | [`switch`]`(ui, &mut on, text)`, or [`Switch`] |
//!
//! [`Splitter`] has no counterpart in egui, whose panels keep their
//! resize lines to themselves and out of the keyboard's reach.
//! [`SortHeader`], a column's header, has none either. Nor has
//! [`Segmented`], a row of exclusive options (a view's modes, a tab strip),
//! which replaces a row of `selectable_value` buttons.
//!
//! A combo box's own box stays egui's: it follows `button` through
//! egui's `Visuals` (`theme::visuals_with`); only its arrow is the kit's.

use egui::{
    AsIdSalt, Atom, Atoms, Color32, ComboBox, Frame, Id, IdSalt, IntoAtoms, Margin, NumExt as _,
    Rect, Response, Role, Sense, Shape, Stroke, Ui, Vec2, Widget, WidgetAtom, WidgetInfo,
    WidgetText, epaint, pos2, style::WidgetVisuals, vec2,
};

use crate::icon::Icon;
use crate::kit::{Component, Glyph, Kit, KitCx, Part, State};

pub use crate::segmented::{SegmentOption, SegmentOverflow, Segmented, segment_fit, segment_step};

/// The colour of a part's label and mark: egui's override when the style
/// sets one, else the state's `text`.
fn text_color(ui: &Ui, component: &Component, state: State) -> Color32 {
    ui.visuals()
        .override_text_color
        .unwrap_or(component.style(state).text)
}

/// Paints a component's box over `rect` in `state`.
fn paint_box(ui: &Ui, component: &Component, rect: Rect, state: State) {
    component.paint(
        &KitCx {
            painter: ui.painter(),
            ppp: ui.ctx().pixels_per_point(),
        },
        &Part {
            rect,
            room: rect,
            state,
            label: None,
        },
    );
}

/// The state egui's response shows, with `SELECTED` when `on` and
/// `DISABLED` in a disabled `ui`.
fn state_of(ui: &Ui, r: &Response, on: bool) -> State {
    State::from_response(r)
        .with(State::SELECTED, on)
        .with(State::DISABLED, !ui.is_enabled())
}

/// A checkbox: its box is the kit's `checkbox` component (`selected`
/// while checked), its mark the `check` glyph (`indeterminate` when so
/// shown), in the state's `text`, its label in the `text` of the same
/// state unchecked. egui's
/// [`egui::Checkbox`], drawn through the kit.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Checkbox<'a> {
    checked: &'a mut bool,
    atoms: Atoms<'a>,
    indeterminate: bool,
}

impl std::fmt::Debug for Checkbox<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Checkbox")
            .field("checked", &self.checked)
            .field("indeterminate", &self.indeterminate)
            .finish_non_exhaustive()
    }
}

impl<'a> Checkbox<'a> {
    pub fn new(checked: &'a mut bool, atoms: impl IntoAtoms<'a>) -> Self {
        Checkbox {
            checked,
            atoms: atoms.into_atoms(),
            indeterminate: false,
        }
    }

    /// A checkbox without a label (name it for assistive technology).
    pub fn without_text(checked: &'a mut bool) -> Self {
        Self::new(checked, ())
    }

    /// Shows the `indeterminate` mark (neither checked nor unchecked); a
    /// click still toggles the value.
    #[inline]
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }
}

impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Checkbox {
            checked,
            atoms,
            indeterminate,
        } = self;
        let kit = Kit::of(ui.ctx());
        let mut toggle = Toggle::allocate(ui, &kit.checkbox, atoms, "egui_pop::checkbox", 1.0);
        if toggle.response().clicked() {
            *checked = !*checked;
            toggle.response_mut().mark_changed();
        }
        let (on, text) = (*checked, toggle.text.clone());
        toggle.response().widget_info(|| {
            let name = text.as_deref().unwrap_or("");
            if indeterminate {
                WidgetInfo::labeled(Role::CheckBox, ui.is_enabled(), name)
            } else {
                WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), on, name)
            }
        });
        let mark = if indeterminate {
            Some(Glyph::Indeterminate)
        } else {
            on.then_some(Glyph::Check)
        };
        toggle.paint(ui, &kit, &kit.checkbox, on, mark, 0.0)
    }
}

/// A radio button: its circle is the kit's `radio` component (`selected`
/// while chosen), its mark the `radio` glyph in the state's `text`, its
/// label in the `text` of the same state unchosen. egui's [`egui::RadioButton`], drawn through the
/// kit.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct RadioButton<'a> {
    checked: bool,
    atoms: Atoms<'a>,
}

impl std::fmt::Debug for RadioButton<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RadioButton")
            .field("checked", &self.checked)
            .finish_non_exhaustive()
    }
}

impl<'a> RadioButton<'a> {
    pub fn new(checked: bool, atoms: impl IntoAtoms<'a>) -> Self {
        RadioButton {
            checked,
            atoms: atoms.into_atoms(),
        }
    }
}

impl Widget for RadioButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let RadioButton { checked, atoms } = self;
        let kit = Kit::of(ui.ctx());
        let toggle = Toggle::allocate(ui, &kit.radio, atoms, "egui_pop::radio_button", 1.0);
        let text = toggle.text.clone();
        toggle.response().widget_info(|| {
            WidgetInfo::selected(
                Role::RadioButton,
                ui.is_enabled(),
                checked,
                text.as_deref().unwrap_or(""),
            )
        });
        // egui's circle grows by its `expansion` under the pointer.
        let expansion = ui.style().interact(toggle.response()).expansion;
        toggle.paint(
            ui,
            &kit,
            &kit.radio,
            checked,
            checked.then_some(Glyph::Radio),
            expansion,
        )
    }
}

/// A checkbox or a radio button laid out as egui lays them out: a square
/// of the box's side (`width`, else egui's icon width) before the label,
/// at least egui's interaction height. A switch's track is `ratio` sides
/// wide.
struct Toggle<'a> {
    prepared: egui::AllocatedWidgetAtom<'a>,
    rect_id: IdSalt,
    side: f32,
    ratio: f32,
    text: Option<String>,
}

impl<'a> Toggle<'a> {
    fn allocate(
        ui: &mut Ui,
        component: &Component,
        mut atoms: Atoms<'a>,
        id: &str,
        ratio: f32,
    ) -> Self {
        let side = if component.data.width > 0.0 {
            component.data.width
        } else {
            ui.spacing().icon_width
        };
        let mut min_size = Vec2::splat(ui.spacing().interact_size.y);
        min_size.y = min_size.y.at_least(side);
        // Centred on the line: the icon is as tall as the line.
        let mut icon_size = vec2(side * ratio, side);
        icon_size.y = icon_size.y.at_least(min_size.y);
        let rect_id = IdSalt::new(id);
        atoms.push_left(Atom::custom(rect_id, icon_size));
        let text = atoms.text().map(String::from);
        let prepared = WidgetAtom::new(atoms)
            .sense(Sense::click())
            .min_size(min_size)
            .allocate(ui);
        Toggle {
            prepared,
            rect_id,
            side,
            ratio,
            text,
        }
    }

    fn response(&self) -> &Response {
        &self.prepared.response
    }

    fn response_mut(&mut self) -> &mut Response {
        &mut self.prepared.response
    }

    /// Paints the label, the box (grown by `expansion`) and the mark.
    fn paint(
        self,
        ui: &Ui,
        kit: &Kit,
        component: &Component,
        on: bool,
        mark: Option<Glyph>,
        expansion: f32,
    ) -> Response {
        self.paint_with(ui, component, on, |big, state, color| {
            paint_box(ui, component, big.expand(expansion), state);
            if let Some(mark) = mark {
                paint_mark(ui, kit, mark, big, color);
            }
        })
    }

    /// Paints the label, then hands the box's rectangle (`ratio` sides
    /// wide, a side high, centred on the line), the state and the mark's
    /// colour to `icon`.
    fn paint_with(
        mut self,
        ui: &Ui,
        component: &Component,
        on: bool,
        icon: impl FnOnce(Rect, State, Color32),
    ) -> Response {
        if !ui.is_rect_visible(self.prepared.response.rect) {
            return self.prepared.response;
        }
        let state = state_of(ui, &self.prepared.response, on);
        let color = text_color(ui, component, state);
        // The label beside the box does not change when checked: a kit
        // filling a checked box keeps its label readable.
        let label = text_color(ui, component, state_of(ui, self.response(), false));
        self.prepared.fallback_text_color = label;
        let (side, ratio, rect_id) = (self.side, self.ratio, self.rect_id);
        let r = self.prepared.paint(ui);
        if let Some(rect) = r.rect(rect_id) {
            let big = Rect::from_min_size(
                pos2(rect.left(), rect.center().y - side / 2.0),
                vec2(side * ratio, side),
            );
            icon(big, state, color);
        }
        r.response
    }
}

/// Paints a toggle's mark in its box `big`: the role's icon, or, for the
/// role's default icon, egui's own mark (a check line, a dash, a dot).
fn paint_mark(ui: &Ui, kit: &Kit, mark: Glyph, big: Rect, color: Color32) {
    let icon = kit.glyph(mark);
    let small = Rect::from_center_size(big.center(), Vec2::splat(ui.spacing().icon_width_inner));
    let stroke = Stroke::new(ui.visuals().widgets.inactive.fg_stroke.width, color);
    let painter = ui.painter();
    if icon != mark.default_icon() {
        // A kit's own icon fills most of the box.
        let side = (big.width() * 0.8).round();
        icon.paint(
            painter,
            Rect::from_center_size(big.center(), Vec2::splat(side)),
            color,
        );
        return;
    }
    match mark {
        Glyph::Check => {
            painter.add(Shape::line(
                vec![
                    pos2(small.left(), small.center().y),
                    pos2(small.center().x, small.bottom()),
                    pos2(small.right(), small.top()),
                ],
                stroke,
            ));
        }
        Glyph::Indeterminate => {
            painter.add(Shape::hline(small.x_range(), small.center().y, stroke));
        }
        Glyph::Radio => {
            painter.add(epaint::CircleShape {
                center: small.center(),
                radius: small.width() / 3.0,
                fill: color,
                stroke: Stroke::NONE,
            });
        }
        _ => icon.paint(painter, small, color),
    }
}

/// A checkbox ([`Checkbox`]): `ui.checkbox`, drawn through the kit.
///
/// Need (input): a checkbox.
pub fn checkbox<'a>(ui: &mut Ui, checked: &'a mut bool, atoms: impl IntoAtoms<'a>) -> Response {
    ui.add(Checkbox::new(checked, atoms))
}

/// A radio button ([`RadioButton`]): `ui.radio`, drawn through the kit.
pub fn radio<'a>(ui: &mut Ui, checked: bool, atoms: impl IntoAtoms<'a>) -> Response {
    ui.add(RadioButton::new(checked, atoms))
}

/// A radio button setting `current` to `alternative` when clicked:
/// `ui.radio_value`, drawn through the kit.
///
/// Need (input): one choice among a few (radio buttons).
pub fn radio_value<'a, V: PartialEq>(
    ui: &mut Ui,
    current: &mut V,
    alternative: V,
    atoms: impl IntoAtoms<'a>,
) -> Response {
    let mut r = radio(ui, *current == alternative, atoms);
    if r.clicked() && *current != alternative {
        *current = alternative;
        r.mark_changed();
    }
    r
}

/// How many of its box's sides a switch's track is wide.
const SWITCH_RATIO: f32 = 1.8;

/// An on/off switch: a track (the kit's `switch` component, `selected`
/// while on) and a round thumb, at the track's start while off and at its
/// end while on, in the state's `text`; its label after it, in the `text`
/// of the same state off. Laid out as a checkbox is (egui's interaction
/// height, the box's side as the track's height), clicked, or pressed
/// with Space or Enter when focused, to toggle. A switch to assistive
/// technology (AccessKit's `Switch` role, toggled while on), named by its
/// label or by [`Switch::name`]. The thumb moves at once: no animation to
/// wait for, none to turn off for reduced motion.
///
/// For a setting that takes effect at once (a feature on or off); a
/// choice confirmed later is a [`Checkbox`].
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
///
/// Need (input): an on/off switch (a toggle with a track and a thumb).
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Switch<'a> {
    on: &'a mut bool,
    atoms: Atoms<'a>,
    name: Option<String>,
}

impl std::fmt::Debug for Switch<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Switch")
            .field("on", &self.on)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl<'a> Switch<'a> {
    /// A switch toggling `on`, labelled by `atoms`.
    pub fn new(on: &'a mut bool, atoms: impl IntoAtoms<'a>) -> Self {
        Switch {
            on,
            atoms: atoms.into_atoms(),
            name: None,
        }
    }

    /// A switch without a label: give it a [`name`](Self::name).
    pub fn without_text(on: &'a mut bool) -> Self {
        Self::new(on, ())
    }

    /// Its name for assistive technology, when it has no label or its
    /// label says too little.
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Switch { on, atoms, name } = self;
        let kit = Kit::of(ui.ctx());
        let mut toggle = Toggle::allocate(ui, &kit.switch, atoms, "egui_pop::switch", SWITCH_RATIO);
        if toggle.response().clicked() {
            *on = !*on;
            toggle.response_mut().mark_changed();
        }
        let value = *on;
        let name = name.or_else(|| toggle.text.clone()).unwrap_or_default();
        toggle
            .response()
            .widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), value, &name));
        let component = &kit.switch;
        toggle.paint_with(ui, component, value, |track, state, color| {
            paint_box(ui, component, track, state);
            let half = track.height() / 2.0;
            let x = if value {
                track.right() - half
            } else {
                track.left() + half
            };
            // The thumb leaves a third of the track's half height around it.
            ui.painter()
                .circle_filled(pos2(x, track.center().y), half * 2.0 / 3.0, color);
        })
    }
}

/// A switch ([`Switch`]): an on/off toggle with a track and a thumb.
pub fn switch<'a>(ui: &mut Ui, on: &'a mut bool, atoms: impl IntoAtoms<'a>) -> Response {
    ui.add(Switch::new(on, atoms))
}

/// A row picked from a short list: its box is the kit's `selectable-row`
/// component, `selected` for the chosen one (never `hover` then, so the
/// choice stays visible under the pointer), its label in the state's
/// `text`. egui's `ui.selectable_label` (a selectable [`egui::Button`]),
/// drawn through the kit, with egui's padding and height.
///
/// Need (data): a row picked from a short list.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct SelectableRow<'a> {
    selected: bool,
    atoms: Atoms<'a>,
    toggle: bool,
    glyph: Option<Icon>,
    wrap: bool,
    name: Option<String>,
}

impl std::fmt::Debug for SelectableRow<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SelectableRow")
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

impl<'a> SelectableRow<'a> {
    pub fn new(selected: bool, atoms: impl IntoAtoms<'a>) -> Self {
        SelectableRow {
            selected,
            atoms: atoms.into_atoms(),
            toggle: false,
            glyph: None,
            wrap: false,
            name: None,
        }
    }

    /// Its name for assistive technology, when its atoms say more than
    /// its name: the cells of a row with columns.
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Keeps the row's size in every state: what every row does now, its
    /// layout never depending on its state.
    #[deprecated(note = "every row keeps its size in every state; drop the call")]
    #[inline]
    pub fn steady(self) -> Self {
        self
    }

    /// Wraps its text at the available width.
    #[inline]
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }
}

impl Widget for SelectableRow<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let kit = Kit::of(ui.ctx());
        let name = self.name.take();
        row_ui(ui, &kit.selectable_row, self, name)
    }
}

/// A small toggle showing a short text or a glyph, on while `selected`:
/// its box is the kit's `toggle-chip` component (based on
/// `selectable-row`), its text or glyph in the state's `text`. It is a
/// checkbox for assistive technology, named by [`ToggleChip::name`]
/// (else its text). The find bar's case, whole word and regular
/// expression options.
///
/// Need (input): a toggle chip, a filter turned on or off.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct ToggleChip<'a> {
    on: &'a mut bool,
    atoms: Atoms<'a>,
    glyph: Option<Icon>,
    name: Option<String>,
}

impl std::fmt::Debug for ToggleChip<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToggleChip")
            .field("on", &self.on)
            .field("glyph", &self.glyph)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl<'a> ToggleChip<'a> {
    /// A chip showing `atoms` (a short text), toggling `on` when clicked.
    pub fn new(on: &'a mut bool, atoms: impl IntoAtoms<'a>) -> Self {
        ToggleChip {
            on,
            atoms: atoms.into_atoms(),
            glyph: None,
            name: None,
        }
    }

    /// Draws `icon` centred on the chip, over its text (a blank text of
    /// the width wanted, such as one monospace space, sizes it).
    #[inline]
    pub fn glyph(mut self, icon: Icon) -> Self {
        self.glyph = Some(icon);
        self
    }

    /// Its name for assistive technology, when its text says too little.
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

impl Widget for ToggleChip<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let ToggleChip {
            on,
            atoms,
            glyph,
            name,
        } = self;
        let kit = Kit::of(ui.ctx());
        let row = SelectableRow {
            selected: *on,
            atoms,
            toggle: true,
            glyph,
            wrap: false,
            name: None,
        };
        let mut r = row_ui(ui, &kit.toggle_chip, row, name);
        if r.clicked() {
            *on = !*on;
            r.mark_changed();
        }
        r
    }
}

/// Lays a selectable row out as egui lays out a framed button (egui's
/// button padding, at least the room of the component's widest border,
/// and at least egui's interaction height), the same in every state, then
/// paints its box, its label and its glyph.
fn row_ui(
    ui: &mut Ui,
    component: &Component,
    row: SelectableRow<'_>,
    name: Option<String>,
) -> Response {
    let SelectableRow {
        selected,
        atoms,
        toggle,
        glyph,
        wrap,
        name: _,
    } = row;
    let text = atoms.text().map(String::from);
    // The content's inset never depends on the state: the border of any
    // state is painted inside the padding, which keeps room for the
    // widest one.
    let room = component.border_room(ui.ctx().pixels_per_point());
    let padding = ui.spacing().button_padding.max(Vec2::splat(room));
    let mut prepared = WidgetAtom::new(atoms)
        .sense(Sense::click())
        .fallback_font(
            ui.style()
                .override_font_id
                .clone()
                .unwrap_or_else(|| egui::TextStyle::Body.resolve(ui.style())),
        )
        .frame(Frame::new().inner_margin(Margin::from(padding)))
        .min_size(vec2(0.0, ui.spacing().interact_size.y));
    if wrap {
        prepared = prepared.wrap_mode(egui::TextWrapMode::Wrap);
    }
    let mut prepared = prepared.allocate(ui);
    let r = &prepared.response;
    let name = name.or(text).unwrap_or_default();
    let enabled = ui.is_enabled();
    r.widget_info(|| {
        if toggle {
            WidgetInfo::selected(Role::CheckBox, enabled, selected, &name)
        } else {
            WidgetInfo::selected(Role::Button, enabled, selected, &name)
        }
    });
    if let Some(cursor) = ui.visuals().interact_cursor
        && r.hovered()
    {
        ui.ctx().set_cursor_icon(cursor);
    }
    if !ui.is_rect_visible(r.rect) {
        return prepared.response;
    }
    // The chosen row is never `hover`: the choice stays under the pointer.
    let state = state_of(ui, r, selected);
    let state = if selected {
        State::REST
            .with(State::SELECTED, true)
            .with(State::FOCUS, state.contains(State::FOCUS))
            .with(State::ACTIVE, state.contains(State::ACTIVE))
            .with(State::DISABLED, state.contains(State::DISABLED))
    } else {
        state
    };
    // egui's frame grows by its `expansion` under the pointer.
    let expansion = if state.contains(State::HOVER) || state.contains(State::ACTIVE) {
        ui.style().interact(r).expansion
    } else {
        0.0
    };
    paint_box(ui, component, r.rect.expand(expansion), state);
    let color = text_color(ui, component, state);
    prepared.fallback_text_color = color;
    let rect = prepared.response.rect;
    let r = prepared.paint(ui).response;
    if let Some(icon) = glyph {
        let side = rect.height() * 0.6;
        icon.paint(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(side)),
            color,
        );
    }
    r
}

/// A frameless text button sized for a bar: small text, no box, as wide
/// as its text, egui's hover look (its text brightens under the pointer)
/// and the focus ring when it has the keyboard. A breadcrumb's step, a
/// profile's name in a title bar, a job's line in a status bar: a click
/// target that must not look like a button among the bar's text.
///
/// The text takes egui's `Small` style; a `LayoutJob` (several colours
/// in one line) keeps its own fonts.
///
/// Need (action): a small frameless text button in a bar (a breadcrumb, a name in a title bar).
pub fn bar_text_button(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    ui.add(egui::Button::new(text.into().small()).frame(false))
}

/// A selectable row ([`SelectableRow`]): `ui.selectable_label`, drawn
/// through the kit.
pub fn selectable_label<'a>(ui: &mut Ui, selected: bool, atoms: impl IntoAtoms<'a>) -> Response {
    ui.add(SelectableRow::new(selected, atoms))
}

/// A column's header: its box is the kit's `table-header-cell` component,
/// `selected` while the rows are sorted by it, the direction the kit's
/// `sort-ascending` or `sort-descending` glyph after the title. A button for
/// assistive technology, a label when it does not sort. The data table's and
/// the file picker's.
///
/// Need (data): a sortable column header.
#[derive(Clone, Copy, Debug)]
pub struct SortHeader<'a> {
    /// What it shows.
    pub title: &'a str,
    /// Its name for assistive technology, which says the direction.
    pub name: &'a str,
    /// Whether the rows are sorted by it, and whether downwards.
    pub descending: Option<bool>,
    /// Whether a click sorts.
    pub sortable: bool,
}

impl SortHeader<'_> {
    /// Draws it over `rect`. The caller decides what a click does.
    pub fn show(self, ui: &Ui, kit: &Kit, rect: Rect, id: egui::Id) -> Response {
        self.show_with(ui, kit, rect, id, None)
    }

    /// Draws it over `rect` with `icon` in its title's place (a narrow
    /// column's header): the title is no longer shown but stays its name
    /// for assistive technology, and the sort glyph follows the icon. The
    /// caller gives the icon's tooltip (`Response::on_hover_text`).
    ///
    /// Need (data): a narrow column's header shown as an icon.
    pub fn show_icon(self, ui: &Ui, kit: &Kit, rect: Rect, id: egui::Id, icon: Icon) -> Response {
        self.show_with(ui, kit, rect, id, Some(icon))
    }

    fn show_with(
        self,
        ui: &Ui,
        kit: &Kit,
        rect: Rect,
        id: egui::Id,
        icon: Option<Icon>,
    ) -> Response {
        let sense = if self.sortable {
            Sense::click()
        } else {
            Sense::hover()
        };
        let r = ui.interact(rect, id, sense);
        let kind = if self.sortable {
            Role::Button
        } else {
            Role::Label
        };
        let enabled = ui.is_enabled();
        r.widget_info(|| WidgetInfo::labeled(kind, enabled, self.name));
        let state = State::REST
            .with(State::HOVER, self.sortable && r.hovered())
            .with(
                State::ACTIVE,
                self.sortable && r.is_pointer_button_down_on(),
            )
            .with(State::SELECTED, self.descending.is_some())
            .with(State::DISABLED, !enabled);
        let font = egui::TextStyle::Body.resolve(ui.style());
        let galley = ui
            .painter()
            .layout_no_wrap(self.title.to_owned(), font, Color32::PLACEHOLDER);
        let cell = &kit.table_header_cell;
        let cx = KitCx {
            painter: ui.painter(),
            ppp: ui.ctx().pixels_per_point(),
        };
        let part = Part {
            rect,
            room: rect,
            state,
            label: icon.is_none().then_some(&galley),
        };
        cell.paint_part(&cx, &part);
        // The icon, a square of the text's height, where the title goes.
        let label = match icon {
            Some(icon) => {
                let at = cell.label_rect(&part, Vec2::splat(galley.size().y));
                icon.paint(ui.painter(), at, cell.style(state).text);
                at
            }
            None => cell.label_rect(&part, galley.size()),
        };
        if let Some(descending) = self.descending {
            let glyph = kit.glyph(if descending {
                Glyph::SortDescending
            } else {
                Glyph::SortAscending
            });
            let side = galley.size().y;
            let at = Rect::from_min_size(
                pos2(label.right() + side * 0.25, label.top()),
                Vec2::splat(side),
            );
            glyph.paint(ui.painter(), at, cell.style(state).text);
        }
        r
    }
}

/// A selectable row setting `current` to `value` when clicked:
/// `ui.selectable_value`, drawn through the kit.
pub fn selectable_value<'a, V: PartialEq>(
    ui: &mut Ui,
    current: &mut V,
    value: V,
    atoms: impl IntoAtoms<'a>,
) -> Response {
    let mut r = selectable_label(ui, *current == value, atoms);
    if r.clicked() && *current != value {
        *current = value;
        r.mark_changed();
    }
    r
}

/// egui's [`ComboBox`] with the kit's arrow ([`paint_combo_arrow`]):
/// `ComboBox::from_id_salt`.
pub fn combo_box(id_salt: impl AsIdSalt) -> ComboBox<'static> {
    ComboBox::from_id_salt(id_salt).icon(paint_combo_arrow)
}

/// egui's [`ComboBox`] with a label and the kit's arrow:
/// `ComboBox::new`.
pub fn combo_box_labelled(
    id_salt: impl AsIdSalt,
    label: impl Into<WidgetText>,
) -> ComboBox<'static> {
    ComboBox::new(id_salt, label.into()).icon(paint_combo_arrow)
}

/// Paints a combo box's arrow ([`ComboBox::icon`]): the kit's
/// `combo-arrow` box over `rect`, `selected` while the list is open, then
/// the `dropdown` glyph in its `text` (the default icon with egui's own
/// geometry, a triangle as wide as egui's).
pub fn paint_combo_arrow(ui: &Ui, rect: Rect, visuals: &WidgetVisuals, open: bool) {
    let kit = Kit::of(ui.ctx());
    let arrow = &kit.combo_arrow;
    let w = &ui.visuals().widgets;
    let state = State::REST
        .with(State::SELECTED, open)
        .with(State::ACTIVE, !open && *visuals == w.active)
        .with(State::HOVER, !open && *visuals == w.hovered)
        .with(State::DISABLED, !ui.is_enabled());
    // egui gives the rectangle grown by its `expansion` already.
    paint_box(ui, arrow, rect, state);
    let color = text_color(ui, arrow, state);
    let icon = kit.glyph(Glyph::Dropdown);
    if icon == Glyph::Dropdown.default_icon() {
        let r = Rect::from_center_size(
            rect.center(),
            vec2(rect.width() * 0.7, rect.height() * 0.45),
        );
        ui.painter().add(Shape::convex_polygon(
            vec![r.left_top(), r.right_top(), r.center_bottom()],
            color,
            Stroke::NONE,
        ));
    } else {
        icon.paint(ui.painter(), rect, color);
    }
}

/// The line between two panes side by side, in the room given to it: a
/// width in `value`, changed by a drag, the left and right arrows while
/// it has the keyboard (with Shift, by bigger steps), and given back to
/// its default by a double click or Enter.
///
/// A splitter to assistive technology, with the name given, the width
/// as its value and the range as its limits. Drawn by the kit's
/// `splitter`.
#[derive(Clone, Debug)]
pub struct Splitter<'a> {
    id: Id,
    name: &'a str,
    min: f32,
    max: f32,
    default: f32,
    after: bool,
}

impl<'a> Splitter<'a> {
    /// A splitter named `name`, for the width of the pane before it
    /// (see [`Splitter::after`]), between `min` and `max`.
    pub fn new(id: Id, name: &'a str, min: f32, max: f32, default: f32) -> Self {
        Self {
            id,
            name,
            min,
            max: max.max(min),
            default,
            after: false,
        }
    }

    /// The width is the one of the pane after it: moving it left widens
    /// the pane.
    pub fn after(mut self) -> Self {
        self.after = true;
        self
    }

    /// Lays it out over `rect` and applies what was done to `value`
    /// (kept in whole points). The response says `changed`, and
    /// `dragged` while a drag is going on.
    pub fn show(self, ui: &mut Ui, rect: Rect, value: &mut f32) -> Response {
        let ctx = ui.ctx().clone();
        let mut r = ui.interact(rect, self.id, Sense::click_and_drag());
        let before = *value;
        let sign = if self.after { -1.0 } else { 1.0 };
        // Its double click resets it, a shortcut behind the drag: dragging
        // is still its only action, its cursor shows hovered.
        crate::pointer::drag_cursor(&r, crate::pointer::DragKind::SplitColumns).clicks(false);
        if r.drag_started() {
            ctx.data_mut(|d| d.insert_temp(self.id, before));
        }
        let mut new = before;
        if r.dragged() {
            // From where it was pressed: past a limit and back, the line
            // comes back with the pointer.
            let from = ctx.data(|d| d.get_temp::<f32>(self.id)).unwrap_or(before);
            let by = ctx.input(
                |i| match (i.pointer.latest_pos(), i.pointer.press_origin()) {
                    (Some(now), Some(origin)) => now.x - origin.x,
                    _ => 0.0,
                },
            );
            new = from + sign * by;
        }
        if r.has_focus() {
            ctx.memory_mut(|m| {
                m.set_focus_lock_filter(
                    self.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                )
            });
            let step = crate::theme::Tokens::of(&ctx).space.m;
            ctx.input_mut(|i| {
                for (key, way) in [(egui::Key::ArrowLeft, -1.0), (egui::Key::ArrowRight, 1.0)] {
                    // Shift first: the plain key takes it too.
                    if i.consume_key(egui::Modifiers::SHIFT, key) {
                        new += sign * way * step * 4.0;
                    }
                    if i.consume_key(egui::Modifiers::NONE, key) {
                        new += sign * way * step;
                    }
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
                    new = self.default;
                }
            });
        }
        if r.double_clicked() {
            new = self.default;
        }
        let new = new.clamp(self.min, self.max).round();
        if new != before {
            *value = new;
            r.mark_changed();
            ctx.request_repaint();
        }
        r.widget_info(|| WidgetInfo::labeled(Role::Unknown, true, self.name));
        ctx.accesskit_node_builder(r.id, |node| {
            node.set_role(egui::accesskit::Role::Splitter);
            node.set_orientation(egui::accesskit::Orientation::Vertical);
            node.set_numeric_value(f64::from(*value));
            node.set_min_numeric_value(f64::from(self.min));
            node.set_max_numeric_value(f64::from(self.max));
        });
        let kit = Kit::of(&ctx);
        let line =
            Rect::from_center_size(rect.center(), vec2(kit.splitter.data.width, rect.height()));
        paint_box(ui, &kit.splitter, line, State::from_response(&r));
        r
    }
}
