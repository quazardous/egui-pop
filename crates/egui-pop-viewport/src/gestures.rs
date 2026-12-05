//! The viewport's gestures, as data so an input profile can remap them.
//! The pointer's come from the pointer profile in force
//! (`egui_pop_core::pointer`, `docs/pointer-gestures.md`): what the
//! wheel, a scroll, a pinch, each click, double click and drag does with
//! each set of modifiers ([`ViewGestures`]); [`set_gestures`] sets them
//! outright. They follow the shared interaction grammar:
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! - **Space held**: a drag pans, whatever is under the pointer (a handle
//!   included);
//! - **Escape** during a gesture puts things back as they were, with no
//!   trace (a `Cancel` signal);
//! - **double click** on the canvas: the profile's view action (fit by
//!   default, or leave the view); on a handle, that handle's reset;
//! - **the wheel** over the canvas zooms around the pointer or pans, as
//!   the profile says; over a handle it adjusts that handle's quantity;
//! - a primary drag on a handle moves it, whatever the profile.

use egui::Context;
use egui_pop_core::model::pointer::SCOPE_GRAPH;
use egui_pop_core::pointer::{self as pointer_map};

/// The views' gestures and their action, shared with every zoomable view
/// (`egui_pop_core::pointer::view`).
pub use egui_pop_core::pointer::view::{ViewAction, ViewGestures};

/// The viewport's gestures: the image canvas's, shared with each pane of
/// the library's comparison (`egui_pop_core::pointer::view`, which runs
/// them).
pub use egui_pop_core::pointer::view::CanvasGestures as Gestures;

/// What the pointer does in a view's scope with the modifiers held now,
/// in words (`Wheel: zoom · MiddleDrag: pan`): a canvas's hint, empty
/// when nothing is bound with them.
pub fn hint(ctx: &Context, scope: &str) -> String {
    use crate::strings as s;
    use egui_pop_core::strings::tr;
    let modifiers = ctx.input(|i| i.modifiers);
    let map = pointer_map::map(ctx);
    pointer_map::hint(&map, scope, modifiers, |command| {
        let key = match ViewAction::of(command) {
            ViewAction::Nothing => return None,
            ViewAction::Zoom => &s::HINT_ZOOM,
            ViewAction::ZoomFree => &s::HINT_ZOOM_FREE,
            ViewAction::Pan => &s::HINT_PAN,
            ViewAction::PanX => &s::HINT_PAN_X,
            ViewAction::PanY => &s::HINT_PAN_Y,
            ViewAction::ZoomCycle => &s::HINT_ZOOM_CYCLE,
            ViewAction::Fit => &s::HINT_FIT,
            ViewAction::ZoomToggle => &s::HINT_ZOOM_TOGGLE,
            ViewAction::Leave => &s::HINT_LEAVE,
        };
        Some(tr(ctx, key))
    })
}

/// The node graph's pointer gestures in a context (its
/// `canvas.graph` scope).
pub fn graph_gestures(ctx: &Context) -> ViewGestures {
    ViewGestures::from_map(&pointer_map::map(ctx), SCOPE_GRAPH)
}

/// The viewports' gestures in a context: those set, else the pointer
/// profile's.
pub fn gestures(ctx: &Context) -> Gestures {
    egui_pop_core::pointer::view::canvas_gestures(ctx)
}

/// Sets the viewports' gestures in a context, over the pointer
/// profile's (the comparison's panes follow them too).
pub fn set_gestures(ctx: &Context, gestures: Gestures) {
    egui_pop_core::pointer::view::set_canvas_gestures(ctx, gestures);
}
