//! A knob: one value on a rotary dial, from the same terms as a
//! [`Slider`](crate::slider::Slider) (soft and hard range, step, unit,
//! default, the `on_change` hook) and under the same history contract: a
//! drag is one gesture, its frames `done: false` and its end once more
//! `done: true` from the value before it; Escape during it puts the value
//! back with no trace.
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! Gestures:
//!
//! - **Drag**, in one mode per knob ([`KnobDrag`]): right and up both
//!   add (`Both`, the default: some people drag up, others sideways),
//!   up only (`Vertical`), right only (`Horizontal`), or around the
//!   centre (`Circular`, relative to the press).
//!   The knob's own mode ([`Knob::drag`]), else the pointer profile's
//!   (`options.knob_drag`). Where the press lands never changes the
//!   mode, and a click never makes the value jump. The linear modes move
//!   over the soft range in [`Knob::travel`] points (200 by default),
//!   whatever the knob's size; the circular one over the dial's 270°
//!   sweep, still near the centre.
//! - **Fine and coarse**: the pointer profile's modifiers
//!   (`gesture.value.fine`, Ctrl by default; `gesture.value.coarse`,
//!   Shift by default) make a drag, the wheel and the arrows ten times
//!   finer or coarser, as on a slider; pressed mid-drag, from where the
//!   value is (no jump).
//! - **Wheel**: as the slider's, by the pointer profile (in the guarded
//!   profiles the panel scrolls unless the knob has the focus or the step
//!   modifier is held), or over the knob whenever the pointer is, with
//!   [`KnobWheel::Hover`], for places that do not scroll. A notch is a
//!   step; a touchpad's scroll steps once a line's length.
//! - **Keys** (arrows, Page Up and Page Down, Home and End),
//!   **typed entry** (Enter) and **assistive actions**: as the slider's,
//!   from the same pointer profile.
//! - **Endless** ([`Knob::endless`]): no arc and no ends, ticks
//!   turning with the value; the value wraps around the soft range
//!   ([`Endless::Wrap`], an angle, a hue) or has no bounds
//!   ([`Endless::Unbounded`]), and each change says how far it moved
//!   (`Change::delta`, unwrapped), for a host that maps it to nudges.
//! - **Hidden pointer** (opt-in, [`Knob::hide_pointer`] or
//!   `Gestures::knob_hide_pointer`): a linear drag hides the pointer and
//!   puts it back where the press was at its end
//!   (`ViewportCommand::CursorVisible` and `CursorPosition`). Windows,
//!   macOS and X11 do both; Wayland hides it but refuses to move an
//!   unlocked pointer, so it reappears where the drag ended; on the web
//!   neither command applies and the pointer stays visible.
//! - **Double click**: back to the default; so does a click with the
//!   profile's `gesture.value.reset` modifiers (`Ctrl+PrimaryClick` for
//!   one), which no shipped profile binds.
//! - **Right click** (or the context menu key): a menu, "Type a value"
//!   (the typed entry) and "Reset" when there is a default
//!   ([`Knob::menu`] turns it off).
//!
//! **Layout.** The dial takes the largest square of its room. In a room
//! at least twice as wide as high, the label and the value stand beside
//! it; in one taller than wide, the value is above and the label below
//! (as a fader's); else the value is inside the dial and the label in
//! the tooltip.
//!
//! **Accessibility.** An AccessKit slider named by its label, with its
//! value, value text, range, step and the increment, decrement and
//! set-value actions, as the slider's.
//!
//! ```
//! use egui_pop_core::knob::Knob;
//!
//! fn knob(ui: &mut egui::Ui, ev: &mut f64) {
//!     Knob::new(ev, "Exposure", -3.0..=4.0).step(0.01).unit("EV").signed().default(0.0).show(ui);
//! }
//! ```

use std::f32::consts::PI;
use std::ops::RangeInclusive;
use std::sync::Arc;

use egui::{
    Color32, Galley, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget, WidgetInfo,
    pos2, vec2,
};

use crate::kit::{Kit, State, Tone};
use crate::slider::{
    Cause, Change, Drag, Hook, Ramp, RampMode, Spec, Thumb, Verdict, access, decide, gestures,
    keep_auto_ids, keys_wheel_access, modifier_scale, open_typed_entry, ramp, ramp_builders,
    reset_clicked, spec_builders, state_of, take_typed_request, typed_entry, typing_id,
    typing_text, value_menu,
};
use crate::state::Slot;

