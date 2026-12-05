//! The panel being drawn (`bus::drawing_panel`), read by a sink of the
//! bus's trace tap: an emit made while a panel draws, its listeners
//! heard and an ask, each tagged with that panel (an instance with its
//! number); the ask paired with its drain after the panels; nothing
//! observed once the guard drops, the tap's counter back to zero.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use egui_kittest::Harness;
use egui_pop_api::bus::BusTrace;
use egui_pop_api::bus::bus_contract::{
    self, FailureKind, HookError, ListenOpts, Point, PointDecl, PointId, PointKind,
};
use egui_pop_api::bus::trace::{Observing, Outcome, Traced};
use egui_pop_api::bus::{self, OpenPlace, PanelOpenAsk};
use egui_pop_api::{App, Ctx, Plugin, PluginError};
use egui_pop_model::ids::{PanelId, PluginId};
use egui_pop_model::panels::{Area, PanelSpec};

/// A view point of the test's own, emitted while a panel draws.
struct Ping;
impl Point for Ping {
    const ID: PointId = PointId::new("test.ping");
    type Input = ();
    type Value = Vec<String>;
}

/// A request asked while a panel draws, heard after the panels.
struct Note;
impl Point for Note {
    const KIND: PointKind = PointKind::Request;
    const ID: PointId = PointId::new("test.note");
    type Input = ();
    type Value = Vec<String>;
}

const PINGER: PanelId = PanelId::from_static("demo.pinger");
const QUIET: PanelId = PanelId::from_static("demo.quiet");
const MANY: PanelId = PanelId::from_static("demo.many");

/// Two panels, one pinging and asking while it draws when `go` is set;
/// a panel with several, each instance pinging.
struct Demo {
    go: Rc<Cell<bool>>,
}

impl Plugin for Demo {
    fn id(&self) -> PluginId {
        PluginId::from_static("demo")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let go = self.go.clone();
        ctx.panel(
            PanelSpec::new(PINGER, "Pinger", Area::EndSide),
            move |ui, app| {
                ui.label("pinger");
                if go.replace(false) {
                    app.bus().alter::<Ping>((), Vec::new());
                    assert!(app.ask::<Note>((), Vec::new()).is_some());
                }
            },
        )?;
        ctx.panel(PanelSpec::new(QUIET, "Quiet", Area::Bottom), |ui, _| {
            ui.label("quiet");
        })?;
        let go = self.go.clone();
        ctx.instance_panel(
            PanelSpec::new(MANY, "Many", Area::Center),
            move |ui, app, inst| {
                ui.label(format!("many {}", inst.number));
                if inst.number == 2 && go.get() {
                    app.bus().alter::<Ping>((), Vec::new());
                }
            },
        )?;
        Ok(())
    }
}

/// What a sink saw: each event and the panel drawn when it was made.
type Seen = Arc<Mutex<Vec<(Traced, Option<String>)>>>;

fn harness(go: Rc<Cell<bool>>) -> Harness<'static, App> {
    let app = App::builder()
        .plugin(Demo { go })
        .build(&egui::Context::default())
        .unwrap();
    let bus = app.handle().bus();
    let refused = bus_contract::declare_all(
        &*bus,
        &[
            PointDecl::of::<Ping>("A test ping."),
            PointDecl::of::<Note>("A test note."),
        ],
    );
    assert!(refused.is_empty(), "{refused:?}");
    bus.listen::<Ping>("test.ok", ListenOpts::new().owner("test"), |_, v| {
        v.push("ok".into());
        Ok(())
    })
    .unwrap();
    bus.listen::<Ping>("test.fails", ListenOpts::new().owner("test"), |_, _| {
        Err(HookError::failed("broken"))
    })
    .unwrap();
    bus.listen::<Note>("test.hear", ListenOpts::new().owner("test"), |_, _| Ok(()))
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 700.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    let handle = h.state().handle().clone();
    handle.set_panel_visible(&PINGER, true);
    handle.set_panel_visible(&QUIET, true);
    h.run();
    h
}

/// Observes the application's bus, tagging each event with the panel
/// being drawn.
fn observe(h: &Harness<'static, App>) -> (Seen, Observing) {
    let seen: Seen = Arc::default();
    let s = seen.clone();
    let bus = h.state().handle().bus();
    let guard = bus
        .trace()
        .expect("egui-pop's kernel offers Trace")
        .observe(move |e| {
            let panel = bus::drawing_panel().map(|d| d.panel().as_str().to_string());
            s.lock().unwrap().push((e.what.clone(), panel));
        });
    (seen, guard)
}

