//! Each application window's own workbench: panels docked in a window's
//! areas, drawn around its content; `pop.panel.open` placing a panel by
//! rule A (its last place while that window is shown, else the window it
//! was asked from, never a window closed); `pop.panel.home` letting the
//! application choose; the windows' areas saved with the layout.

use std::sync::{Arc, Mutex};

use bus_contract::ListenOpts;
use egui::ViewportId;
use egui_pop_api::bus::{OpenPlace, PanelHome, PanelHomeArea, PanelOpenAsk};
use egui_pop_api::steps::Before;
use egui_pop_api::windows::{WindowId, WindowSpec};
use egui_pop_api::workbench::{Change, STEP_MOVE};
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
    MultiWindow::new(|ctx| {
        let mut b = App::builder().plugin(Demo);
        if layout != Layout::default() {
            b = b.layout(layout);
        }
        b.build(ctx).unwrap()
    })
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

#[test]
fn the_application_may_answer_the_area_with_the_window() {
    let mut m = multi();
    open_window(&mut m, "b");
    open_window(&mut m, "home");
    m.app()
        .bus()
        .listen::<PanelHome>("demo.home", ListenOpts::new(), |_, value| {
            *value = Some("home".to_string());
            Ok(())
        })
        .unwrap();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    m.app()
        .bus()
        .listen::<PanelHomeArea>("demo.home_area", ListenOpts::new(), move |ask, value| {
            seen.lock()
                .unwrap()
                .push((ask.panel.clone(), ask.window.clone()));
            if ask.panel == NOTICES.as_str() {
                *value = Some(Area::Center);
            }
            Ok(())
        })
        .unwrap();
    // The area answered, in the window answered.
    m.app().open_panel(ask(&NOTICES).origin("b")).unwrap();
    assert_eq!(place(&m, &NOTICES), at("home", Area::Center));
    assert_eq!(
        asked.lock().unwrap().as_slice(),
        [(NOTICES.to_string(), "home".to_string())]
    );
    // No area answered: its declared one.
    m.app().open_panel(ask(&OUTLINE).origin("b")).unwrap();
    assert_eq!(place(&m, &OUTLINE), at("home", Area::EndSide));
}

#[test]
fn an_area_answered_alone_applies_in_the_main_window() {
    let m = multi();
    m.app()
        .bus()
        .listen::<PanelHomeArea>("demo.home_area", ListenOpts::new(), |_, value| {
            *value = Some(Area::StartSide);
            Ok(())
        })
        .unwrap();
    m.app().open_panel(ask(&NOTICES).origin("main")).unwrap();
    assert_eq!(place(&m, &NOTICES), at("main", Area::StartSide));
}

/// Window B with the outline on its end side and the notices at its
/// bottom, both drawn.
fn b_with_panels(m: &mut MultiWindow) -> ViewportId {
    let vb = open_window(m, "b");
    m.app().open_panel(ask(&OUTLINE).origin("b")).unwrap();
    m.app().open_panel(ask(&NOTICES).origin("b")).unwrap();
    m.window_pass(vb);
    m.window_pass(vb);
    vb
}

#[test]
fn a_window_area_folds_to_its_strip_and_unfolds() {
    let mut m = multi();
    let vb = b_with_panels(&mut m);
    assert!(m.names(vb).iter().any(|n| n == "outline body"));
    assert!(
        m.app()
            .fold_window_area("b", Area::EndSide, true)
            .unwrap()
            .ok()
    );
    assert!(m.app().layout().window_folded("b", Area::EndSide));
    m.window_pass(vb);
    m.window_pass(vb);
    let names = m.names(vb);
    assert!(!names.iter().any(|n| n == "outline body"), "{names:?}");
    // Its strip: the grip, the outline's icon; the content still drawn.
    assert!(names.iter().any(|n| n == "Outline"), "{names:?}");
    assert!(names.iter().any(|n| n == "b content"), "{names:?}");
    let grip = names
        .iter()
        .find(|n| n.starts_with("Unfold"))
        .cloned()
        .expect("the strip's grip");
    // Saved with the layout.
    let saved = m.app().layout();
    let reloaded = multi_with(saved);
    assert!(reloaded.app().layout().window_folded("b", Area::EndSide));
    // The grip clicked: unfolded.
    let (rect, _) = m.node(vb, &grip).unwrap();
    m.click(vb, rect.center());
    m.window_pass(vb);
    m.window_pass(vb);
    assert!(!m.app().layout().window_folded("b", Area::EndSide));
    assert!(m.names(vb).iter().any(|n| n == "outline body"));
    // The centre never folds.
    assert!(
        !m.app()
            .fold_window_area("b", Area::Center, true)
            .unwrap()
            .ok()
    );
}