pub use egui_pop_model::pointer::KnobDrag;

/// When the wheel turns a knob.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KnobWheel {
    /// As the pointer profile says for sliders (`options.slider_wheel`):
    /// in the guarded profiles the wheel scrolls the panel unless the
    /// knob has the focus or the step modifier is held.
    #[default]
    Profile,
    /// Whenever the pointer is over the knob, focused or not: for knobs
    /// in places that do not scroll (a strip of controls, a HUD over an
    /// image). The panel modifiers (`gesture.value.panel`) still give the
    /// wheel to what is under the knob.
    Hover,
}

/// How an endless knob's value goes past its soft range
/// ([`Knob::endless`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Endless {
    /// Around the soft range, as an angle or a hue: past the end is the
    /// start again (`to` wrapped into `[start, end)`, the change's
    /// `delta` unwrapped).
    Wrap,
    /// No bounds at all: the soft range is one turn of the face and the
    /// span the drag's travel covers.
    Unbounded,
}

/// The dial's sweep, in radians: from 7:30 to 4:30 through 12.
pub const SWEEP: f32 = 1.5 * PI;

/// Points of drag over the soft range, by default.
pub const TRAVEL: f32 = 200.0;

/// A drag's state, from its press to its end.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Turn {
    /// The value before the drag.
    start: f64,
    /// Where the drag has led, as a place on the soft range (0 to 1),
    /// accumulated exactly.
    frac: f64,
    /// The mode, from the press to the end.
    mode: KnobDrag,
    /// The pointer's last angle, for a drag around; NaN near the centre.
    angle: f32,
    /// The pointer's last place.
    at: Pos2,
}

const TURN: Slot<Turn> = Slot::new("core.knob.turn");
/// An endless knob's drag: its place unwrapped, as last written.
const UNWRAPPED: Slot<f64> = Slot::new("core.knob.unwrapped");

/// A rotary knob over an `f64`.
///
/// Need (input): a rotary knob.
#[derive(Debug)]
pub struct Knob<'a> {
    value: &'a mut f64,
    spec: Spec,
    default: Option<f64>,
    hook: Option<Hook<'a>>,
    size: Option<Vec2>,
    travel: f32,
    drag: Option<KnobDrag>,
    wheel: KnobWheel,
    menu: bool,
    hide_pointer: Option<bool>,
    endless: Option<Endless>,
}

impl<'a> Knob<'a> {
    /// A knob spanning `soft`, which is also its hard range until
    /// [`Knob::hard`] widens it.
    pub fn new(value: &'a mut f64, label: &str, soft: RangeInclusive<f64>) -> Self {
        Self {
            value,
            spec: Spec::new(label, soft),
            default: None,
            hook: None,
            size: None,
            travel: TRAVEL,
            drag: None,
            wheel: KnobWheel::Profile,
            menu: true,
            hide_pointer: None,
            endless: None,
        }
    }

    spec_builders!();
    ramp_builders!();

    /// What a double click goes back to.
    pub fn default(mut self, default: f64) -> Self {
        self.default = Some(default);
        self
    }

    /// Sees every change before it is written, as the slider's hook.
    pub fn on_change(mut self, hook: impl FnMut(&Change) -> Verdict + 'a) -> Self {
        self.hook = Some(Hook(Box::new(hook)));
        self
    }

    /// Its room, in points (a slot). By default two rows high and as wide
    /// as the dial with its label and value beside it.
    pub fn size(mut self, size: Vec2) -> Self {
        self.size = Some(size);
        self
    }

    /// How a drag turns this knob, over the pointer profile's
    /// (`options.knob_drag`).
    pub fn drag(mut self, mode: KnobDrag) -> Self {
        self.drag = Some(mode);
        self
    }

    /// When the wheel turns this knob; by default as the pointer profile
    /// says.
    pub fn wheel(mut self, wheel: KnobWheel) -> Self {
        self.wheel = wheel;
        self
    }

