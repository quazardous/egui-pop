//! The activity wizard: a window of its own walking a task through steps,
//! each showing registered panels in fixed regions; Next waits for the
//! step to be ready; Finish is the one moment the application commits;
//! Cancel and the window's close commit nothing; the panels it hosts can
//! be neither dragged out nor reopened elsewhere, and nothing docks in its
//! window.

use std::cell::RefCell;
use std::rc::Rc;

use egui::{Event, Modifiers, PointerButton, Pos2, ViewportId};
use egui_pop_api::activity_wizard::{ActivityHooks, ActivityStep, ActivityWizard, WizardEnd};
use egui_pop_api::app::AppHandle;
use egui_pop_api::bus::{OpenPlace, PanelOpenAsk};
use egui_pop_api::windows::{WindowId, WindowSpec};
use egui_pop_api::{App, Ctx, Plugin, PluginError};
use egui_pop_model::ids::{PanelId, PluginId};
use egui_pop_model::panels::{Area, PanelSpec};
use egui_pop_test::windows::MultiWindow;

const SOURCES: PanelId = PanelId::from_static("demo.sources");
const PHOTOS: PanelId = PanelId::from_static("demo.photos");
const DETAIL: PanelId = PanelId::from_static("demo.detail");
const OPTIONS: PanelId = PanelId::from_static("demo.options");
/// A panel of the main window's, not hosted by the wizard.
const NOTICES: PanelId = PanelId::from_static("demo.notices");

struct Demo;

impl Plugin for Demo {
    fn id(&self) -> PluginId {
        PluginId::from_static("demo")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        for (id, title, body) in [
            (SOURCES, "Sources", "sources body"),
            (PHOTOS, "Photos", "photos body"),
            (DETAIL, "Detail", "detail body"),
            (OPTIONS, "Options", "options body"),
            (NOTICES, "Notices", "notices body"),
        ] {
            ctx.panel(
                PanelSpec::new(id, title, Area::Bottom).closed(),
                move |ui, _| {
                    ui.label(body);
                },
            )?;
        }
        Ok(())
    }
}

/// What the hooks saw: the steps entered, what was committed, cancels.
#[derive(Default)]
struct Seen {
    entered: Vec<String>,
    committed: Vec<String>,
    cancelled: u32,
    /// Whether the sources step lets the person go on.
    picked: bool,
}

struct Hooks(Rc<RefCell<Seen>>);

impl ActivityHooks for Hooks {
    fn ready(&mut self, _: &AppHandle, step: &str) -> Result<(), String> {
        if step == "sources" && !self.0.borrow().picked {
            return Err("Pick a source first".into());
        }
        Ok(())
    }

    fn entered(&mut self, _: &AppHandle, step: &str) {
        self.0.borrow_mut().entered.push(step.to_string());
    }

    fn finish(&mut self, _: &AppHandle) -> Result<(), String> {
        self.0.borrow_mut().committed.push("import".into());
        Ok(())
    }

    fn cancel(&mut self, _: &AppHandle) {
        self.0.borrow_mut().cancelled += 1;
    }
}

fn wizard(seen: &Rc<RefCell<Seen>>) -> ActivityWizard {
    ActivityWizard::new("import", "Import", Hooks(seen.clone()))
        .step(ActivityStep::new("sources", "Sources").region(Area::Center, SOURCES))
        .step(
            ActivityStep::new("photos", "Photos")
                .region(Area::StartSide, SOURCES)
                .region(Area::Center, PHOTOS)
                .region(Area::EndSide, DETAIL),
        )
        .step(ActivityStep::new("options", "Options").region(Area::Center, OPTIONS))
        .finish_verb("Import")
}

/// A multi-window app with the wizard opened; its viewport.
fn opened(seen: &Rc<RefCell<Seen>>) -> (MultiWindow, ViewportId) {
    let mut m = MultiWindow::new(|ctx| App::builder().plugin(Demo).build(ctx).unwrap());
    m.app().open_activity_wizard(
        WindowSpec::new("import", "Import").size([900.0, 600.0]),
        wizard(seen),
    );
    m.root_pass();
    let v = m.app().window_viewport(&"import".into()).unwrap();
    m.window_pass(v);
    m.window_pass(v);
    (m, v)
}

fn click_named(m: &mut MultiWindow, v: ViewportId, name: &str) {
    let (rect, _) = m
        .node(v, name)
        .unwrap_or_else(|| panic!("no `{name}` in {:?}", m.names(v)));
    m.click(v, rect.center());
    m.window_pass(v);
}

fn has(m: &MultiWindow, v: ViewportId, name: &str) -> bool {
    m.names(v).iter().any(|n| n == name)
}