#[test]
fn a_folded_window_sides_panel_opens_as_a_flyout() {
    let mut m = multi();
    let vb = b_with_panels(&mut m);
    m.app().fold_window_area("b", Area::EndSide, true);
    m.window_pass(vb);
    // Refused while its area is open, as in the main window.
    assert!(!m.app().open_flyout(&NOTICES, true).unwrap().ok());
    // A click on its strip icon: the outline over the content.
    let (icon, _) = m.node(vb, "Outline").expect("the outline's strip icon");
    m.click(vb, icon.center());
    m.window_pass(vb);
    m.window_pass(vb);
    assert_eq!(m.app().flyout().map(|(p, _)| p), Some(OUTLINE));
    let names = m.names(vb);
    assert!(names.iter().any(|n| n == "outline body"), "{names:?}");
    // The area stays folded; Escape closes the flyout.
    assert!(m.app().layout().window_folded("b", Area::EndSide));
    m.press(vb, egui::Key::Escape, egui::Modifiers::NONE);
    m.window_pass(vb);
    m.window_pass(vb);
    assert_eq!(m.app().flyout(), None);
    assert!(!m.names(vb).iter().any(|n| n == "outline body"));
}

#[test]
fn zen_mode_on_a_window_areas_panel_draws_it_alone_in_that_window() {
    let mut m = multi();
    let vb = b_with_panels(&mut m);
    assert!(m.app().set_zen_panel(&OUTLINE).unwrap().ok());
    m.window_pass(vb);
    m.window_pass(vb);
    let names = m.names(vb);
    assert!(names.iter().any(|n| n == "outline body"), "{names:?}");
    assert!(!names.iter().any(|n| n == "b content"), "{names:?}");
    assert!(!names.iter().any(|n| n == "notices body"), "{names:?}");
    // The main window is left as it is.
    m.root_pass();
    let main = m.names(ViewportId::ROOT);
    assert!(!main.iter().any(|n| n == "outline body"), "{main:?}");
    // Off: the window's areas again.
    m.app().set_zen(false);
    m.window_pass(vb);
    m.window_pass(vb);
    let names = m.names(vb);
    assert!(names.iter().any(|n| n == "b content"), "{names:?}");
    assert!(names.iter().any(|n| n == "notices body"), "{names:?}");
}

/// Presses F6 in a window: its pass dispatches it, the command runs
/// before the main window's next pass, the window draws where it went.
fn f6(m: &mut MultiWindow, v: ViewportId, modifiers: egui::Modifiers) {
    m.press(v, egui::Key::F6, modifiers);
    m.window_pass(v);
    m.root_pass();
    m.window_pass(v);
    m.window_pass(v);
}

#[test]
fn f6_cycles_through_a_windows_areas() {
    // The keys bound, as an application has them.
    let mut m = MultiWindow::new(|ctx| {
        App::builder()
            .plugins(egui_pop_api::DefaultPlugins)
            .plugin(Demo)
            .build(ctx)
            .unwrap()
    });
    m.root_pass();
    let vb = b_with_panels(&mut m);
    m.focus(vb);
    m.window_pass(vb);
    let mut seen = Vec::new();
    for _ in 0..3 {
        f6(&mut m, vb, egui::Modifiers::NONE);
        seen.push(m.app().focused_panel());
    }
    // The end side, then the bottom (by rank), then around again.
    assert_eq!(
        seen,
        [Some(OUTLINE), Some(NOTICES), Some(OUTLINE)],
        "F6's stops"
    );
    f6(&mut m, vb, egui::Modifiers::SHIFT);
    assert_eq!(m.app().focused_panel(), Some(NOTICES));
}

