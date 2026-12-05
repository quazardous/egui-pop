//! The gestures of a zoomable image canvas, implemented once: the image
//! viewport (`egui_pop_viewport::Viewport`) and each pane of the library's
//! comparison run these functions over their own [`ZoomPan`], so the
//! same gesture makes the same [`View`] change in each.
//!
//! - **a drag** pans as the profile says (any button with the pan key,
//!   Space, held);
//! - **a click** and **a double click** run the profile's view action
//!   (darktable's middle click cycles the zoom);
//! - **the wheel**, a scroll and a pinch zoom around the pointer (holding
//!   at 100 % while the wheel goes on, unless free) or pan;
//! - **the keys** (with the keyboard): a ladder step up or down, fit,
//!   100 %, 200 %, and the arrows to pan.

use egui::{Context, Key, Modifiers, PointerButton, Pos2, Response, Ui, Vec2};

use super::model::{self, Mapping, View};
use super::{ViewAction, ViewGestures, ViewWheel, slot, view_wheel, wheel_factor};
use crate::model::keymap::Button;
use crate::model::pointer::{ImageDoubleClick, PointerMap, SCOPE_IMAGE};
use crate::pointer::claim::{self, Secondary};
use crate::state::Slot;

/// What made a view change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Pan,
    Wheel,
    Pinch,
    Key,
    DoubleClick,
    /// A click the pointer profile gives a view action (a middle click
    /// cycling the zoom).
    Click,
    /// The application called the view (a command).
    Command,
}

impl Cause {
    pub fn name(self) -> &'static str {
        match self {
            Cause::Pan => "pan",
            Cause::Wheel => "wheel",
            Cause::Pinch => "pinch",
            Cause::Key => "key",
            Cause::DoubleClick => "double-click",
            Cause::Click => "click",
            Cause::Command => "command",
        }
    }
}

/// Where a change stands in its gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// A gesture starts (a drag); the value is the one before it.
    Begin,
    /// A gesture goes on.
    Update,
    /// A gesture ends; the value is the final one.
    End,
    /// A gesture is cancelled; the value is the one before it, restored.
    Cancel,
    /// A change in one step (a wheel notch, a key, a double click, a
    /// command).
    Once,
}

impl Phase {
    pub fn name(self) -> &'static str {
        match self {
            Phase::Begin => "begin",
            Phase::Update => "update",
            Phase::End => "end",
            Phase::Cancel => "cancel",
            Phase::Once => "once",
        }
    }
}

/// An image canvas's gestures, as data so an input profile can remap
/// them: the pointer's from the profile in force, the keys as by default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasGestures {
    /// The button that drags a handle and the comparison's split, and
    /// clicks a handle.
    pub pan_button: PointerButton,
    /// Held: a drag pans anywhere, handles included.
    pub pan_key: Key,
    /// During a gesture: back to where it started, no trace.
    pub cancel: Key,
    /// The pointer's gestures on the canvas (the profile's
    /// `canvas.image` scope, a plain primary double click from its
    /// option when the scope binds none).
    pub pointer: ViewGestures,
    /// Keys when the canvas has the focus: the next ladder step up.
    pub zoom_in: &'static [Key],
    /// The next ladder step down.
    pub zoom_out: &'static [Key],
    /// Fit the image.
    pub fit: Key,
    /// 100 %.
    pub actual: Key,
    /// 200 %.
    pub double: Key,
    /// Held with the arrows: pan five times further.
    pub coarse: Modifiers,
    /// Held: shows the "before" image (a quasimode).
    pub before: Key,
}

