//! A focus you can see: the focus plugin rings what the keyboard focused, not
//! what a click did, and leaves alone a widget showing its own focus.

use egui::{Id, Rect, Sense, Ui, vec2};
use egui_kittest::Harness;
use egui_pop_core::focus;
use egui_pop_core::theme::{ThemeSpec, Tokens};
use egui_pop_test::themed;
use egui_pop_test::walk::{self, TAB};

const SIZE: egui::Vec2 = vec2(240.0, 120.0);

fn page<'a>(ui: impl FnMut(&mut Ui) + 'a) -> Harness<'a> {
    let mut h = themed(&ThemeSpec::default(), SIZE, ui);
    focus::install(&h.ctx);
    let _ = h.run_ok();
    h
}

/// How many outlines of the `focus.ring` colour the last pass painted on a
/// rectangle: a focused button's own look may be one.
fn rings(h: &Harness<'_>, rect: Rect) -> usize {
    let ring = Tokens::of(&h.ctx).focus_ring;
    h.output()
        .shapes
        .iter()
        .filter(|c| match &c.shape {
            egui::Shape::Rect(r) => {
                r.stroke.color == ring && r.stroke.width > 0.0 && r.rect == rect
            }
            _ => false,
        })
        .count()
}

/// A press and a release of the primary button at `pos`.
fn click(h: &mut Harness<'_>, pos: egui::Pos2) {
    h.event(egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        let _ = h.run_ok();
    }
}

fn buttons(ui: &mut Ui) {
    let _ = ui.button("First");
    let _ = ui.button("Second");
}

#[test]
fn tab_rings_a_plain_button() {
    let mut h = page(buttons);
    let stop = walk::press(&mut h, TAB).expect("a stop");
    assert_eq!(stop.name, "First");
    assert!(focus::ring_shown(&h.ctx));
    // A focused button's own look may be of the same colour: one more than
    // without the plugin.
    let mut plain = themed(&ThemeSpec::default(), SIZE, buttons);
    let _ = plain.run_ok();
    let bare = walk::press(&mut plain, TAB).expect("a stop");
    assert_eq!(
        rings(&h, stop.rect),
        rings(&plain, bare.rect) + 1,
        "Tab shows a ring"
    );
}

/// Two boxes taking the focus on a click, as a canvas does.
fn boxes(ui: &mut Ui) {
    for name in ["One", "Two"] {
        let r = ui.allocate_response(vec2(60.0, 30.0), Sense::click());
        if r.clicked() {
            r.request_focus();
        }
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    }
}

#[test]
fn a_click_focuses_without_a_ring_and_the_keyboard_brings_it_back() {
    let mut h = page(boxes);
    let one = walk::press(&mut h, TAB).expect("a stop");
    assert_eq!(rings(&h, one.rect), 1, "Tab shows a ring");
    let two = walk::press(&mut h, TAB).expect("a stop");
    click(&mut h, one.rect.center());
    assert_eq!(h.ctx.memory(|m| m.focused()), Some(one.id));
    assert!(!focus::ring_shown(&h.ctx));
    assert_eq!(rings(&h, one.rect), 0, "a click shows none");
    // The keyboard again: the ring is back.
    let next = walk::press(&mut h, TAB).expect("a stop");
    assert_eq!(next.id, two.id);
    assert_eq!(rings(&h, two.rect), 1);
}

#[test]
fn a_widget_showing_its_own_focus_gets_no_ring() {
    let mut h = page(|ui| {
        let r = ui.allocate_response(vec2(60.0, 30.0), Sense::click());
        if r.has_focus() {
            focus::own_ring(ui.ctx(), r.id);
        }
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Own"));
    });
    let stop = walk::press(&mut h, TAB).expect("a stop");
    assert_eq!(stop.name, "Own");
    assert_eq!(rings(&h, stop.rect), 0);
}