fn send(m: &mut MultiWindow, v: ViewportId, e: egui::Event) {
    m.queue(v, e);
    m.window_pass(v);
}

fn button(at: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// Windows B and C each with a panel in an area: the outline on B's end
/// side, the notices at C's bottom, both drawn.
fn b_and_c(m: &mut MultiWindow) -> (ViewportId, ViewportId) {
    let vb = open_window(m, "b");
    let vc = open_window(m, "c");
    m.app().open_panel(ask(&OUTLINE).origin("b")).unwrap();
    m.app().open_panel(ask(&NOTICES).origin("c")).unwrap();
    for _ in 0..2 {
        m.root_pass();
        m.window_pass(vb);
        m.window_pass(vc);
    }
    (vb, vc)
}

/// Drags the outline's tab out of window B (the button held, the pointer
/// past B's edge), lets it go there, and the system gives the pointer to
/// window C over its notices: C's area takes it (where window positions
/// are hidden, as on Wayland).
fn drag_outline_into_c(m: &mut MultiWindow, vb: ViewportId, vc: ViewportId) {
    let (tab, _) = m.node(vb, "Outline").expect("the outline's tab in B");
    let from = tab.center();
    let (body, _) = m.node(vc, "notices body").expect("the notices in C");
    let to = egui::pos2(from.x + 900.0, from.y);
    send(m, vb, egui::Event::PointerMoved(from));
    send(m, vb, button(from, true));
    for i in 1..=8 {
        let at = from + (to - from) * (i as f32 / 8.0);
        send(m, vb, egui::Event::PointerMoved(at));
        m.window_pass(vc);
    }
    send(m, vb, button(to, false));
    send(m, vb, egui::Event::PointerGone);
    m.queue(vc, egui::Event::PointerMoved(body.center()));
    for _ in 0..4 {
        m.window_pass(vc);
        m.window_pass(vb);
        m.root_pass();
    }
}

#[test]
fn a_tab_dragged_from_one_windows_area_lands_in_anothers() {
    let mut m = multi();
    m.hide_positions();
    let (vb, vc) = b_and_c(&mut m);
    assert_eq!(place(&m, &OUTLINE), at("b", Area::EndSide));
    drag_outline_into_c(&mut m, vb, vc);
    // In C's bottom area, with the notices; B keeps none.
    assert_eq!(place(&m, &OUTLINE), at("c", Area::Bottom));
    assert_eq!(place(&m, &NOTICES), at("c", Area::Bottom));
    assert!(m.app().layout().window_areas("b").is_none());
    m.window_pass(vb);
    m.window_pass(vc);
    m.window_pass(vc);
    assert!(!m.names(vb).iter().any(|n| n == "Outline"));
    assert!(m.names(vc).iter().any(|n| n == "Outline"));
}

#[test]
fn a_tab_moved_to_another_window_keeps_its_place_after_a_reload() {
    let mut m = multi();
    m.hide_positions();
    let (vb, vc) = b_and_c(&mut m);
    drag_outline_into_c(&mut m, vb, vc);
    let saved = Layout::from_json(&m.app().layout().to_json()).unwrap();
    let mut m = multi_with(saved);
    open_window(&mut m, "b");
    let vc = open_window(&mut m, "c");
    m.window_pass(vc);
    assert_eq!(place(&m, &OUTLINE), at("c", Area::Bottom));
    let names = m.names(vc);
    assert!(names.iter().any(|n| n == "Outline"), "{names:?}");
}

/// Watches the `workbench.move` steps: keeps each one's arguments, and
/// vetoes the outline's moves when asked to.
struct Watch {
    veto: Option<PanelId>,
    moves: Arc<Mutex<Vec<serde_json::Value>>>,
}

impl Plugin for Watch {
    fn id(&self) -> PluginId {
        PluginId::from_static("watch")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let (veto, moves) = (self.veto.clone(), self.moves.clone());
        ctx.before(STEP_MOVE, move |_, args| {
            moves.lock().unwrap().push(args.clone());
            if veto.as_ref().is_some_and(|p| args["panel"] == p.as_str()) {
                Before::Veto("the outline stays".into())
            } else {
                Before::Go
            }
        });
        Ok(())
    }
}

/// The demo's panels, with the moves watched (and the outline's vetoed).
fn watched(veto: bool) -> (MultiWindow, Arc<Mutex<Vec<serde_json::Value>>>) {
    watching(veto.then_some(OUTLINE))
}

/// The demo's panels, with the moves watched (and the notices' vetoed).
fn watched_notices(veto: bool) -> (MultiWindow, Arc<Mutex<Vec<serde_json::Value>>>) {
    watching(veto.then_some(NOTICES))
}

/// The demo's panels, with the moves watched (and `veto`'s vetoed).
fn watching(veto: Option<PanelId>) -> (MultiWindow, Arc<Mutex<Vec<serde_json::Value>>>) {
    let moves = Arc::new(Mutex::new(Vec::new()));
    let seen = moves.clone();
    let m = MultiWindow::new(move |ctx| {
        App::builder()
            .plugin(Demo)
            .plugin(Watch { veto, moves: seen })
            .build(ctx)
            .unwrap()
    });
    (m, moves)
}

/// Window B with the outline on its end side and the notices at its
/// bottom, both drawn.
fn b_with_two_areas(m: &mut MultiWindow) -> ViewportId {
    let vb = open_window(m, "b");
    m.app().open_panel(ask(&OUTLINE).origin("b")).unwrap();
    m.app().open_panel(ask(&NOTICES).origin("b")).unwrap();
    for _ in 0..2 {
        m.root_pass();
        m.window_pass(vb);
    }
    vb
}

/// Drags the outline's tab onto the notices' body, in window B.
fn drag_outline_to_bottom(m: &mut MultiWindow, vb: ViewportId) {
    let (tab, _) = m.node(vb, "Outline").expect("the outline's tab in B");
    let (body, _) = m.node(vb, "notices body").expect("the notices in B");
    let (from, to) = (tab.center(), body.center());
    send(m, vb, egui::Event::PointerMoved(from));
    send(m, vb, button(from, true));
    for i in 1..=8 {
        let at = from + (to - from) * (i as f32 / 8.0);
        send(m, vb, egui::Event::PointerMoved(at));
    }
    send(m, vb, button(to, false));
    for _ in 0..3 {
        m.window_pass(vb);
        m.root_pass();
    }
}

#[test]
fn a_plugin_vetoes_a_tab_dropped_in_another_windows_area() {
    let (mut m, moves) = watched(true);
    m.hide_positions();
    let (vb, vc) = b_and_c(&mut m);
    moves.lock().unwrap().clear();
    drag_outline_into_c(&mut m, vb, vc);
    // Its step was asked, and vetoed: back in B, C's bottom as it was.
    let asked = moves.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0]["window"], "c");
    assert_eq!(asked[0]["area"], "bottom");
    assert_eq!(place(&m, &OUTLINE), at("b", Area::EndSide));
    assert_eq!(place(&m, &NOTICES), at("c", Area::Bottom));
    m.window_pass(vb);
    m.window_pass(vc);
    m.window_pass(vb);
    assert!(m.names(vb).iter().any(|n| n == "Outline"));
    assert!(!m.names(vc).iter().any(|n| n == "Outline"));
}