impl CanvasGestures {
    /// What a pointer map says, the keys as by default.
    pub fn from_map(map: &PointerMap) -> CanvasGestures {
        let mut pointer = ViewGestures::from_map(map, SCOPE_IMAGE);
        let primary = &mut pointer.double_click[0][slot(Button::Primary)];
        if *primary == ViewAction::Nothing {
            *primary = match map.options.image_double_click {
                ImageDoubleClick::Fit => ViewAction::Fit,
                ImageDoubleClick::Leave => ViewAction::Leave,
                ImageDoubleClick::Nothing => ViewAction::Nothing,
            };
        }
        CanvasGestures {
            pan_button: PointerButton::Primary,
            pan_key: Key::Space,
            cancel: Key::Escape,
            pointer,
            zoom_in: &[Key::Plus, Key::Equals],
            zoom_out: &[Key::Minus],
            fit: Key::Num0,
            actual: Key::Num1,
            double: Key::Num2,
            coarse: Modifiers::SHIFT,
            before: Key::Backslash,
        }
    }
}

impl Default for CanvasGestures {
    /// The default pointer profile's.
    fn default() -> Self {
        CanvasGestures::from_map(&crate::pointer::default_map())
    }
}

const GESTURES: Slot<CanvasGestures> = Slot::new("viewport.gestures");

/// The image canvases' gestures in a context: those set, else the
/// pointer profile's.
pub fn canvas_gestures(ctx: &Context) -> CanvasGestures {
    GESTURES
        .get(ctx)
        .unwrap_or_else(|| CanvasGestures::from_map(&crate::pointer::map(ctx)))
}

/// Sets the image canvases' gestures in a context, over the pointer
/// profile's.
pub fn set_canvas_gestures(ctx: &Context, gestures: CanvasGestures) {
    GESTURES.set(ctx, gestures);
}

/// What a canvas keeps between frames for its gestures.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GestureState {
    /// A pan going on, and the view it started from (Escape goes back
    /// to it).
    pub pan: Option<View>,
    /// The wheel landed on 100 % and is held there until it stops.
    pub detent: bool,
}

/// A zoomable, pannable view the canvas gestures drive: its view and
/// mapping this frame, and what it does with a change.
pub trait ZoomPan {
    /// The view shown now.
    fn view(&self) -> View;
    /// The mapping of the view shown now.
    fn mapping(&self) -> Mapping;
    /// The gestures' memory between frames.
    fn gesture(&mut self) -> &mut GestureState;
    /// Proposes a change; returns whether it was applied (a hook may
    /// refuse it). A `Cancel` is always applied.
    fn change(&mut self, to: View, cause: Cause, phase: Phase) -> bool;
    /// A gesture begins or ends without a change of its own.
    fn signal(&mut self, phase: Phase, cause: Cause) {
        let _ = (phase, cause);
    }
    /// The profile's "leave the view" ([`ViewAction::Leave`]).
    fn leave(&mut self) {}
    /// A double click at `at`: the view it leads to. By default, the
    /// profile's action (`default`); a hook may run it or not.
    fn double_click(
        &mut self,
        at: Pos2,
        default: &mut dyn FnMut() -> Option<View>,
    ) -> Option<View> {
        let _ = at;
        default()
    }
}

/// The buttons a gesture can use.
const BUTTONS: [PointerButton; 5] = [
    PointerButton::Primary,
    PointerButton::Secondary,
    PointerButton::Middle,
    PointerButton::Extra1,
    PointerButton::Extra2,
];

/// Whether the pan key is held over the canvas (a drag then pans,
/// whatever is under the pointer).
pub fn pan_key_held(ui: &Ui, response: &Response, g: &CanvasGestures) -> bool {
    response.hovered() && ui.input(|i| i.key_down(g.pan_key))
}

/// A widget over the image (an overlay of the application's) claimed
/// this gesture of the secondary button where it started: the profile's
/// binding leaves it to that widget.
fn claimed(ui: &Ui, b: PointerButton, gesture: Secondary) -> bool {
    b == PointerButton::Secondary && claim::claimed(ui.ctx(), gesture).is_some()
}

