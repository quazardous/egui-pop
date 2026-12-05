//! The workbench page's second window: an application window with a
//! workbench of its own (the outline on its start side, the console at
//! its bottom, around its content), then its start side folded to a
//! strip and the outline opened from it as a flyout. The window is a
//! real viewport of the test kit's `MultiWindow`, rendered on its own.
//! Its home window: a window whose middle is its centre dock.

use egui::ViewportId;
use egui_kittest::SnapshotOptions;
use egui_pop::model::panels::Area;
use egui_pop_gallery::Options;
use egui_pop_gallery::pages::workbench::{
    HOME_WINDOW, OUTLINE, PROPERTIES, SECOND_WINDOW, open_home_window, open_second_window,
};
use egui_pop_test::snapshot_skip_reason;
use egui_pop_test::windows::MultiWindow;

/// The gallery with the second window open and drawn, or `None` where
/// snapshots are not compared.
fn second() -> Option<(MultiWindow, ViewportId)> {
    if let Some(reason) = snapshot_skip_reason() {
        eprintln!("snapshot skipped: {reason}");
        return None;
    }
    let mut m = MultiWindow::new(|ctx| {
        egui_pop_gallery::builder(&Options::default())
            .build(ctx)
            .unwrap()
    });
    m.root_pass();
    open_second_window(m.app());
    m.root_pass();
    let v = m
        .app()
        .window_viewport(&SECOND_WINDOW.into())
        .expect("the second window");
    m.set_inner_size(v, [720.0, 480.0]);
    for _ in 0..3 {
        m.window_pass(v);
    }
    Some((m, v))
}

fn shot(m: &MultiWindow, v: ViewportId, name: &str) {
    let image = m.render(v).expect("the window renders");
    if let Err(e) =
        egui_kittest::try_image_snapshot_options(&image, name, &SnapshotOptions::default())
    {
        panic!("{e}");
    }
}

#[test]
fn the_second_window_has_a_workbench_of_its_own() {
    let Some((m, v)) = second() else {
        return;
    };
    let layout = m.app().layout();
    assert_eq!(
        layout.window_place(&OUTLINE),
        Some((SECOND_WINDOW, Area::StartSide))
    );
    let names = m.names(v);
    assert!(names.iter().any(|n| n == "Second window"), "{names:?}");
    assert!(names.iter().any(|n| n == "Console"), "{names:?}");
    shot(&m, v, "window-workbench-pop-dark");
}

#[test]
fn the_second_windows_side_folds_and_its_panel_flies_out() {
    let Some((mut m, v)) = second() else {
        return;
    };
    assert!(
        m.app()
            .fold_window_area(SECOND_WINDOW, Area::StartSide, true)
            .unwrap()
            .ok()
    );
    m.window_pass(v);
    m.window_pass(v);
    shot(&m, v, "window-workbench-folded-pop-dark");
    assert!(m.app().open_flyout(&OUTLINE, true).unwrap().ok());
    m.window_pass(v);
    m.window_pass(v);
    shot(&m, v, "window-workbench-flyout-pop-dark");
}

#[test]
fn the_home_window_is_its_centre_dock() {
    let mut m = MultiWindow::new(|ctx| {
        egui_pop_gallery::builder(&Options::default())
            .build(ctx)
            .unwrap()
    });
    m.root_pass();
    open_home_window(m.app());
    m.root_pass();
    let v = m
        .app()
        .window_viewport(&HOME_WINDOW.into())
        .expect("the home window");
    m.set_inner_size(v, [720.0, 480.0]);
    for _ in 0..3 {
        m.window_pass(v);
    }
    assert_eq!(
        m.app().layout().window_place(&PROPERTIES),
        Some((HOME_WINDOW, Area::Center))
    );
    let (tab, _) = m.node(v, "Properties").expect("the properties' tab");
    assert!(tab.left() < 40.0, "the centre is the whole middle: {tab:?}");
}