#[test]
fn a_tab_dropped_in_another_windows_area_is_one_move_step() {
    let (mut m, moves) = watched(false);
    m.hide_positions();
    let (vb, vc) = b_and_c(&mut m);
    moves.lock().unwrap().clear();
    drag_outline_into_c(&mut m, vb, vc);
    let asked = moves.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(place(&m, &OUTLINE), at("c", Area::Bottom));
}

#[test]
fn a_plugin_vetoes_a_move_between_one_windows_areas() {
    let (mut m, moves) = watched(true);
    let vb = b_with_two_areas(&mut m);
    moves.lock().unwrap().clear();
    drag_outline_to_bottom(&mut m, vb);
    let asked = moves.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0]["window"], "b");
    assert_eq!(asked[0]["area"], "bottom");
    assert_eq!(place(&m, &OUTLINE), at("b", Area::EndSide));
}

#[test]
fn a_move_between_one_windows_areas_is_one_move_step() {
    let (mut m, moves) = watched(false);
    let vb = b_with_two_areas(&mut m);
    moves.lock().unwrap().clear();
    drag_outline_to_bottom(&mut m, vb);
    let asked = moves.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(place(&m, &OUTLINE), at("b", Area::Bottom));
    assert_eq!(place(&m, &NOTICES), at("b", Area::Bottom));
}

