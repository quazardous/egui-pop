//! One gesture implementation for every image canvas (kittest): each
//! gesture of the pointer profiles, on the image viewport and on a pane
//! of the comparison of the same size showing an image of the same size,
//! from the same view, makes the same `View` change, under Photoshop's
//! profile and darktable's.

use egui::{
    Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, Rect, TextureId, Vec2, vec2,
};
use egui_kittest::Harness;
use egui_pop_core::model::pointer::{self, PointerMap};
use egui_pop_core::pointer::view::{View, Zoom};
use egui_pop_core::theme::Tokens;
use egui_pop_viewport::{Viewport, ViewportState};
use egui_pop_views::library::compare::{CompareState, CompareView, Pane};
use egui_pop_views::library::grid::{Thumb, ThumbSource};

const IMAGE: [u32; 2] = [3000, 2000];
const WINDOW: Vec2 = vec2(700.0, 500.0);

struct Photo;

impl ThumbSource<u64> for Photo {
    fn thumb(&self, _: &u64, _: u32) -> Thumb {
        Thumb::Ready {
            texture: TextureId::User(1),
            size: [600, 400],
        }
    }
}

/// A canvas under test: its view now and where it lies.
trait Canvas {
    fn view(&self) -> View;
    fn room(&self) -> Rect;
}

struct CompareBench {
    state: CompareState,
    room: Rect,
}

impl Canvas for CompareBench {
    fn view(&self) -> View {
        self.state.view(0, true)
    }
    fn room(&self) -> Rect {
        self.room
    }
}

struct ImageBench {
    state: ViewportState,
    view: View,
    size: Vec2,
    room: Rect,
}

impl Canvas for ImageBench {
    fn view(&self) -> View {
        self.view
    }
    fn room(&self) -> Rect {
        self.room
    }
}

fn use_profile(ctx: &egui::Context, id: &str) {
    egui_pop_core::pointer::set_map(ctx, PointerMap::from_profile(pointer::profile(id).unwrap()));
}

fn compare(profile: &str, start: View) -> Harness<'static, CompareBench> {
    let mut state = CompareState::new();
    state.set_view(0, true, start);
    let mut h = Harness::builder().with_size(WINDOW).build_ui_state(
        |ui, b: &mut CompareBench| {
            let panes = [Pane::new(1u64, "P").size(IMAGE)];
            let out = CompareView::new("compare").show(ui, &mut b.state, &panes, &Photo);
            b.room = out.panes[0].shrink(Tokens::of(ui.ctx()).space.xs);
        },
        CompareBench {
            state,
            room: Rect::NOTHING,
        },
    );
    use_profile(&h.ctx, profile);
    h.run();
    h
}

fn image(profile: &str, start: View, size: Vec2) -> Harness<'static, ImageBench> {
    let mut h = Harness::builder().with_size(WINDOW).build_ui_state(
        |ui, b: &mut ImageBench| {
            let out = Viewport::new("image").image_size(IMAGE).size(b.size).show(
                ui,
                &mut b.state,
                &mut b.view,
            );
            b.room = out.response.rect;
        },
        ImageBench {
            state: ViewportState::new(),
            view: start,
            size,
            room: Rect::NOTHING,
        },
    );
    use_profile(&h.ctx, profile);
    h.run();
    h
}

#[derive(Clone, Copy, Debug)]
enum Gesture {
    Wheel(Modifiers),
    Pinch,
    /// Two fingers on a trackpad: a scroll in points.
    TwoFingers,
    Drag,
    /// The secondary button's drag, which pans only with Space held.
    SpaceDrag,
    DoubleClick,
    MiddleClick,
    Key(Key),
}

fn press(h: &mut Harness<'_, impl Canvas>, at: Pos2, button: PointerButton, pressed: bool) {
    h.event(Event::PointerButton {
        pos: at,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    });
    h.run();
}

