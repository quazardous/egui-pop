//! The segmented control ([`Segmented`]): a row of exclusive options, one
//! selected, re-exported by [`widgets`](crate::widgets).

use egui::{
    IdSalt, Key, Modifiers, Rect, Response, Role, Sense, TextStyle, TextWrapMode, Ui, Vec2, Widget,
    WidgetInfo, WidgetText, vec2,
};

use crate::icon::{Icon, Size};
use crate::kit::{Glyph, Kit, State};
use crate::strings;
use crate::theme::Tokens;

/// What a [`Segmented`] does with the options that do not fit its row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SegmentOverflow {
    /// The options that do not fit go, from the end, into a "More
    /// choices" button ([`Glyph::More`]) opening them as a menu, as a
    /// toolbar's tools do; the selected option always stays in the row.
    #[default]
    Menu,
    /// The row wraps onto as many lines as it needs.
    Wrap,
    /// The row scrolls sideways.
    Scroll,
}

/// One option of a [`Segmented`]: its value, its label, and an icon of the
/// registry drawn before the label.
#[derive(Clone, Debug, PartialEq)]
pub struct SegmentOption<V> {
    pub value: V,
    pub label: String,
    /// An icon's name in the registry (`phosphor:images`,
    /// `<plugin-id>:<name>`); one that does not resolve draws the
    /// placeholder, and the registry reports it.
    pub icon: Option<String>,
    /// Its tooltip.
    pub tip: Option<String>,
    pub enabled: bool,
}

impl<V> SegmentOption<V> {
    pub fn new(value: V, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
            icon: None,
            tip: None,
            enabled: true,
        }
    }

    /// Draws the registry's icon `name` before the label.
    #[must_use]
    pub fn icon(mut self, name: impl Into<String>) -> Self {
        self.icon = Some(name.into());
        self
    }

    /// Its tooltip.
    #[must_use]
    pub fn tip(mut self, tip: impl Into<String>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Greyed and passed over by the keyboard when not `enabled`.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// A segmented control: a row of exclusive options, one selected (a view's
/// modes, a panel's tabs), as Mantine's `SegmentedControl`, Ant's
/// `Segmented` or libadwaita's `AdwToggleGroup` have it.
///
/// - **For assistive technology** it is a radio group named by
///   [`Segmented::name`], each option a radio button, checked when
///   selected.
/// - **The keyboard**: it is one Tab stop; Left and Right select the
///   option before or after (round from one end to the other), Home and
///   End the first and the last; disabled options are passed over.
/// - **Too narrow a row** goes by [`SegmentOverflow`]: by default the last
///   options fold into a "More choices" menu, the selected one staying in
///   the row; or the row wraps, or scrolls.
/// - **Looks** come from the kit: each option is the `toggle-chip`
///   component (`selected` for the option chosen), its padding egui's
///   button padding, its icon `size.icon.inline` and the gap before its
///   label `space.xs`.
///
/// It replaces a row of `selectable_value` buttons:
///
/// ```
/// use egui_pop_core::widgets::{SegmentOption, Segmented};
///
/// #[derive(Clone, Copy, PartialEq)]
/// enum Scope { Folders, Albums, Keywords }
///
/// fn scopes(ui: &mut egui::Ui, scope: &mut Scope) {
///     let changed = ui
///         .add(
///             Segmented::new("library.scope", scope, [
///                 SegmentOption::new(Scope::Folders, "Folders").icon("phosphor:folder"),
///                 SegmentOption::new(Scope::Albums, "Albums"),
///                 SegmentOption::new(Scope::Keywords, "Keywords"),
///             ])
///             .name("Browse by"),
///         )
///         .changed();
///     let _ = changed;
/// }
/// ```
///
/// Need (input): one mode among a few, as a segmented control or a tab strip.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Segmented<'a, V> {
    salt: IdSalt,
    value: &'a mut V,
    options: Vec<SegmentOption<V>>,
    name: String,
    overflow: SegmentOverflow,
}

impl<V> std::fmt::Debug for Segmented<'_, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Segmented")
            .field("salt", &self.salt)
            .field("options", &self.options.len())
            .field("name", &self.name)
            .field("overflow", &self.overflow)
            .finish_non_exhaustive()
    }
}

impl<'a, V: PartialEq + Clone> Segmented<'a, V> {
    /// A control under `id_salt` (unique in its parent), selecting one of
    /// `options` into `value`.
    pub fn new(
        id_salt: impl egui::AsIdSalt,
        value: &'a mut V,
        options: impl IntoIterator<Item = SegmentOption<V>>,
    ) -> Self {
        Self {
            salt: IdSalt::new(id_salt),
            value,
            options: options.into_iter().collect(),
            name: String::new(),
            overflow: SegmentOverflow::default(),
        }
    }

    /// Its name for assistive technology ("View", "Browse by"): the radio
    /// group's, and its "More choices" button's.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// What it does with the options that do not fit.
    #[must_use]
    pub fn overflow(mut self, overflow: SegmentOverflow) -> Self {
        self.overflow = overflow;
        self
    }
}