/// The notices detached into a window of their own, and window B with the
/// outline on its end side, both drawn; the notices' window's viewport
/// and B's.
fn detached_and_b(m: &mut MultiWindow) -> (ViewportId, ViewportId) {
    let vb = open_window(m, "b");
    m.app().open_panel(ask(&OUTLINE).origin("b")).unwrap();
    m.app()
        .open_panel(ask(&NOTICES).origin(WindowId::MAIN))
        .unwrap();
    m.root_pass();
    assert!(m.app().detach_panel(&NOTICES).unwrap().ok());
    for _ in 0..2 {
        m.root_pass();
        m.window_pass(vb);
    }
    let vn = egui_pop_api::workbench::window_id(&NOTICES);
    assert!(m.shown_immediate().contains(&vn), "the notices' window");
    (vn, vb)
}

/// Drags the notices' tab out of their window (the button held, the
/// pointer past its edge), lets it go there, and the system gives the
/// pointer to window B over its outline (where window positions are
/// hidden, as on Wayland).
fn drag_notices_into_b(m: &mut MultiWindow, vn: ViewportId, vb: ViewportId) {
    let (tab, _) = m
        .node(vn, "Notices")
        .unwrap_or_else(|| panic!("the notices' tab: {:?}", m.names(vn)));
    let (body, _) = m.node(vb, "outline body").expect("the outline in B");
    let from = tab.center();
    let to = egui::pos2(from.x + 900.0, from.y);
    let root = |m: &mut MultiWindow, e: egui::Event| {
        m.queue(vn, e);
        m.root_pass();
    };
    root(m, egui::Event::PointerMoved(from));
    root(m, button(from, true));
    for i in 1..=8 {
        let at = from + (to - from) * (i as f32 / 8.0);
        root(m, egui::Event::PointerMoved(at));
        m.window_pass(vb);
    }
    root(m, button(to, false));
    root(m, egui::Event::PointerGone);
    m.queue(vb, egui::Event::PointerMoved(body.center()));
    for _ in 0..4 {
        m.window_pass(vb);
        m.root_pass();
    }
}

#[test]
fn a_plugin_vetoes_a_tab_dropped_from_a_detached_window_into_a_windows_area() {
    let (mut m, moves) = watched_notices(true);
    m.hide_positions();
    let (vn, vb) = detached_and_b(&mut m);
    moves.lock().unwrap().clear();
    drag_notices_into_b(&mut m, vn, vb);
    let asked = moves.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0]["window"], "b");
    assert_eq!(asked[0]["area"], "end_side");
    // Back in its own window, not in B.
    let layout = m.app().layout();
    assert_eq!(
        layout.window_of(&NOTICES).map(|w| w.panel.clone()),
        Some(NOTICES)
    );
    assert_eq!(layout.window_place(&NOTICES), None);
    drop(layout);
    m.window_pass(vb);
    assert!(!m.names(vb).iter().any(|n| n == "Notices"));
}