fn key(h: &mut Harness<'_, impl Canvas>, key: Key, pressed: bool) {
    h.event(Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    h.run();
}

fn drag(h: &mut Harness<'_, impl Canvas>, at: Pos2, button: PointerButton) {
    press(h, at, button, true);
    let mut p = at;
    for _ in 0..6 {
        p += vec2(9.0, -5.0);
        h.event(Event::PointerMoved(p));
        h.run();
    }
    press(h, p, button, false);
}

/// Does `g` at `offset` from the canvas's centre.
fn apply(h: &mut Harness<'_, impl Canvas>, g: Gesture, offset: Vec2) {
    let at = h.state().room().center() + offset;
    h.event(Event::PointerMoved(at));
    h.run();
    let wheel = |unit, delta, modifiers| Event::MouseWheel {
        unit,
        delta,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers,
    };
    match g {
        Gesture::Wheel(m) => {
            h.event(wheel(MouseWheelUnit::Line, vec2(0.0, 2.0), m));
            h.run();
        }
        Gesture::Pinch => {
            h.event(Event::Zoom(1.25));
            h.run();
        }
        Gesture::TwoFingers => {
            h.event(wheel(
                MouseWheelUnit::Point,
                vec2(14.0, -30.0),
                Modifiers::NONE,
            ));
            h.run();
        }
        Gesture::Drag => drag(h, at, PointerButton::Primary),
        Gesture::SpaceDrag => {
            key(h, Key::Space, true);
            drag(h, at, PointerButton::Secondary);
            key(h, Key::Space, false);
        }
        Gesture::DoubleClick => {
            press(h, at, PointerButton::Primary, true);
            press(h, at, PointerButton::Primary, false);
            press(h, at, PointerButton::Primary, true);
            press(h, at, PointerButton::Primary, false);
        }
        Gesture::MiddleClick => {
            press(h, at, PointerButton::Middle, true);
            press(h, at, PointerButton::Middle, false);
        }
        Gesture::Key(k) => {
            // A click hands the canvas the keyboard first.
            press(h, at, PointerButton::Primary, true);
            press(h, at, PointerButton::Primary, false);
            key(h, k, true);
            key(h, k, false);
        }
    }
    h.run();
}

fn same(a: View, b: View) -> bool {
    match (a.zoom, b.zoom) {
        (Zoom::Fit, Zoom::Fit) => true,
        (Zoom::Px(x), Zoom::Px(y)) => {
            // Half a physical pixel of the view, in image pixels.
            let tol = 0.6 / x.min(y);
            (x - y).abs() < 1e-6 * x.max(1.0)
                && (a.center[0] - b.center[0]).abs() < tol
                && (a.center[1] - b.center[1]).abs() < tol
        }
        _ => false,
    }
}

#[test]
fn every_gesture_changes_the_view_alike_in_the_image_and_a_compare_pane() {
    let gestures = [
        Gesture::Wheel(Modifiers::NONE),
        Gesture::Wheel(Modifiers::CTRL),
        Gesture::Wheel(Modifiers::ALT),
        Gesture::Wheel(Modifiers::SHIFT),
        Gesture::Pinch,
        Gesture::TwoFingers,
        Gesture::Drag,
        Gesture::SpaceDrag,
        Gesture::DoubleClick,
        Gesture::MiddleClick,
        Gesture::Key(Key::Plus),
        Gesture::Key(Key::Minus),
    ];
    let starts = [View::fit(), View::at(0.3, [1400.0, 900.0])];
    let offset = vec2(37.0, -21.0);
    let mut moved = 0;
    let mut failures = Vec::new();
    for profile in ["photoshop", "darktable"] {
        for start in starts {
            for g in gestures {
                let mut c = compare(profile, start);
                let room = c.state().room;
                let mut i = image(profile, start, room.size());
                assert_eq!(
                    i.state().room.size(),
                    room.size(),
                    "the image viewport is the pane's size"
                );
                apply(&mut c, g, offset);
                apply(&mut i, g, offset);
                let (cv, iv) = (c.state().view(), i.state().view());
                if iv != start {
                    moved += 1;
                }
                if !same(cv, iv) {
                    failures.push(format!(
                        "{profile}, from {start:?}, {g:?}: image {iv:?}, compare {cv:?}"
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    // The table means something: most gestures do change the view.
    assert!(
        moved >= 30,
        "only {moved} gestures changed the image's view"
    );
}