/// The button of a drag that starts this frame and pans with the keys
/// held, as the profile says (or any button with the pan key held).
fn pan_starts(ui: &Ui, response: &Response, g: &CanvasGestures, pan_key: bool) -> bool {
    if pan_key && response.drag_started() {
        return true;
    }
    let modifiers = ui.input(|i| i.modifiers);
    BUTTONS.into_iter().any(|b| {
        response.drag_started_by(b)
            && g.pointer.drag_pans(b, modifiers)
            && !claimed(ui, b, Secondary::Drag)
    })
}

/// A drag that pans (as the profile says, or with the pan key held):
/// the image follows the pointer; Escape puts it back.
pub fn pan(ui: &Ui, response: &Response, g: &CanvasGestures, pan_key: bool, t: &mut impl ZoomPan) {
    if pan_starts(ui, response, g, pan_key) && t.gesture().pan.is_none() {
        t.gesture().pan = Some(t.view());
        t.signal(Phase::Begin, Cause::Pan);
    }
    let Some(start) = t.gesture().pan else {
        return;
    };
    if crate::focus::cancel_pressed(ui.ctx(), g.cancel) {
        t.gesture().pan = None;
        t.change(start, Cause::Pan, Phase::Cancel);
        return;
    }
    let delta = response.drag_delta();
    if delta != Vec2::ZERO {
        let to = t.mapping().panned(delta);
        t.change(to, Cause::Pan, Phase::Update);
    }
    if response.drag_stopped() || !response.dragged() && !response.drag_started() {
        t.gesture().pan = None;
        t.signal(Phase::End, Cause::Pan);
    }
}

/// The view a click-like action leads to from `view` (`None`: no
/// change).
pub fn click_view(action: ViewAction, at: Pos2, view: &View, m: &Mapping) -> Option<View> {
    match action {
        ViewAction::Fit => Some(View::fit()),
        ViewAction::ZoomToggle => Some(if view.is_fit() {
            m.zoom_around(at, 1.0)
        } else {
            View::fit()
        }),
        // 100 %, then 200 %, then fit (from fit or any other zoom: 100 %).
        ViewAction::ZoomCycle => Some(if view.is_fit() {
            m.zoom_around(at, 1.0)
        } else if (m.zoom - 1.0).abs() < 1e-6 {
            m.zoom_around(at, 2.0)
        } else if (m.zoom - 2.0).abs() < 1e-6 {
            View::fit()
        } else {
            m.zoom_around(at, 1.0)
        }),
        _ => None,
    }
}

/// A click the profile gives a view action (a middle click cycling the
/// zoom, a primary click toggling fit and 100 %).
pub fn click(ui: &Ui, response: &Response, g: &CanvasGestures, t: &mut impl ZoomPan) {
    let modifiers = ui.input(|i| i.modifiers);
    for b in BUTTONS {
        if !response.clicked_by(b) || claimed(ui, b, Secondary::Click) {
            continue;
        }
        let action = g.pointer.click_action(b, modifiers);
        let m = t.mapping();
        let at = response.hover_pos().unwrap_or(m.rect.center());
        if action == ViewAction::Leave {
            t.leave();
        } else if let Some(to) = click_view(action, at, &t.view(), &m) {
            t.change(to, Cause::Click, Phase::Once);
        }
    }
}

/// A primary double click: the profile's view action (fit, 100 % and
/// back, the zoom cycle, leave), through [`ZoomPan::double_click`].
pub fn double_click(ui: &Ui, response: &Response, g: &CanvasGestures, t: &mut impl ZoomPan) {
    if !response.double_clicked() {
        return;
    }
    let modifiers = ui.input(|i| i.modifiers);
    let action = g
        .pointer
        .double_click_action(PointerButton::Primary, modifiers);
    let m = t.mapping();
    let at = response.hover_pos().unwrap_or(m.rect.center());
    let fit = t.view().is_fit();
    // The default action: leaving the view is a signal, sent only when
    // the default runs (without a hook, or when the hook calls it).
    let mut leave = false;
    let mut default = || match action {
        ViewAction::Leave => {
            leave = true;
            None
        }
        ViewAction::Fit => Some(View::fit()),
        ViewAction::ZoomToggle => Some(if fit {
            m.zoom_around(at, 1.0)
        } else {
            View::fit()
        }),
        ViewAction::ZoomCycle => Some(if fit {
            m.zoom_around(at, 1.0)
        } else if (m.zoom - 1.0).abs() < 1e-6 {
            m.zoom_around(at, 2.0)
        } else {
            View::fit()
        }),
        _ => None,
    };
    let to = t.double_click(at, &mut default);
    if leave {
        t.leave();
    }
    if let Some(to) = to {
        t.change(to, Cause::DoubleClick, Phase::Once);
    }
}