#[test]
fn a_tab_dropped_from_a_detached_window_into_a_windows_area_is_one_move_step() {
    let (mut m, moves) = watched_notices(false);
    m.hide_positions();
    let (vn, vb) = detached_and_b(&mut m);
    moves.lock().unwrap().clear();
    drag_notices_into_b(&mut m, vn, vb);
    let asked = moves.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(place(&m, &NOTICES), at("b", Area::EndSide));
    assert!(m.app().layout().window_of(&NOTICES).is_none());
    m.window_pass(vb);
    m.window_pass(vb);
    assert!(m.names(vb).iter().any(|n| n == "Notices"));
}

/// Opens window `id` whose middle is its centre dock
/// (`WindowSpec::centre_dock`), its content a label, and draws a pass of
/// it; its viewport.
fn open_centre_dock_window(m: &mut MultiWindow, id: &str) -> ViewportId {
    let label = format!("{id} content");
    m.app().open_window(
        WindowSpec::new(id, id.to_uppercase())
            .size([640.0, 480.0])
            .centre_dock(true),
        move |ui, _| {
            ui.label(&label);
        },
    );
    m.root_pass();
    let v = m.app().window_viewport(&id.into()).unwrap();
    m.window_pass(v);
    m.window_pass(v);
    v
}

#[test]
fn a_centre_dock_window_has_no_content_and_its_centre_fills_the_middle() {
    let mut m = multi();
    let vh = open_centre_dock_window(&mut m, "home");
    // No panel yet: the empty centre is drawn and says so, the content
    // is not.
    let names = m.names(vh);
    assert!(!names.iter().any(|n| n == "home content"), "{names:?}");
    let (empty, _) = m.node(vh, "Drop a panel here").expect("the empty centre");
    assert!(
        (empty.center().x - 320.0).abs() < 20.0,
        "the empty centre spans the window, its text in the middle: {empty:?}"
    );
    // No layout entry for a window without panels.
    assert!(m.app().layout().window_areas("home").is_none());
    // A panel in its centre takes the whole middle; the outline on its end
    // side keeps its place beside it.
    m.app()
        .change_workbench(Change::MoveInWindow(NOTICES, "home".into(), Area::Center))
        .unwrap();
    m.app()
        .change_workbench(Change::MoveInWindow(OUTLINE, "home".into(), Area::EndSide))
        .unwrap();
    for _ in 0..3 {
        m.root_pass();
        m.window_pass(vh);
    }
    assert_eq!(place(&m, &NOTICES), at("home", Area::Center));
    let names = m.names(vh);
    assert!(!names.iter().any(|n| n == "home content"), "{names:?}");
    assert!(!names.iter().any(|n| n == "Drop a panel here"), "{names:?}");
    let (tab, _) = m.node(vh, "Notices").expect("the notices' tab");
    let (outline, _) = m.node(vh, "Outline").expect("the outline's tab");
    assert!(
        tab.left() < 40.0,
        "the centre starts at the window's start: {tab:?}"
    );
    assert!(
        outline.left() > 400.0,
        "the end side keeps its place: {outline:?}"
    );
}

#[test]
fn a_window_without_the_centre_dock_keeps_its_content_beside_its_centre() {
    let mut m = multi();
    let vb = open_window(&mut m, "b");
    m.app()
        .change_workbench(Change::MoveInWindow(NOTICES, "b".into(), Area::Center))
        .unwrap();
    for _ in 0..3 {
        m.root_pass();
        m.window_pass(vb);
    }
    let names = m.names(vb);
    assert!(names.iter().any(|n| n == "b content"), "{names:?}");
    let (tab, _) = m.node(vb, "Notices").expect("the notices' tab");
    assert!(
        tab.left() > 200.0,
        "the centre's panels go beside the content: {tab:?}"
    );
}