/// The option a key asks for, from `at` among `options` (`enabled` each),
/// round from one end to the other; `None` for a key that moves nothing.
///
/// Left and Right step to the enabled option before or after, Home and End
/// to the first and the last enabled.
pub fn segment_step(enabled: &[bool], at: usize, key: Key) -> Option<usize> {
    let n = enabled.len();
    if n == 0 || !enabled.iter().any(|e| *e) {
        return None;
    }
    let to = match key {
        Key::Home => enabled.iter().position(|e| *e)?,
        Key::End => enabled.iter().rposition(|e| *e)?,
        Key::ArrowLeft | Key::ArrowRight => {
            let forward = key == Key::ArrowRight;
            let mut i = at.min(n - 1);
            loop {
                i = if forward {
                    (i + 1) % n
                } else {
                    (i + n - 1) % n
                };
                if enabled[i] || i == at {
                    break i;
                }
            }
        }
        _ => return None,
    };
    (to != at).then_some(to)
}

/// Which options a row of `room` points shows, with `widths` each and a
/// "More" button of `more` points: all when they fit, else those from the
/// start that fit beside the button, `selected` always among them. The rest
/// go into the menu.
pub fn segment_fit(widths: &[f32], more: f32, room: f32, selected: Option<usize>) -> Vec<usize> {
    let total: f32 = widths.iter().sum();
    if total <= room {
        return (0..widths.len()).collect();
    }
    let mut shown = Vec::new();
    let mut used = more;
    for (i, w) in widths.iter().enumerate() {
        if used + w > room {
            break;
        }
        used += w;
        shown.push(i);
    }
    if let Some(sel) = selected
        && sel < widths.len()
        && !shown.contains(&sel)
    {
        while used + widths[sel] > room
            && let Some(last) = shown.pop()
        {
            used -= widths[last];
        }
        shown.push(sel);
    }
    shown
}

/// One option laid out: its label's galley, its icon, its size.
struct Laid {
    galley: std::sync::Arc<egui::Galley>,
    icon: Option<Icon>,
    size: Vec2,
}