#[test]
fn a_text_field_shows_its_focus_itself() {
    let mut text = String::new();
    let mut h = page(move |ui| {
        let r = ui.add(egui::TextEdit::singleline(&mut text).id(Id::unique("field")));
        egui_pop_core::a11y::name(&r, egui::Role::TextInput, "Field");
    });
    let stop = walk::press(&mut h, TAB).expect("a stop");
    assert_eq!(stop.id, Id::unique("field"));
    let ring = Tokens::of(&h.ctx).focus_ring;
    // egui's own outline for a focused field is the selection stroke; the
    // plugin adds nothing of the ring's colour unless that is the same colour.
    let selection = h.ctx.global_style().visuals.selection.stroke.color;
    if selection != ring {
        assert_eq!(rings(&h, stop.rect), 0);
    }
}

/// A grid-like container, as a thumbnail grid is: a click focuses it, the
/// arrows move a cursor inside it and leave the focus where it is, and it
/// draws its own ring only while the focus is visible.
fn container(ui: &mut Ui) {
    let id = Id::new("container");
    let rect = Rect::from_min_size(ui.max_rect().min + vec2(10.0, 10.0), vec2(120.0, 60.0));
    let r = ui.interact(rect, id, Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Grid, true, "Grid"));
    if r.clicked() {
        r.request_focus();
    }
    if r.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            );
        });
        focus::own_ring(ui.ctx(), id);
    }
    if focus::shows_ring(&r) {
        let ring = Tokens::of(ui.ctx()).focus_ring;
        ui.painter().rect_stroke(
            rect,
            0.0,
            egui::Stroke::new(2.0, ring),
            egui::StrokeKind::Inside,
        );
    }
}

/// The `:focus-visible` rule: a click focuses with no ring, Tab and an arrow
/// show it (the arrow without moving the focus), the next click hides it.
/// The focus itself, and what AccessKit says of it, stay the same.
#[test]
fn the_ring_shows_on_keyboard_navigation_only() {
    let mut h = page(container);
    let rect = Rect::from_min_size(egui::pos2(10.0, 10.0), vec2(120.0, 60.0));
    let id = Id::new("container");
    let focused = |h: &Harness<'_>| h.ctx.memory(|m| m.focused());

    click(&mut h, rect.center());
    assert_eq!(focused(&h), Some(id), "a click focuses");
    assert!(!focus::ring_shown(&h.ctx));
    assert_eq!(rings(&h, rect), 0, "a click shows no ring");

    let stop = walk::press(&mut h, walk::SHIFT_TAB).expect("a stop");
    assert_eq!(stop.id, id, "the only stop keeps the focus");
    assert!(focus::ring_shown(&h.ctx));
    assert_eq!(rings(&h, rect), 1, "Tab shows the ring");

    click(&mut h, rect.center());
    assert_eq!(focused(&h), Some(id));
    assert_eq!(rings(&h, rect), 0, "a click hides it");

    h.key_press(egui::Key::ArrowDown);
    let _ = h.run_ok();
    assert_eq!(
        focused(&h),
        Some(id),
        "an arrow leaves the focus where it is"
    );
    assert_eq!(rings(&h, rect), 1, "an arrow shows the ring");

    click(&mut h, rect.center());
    assert_eq!(focused(&h), Some(id), "the focus stays");
    assert_eq!(rings(&h, rect), 0, "a click hides the ring again");
}

/// Without the focus plugin, nothing tracks the pointer and the keys: a
/// widget drawing its own ring keeps drawing it whenever it has the focus.
#[test]
fn without_the_plugin_the_focus_always_shows() {
    let mut h = themed(&ThemeSpec::default(), SIZE, container);
    let _ = h.run_ok();
    let rect = Rect::from_min_size(egui::pos2(10.0, 10.0), vec2(120.0, 60.0));
    click(&mut h, rect.center());
    assert!(focus::ring_shown(&h.ctx));
    assert_eq!(rings(&h, rect), 1);
}