    /// Whether a right click (or the context menu key) opens the value's
    /// menu: "Type a value", and "Reset" with a default. On by default;
    /// off for a host that gives the knob a menu of its own (its "Type a
    /// value" item calls [`request_typed_entry`](crate::slider::request_typed_entry)).
    pub fn menu(mut self, on: bool) -> Self {
        self.menu = on;
        self
    }

    /// An endless knob: a face with no arc and no ends, ticks turning
    /// with the value (one turn over the soft range), driven by the same
    /// drag modes, travel, wheel and keys; its value wraps or has no
    /// bounds ([`Endless`]), and each [`Change`] carries the motion in
    /// `delta`, for a host that maps it to nudges (an encoder's
    /// increments). Home and End do nothing on it; a circular drag's full
    /// turn is the soft range. Its bar is always linear.
    pub fn endless(mut self, ends: Endless) -> Self {
        self.endless = Some(ends);
        if ends == Endless::Unbounded {
            self.spec.hard = (f64::NEG_INFINITY, f64::INFINITY);
        }
        self
    }

    /// Whether a drag hides the pointer and, at its end, puts it back
    /// where the press was, so a long drag is not stopped by the edge of
    /// the screen and the pointer does not wander off the knob; by
    /// default the pointer profile's sliders' gestures say
    /// (`Gestures::knob_hide_pointer`, off). Only in the linear modes:
    /// a circular drag follows the pointer around the dial, which stays
    /// in view. Where the platform refuses (module docs, "Hidden
    /// pointer"), the pointer stays visible or reappears where the drag
    /// ended.
    pub fn hide_pointer(mut self, on: bool) -> Self {
        self.hide_pointer = Some(on);
        self
    }

    /// Points of drag over the soft range, in the linear modes
    /// (`Vertical`, `Horizontal`, `Both`), whatever the knob's size.
    pub fn travel(mut self, points: f32) -> Self {
        if points > 0.0 {
            self.travel = points;
        }
        self
    }

    /// Draws the knob; says what changed.
    pub fn show(self, ui: &mut Ui) -> crate::slider::SliderOutput {
        if self.spec.state.is_disabled() {
            return ui
                .scope(|ui| {
                    ui.disable();
                    self.draw(ui)
                })
                .inner;
        }
        self.draw(ui)
    }