#[test]
fn a_tab_dropped_in_an_empty_centre_dock_docks_there() {
    let mut m = multi();
    m.hide_positions();
    let vb = open_window(&mut m, "b");
    m.app().open_panel(ask(&OUTLINE).origin("b")).unwrap();
    let vh = open_centre_dock_window(&mut m, "home");
    for _ in 0..2 {
        m.root_pass();
        m.window_pass(vb);
        m.window_pass(vh);
    }
    // The outline's tab dragged out of B, the pointer then over the
    // home window's empty centre.
    let (tab, _) = m.node(vb, "Outline").expect("the outline's tab in B");
    let (empty, _) = m.node(vh, "Drop a panel here").expect("the empty centre");
    let from = tab.center();
    let to = egui::pos2(from.x + 900.0, from.y);
    send(&mut m, vb, egui::Event::PointerMoved(from));
    send(&mut m, vb, button(from, true));
    for i in 1..=8 {
        let at = from + (to - from) * (i as f32 / 8.0);
        send(&mut m, vb, egui::Event::PointerMoved(at));
        m.window_pass(vh);
    }
    send(&mut m, vb, button(to, false));
    send(&mut m, vb, egui::Event::PointerGone);
    m.queue(vh, egui::Event::PointerMoved(empty.center()));
    for _ in 0..4 {
        m.window_pass(vh);
        m.window_pass(vb);
        m.root_pass();
    }
    assert_eq!(place(&m, &OUTLINE), at("home", Area::Center));
    m.window_pass(vh);
    let names = m.names(vh);
    assert!(names.iter().any(|n| n == "outline body"), "{names:?}");
    assert!(!names.iter().any(|n| n == "Drop a panel here"), "{names:?}");
}

/// Declared closed, on the end side, never narrower than 300 points.
const INSPECTOR: PanelId = PanelId::from_static("wide.inspector");

struct Wide;

impl Plugin for Wide {
    fn id(&self) -> PluginId {
        PluginId::from_static("wide")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        ctx.panel(
            PanelSpec::new(INSPECTOR, "Inspector", Area::EndSide)
                .min_size(300.0)
                .closed(),
            |ui, _| {
                ui.label("inspector body");
            },
        )?;
        Ok(())
    }
}

#[test]
fn a_windows_side_area_is_never_narrower_than_its_panels_least_size() {
    // The window's content ends where its end side area begins: the area
    // is at least the window's width less the content's right edge.
    let content_right = Arc::new(Mutex::new(f32::NAN));
    let mut m = MultiWindow::new(|ctx| App::builder().plugin(Wide).build(ctx).unwrap());
    let right = Arc::clone(&content_right);
    m.app().open_window(
        WindowSpec::new("b", "B").size([640.0, 480.0]),
        move |ui, _| {
            *right.lock().unwrap() = ui.max_rect().right();
            ui.label("b content");
        },
    );
    m.root_pass();
    let vb = m.app().window_viewport(&"b".into()).unwrap();
    m.window_pass(vb);
    m.app().open_panel(ask(&INSPECTOR).origin("b")).unwrap();
    assert_eq!(place(&m, &INSPECTOR), at("b", Area::EndSide));
    let side = |m: &mut MultiWindow| {
        for _ in 0..3 {
            m.window_pass(vb);
        }
        assert!(m.names(vb).iter().any(|n| n == "inspector body"));
        640.0 - *content_right.lock().unwrap()
    };
    // Its own least size (`PanelSpec::min_size`), over the window's
    // default share (160 points in a 640-point window).
    let width = side(&mut m);
    assert!(width >= 300.0, "the end side is {width} wide, under 300");
    assert!(width < 420.0, "the end side is {width} wide");
    // The application raises it while it runs, as for the main window.
    m.app()
        .set_shell_panel_min_size(INSPECTOR, Some(420.0.into()));
    let width = side(&mut m);
    assert!(width >= 420.0, "the end side is {width} wide, under 420");
}