/// The wheel, a scroll and a pinch, raw, as the profile says: zoom
/// around the pointer (holding at 100 % while the wheel goes on, unless
/// free), or pan. Only while the canvas is hovered: the wheel is then
/// taken from the panel around.
pub fn wheel(ui: &Ui, response: &Response, g: &CanvasGestures, t: &mut impl ZoomPan) {
    if !response.hovered() {
        t.gesture().detent = false;
        return;
    }
    let steps = view_wheel(ui.ctx(), &g.pointer);
    let mut moved = false;
    for step in steps {
        moved = true;
        let m = t.mapping();
        let pointer = response.hover_pos().unwrap_or(m.rect.center());
        match step {
            ViewWheel::Zoom {
                points,
                free,
                pinch,
            } => {
                let cause = if pinch { Cause::Pinch } else { Cause::Wheel };
                if !free && t.gesture().detent {
                    // Held on 100 % until the wheel stops.
                    continue;
                }
                let z = if free {
                    (m.zoom * wheel_factor(points)).clamp(model::MIN_ZOOM, model::MAX_ZOOM)
                } else {
                    model::wheel_zoom(m.zoom, points)
                };
                if !free {
                    t.gesture().detent = z == 1.0 && m.zoom != 1.0;
                }
                t.change(m.zoom_around(pointer, z), cause, Phase::Once);
            }
            ViewWheel::Pan(delta) => {
                t.change(m.panned(delta), Cause::Wheel, Phase::Once);
            }
        }
    }
    if !moved {
        t.gesture().detent = false;
    }
}

/// The keys, for a canvas with the keyboard (the caller says when): a
/// ladder step up or down, fit, 100 % and 200 % around the centre, and
/// with `arrows` the arrows pan (Shift: further). Not during a pan.
pub fn keys(ui: &Ui, g: &CanvasGestures, arrows: bool, t: &mut impl ZoomPan) {
    if t.gesture().pan.is_some() {
        return;
    }
    let m = t.mapping();
    let center = m.rect.center();
    let pressed = |k: Key| ui.input(|i| i.key_pressed(k));
    let to = if g.zoom_in.iter().any(|k| pressed(*k)) {
        Some(m.zoom_around(center, model::zoom_in(m.zoom)))
    } else if g.zoom_out.iter().any(|k| pressed(*k)) {
        Some(m.zoom_around(center, model::zoom_out(m.zoom)))
    } else if pressed(g.fit) {
        Some(View::fit())
    } else if pressed(g.actual) {
        Some(m.zoom_around(center, 1.0))
    } else if pressed(g.double) {
        Some(m.zoom_around(center, 2.0))
    } else if arrows {
        let coarse = !g.coarse.is_none() && ui.input(|i| i.modifiers.matches_logically(g.coarse));
        let step = m.rect.size() * if coarse { 0.5 } else { 0.1 };
        let mut d = Vec2::ZERO;
        if pressed(Key::ArrowLeft) {
            d.x += step.x;
        }
        if pressed(Key::ArrowRight) {
            d.x -= step.x;
        }
        if pressed(Key::ArrowUp) {
            d.y += step.y;
        }
        if pressed(Key::ArrowDown) {
            d.y -= step.y;
        }
        (d != Vec2::ZERO).then(|| m.panned(d))
    } else {
        None
    };
    if let Some(to) = to {
        t.change(to, Cause::Key, Phase::Once);
    }
}