    fn draw(self, ui: &mut Ui) -> crate::slider::SliderOutput {
        let Knob {
            value,
            spec,
            default,
            mut hook,
            size,
            travel,
            drag,
            wheel,
            menu,
            hide_pointer,
            endless,
        } = self;
        let mut spec = spec;
        if endless.is_some() {
            spec.curve = crate::slider::Curve::Linear;
        }
        // Where a value lands: kept to the hard range, or wrapped.
        let fit = |v: f64| -> f64 {
            match endless {
                Some(Endless::Wrap) => {
                    let (lo, hi) = spec.soft;
                    let v = spec.settle(v, (f64::NEG_INFINITY, f64::INFINITY));
                    if hi > lo {
                        lo + (v - lo).rem_euclid(hi - lo)
                    } else {
                        v
                    }
                }
                Some(Endless::Unbounded) => spec.settle(v, (f64::NEG_INFINITY, f64::INFINITY)),
                None => spec.settle(v, spec.hard),
            }
        };
        let row = ui.spacing().interact_size.y;
        let wanted = size.unwrap_or(vec2(row * 2.0 * 3.0, row * 2.0));
        let (_, rect) = ui.allocate_space(vec2(wanted.x.max(row), wanted.y.max(row)));
        let id = crate::slider::stable_id(ui, "egui_pop.knob", &spec.label);
        let layout = Layout::of(rect);
        let mut response = ui.interact(rect, id, Sense::click_and_drag());
        let before = *value;
        let mut changes = Vec::new();
        let mut apply = |change: Change, value: &mut f64| -> bool {
            match decide(&mut hook, change, &spec) {
                Some(c) => {
                    *value = c.to;
                    changes.push(c);
                    true
                }
                None => false,
            }
        };
        let moved = |from: f64, to: f64, delta: f64, cause: Cause, done: bool| Change {
            thumb: Thumb::Value,
            from,
            to,
            cause,
            done,
            delta,
        };
        let change =
            |from: f64, to: f64, cause: Cause, done: bool| moved(from, to, to - from, cause, done);
        let typing = typing_id(id);
        if take_typed_request(ui.ctx(), id) && spec.state.is_editable() {
            open_typed_entry(ui, typing, spec.number(ui.ctx(), *value));
        }
        if let Some(text) = typing_text(ui.ctx(), typing) {
            let entry = Rect::from_center_size(rect.center(), vec2(rect.width(), row));
            if let Some(end) = typed_entry(ui, entry, typing, text, &spec, *value) {
                if let Some(v) = end.value {
                    let to = fit(v);
                    if to != *value {
                        apply(change(*value, to, Cause::Typed, true), value);
                    }
                }
                if end.refocus {
                    response.request_focus();
                }
            }
        } else {
            keep_auto_ids(ui);
            let g = gestures(ui.ctx());
            // One fine and one coarse modifier for the drag, the wheel
            // and the keys: the profile's (`gesture.value.fine` and
            // `gesture.value.coarse`).
            let scale = modifier_scale(ui, &g);
            let mode = drag.unwrap_or(g.knob_drag);
            let hide = hide_pointer.unwrap_or(g.knob_hide_pointer) && mode != KnobDrag::Circular;
            let unwrapped = UNWRAPPED.keyed(response.id);
            match turn(
                ui,
                &response,
                &layout,
                &spec,
                *value,
                scale,
                travel,
                mode,
                hide,
                endless.is_some(),
            ) {
                Drag::None => {}
                Drag::Moved(v) if endless.is_some() => {
                    // The drag's place unwrapped, from the value at its
                    // start: each frame's delta is the motion since the
                    // last one written.
                    let u = spec.settle(v, (f64::NEG_INFINITY, f64::INFINITY));
                    let last = unwrapped.get(ui.ctx()).unwrap_or(*value);
                    if u != last
                        && apply(moved(*value, fit(u), u - last, Cause::Drag, false), value)
                    {
                        unwrapped.set(ui.ctx(), u);
                    }
                }
                Drag::Moved(v) => {
                    let to = spec.settle(v, spec.hard);
                    if to != *value {
                        apply(change(*value, to, Cause::Drag, false), value);
                    }
                }
                Drag::Ended(start) => {
                    let total = unwrapped
                        .get(ui.ctx())
                        .map_or(*value - start, |u| u - start);
                    unwrapped.remove(ui.ctx());
                    if (start != *value || total != 0.0)
                        && !apply(moved(start, *value, total, Cause::Drag, true), value)
                    {
                        *value = start;
                        crate::binding::cancel_gesture(ui.ctx(), response.id);
                    }
                }
                Drag::Cancelled(start) => {
                    unwrapped.remove(ui.ctx());
                    *value = start;
                    crate::binding::cancel_gesture(ui.ctx(), response.id);
                }
            }
            if g.reset_on_double_click
                && response.double_clicked()
                && let Some(d) = default
                && d != *value
            {
                apply(change(*value, d, Cause::Reset, true), value);
            }
            if reset_clicked(ui, &response, &g)
                && let Some(d) = default
                && d != *value
            {
                apply(change(*value, d, Cause::Reset, true), value);
            }
            if response.clicked() {
                response.request_focus();
            }
            if menu
                && value_menu(&response, &spec, default.filter(|d| *d != *value).is_some())
                && let Some(d) = default
            {
                apply(change(*value, d, Cause::Reset, true), value);
            }
            let mut wheel_g = g;
            if wheel == KnobWheel::Hover {
                wheel_g.wheel_steps = true;
            }
            let bounds = if endless.is_some() {
                (f64::NEG_INFINITY, f64::INFINITY)
            } else {
                spec.soft
            };
            if let Some((v, cause)) =
                keys_wheel_access(ui, &response, &spec, *value, bounds, scale, &wheel_g)
            {
                // Home and End lead nowhere on an endless knob.
                if v.is_finite() {
                    let to = fit(v);
                    let delta = spec.settle(v, (f64::NEG_INFINITY, f64::INFINITY)) - *value;
                    if to != *value || delta != 0.0 {
                        apply(moved(*value, to, delta, cause, true), value);
                    }
                }
            }
            if response.has_focus()
                && spec.state.is_editable()
                && ui.input(|i| i.key_pressed(g.typed_entry))
            {
                open_typed_entry(ui, typing, spec.number(ui.ctx(), *value));
            }
            paint(ui, &layout, &response, &spec, *value, endless.is_some());
        }
        if *value != before {
            response.mark_changed();
        }
        let enabled = ui.is_enabled();
        let v = *value;
        response.widget_info(|| WidgetInfo::slider(enabled, v, &spec.label));
        access(ui, response.id, &spec, v, spec.soft);
        state_of(ui, &[&response], &spec, "knob");
        let mut response = crate::field::hover(ui, &response, &spec.state);
        if layout.label.is_none() {
            response = response.on_hover_text(&spec.label);
        }
        crate::slider::SliderOutput {
            response,
            changes,
            quad: None,
        }
    }
}

