//! The thumbnail grid's pending cells (`ThumbGrid::expected_len`): cells
//! laid out for images counted but not arrived, never items (kittest).

use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use egui_pop_views::library::grid::{
    LibraryItems, LibraryState, Signal, Thumb, ThumbGrid, ThumbSource,
};

/// `n` images arrived of a query.
struct Shoot(usize);

impl LibraryItems<u32> for Shoot {
    fn len(&self) -> usize {
        self.0
    }
    fn key(&self, i: usize) -> u32 {
        i as u32
    }
    fn label(&self, i: usize) -> String {
        format!("IMG_{i:05}")
    }
}

struct Thumbs;

impl ThumbSource<u32> for Thumbs {
    fn thumb(&self, _: &u32, _: u32) -> Thumb {
        Thumb::Pending { average: None }
    }
}

struct Grid {
    state: LibraryState<u32>,
    arrived: usize,
    expected: usize,
    signals: Vec<Signal<u32>>,
    built: usize,
    columns: usize,
}

fn grid(arrived: usize, expected: usize) -> Harness<'static, Grid> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .build_ui_state(
            |ui, g: &mut Grid| {
                let out = ThumbGrid::new("grid").expected_len(g.expected).show(
                    ui,
                    &mut g.state,
                    &Shoot(g.arrived),
                    &Thumbs,
                );
                g.built = out.built;
                g.columns = out.columns;
                g.signals.extend(out.signals);
            },
            Grid {
                state: LibraryState::new("shoot"),
                arrived,
                expected,
                signals: Vec::new(),
                built: 0,
                columns: 0,
            },
        );
    h.run();
    h
}

fn loading(number: usize, total: usize) -> String {
    format!("Loading image {number} of {total}")
}

fn cursor(h: &Harness<'_, Grid>) -> Option<u32> {
    h.state().state.selection().cursor().copied()
}

/// Scrolls the grid by `lines` wheel lines down.
fn wheel(h: &mut Harness<'_, Grid>, lines: f32) {
    h.hover_at(egui::pos2(400.0, 300.0));
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -lines),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    // The scroll animates over a few passes.
    h.run_steps(60);
}

#[test]
fn pending_cells_give_the_full_content_height() {
    let mut full = grid(100, 0);
    let mut partial = grid(10, 100);
    assert_eq!(full.state().columns, partial.state().columns);
    assert_eq!(
        full.state().built,
        partial.state().built,
        "a screenful of cells, pending ones included"
    );
    wheel(&mut full, 10_000.0);
    wheel(&mut partial, 10_000.0);
    let last_real = full.get_by_label("IMG_00099").rect();
    let last_pending = partial.get_by_label(&loading(100, 100)).rect();
    assert_eq!(
        last_real, last_pending,
        "the same height, scrolled to the same end"
    );
}

#[test]
fn pending_cells_are_neither_clicked_nor_selected_by_ctrl_a() {
    let mut h = grid(10, 40);
    h.get_by_label(&loading(15, 40)).click();
    h.run();
    assert!(h.state().signals.is_empty(), "{:?}", h.state().signals);
    assert!(h.state().state.selection().is_empty());
    h.get_by_label("IMG_00000").click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run();
    let keys: Vec<u32> = (0..10).collect();
    assert_eq!(h.state().state.selection().keys(), keys.as_slice());
    // A rubber band across real and pending cells takes the real ones.
    let a = h.get_by_label("IMG_00008").rect().center();
    let b = h.get_by_label(&loading(20, 40)).rect().center();
    h.drag_at(a);
    h.run();
    for i in 1..=4 {
        h.hover_at(a + (b - a) * (i as f32 / 4.0));
        h.run();
    }
    h.drop_at(b);
    h.run();
    assert!(
        h.state().state.selection().keys().iter().all(|&k| k < 10),
        "{:?}",
        h.state().state.selection().keys()
    );
    assert!(
        !h.state()
            .signals
            .iter()
            .any(|s| matches!(s, Signal::Activate { .. } | Signal::DragOut { .. }))
    );
}

#[test]
fn the_keyboard_stops_at_the_last_real_image() {
    let mut h = grid(10, 40);
    let cols = h.state().columns as u32;
    assert!(cols > 1 && cols < 10, "{cols} columns");
    h.get_by_label("IMG_00009").click();
    h.run();
    assert_eq!(cursor(&h), Some(9));
    for key in [Key::ArrowRight, Key::ArrowDown, Key::PageDown, Key::End] {
        h.key_press(key);
        h.run();
        assert_eq!(cursor(&h), Some(9), "{key:?}");
    }
    // From the row above, down lands on a real image or stays.
    let above = 9 - cols;
    h.get_by_label(&format!("IMG_{above:05}")).click();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert_eq!(cursor(&h), Some(9));
    h.state_mut().signals.clear();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().signals, [Signal::Activate { key: 9 }]);
}

#[test]
fn arriving_images_take_the_pending_cells_in_order() {
    let mut h = grid(10, 40);
    assert!(h.query_by_label("IMG_00010").is_none());
    let place = h.get_by_label(&loading(11, 40)).rect();
    h.state_mut().arrived = 11;
    h.run();
    assert_eq!(h.get_by_label("IMG_00010").rect(), place);
    assert!(h.query_by_label(&loading(11, 40)).is_none());
    assert!(h.query_by_label(&loading(12, 40)).is_some());
    // All arrived: nothing pending.
    h.state_mut().arrived = 40;
    h.run();
    assert_eq!(h.query_all_by_label_contains("Loading image").count(), 0);
    // More than expected: no pending tail either.
    h.state_mut().arrived = 50;
    h.run();
    assert_eq!(h.query_all_by_label_contains("Loading image").count(), 0);
    assert_eq!(h.state().state.shown(), 50);
}
