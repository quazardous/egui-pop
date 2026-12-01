//! A focus you can see: the ring the focus plugin paints around the focused
//! widget, part of the focus plugin ([`focus::install`](crate::focus::install)).
//!
//! egui's widgets draw no focus ring: a focused button has the pressed
//! button's look, and other widgets show nothing. So at the end of each pass
//! the plugin outlines the focused widget with the `focus.ring` token, inside
//! the part of it that is shown (a ring never spills out of the area that
//! clips the widget).
//!
//! Only while the focus is *visible*, the web's `:focus-visible` rule, as
//! GTK's and Qt's focus flags have it too. Each window keeps one flag:
//!
//! - it turns **on** at a press of a navigation key (Tab and Shift+Tab, the
//!   arrows, Home, End, Page Up, Page Down), even when the focus stays where
//!   it is (an arrow moving a grid's cursor), and when the focus moves with
//!   no pointer lately (F6, a command or its shortcut, a screen reader);
//! - it turns **off** at any press of the pointer.
//!
//! So a click focuses without a ring, and the ring goes at the next press of
//! the pointer. The flag changes only what is drawn: where the keyboard goes,
//! and the focus AccessKit reports, stay the same.
//!
//! A widget that shows its focus itself (egui-pop's sliders, fields, views,
//! the graph, the viewport) says so with [`own_ring`](crate::focus::own_ring)
//! each pass, and gets none; it draws its own ring only while
//! [`ring_shown`](crate::focus::ring_shown) says so (a kit state from
//! [`State::from_response`](crate::kit::State::from_response) does it for
//! it). egui's text fields show theirs on a click too, as the web's do, and
//! are left alone.

use egui::{Context, CornerRadius, Id, Stroke, StrokeKind};

use crate::state::{lock, shared_in_window};
use crate::theme::Tokens;

/// The ring's width, in points.
const WIDTH: f32 = 2.0;

#[derive(Debug, Default)]
struct Ring {
    /// The widget holding the focus when last looked at.
    seen: Option<Id>,
    /// Whether the focus is visible: a navigation key pressed, or the focus
    /// moved without the pointer, since the last press of the pointer.
    visible: bool,
    /// Whether a navigation key was pressed this pass.
    key: bool,
    /// The widgets that said this pass that they show their focus.
    own: Vec<Id>,
}

fn ring(ctx: &Context) -> std::sync::Arc<std::sync::Mutex<Ring>> {
    shared_in_window::<Ring>(ctx, "core.focus.ring")
}

/// Says that a widget shows its focus itself this pass.
pub(crate) fn own(ctx: &Context, id: Id) {
    lock(&ring(ctx)).own.push(id);
}

/// Whether the focus is visible where it is now, so that a ring shows: a
/// navigation key this pass, or the flag on and the focus still where the
/// last pass left it (a focus a click moved shows none, even on a pass the
/// flag is still on).
pub(crate) fn visible(ctx: &Context) -> bool {
    let st = ring(ctx);
    let s = lock(&st);
    let focused = ctx.memory(|m| m.focused());
    s.visible && focused.is_some() && (s.key || s.seen == focused)
}

/// The keys that make the focus visible: those that move it, or move a
/// cursor inside the focused widget.
const NAVIGATION: [egui::Key; 9] = [
    egui::Key::Tab,
    egui::Key::ArrowUp,
    egui::Key::ArrowDown,
    egui::Key::ArrowLeft,
    egui::Key::ArrowRight,
    egui::Key::Home,
    egui::Key::End,
    egui::Key::PageUp,
    egui::Key::PageDown,
];

/// Runs at the start of each pass, before widgets read the input (and before
/// a shortcut could consume a key): a press of the pointer hides the ring, a
/// navigation key shows it, both from this pass on.
pub(crate) fn begin_pass(ctx: &Context) {
    let (pointer, key) = ctx.input(|i| {
        let key = i.events.iter().any(|e| {
            matches!(e, egui::Event::Key { key, pressed: true, .. } if NAVIGATION.contains(key))
        });
        (i.pointer.any_pressed(), key)
    });
    let st = ring(ctx);
    let mut s = lock(&st);
    s.key = key;
    if pointer {
        s.visible = false;
    }
    if key {
        s.visible = true;
    }
}

/// Runs at the end of each pass, once every widget is drawn.
pub(crate) fn end_pass(ctx: &Context) {
    let st = ring(ctx);
    let mut s = lock(&st);
    let own = std::mem::take(&mut s.own);
    if ctx.input(|i| i.pointer.any_pressed()) {
        s.visible = false;
    }
    let focused = ctx.memory(|m| m.focused());
    if std::mem::replace(&mut s.seen, focused) != focused {
        s.visible = focused.is_some() && (s.key || !crate::reveal::pointer_lately(ctx));
    }
    let Some(id) = focused.filter(|_| s.visible) else {
        return;
    };
    drop(s);
    if own.contains(&id) || egui::TextEdit::load_state(ctx, id).is_some() {
        return;
    }
    let Some(widget) = ctx.viewport(|v| v.this_pass.widgets.get(id).copied()) else {
        return;
    };
    let shown = widget.interact_rect;
    if !shown.is_positive() {
        return;
    }
    let t = Tokens::of(ctx);
    let radius = CornerRadius::same(t.radius.widget.round().clamp(0.0, 255.0) as u8);
    let w = crate::scale::snap(WIDTH, ctx.pixels_per_point());
    ctx.layer_painter(widget.layer_id)
        .with_clip_rect(shown)
        .rect_stroke(
            widget.rect,
            radius,
            Stroke::new(w, t.focus_ring),
            StrokeKind::Inside,
        );
}