impl Widget for Knob<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui).response
    }
}

/// Where a knob's parts go in its room.
#[derive(Clone, Copy, Debug)]
struct Layout {
    dial: Rect,
    /// Where the value goes; `None`: inside the dial.
    value: Option<Rect>,
    /// Where the label goes; `None`: in the tooltip.
    label: Option<Rect>,
}

impl Layout {
    fn of(rect: Rect) -> Self {
        let (w, h) = (rect.width(), rect.height());
        if w >= 2.0 * h {
            // Beside: the dial at the start, the label over the value.
            let dial = Rect::from_min_size(rect.min, vec2(h, h));
            let text = Rect::from_min_max(pos2(dial.right() + 4.0, rect.top()), rect.max);
            let (label, value) = text.split_top_bottom_at_fraction(0.5);
            Self {
                dial,
                value: Some(value),
                label: Some(label),
            }
        } else if h >= 1.6 * w {
            // A fader's order: the value above, the label below.
            let band = (h - w) / 2.0;
            let value = Rect::from_min_size(rect.min, vec2(w, band));
            let dial = Rect::from_min_size(pos2(rect.left(), value.bottom()), vec2(w, w));
            let label = Rect::from_min_max(pos2(rect.left(), dial.bottom()), rect.max);
            Self {
                dial,
                value: Some(value),
                label: Some(label),
            }
        } else {
            let side = w.min(h);
            Self {
                dial: Rect::from_center_size(rect.center(), vec2(side, side)),
                value: None,
                label: None,
            }
        }
    }

    fn radius(&self) -> f32 {
        (self.dial.width().min(self.dial.height()) / 2.0 - 2.0).max(1.0)
    }
}

/// Within this distance of the centre, a circular drag does not turn.
fn still_radius(layout: &Layout) -> f32 {
    (layout.radius() * 0.25).max(4.0)
}

/// The angle of a place on the soft range (0 to 1), in screen radians
/// (y down): 0 at 7:30, 1 at 4:30, through 12.
fn angle_of(frac: f32) -> f32 {
    // 7:30 is 135° below the right, clockwise on screen.
    PI * 0.75 + frac.clamp(0.0, 1.0) * SWEEP
}

/// The pointer's angle around `centre`, in screen radians.
fn pointer_angle(centre: Pos2, at: Pos2) -> f32 {
    (at.y - centre.y).atan2(at.x - centre.x)
}