#[test]
fn the_wizard_walks_its_steps_and_commits_only_on_finish() {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let (mut m, v) = opened(&seen);
    // Step 1: its region's panel, Next greyed until a source is picked.
    assert!(has(&m, v, "sources body"), "{:?}", m.names(v));
    assert!(!has(&m, v, "photos body"));
    let (_, disabled) = m.node(v, "Next").unwrap();
    assert!(disabled, "Next waits for the step to be ready");
    click_named(&mut m, v, "Next");
    assert!(seen.borrow().entered.is_empty());
    seen.borrow_mut().picked = true;
    m.window_pass(v);
    click_named(&mut m, v, "Next");
    // Step 2: three regions, Back appears.
    for body in ["sources body", "photos body", "detail body"] {
        assert!(has(&m, v, body), "{body} in {:?}", m.names(v));
    }
    assert!(has(&m, v, "Back"));
    click_named(&mut m, v, "Back");
    assert!(!has(&m, v, "photos body"));
    click_named(&mut m, v, "Next");
    click_named(&mut m, v, "Next");
    // Last step: Finish carries the application's verb.
    assert!(has(&m, v, "options body"));
    assert!(seen.borrow().committed.is_empty(), "nothing before Finish");
    click_named(&mut m, v, "Import");
    m.root_pass();
    assert_eq!(
        seen.borrow().entered,
        ["photos", "sources", "photos", "options"]
    );
    assert_eq!(seen.borrow().committed, ["import"]);
    assert_eq!(seen.borrow().cancelled, 0);
    // Its window closed; its panels free again.
    assert!(m.app().window_viewport(&"import".into()).is_none());
    assert_eq!(m.app().wizard_holding(&PHOTOS), None);
}

#[test]
fn cancel_and_closing_the_window_commit_nothing() {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let (mut m, v) = opened(&seen);
    click_named(&mut m, v, "Cancel");
    m.root_pass();
    assert_eq!(seen.borrow().cancelled, 1);
    assert!(seen.borrow().committed.is_empty());
    assert!(m.app().window_viewport(&"import".into()).is_none());

    let seen = Rc::new(RefCell::new(Seen::default()));
    let (mut m, v) = opened(&seen);
    m.request_close(v);
    m.window_pass(v);
    m.root_pass();
    assert_eq!(seen.borrow().cancelled, 1);
    assert!(seen.borrow().committed.is_empty());
    assert_eq!(m.app().wizard_holding(&SOURCES), None);

    // Closed by the application, unseen by the wizard: its panels free.
    let seen = Rc::new(RefCell::new(Seen::default()));
    let (mut m, _) = opened(&seen);
    assert!(m.app().wizard_holding(&SOURCES).is_some());
    m.app().close_window(&WindowId::new("import"));
    m.root_pass();
    let shown: Vec<_> = m.app().windows().into_iter().map(|w| w.id).collect();
    assert_eq!(m.app().wizard_holding(&SOURCES), None, "{shown:?}");
}

#[test]
fn a_hosted_panel_stays_in_its_fixed_region() {
    let seen = Rc::new(RefCell::new(Seen {
        picked: true,
        ..Seen::default()
    }));
    let (mut m, v) = opened(&seen);
    click_named(&mut m, v, "Next");
    let layout_before = m.app().layout();
    // A drag from the photos panel to the start side: no tab to drag, no
    // drop target; nothing moves.
    let (from, _) = m.node(v, "photos body").unwrap();
    let (to, _) = m.node(v, "sources body").unwrap();
    let press = |pos: Pos2, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    m.queue(v, Event::PointerMoved(from.center()));
    m.queue(v, press(from.center(), true));
    m.window_pass(v);
    for t in [0.25, 0.5, 0.75, 1.0] {
        m.queue(v, Event::PointerMoved(from.center().lerp(to.center(), t)));
        m.window_pass(v);
    }
    m.queue(v, press(to.center(), false));
    m.window_pass(v);
    m.window_pass(v);
    assert_eq!(m.app().layout(), layout_before, "the layout is untouched");
    let (still, _) = m.node(v, "photos body").unwrap();
    assert_eq!(still, from, "the photos panel is where it was");
    // Nor can it be opened elsewhere while the wizard holds it: the
    // wizard comes to the front instead.
    let window = WindowId::new("import");
    assert_eq!(m.app().wizard_holding(&PHOTOS), Some(window));
    let ask = PanelOpenAsk::new(PHOTOS.as_str(), OpenPlace::Area(Area::Bottom), "test");
    let refused = m.app().open_panel(ask.origin("main"));
    assert!(refused.is_err(), "{refused:?}");
    m.root_pass();
    assert_eq!(m.app().layout().area_of(&PHOTOS), None);
}

#[test]
fn nothing_docks_in_the_wizards_window() {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let (m, _) = opened(&seen);
    // Asked from the wizard's window (its menu, a key): the main window.
    let ask = PanelOpenAsk::new(NOTICES.as_str(), OpenPlace::Last, "test");
    m.app().open_panel(ask.origin("import")).unwrap();
    let layout = m.app().layout();
    assert_eq!(layout.window_place(&NOTICES), None);
    assert_eq!(layout.area_of(&NOTICES), Some(Area::Bottom));
    assert!(layout.window_areas("import").is_none());
}

#[test]
fn the_wizard_ends_once_and_says_how() {
    let seen = Rc::new(RefCell::new(Seen {
        picked: true,
        ..Seen::default()
    }));
    let mut m = MultiWindow::new(|ctx| App::builder().plugin(Demo).build(ctx).unwrap());
    let app = m.app().clone();
    let mut w = wizard(&seen);
    assert!(w.finish(&app).is_err(), "Finish waits for the last step");
    w.go_to(&app, 2).unwrap();
    assert_eq!(w.step_id(), Some("options"));
    w.finish(&app).unwrap();
    assert_eq!(w.ended(), Some(WizardEnd::Finished));
    w.cancel(&app);
    assert_eq!(seen.borrow().cancelled, 0, "ended already");
    m.root_pass();
}
