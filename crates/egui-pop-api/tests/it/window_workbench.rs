//! Each application window's own workbench: panels docked in a window's
//! areas, drawn around its content; `pop.panel.open` placing a panel by
//! rule A (its last place while that window is shown, else the window it
//! was asked from, never a window closed); `pop.panel.home` letting the
//! application choose; the windows' areas saved with the layout.

use std::sync::{Arc, Mutex};

use bus_contract::ListenOpts;
use egui::ViewportId;
use egui_pop_api::bus::{OpenPlace, PanelHome, PanelOpenAsk};
use egui_pop_api::windows::{WindowId, WindowSpec};
use egui_pop_api::workbench::Change;
use egui_pop_api::{App, Ctx, Plugin, PluginError};
use egui_pop_model::ids::{PanelId, PluginId};
use egui_pop_model::layout::{DormantPlace, Layout, Node};
use egui_pop_model::panels::{Area, PanelSpec};
use egui_pop_test::windows::MultiWindow;

/// Declared closed, in the bottom area (as an application's notices).
const NOTICES: PanelId = PanelId::from_static("demo.notices");
/// Declared closed, on the end side.
const OUTLINE: PanelId = PanelId::from_static("demo.outline");

struct Demo;

impl Plugin for Demo {
    fn id(&self) -> PluginId {
        PluginId::from_static("demo")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        ctx.panel(
            PanelSpec::new(NOTICES, "Notices", Area::Bottom).closed(),
            |ui, _| {
                ui.label("notices body");
            },
        )?;
        ctx.panel(
            PanelSpec::new(OUTLINE, "Outline", Area::EndSide).closed(),
            |ui, _| {
                ui.label("outline body");
            },
        )?;
        Ok(())
    }
}

fn multi() -> MultiWindow {
    multi_with(Layout::default())
}

fn multi_with(layout: Layout) -> MultiWindow {
    let m = MultiWindow::new(|ctx| {
        let mut b = App::builder().plugin(Demo);
        if layout != Layout::default() {
            b = b.layout(layout);
        }
        b.build(ctx).unwrap()
    });
    m
}

/// Opens window `id` and draws a pass of it; its viewport.
fn open_window(m: &mut MultiWindow, id: &str) -> ViewportId {
    let label = format!("{id} content");
    m.app().open_window(
        WindowSpec::new(id, id.to_uppercase()).size([640.0, 480.0]),
        move |ui, _| {
            ui.label(&label);
        },
    );
    m.root_pass();
    let v = m.app().window_viewport(&id.into()).unwrap();
    m.window_pass(v);
    v
}

fn ask(panel: &PanelId) -> PanelOpenAsk {
    PanelOpenAsk::new(panel.as_str(), OpenPlace::Last, "test")
}

fn place(m: &MultiWindow, panel: &PanelId) -> Option<(String, Area)> {
    let layout = m.app().layout();
    if let Some((w, a)) = layout.window_place(panel) {
        return Some((w.to_string(), a));
    }
    layout.area_of(panel).map(|a| ("main".to_string(), a))
}

fn at(window: &str, area: Area) -> Option<(String, Area)> {
    Some((window.to_string(), area))
}

#[test]
fn a_panel_opened_from_a_second_window_lands_in_that_window() {
    // The owner's report: Notices opened from the Panels menu of a
    // second window went to the main window's bottom area.
    let mut m = multi();
    let vb = open_window(&mut m, "b");
    // Worked in window B: its menu's command runs there, the origin
    // filled in with it.
    m.focus(vb);
    m.window_pass(vb);
    m.app().open_panel(ask(&NOTICES)).unwrap();
    assert_eq!(place(&m, &NOTICES), at("b", Area::Bottom));
    // Drawn in window B, as a tab of its bottom area, around its content.
    m.window_pass(vb);
    m.window_pass(vb);
    let names = m.names(vb);
    assert!(names.iter().any(|n| n == "Notices"), "{names:?}");
    assert!(names.iter().any(|n| n == "notices body"), "{names:?}");
    assert!(names.iter().any(|n| n == "b content"), "{names:?}");
    // Not in the main window.
    m.root_pass();
    assert!(
        !m.names(ViewportId::ROOT)
            .iter()
            .any(|n| n == "notices body")
    );
}

#[test]
fn the_origin_named_wins_over_the_window_worked_in() {
    let mut m = multi();
    open_window(&mut m, "b");
    open_window(&mut m, "c");
    m.app().open_panel(ask(&OUTLINE).origin("c")).unwrap();
    assert_eq!(place(&m, &OUTLINE), at("c", Area::EndSide));
    // From the main window: its own areas, as before.
    m.app().open_panel(ask(&NOTICES).origin("main")).unwrap();
    assert_eq!(place(&m, &NOTICES), at("main", Area::Bottom));
}