fn pings(seen: &Seen) -> Vec<(Traced, Option<String>)> {
    seen.lock()
        .unwrap()
        .iter()
        .filter(|(w, _)| match w {
            Traced::Emit { point, .. }
            | Traced::Emitted { point, .. }
            | Traced::Heard { point, .. }
            | Traced::Asked { point, .. }
            | Traced::Drained { point, .. } => point.starts_with("test."),
            _ => false,
        })
        .cloned()
        .collect()
}

#[test]
fn outside_a_draw_no_panel_is_drawing_and_nothing_observes() {
    let h = harness(Rc::default());
    assert!(bus::drawing_panel().is_none());
    let bus = h.state().handle().bus();
    assert_eq!(
        bus.trace().unwrap().observers(),
        0,
        "egui-pop itself observes nothing"
    );
}

#[test]
fn an_emit_in_a_panel_draw_is_tagged_with_its_panel_and_its_ask_paired_with_the_drain() {
    let go: Rc<Cell<bool>> = Rc::default();
    let mut h = harness(go.clone());
    let (seen, guard) = observe(&h);
    go.set(true);
    h.step();
    let got = pings(&seen);
    let pinger = Some(PINGER.as_str().to_string());
    // The emit, its two listeners and its end, made while the pinger drew.
    assert!(
        matches!(&got[0], (Traced::Emit { point: "test.ping", ask: None, .. }, p) if *p == pinger),
        "{got:?}"
    );
    assert!(
        matches!(&got[1], (Traced::Heard { listener, outcome: Outcome::Ok, .. }, p)
        if listener == "test.ok" && *p == pinger)
    );
    assert!(
        matches!(&got[2], (Traced::Heard { listener, outcome: Outcome::Failed(FailureKind::Error(e)), .. }, p)
        if listener == "test.fails" && e == "broken" && *p == pinger)
    );
    assert!(matches!(&got[3], (Traced::Emitted { ran: 2, failures: 1, .. }, p) if *p == pinger));
    // The ask, made while it drew; its drain after the panels, under no
    // panel, with the same number.
    let Some((Traced::Asked { ask, .. }, p)) = got.get(4).cloned() else {
        panic!("{got:?}");
    };
    assert_eq!(p, pinger);
    let drained = got
        .iter()
        .find_map(|(w, p)| match w {
            Traced::Drained { ask: a, ran, .. } if *a == ask => Some((ran.clone(), p.clone())),
            _ => None,
        })
        .expect("the ask is drained in the same pass");
    assert_eq!(drained, (vec!["test.hear".to_string()], None));
    // Nothing tagged with the quiet panel.
    let quiet = Some(QUIET.as_str().to_string());
    assert!(got.iter().all(|(_, p)| *p != quiet));

    // The guard dropped: the counter is back to zero, nothing more seen.
    drop(guard);
    assert_eq!(h.state().handle().bus().trace().unwrap().observers(), 0);
    seen.lock().unwrap().clear();
    go.set(true);
    h.step();
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn an_instance_draws_under_its_own_id() {
    let go: Rc<Cell<bool>> = Rc::default();
    let mut h = harness(go.clone());
    let app = h.state().handle().clone();
    app.open_panel(
        PanelOpenAsk::new(MANY.as_str(), OpenPlace::Area(Area::Center), "test").instance("new"),
    )
    .unwrap();
    h.run();
    h.run();
    let (seen, _guard) = observe(&h);
    go.set(true);
    h.step();
    go.set(false);
    let got = pings(&seen);
    assert!(
        got.iter().any(|(w, p)| matches!(
            w,
            Traced::Emit {
                point: "test.ping",
                ..
            }
        ) && p.as_deref() == Some("demo.many#2")),
        "{got:?}"
    );
}

#[test]
fn the_drawing_scope_names_window_viewport_and_topology() {
    let go: Rc<Cell<bool>> = Rc::default();
    let mut h = harness(go.clone());
    let app = h.state().handle().clone();
    app.set_panel_topology(|_, panel, window| {
        (window.is_none() && panel.as_str() == "demo.pinger").then(|| "main#1".to_string())
    });
    let scopes: Arc<Mutex<Vec<String>>> = Arc::default();
    let s = scopes.clone();
    let bus = app.bus();
    let _guard = bus.trace().unwrap().observe(move |e| {
        if matches!(
            e.what,
            Traced::Emit {
                point: "test.ping",
                ..
            }
        ) && let Some(d) = bus::drawing_panel()
        {
            s.lock().unwrap().push(format!(
                "{} window={:?} viewport_root={} topology={:?}",
                d.panel(),
                d.window(),
                d.viewport() == egui::ViewportId::ROOT,
                d.topology()
            ));
        }
    });
    go.set(true);
    h.step();
    assert_eq!(
        *scopes.lock().unwrap(),
        ["demo.pinger window=None viewport_root=true topology=Some(\"main#1\")"]
    );
}