impl<V: PartialEq + Clone> Widget for Segmented<'_, V> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Segmented {
            salt,
            value,
            options,
            name,
            overflow,
        } = self;
        let id = ui.make_persistent_id(salt);
        let ctx = ui.ctx().clone();
        let t = Tokens::of(&ctx);
        let kit = Kit::of(&ctx);
        let look = &kit.toggle_chip;
        let room = look.border_room(ctx.pixels_per_point());
        let padding = ui.spacing().button_padding.max(Vec2::splat(room));
        let side = Size::Inline.points(&t);
        let height = ui.spacing().interact_size.y;
        let laid: Vec<Laid> = options
            .iter()
            .map(|o| {
                let galley = WidgetText::from(o.label.as_str()).into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextStyle::Button,
                );
                let icon = o.icon.as_deref().map(|n| {
                    crate::icon::registry::resolve(n, "segmented")
                        .unwrap_or(crate::icon::PLACEHOLDER)
                });
                let icon_w = if icon.is_some() {
                    side + t.space.xs
                } else {
                    0.0
                };
                let size = vec2(
                    2.0 * padding.x + icon_w + galley.size().x,
                    height.max(galley.size().y + 2.0 * padding.y),
                );
                Laid { galley, icon, size }
            })
            .collect();
        let selected = options.iter().position(|o| o.value == *value);
        let seg_id = |i: usize| id.with(("segment", i));
        // A step to an option folded in the menu: its focus is given once
        // it is drawn in the row.
        let pending_id = id.with("pending focus");
        let pending: Option<usize> = ctx.data_mut(|d| d.remove_temp(pending_id));
        let more_w = 2.0 * padding.x + side;
        let shown = match overflow {
            SegmentOverflow::Menu => {
                let widths: Vec<f32> = laid.iter().map(|l| l.size.x).collect();
                segment_fit(&widths, more_w, ui.available_width(), selected)
            }
            _ => (0..options.len()).collect(),
        };
        let mut picked: Option<usize> = None;
        let mut focused: Option<usize> = None;
        let group_name = name.clone();
        let body = |ui: &mut Ui, picked: &mut Option<usize>, focused: &mut Option<usize>| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for &i in &shown {
                let o = &options[i];
                let l = &laid[i];
                let on = selected == Some(i);
                let r = ui
                    .add_enabled_ui(o.enabled, |ui| {
                        let (rect, _) = ui.allocate_exact_size(l.size, Sense::hover());
                        let r = ui.interact(rect, seg_id(i), Sense::click());
                        paint_segment(ui, &r, l, on, padding, side, t.space.xs);
                        r
                    })
                    .inner;
                let enabled = o.enabled;
                let label = o.label.clone();
                r.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, on, &label));
                if pending == Some(i) {
                    r.request_focus();
                }
                if r.has_focus() {
                    *focused = Some(i);
                }
                let r = match &o.tip {
                    Some(tip) => r.on_hover_text(tip),
                    None => r,
                };
                if r.clicked() && !on {
                    *picked = Some(i);
                }
            }
            if shown.len() < options.len() {
                let more_name =
                    strings::tr_args(&ctx, &strings::SEGMENTED_MORE, &[("control", &group_name)]);
                let (rect, _) = ui.allocate_exact_size(vec2(more_w, height), Sense::hover());
                let r = ui.interact(rect, id.with("more"), Sense::click());
                r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &more_name));
                if ui.is_rect_visible(rect) {
                    let state = State::from_response(&r).with(State::DISABLED, !ui.is_enabled());
                    paint_box(ui, rect, state);
                    let at = Rect::from_center_size(rect.center(), Vec2::splat(side));
                    Kit::of(ui.ctx()).glyph(Glyph::More).paint(
                        ui.painter(),
                        at,
                        Kit::of(ui.ctx()).toggle_chip.style(state).text,
                    );
                }
                egui::Popup::menu(&r).id(id.with("more menu")).show(|ui| {
                    for (i, o) in options.iter().enumerate() {
                        if shown.contains(&i) {
                            continue;
                        }
                        let on = selected == Some(i);
                        let r = ui.add_enabled(
                            o.enabled,
                            crate::widgets::SelectableRow::new(on, o.label.as_str()),
                        );
                        let label = o.label.clone();
                        let enabled = o.enabled;
                        r.widget_info(|| {
                            WidgetInfo::selected(Role::RadioButton, enabled, on, &label)
                        });
                        if r.clicked() {
                            *picked = Some(i);
                            ui.close();
                        }
                    }
                });
            }
        };
        let roving = format!("egui_pop.segmented.{id:?}");
        let inner = crate::tab::roving(ui, &roving, crate::tab::Axis::Own, |ui| {
            ui.scope_builder(
                egui::UiBuilder::new()
                    .id_salt(id)
                    .accessibility_role(egui::accesskit::Role::RadioGroup)
                    .accessibility_label(name.clone()),
                |ui| match overflow {
                    SegmentOverflow::Wrap => {
                        ui.horizontal_wrapped(|ui| body(ui, &mut picked, &mut focused));
                    }
                    SegmentOverflow::Scroll => {
                        egui::ScrollArea::horizontal()
                            .id_salt(id.with("scroll"))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| body(ui, &mut picked, &mut focused));
                            });
                    }
                    SegmentOverflow::Menu => {
                        ui.horizontal(|ui| body(ui, &mut picked, &mut focused));
                    }
                },
            )
        });
        let mut response = inner.response;
        // The keys, from the option that has the keyboard.
        if let Some(at) = focused {
            let enabled: Vec<bool> = options.iter().map(|o| o.enabled).collect();
            let step = [Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End]
                .into_iter()
                .find_map(|k| {
                    let to = segment_step(&enabled, at, k)?;
                    ui.input_mut(|i| i.consume_key(Modifiers::NONE, k))
                        .then_some(to)
                });
            if let Some(to) = step {
                picked = Some(to);
                if shown.contains(&to) {
                    ctx.memory_mut(|m| {
                        m.request_focus(seg_id(to));
                        m.move_focus(egui::FocusDirection::None);
                    });
                } else {
                    ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                    ctx.data_mut(|d| d.insert_temp(pending_id, to));
                }
            }
        }
        if let Some(i) = picked {
            *value = options[i].value.clone();
            response.mark_changed();
            ctx.request_repaint();
        }
        response
    }
}

/// Paints the `toggle-chip` box over `rect` in `state`.
fn paint_box(ui: &Ui, rect: Rect, state: State) {
    let kit = Kit::of(ui.ctx());
    kit.toggle_chip.paint(
        &crate::kit::KitCx {
            painter: ui.painter(),
            ppp: ui.ctx().pixels_per_point(),
        },
        &crate::kit::Part {
            rect,
            room: rect,
            state,
            label: None,
        },
    );
}

/// Paints an option: its box, its icon and its label.
fn paint_segment(ui: &Ui, r: &Response, l: &Laid, on: bool, padding: Vec2, side: f32, gap: f32) {
    if !ui.is_rect_visible(r.rect) {
        return;
    }
    let state = State::from_response(r).with(State::DISABLED, !ui.is_enabled());
    // The chosen option is never `hover`: the choice stays under the
    // pointer.
    let state = if on {
        State::REST
            .with(State::SELECTED, true)
            .with(State::FOCUS, state.contains(State::FOCUS))
            .with(State::ACTIVE, state.contains(State::ACTIVE))
            .with(State::DISABLED, state.contains(State::DISABLED))
    } else {
        state
    };
    paint_box(ui, r.rect, state);
    let kit = Kit::of(ui.ctx());
    let colour = ui
        .visuals()
        .override_text_color
        .unwrap_or(kit.toggle_chip.style(state).text);
    let mut x = r.rect.left() + padding.x;
    if let Some(icon) = l.icon {
        let at = Rect::from_min_size(
            egui::pos2(x, r.rect.center().y - side / 2.0),
            Vec2::splat(side),
        );
        icon.paint(ui.painter(), at, colour);
        x += side + gap;
    }
    let pos = egui::pos2(x, r.rect.center().y - l.galley.size().y / 2.0);
    ui.painter().galley(pos, l.galley.clone(), colour);
}
