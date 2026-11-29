//! The segmented control driven as a user would: a radio group of named
//! options, a click, the arrows, Home and End, disabled options passed
//! over, and a row too narrow folding its last options into a menu.

use egui::Key;
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_pop_core::widgets::{
    SegmentOption, SegmentOverflow, Segmented, segment_fit, segment_step,
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    List,
    Grid,
    Columns,
    Map,
}

struct State {
    mode: Mode,
    changes: u32,
    overflow: SegmentOverflow,
    map_enabled: bool,
}

fn app(width: f32, overflow: SegmentOverflow) -> Harness<'static, State> {
    Harness::builder()
        .with_size(egui::vec2(width, 120.0))
        .build_ui_state(
            |ui, s: &mut State| {
                let r = ui.add(
                    Segmented::new(
                        "test.modes",
                        &mut s.mode,
                        [
                            SegmentOption::new(Mode::List, "List").tip("A list"),
                            SegmentOption::new(Mode::Grid, "Grid"),
                            SegmentOption::new(Mode::Columns, "Columns"),
                            SegmentOption::new(Mode::Map, "Map").enabled(s.map_enabled),
                        ],
                    )
                    .name("View")
                    .overflow(s.overflow),
                );
                if r.changed() {
                    s.changes += 1;
                }
            },
            State {
                mode: Mode::Grid,
                changes: 0,
                overflow,
                map_enabled: true,
            },
        )
}

fn checked(h: &Harness<'static, State>, label: &str) -> Option<Toggled> {
    h.get_by_role_and_label(Role::RadioButton, label)
        .accesskit_node()
        .toggled()
}

#[test]
fn the_options_are_radio_buttons_of_a_named_group_the_selected_checked() {
    let mut h = app(400.0, SegmentOverflow::Menu);
    h.run();
    let group = h.get_by_role_and_label(Role::RadioGroup, "View");
    assert_eq!(group.query_all_by_role(Role::RadioButton).count(), 4);
    assert_eq!(checked(&h, "Grid"), Some(Toggled::True));
    assert_eq!(checked(&h, "List"), Some(Toggled::False));
    assert!(h.query_by_label("More choices: View").is_none(), "all fit");
}

#[test]
fn a_click_selects_and_reports_a_change_once() {
    let mut h = app(400.0, SegmentOverflow::Menu);
    h.run();
    h.get_by_role_and_label(Role::RadioButton, "Columns")
        .click();
    h.run();
    assert_eq!(h.state().mode, Mode::Columns);
    assert_eq!(h.state().changes, 1);
    assert_eq!(checked(&h, "Columns"), Some(Toggled::True));
    // A click on the selected option changes nothing.
    h.get_by_role_and_label(Role::RadioButton, "Columns")
        .click();
    h.run();
    assert_eq!(h.state().changes, 1);
}

#[test]
fn the_arrows_home_and_end_select_and_move_the_keyboard() {
    let mut h = app(400.0, SegmentOverflow::Menu);
    h.run();
    h.get_by_role_and_label(Role::RadioButton, "Grid").focus();
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    assert_eq!(h.state().mode, Mode::Columns);
    assert!(
        h.get_by_role_and_label(Role::RadioButton, "Columns")
            .is_focused()
    );
    h.key_press(Key::End);
    h.run();
    assert_eq!(h.state().mode, Mode::Map);
    // Round from the last to the first.
    h.key_press(Key::ArrowRight);
    h.run();
    assert_eq!(h.state().mode, Mode::List);
    h.key_press(Key::ArrowLeft);
    h.run();
    assert_eq!(h.state().mode, Mode::Map);
    h.key_press(Key::Home);
    h.run();
    assert_eq!(h.state().mode, Mode::List);
    assert!(
        h.get_by_role_and_label(Role::RadioButton, "List")
            .is_focused()
    );
    assert_eq!(h.state().changes, 5);
}

#[test]
fn a_disabled_option_is_passed_over_by_the_keys() {
    let mut h = app(400.0, SegmentOverflow::Menu);
    h.state_mut().map_enabled = false;
    h.state_mut().mode = Mode::Columns;
    h.run();
    h.get_by_role_and_label(Role::RadioButton, "Columns")
        .focus();
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    assert_eq!(h.state().mode, Mode::List, "Map is passed over");
    h.key_press(Key::End);
    h.run();
    assert_eq!(h.state().mode, Mode::Columns);
}

#[test]
fn too_narrow_a_row_folds_its_last_options_into_a_menu_keeping_the_selected() {
    let mut h = app(150.0, SegmentOverflow::Menu);
    h.run();
    h.run();
    let shown: Vec<String> = h
        .query_all_by_role(Role::RadioButton)
        .filter_map(|n| n.accesskit_node().label())
        .collect();
    assert!(shown.len() < 4, "some options folded: {shown:?}");
    assert!(shown.contains(&"Grid".to_owned()), "the selected stays");
    let more = h.get_by_label("More choices: View");
    assert_eq!(more.accesskit_node().role(), Role::Button);
    more.click();
    h.run();
    h.get_by_role_and_label(Role::RadioButton, "Map").click();
    h.run();
    h.run();
    assert_eq!(h.state().mode, Mode::Map);
    // The selected option comes into the row.
    assert_eq!(checked(&h, "Map"), Some(Toggled::True));
}

#[test]
fn a_wrapping_row_shows_every_option_without_a_menu() {
    let mut h = app(150.0, SegmentOverflow::Wrap);
    h.run();
    assert_eq!(h.query_all_by_role(Role::RadioButton).count(), 4);
    assert!(h.query_by_label("More choices: View").is_none());
}

#[test]
fn a_step_goes_round_and_passes_disabled_options_over() {
    let all = [true, true, true];
    assert_eq!(segment_step(&all, 0, Key::ArrowRight), Some(1));
    assert_eq!(segment_step(&all, 2, Key::ArrowRight), Some(0));
    assert_eq!(segment_step(&all, 0, Key::ArrowLeft), Some(2));
    assert_eq!(segment_step(&all, 1, Key::Home), Some(0));
    assert_eq!(segment_step(&all, 1, Key::End), Some(2));
    assert_eq!(segment_step(&all, 0, Key::Home), None, "already there");
    assert_eq!(segment_step(&all, 0, Key::ArrowUp), None);
    let some = [false, true, false, true];
    assert_eq!(segment_step(&some, 1, Key::ArrowRight), Some(3));
    assert_eq!(segment_step(&some, 3, Key::ArrowRight), Some(1));
    assert_eq!(segment_step(&some, 3, Key::Home), Some(1));
    assert_eq!(segment_step(&some, 1, Key::End), Some(3));
    assert_eq!(segment_step(&[true], 0, Key::ArrowRight), None);
    assert_eq!(segment_step(&[false, false], 0, Key::End), None);
}

#[test]
fn a_fit_keeps_the_start_and_the_selected_beside_the_more_button() {
    let w = [40.0, 40.0, 40.0, 40.0];
    assert_eq!(segment_fit(&w, 20.0, 160.0, Some(3)), [0, 1, 2, 3]);
    assert_eq!(segment_fit(&w, 20.0, 110.0, Some(0)), [0, 1]);
    assert_eq!(segment_fit(&w, 20.0, 110.0, Some(3)), [0, 3]);
    assert_eq!(
        segment_fit(&w, 20.0, 10.0, Some(2)),
        [2],
        "the selected even alone"
    );
    assert_eq!(segment_fit(&w, 20.0, 110.0, None), [0, 1]);
}