#[test]
fn rule_a_its_last_place_while_that_window_is_shown() {
    let mut m = multi();
    open_window(&mut m, "b");
    m.app().open_panel(ask(&NOTICES).origin("b")).unwrap();
    m.app().change_workbench(Change::Hide(NOTICES));
    assert_eq!(place(&m, &NOTICES), None);
    assert!(matches!(
        m.app().layout().last_place(&NOTICES),
        Some(DormantPlace::InWindow { window, area: Area::Bottom, .. }) if window == "b"
    ));
    // Asked from the main window: back where it was, in window B.
    m.app().open_panel(ask(&NOTICES).origin("main")).unwrap();
    assert_eq!(place(&m, &NOTICES), at("b", Area::Bottom));
}

#[test]
fn rule_a_its_last_window_closed_it_opens_in_the_window_asked_from() {
    let mut m = multi();
    open_window(&mut m, "b");
    open_window(&mut m, "c");
    m.app().open_panel(ask(&NOTICES).origin("b")).unwrap();
    m.app().change_workbench(Change::Hide(NOTICES));
    m.app().close_window(&WindowId::new("b"));
    m.root_pass();
    // Window B is closed: never there, but in C, which asked.
    m.app().open_panel(ask(&NOTICES).origin("c")).unwrap();
    assert_eq!(place(&m, &NOTICES), at("c", Area::Bottom));
}

#[test]
fn rule_a_never_a_window_closed_even_named_as_origin() {
    let mut m = multi();
    open_window(&mut m, "b");
    m.app().close_window(&WindowId::new("b"));
    m.root_pass();
    // Asked from a window gone: the main window, which shows the shell.
    m.app().open_panel(ask(&OUTLINE).origin("b")).unwrap();
    assert_eq!(place(&m, &OUTLINE), at("main", Area::EndSide));
}

#[test]
fn an_area_named_opens_in_the_window_asked_from() {
    let mut m = multi();
    open_window(&mut m, "b");
    let ask = PanelOpenAsk::new(OUTLINE.as_str(), OpenPlace::Area(Area::StartSide), "test");
    m.app().open_panel(ask.origin("b")).unwrap();
    assert_eq!(place(&m, &OUTLINE), at("b", Area::StartSide));
}

#[test]
fn the_application_sends_a_panel_to_its_home_window() {
    let mut m = multi();
    open_window(&mut m, "b");
    open_window(&mut m, "home");
    let choice = Arc::new(Mutex::new(Some("home".to_string())));
    let answer = choice.clone();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    m.app()
        .bus()
        .listen::<PanelHome>("demo.home", ListenOpts::new(), move |ask, value| {
            seen.lock()
                .unwrap()
                .push((ask.panel.clone(), ask.origin.clone()));
            *value = answer.lock().unwrap().clone();
            Ok(())
        })
        .unwrap();
    m.app().open_panel(ask(&NOTICES).origin("b")).unwrap();
    assert_eq!(place(&m, &NOTICES), at("home", Area::Bottom));
    assert_eq!(
        asked.lock().unwrap().as_slice(),
        [(NOTICES.to_string(), Some("b".to_string()))]
    );
    // A home window that is not shown is passed over: rule A.
    *choice.lock().unwrap() = Some("gone".to_string());
    m.app().open_panel(ask(&OUTLINE).origin("b")).unwrap();
    assert_eq!(place(&m, &OUTLINE), at("b", Area::EndSide));
}

#[test]
fn a_windows_areas_are_saved_and_loaded_with_the_layout() {
    let mut m = multi();
    open_window(&mut m, "b");
    m.app().open_panel(ask(&NOTICES).origin("b")).unwrap();
    m.app().open_panel(ask(&OUTLINE).origin("b")).unwrap();
    let saved = m.app().layout();
    let text = saved.to_json();
    let loaded = Layout::from_json(&text).unwrap();
    assert_eq!(loaded, saved);
    let b = loaded.window_areas("b").unwrap();
    assert_eq!(
        b.areas,
        vec![
            (Area::EndSide, Node::tab(OUTLINE)),
            (Area::Bottom, Node::tab(NOTICES)),
        ]
    );
    // A new run with that layout: the window's panels drawn in it again.
    let mut m = multi_with(loaded);
    let vb = open_window(&mut m, "b");
    m.window_pass(vb);
    let names = m.names(vb);
    assert!(names.iter().any(|n| n == "notices body"), "{names:?}");
    assert!(names.iter().any(|n| n == "outline body"), "{names:?}");
    assert_eq!(place(&m, &OUTLINE), at("b", Area::EndSide));
}

#[test]
fn a_layout_from_before_window_areas_loads_by_migration() {
    let v2 = r#"{"version":2,"areas":[["bottom",{"kind":"tabs","panels":["demo.notices"],"active":0}]],"auxiliary":[]}"#;
    let layout = Layout::from_json(v2).unwrap();
    assert!(layout.windows.is_empty());
    assert_eq!(layout.area_of(&NOTICES), Some(Area::Bottom));
}