/// A drag's effect in a frame, in `mode` (taken at the press, kept to
/// the end); `scale` (the modifiers') scales the motion.
#[allow(
    clippy::too_many_arguments,
    reason = "independent inputs of one drawing or step; a struct would bundle them for this call only"
)]
fn turn(
    ui: &Ui,
    response: &Response,
    layout: &Layout,
    spec: &Spec,
    value: f64,
    scale: f64,
    travel: f32,
    mode: KnobDrag,
    hide: bool,
    endless: bool,
) -> Drag {
    let slot = TURN.keyed(response.id);
    let centre = layout.dial.center();
    crate::pointer::drag_cursor(response, crate::pointer::DragKind::Value);
    if response.drag_started() {
        // From the press, not from where the drag is first seen: the
        // motion up to then counts.
        let at = ui
            .input(|i| i.pointer.press_origin())
            .or(response.interact_pointer_pos())
            .unwrap_or(centre);
        slot.set(
            ui.ctx(),
            Turn {
                start: value,
                frac: spec.frac(value),
                mode,
                angle: if at.distance(centre) < still_radius(layout) {
                    f32::NAN
                } else {
                    pointer_angle(centre, at)
                },
                at,
            },
        );
        if hide {
            hide_pointer_from(ui.ctx(), at);
        }
    }
    if response.drag_stopped() {
        show_pointer(ui.ctx());
        let start = slot.get(ui.ctx()).map_or(value, |t| t.start);
        slot.remove(ui.ctx());
        let cancel = gestures(ui.ctx()).cancel;
        return if crate::focus::cancel_pressed(ui.ctx(), cancel) {
            Drag::Cancelled(start)
        } else {
            Drag::Ended(start)
        };
    }
    if response.dragged()
        && let Some(mut t) = slot.get(ui.ctx())
    {
        let Some(at) = response.interact_pointer_pos() else {
            return Drag::None;
        };
        // From the last place, the press's at first: the motion before
        // egui calls it a drag counts.
        let d = at - t.at;
        t.at = at;
        let along = |points: f32| f64::from(points / travel.max(1.0));
        let delta = match t.mode {
            KnobDrag::Vertical => along(-d.y),
            KnobDrag::Horizontal => along(d.x),
            KnobDrag::Both => along(d.x - d.y),
            KnobDrag::Circular => {
                // Near the centre a point of motion sweeps a wide angle:
                // the turn waits there, and goes on from the angle it
                // finds on the way out.
                if at.distance(centre) < still_radius(layout) {
                    t.angle = f32::NAN;
                    0.0
                } else {
                    let now = pointer_angle(centre, at);
                    let mut a = if t.angle.is_nan() { 0.0 } else { now - t.angle };
                    // The short way round.
                    if a > PI {
                        a -= 2.0 * PI;
                    } else if a < -PI {
                        a += 2.0 * PI;
                    }
                    t.angle = now;
                    // An endless face turns once over the soft range.
                    f64::from(a / if endless { 2.0 * PI } else { SWEEP })
                }
            }
        } * scale;
        if delta != 0.0 {
            let (lo, hi) = (spec.frac(spec.soft.0), spec.frac(spec.soft.1));
            t.frac = if endless {
                t.frac + delta
            } else {
                (t.frac + delta).clamp(lo.min(t.frac), hi.max(t.frac))
            };
            slot.set(ui.ctx(), t);
            return Drag::Moved(spec.value_at(t.frac));
        }
        slot.set(ui.ctx(), t);
    }
    Drag::None
}

/// A hidden pointer: the viewport it was hidden in, and where to put it
/// back.
const HIDDEN: Slot<(egui::ViewportId, Pos2)> = Slot::new("core.knob.hidden");
/// The guard showing a hidden pointer again is in place.
const GUARD: Slot<bool> = Slot::new("core.knob.hidden_guard");

/// Hides the pointer until the drag ends, to come back at `origin`.
fn hide_pointer_from(ctx: &egui::Context, origin: Pos2) {
    let viewport = ctx.viewport_id();
    HIDDEN.set(ctx, (viewport, origin));
    ctx.send_viewport_cmd_to(viewport, egui::ViewportCommand::CursorVisible(false));
    if GUARD.get(ctx).is_none() {
        GUARD.set(ctx, true);
        // A knob that is no longer drawn never sees its drag end: once
        // no button is down, the pointer comes back all the same.
        ctx.on_begin_pass(
            "egui_pop_knob_pointer",
            Arc::new(|ui: &mut Ui| {
                let ctx = ui.ctx();
                if let Some((viewport, _)) = HIDDEN.get(ctx)
                    && viewport == ctx.viewport_id()
                    && !ctx.input(|i| i.pointer.any_down())
                {
                    show_pointer(ctx);
                }
            }),
        );
    }
}

/// Puts a hidden pointer back where its drag started, and shows it.
fn show_pointer(ctx: &egui::Context) {
    if let Some((viewport, origin)) = HIDDEN.get(ctx) {
        HIDDEN.remove(ctx);
        ctx.send_viewport_cmd_to(viewport, egui::ViewportCommand::CursorPosition(origin));
        ctx.send_viewport_cmd_to(viewport, egui::ViewportCommand::CursorVisible(true));
    }
}