/// A place with an arrangement of its own, for the stack of places.
const ALBUM: egui_pop_model::ids::FrameId =
    egui_pop_model::ids::FrameId::from_static("places.album");
/// Declared in the main window's start side.
const TREE: PanelId = PanelId::from_static("places.tree");
/// Declared in the main window's bottom area.
const LOG: PanelId = PanelId::from_static("places.log");

struct Places;

impl Plugin for Places {
    fn id(&self) -> PluginId {
        PluginId::from_static("places")
    }

    fn requires(&self) -> Vec<PluginId> {
        vec![egui_pop_api::contexts::PLUGIN]
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        ctx.panel(PanelSpec::new(TREE, "Tree", Area::StartSide), |ui, _| {
            ui.label("tree body");
        })?
        .panel(PanelSpec::new(LOG, "Log", Area::Bottom), |ui, _| {
            ui.label("log body");
        })?;
        // The album's arrangement knows the main window only: the tree on
        // the end side, the log nowhere.
        let mut album = Layout::default();
        album.place(&TREE, Area::EndSide);
        ctx.arrangement("Album view", album);
        ctx.frame(
            egui_pop_api::contexts::FrameSpec::place(ALBUM, "Album").arrangement("Album view"),
        )?;
        Ok(())
    }
}

#[test]
fn a_place_switch_leaves_the_other_windows_panels_alone() {
    // The owner's report: switching the main window's place emptied the
    // panels docked in another window (its layout was put in whole).
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let mut m = MultiWindow::new(|ctx| {
        App::builder()
            .plugin(egui_pop_api::contexts::ContextsPlugin::default())
            .plugin(Places)
            .plugin(Demo)
            .build(ctx)
            .unwrap()
    });
    let vb = open_window(&mut m, "b");
    m.app()
        .change_workbench(Change::MoveInWindow(LOG, "b".into(), Area::Bottom))
        .unwrap();
    let passes = |m: &mut MultiWindow| {
        for _ in 0..3 {
            m.root_pass();
            m.window_pass(vb);
        }
        assert!(std::time::Instant::now() < deadline, "timed out");
    };
    passes(&mut m);
    assert_eq!(place(&m, &LOG), at("b", Area::Bottom));
    assert_eq!(place(&m, &TREE), at("main", Area::StartSide));
    // The main window enters the album: its arrangement there, window B
    // as it was.
    let app = m.app().clone();
    assert!(egui_pop_api::contexts::enter(&app, ALBUM, serde_json::Value::Null).ok());
    passes(&mut m);
    assert_eq!(place(&m, &TREE), at("main", Area::EndSide));
    assert_eq!(
        place(&m, &LOG),
        at("b", Area::Bottom),
        "{:?}",
        m.app().layout()
    );
    assert!(m.names(vb).iter().any(|n| n == "log body"));
    // Window B changes while the album is shown: a panel opened there.
    m.app().open_panel(ask(&NOTICES).origin("b")).unwrap();
    passes(&mut m);
    assert_eq!(place(&m, &NOTICES), at("b", Area::Bottom));
    // Back to the root: the main window's layout as the root left it,
    // window B as it is now (the root kept the main window's part only).
    assert!(egui_pop_api::contexts::back(&app).ok());
    passes(&mut m);
    assert_eq!(place(&m, &TREE), at("main", Area::StartSide));
    assert_eq!(
        place(&m, &LOG),
        at("b", Area::Bottom),
        "{:?}",
        m.app().layout()
    );
    assert_eq!(
        place(&m, &NOTICES),
        at("b", Area::Bottom),
        "{:?}",
        m.app().layout()
    );
    // Both drawn there as tabs of its bottom area, the notices shown.
    let names = m.names(vb);
    assert!(names.iter().any(|n| n == "Log"), "{names:?}");
    assert!(names.iter().any(|n| n == "notices body"), "{names:?}");
}