/// The dial: the track's arc, the value's arc (from zero when the soft
/// range holds it, else from the start), the pointer, the focus ring;
/// then the label and the value where the layout puts them. Drawn with
/// the slider's kit parts: `slider` (the dial), `slider-fill` (the
/// value's arc), `slider-thumb` (the pointer), `slider-value` (the
/// text).
/// With a colour ramp, the value's arc and the pointer take its colour
/// at the value, or the track's arc shows the whole ramp
/// ([`RampMode::Track`]).
/// An endless knob's face has no arcs: twelve ticks turn with the value,
/// one turn over the soft range, the pointer the longest.
fn paint(ui: &Ui, layout: &Layout, response: &Response, spec: &Spec, v: f64, endless: bool) {
    let room = layout
        .dial
        .union(layout.value.unwrap_or(layout.dial))
        .union(layout.label.unwrap_or(layout.dial));
    if !ui.is_rect_visible(room) {
        return;
    }
    let kit = Kit::of(ui.ctx());
    let past = !endless && (v < spec.soft.0 || v > spec.soft.1);
    let tone = if past { Tone::Warning } else { Tone::Neutral };
    let state = State::from_response(response).toned(tone);
    let dial = kit.slider.style(state);
    let fill = kit.slider_fill.style(state);
    let thumb = kit.slider_thumb.style(state);
    let painter = ui.painter_at(room.expand(4.0));
    let centre = layout.dial.center();
    let r = layout.radius();
    let width = (r * 0.18).clamp(2.0, 5.0);
    // The body, then the track's arc.
    painter.circle(
        centre,
        r - width,
        dial.fill,
        Stroke::new(dial.border_width, dial.border_color),
    );
    let track = if dial.border_color == Color32::TRANSPARENT {
        dial.text.gamma_multiply(0.3)
    } else {
        dial.border_color
    };
    let pointer = if thumb.fill == Color32::TRANSPARENT {
        dial.text
    } else {
        thumb.fill
    };
    if endless {
        // 12 o'clock at the soft range's start, clockwise for more.
        let turn = -PI / 2.0 + (spec.frac(v).rem_euclid(1.0) as f32) * 2.0 * PI;
        for k in 1..12 {
            let a = turn + k as f32 * PI / 6.0;
            let dir = vec2(a.cos(), a.sin());
            painter.line_segment(
                [
                    centre + (r - width) * 0.72 * dir,
                    centre + (r - width) * 0.9 * dir,
                ],
                Stroke::new((width * 0.5).max(1.0), track),
            );
        }
        let dir = vec2(turn.cos(), turn.sin());
        painter.line_segment(
            [
                centre + (r - width) * 0.25 * dir,
                centre + (r - width) * 0.9 * dir,
            ],
            Stroke::new(width.max(2.0), pointer),
        );
    } else {
        let tokens = crate::theme::Tokens::of(ui.ctx());
        let colours = match ramp::active(spec.ramp.as_ref(), &tokens) {
            // The ramp along the track's arc; the pointer marks the value.
            Some(ramp) if spec.ramp_mode == RampMode::Track => Arcs {
                track,
                ramp: Some((ramp, &tokens)),
                fill: Color32::TRANSPARENT,
                pointer,
            },
            // The value's arc and the pointer in the ramp's colour at the
            // value, standing against the dial.
            Some(ramp) => {
                let back = crate::slider::backdrop(dial.fill, &tokens);
                let c = ramp.value_color(spec.frac(v) as f32, &tokens, back);
                Arcs {
                    track,
                    ramp: None,
                    fill: c,
                    pointer: c,
                }
            }
            None => Arcs {
                track,
                ramp: None,
                fill: if fill.fill == Color32::TRANSPARENT {
                    dial.text
                } else {
                    fill.fill
                },
                pointer,
            },
        };
        paint_arcs(&painter, centre, r, width, &colours, spec, v);
    }
    if crate::focus::shows_ring(response) {
        let ring = kit.slider.style(state.with(State::FOCUS, true));
        let color = if ring.ring_width > 0.0 {
            ring.ring_color
        } else {
            ui.visuals().selection.stroke.color
        };
        painter.circle_stroke(
            centre,
            r + 1.5,
            Stroke::new(ring.ring_width.max(1.5), color),
        );
    }
    paint_text(ui, &painter, layout, spec, v, dial.text, r);
}

/// The colours of a dial's arcs.
struct Arcs<'r> {
    track: Color32,
    /// The ramp drawn along the track's arc, over `track`.
    ramp: Option<(&'r Ramp, &'r crate::theme::Tokens)>,
    /// The value's arc; none when transparent.
    fill: Color32,
    pointer: Color32,
}

/// The track's arc, the value's arc (from zero when the soft range holds
/// it, else from the start) and the pointer.
fn paint_arcs(
    painter: &egui::Painter,
    centre: Pos2,
    r: f32,
    width: f32,
    colours: &Arcs<'_>,
    spec: &Spec,
    v: f64,
) {
    let arc = |from: f32, to: f32, radius: f32| -> Vec<Pos2> {
        let n = (((to - from).abs() / SWEEP) * 48.0).ceil().max(2.0) as usize;
        (0..=n)
            .map(|i| {
                let a = from + (to - from) * i as f32 / n as f32;
                centre + radius * vec2(a.cos(), a.sin())
            })
            .collect()
    };
    if let Some((ramp, tokens)) = colours.ramp {
        // Short pieces, each in the ramp's colour at its middle.
        const N: usize = 48;
        for i in 0..N {
            let (a, b) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
            let c = ramp.color_at((a + b) / 2.0, tokens);
            painter.add(Shape::line(
                arc(angle_of(a), angle_of(b), r - width / 2.0),
                Stroke::new(width, c),
            ));
        }
    } else {
        painter.add(Shape::line(
            arc(angle_of(0.0), angle_of(1.0), r - width / 2.0),
            Stroke::new(width, colours.track),
        ));
    }
    let at = spec.frac(v) as f32;
    let zero = if spec.soft.0 < 0.0 && spec.soft.1 > 0.0 {
        spec.frac(0.0) as f32
    } else {
        0.0
    };
    if (at - zero).abs() > f32::EPSILON && colours.fill != Color32::TRANSPARENT {
        painter.add(Shape::line(
            arc(angle_of(zero), angle_of(at), r - width / 2.0),
            Stroke::new(width, colours.fill),
        ));
    }
    let a = angle_of(at);
    painter.line_segment(
        [
            centre + (r - width) * 0.25 * vec2(a.cos(), a.sin()),
            centre + (r - width) * 0.9 * vec2(a.cos(), a.sin()),
        ],
        Stroke::new(width.max(2.0), colours.pointer),
    );
}

/// The label and the value, where the layout puts them.
fn paint_text(
    ui: &Ui,
    painter: &egui::Painter,
    layout: &Layout,
    spec: &Spec,
    v: f64,
    color: Color32,
    r: f32,
) {
    let centre = layout.dial.center();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let fit = |text: String, room: Rect, color: Color32| -> Arc<Galley> {
        let mut job = egui::text::LayoutJob::simple_singleline(text, font.clone(), color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(room.width().max(1.0));
        ui.painter().layout_job(job)
    };
    let place = |g: &Arc<Galley>, room: Rect, centred: bool| {
        let x = if centred {
            room.center().x - g.size().x / 2.0
        } else {
            room.left()
        };
        painter.galley(
            pos2(x, room.center().y - g.size().y / 2.0),
            g.clone(),
            color,
        );
    };
    let text = spec.text(ui.ctx(), v);
    let centred = layout
        .value
        .is_some_and(|r| r.width() < 2.0 * layout.dial.width());
    if let Some(room) = layout.value {
        let mut g = fit(text, room, color);
        if g.elided {
            g = fit(spec.number(ui.ctx(), v), room, color);
        }
        place(&g, room, centred);
    } else if r > font.size * 1.2 {
        // Inside the dial: the number only.
        let inner = Rect::from_center_size(centre, Vec2::splat(r * 1.3));
        let g = fit(spec.number(ui.ctx(), v), inner, color);
        place(&g, inner, true);
    }
    if let Some(room) = layout.label {
        let g = fit(spec.label.clone(), room, color.gamma_multiply(0.75));
        place(&g, room, centred);
    }
}
