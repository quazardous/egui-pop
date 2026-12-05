//! Nested drop targets (`bus::drag`): a panel's background holds finer
//! targets (a box on a shelf). While a drag lasts, every target that
//! takes its payload is highlighted, wherever the pointer is, and one
//! that refuses it is not; under the pointer the most specific target
//! wins, whatever the order the targets registered in, and only it takes
//! the drop.
//!
//! Every wait is bounded: a fixed number of passes, no loop on a
//! condition.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use egui::{Pos2, Rect, ViewportId, vec2};
use egui_pop_api::bus::drag::{self, Seen};
use egui_pop_api::{App, Ctx, DefaultPlugins, Plugin, PluginError};
use egui_pop_model::ids::{PanelId, PluginId};
use egui_pop_model::panels::{Area, PanelSpec};
use egui_pop_test::windows::MultiWindow;

const SOURCE: PanelId = PanelId::from_static("demo.photos");
const SHELF: PanelId = PanelId::from_static("demo.shelf");

/// The shelf's background, the box on it, a locked drawer that refuses
/// photos, and a tray beside them.
const BACKGROUND: &str = "demo.shelf";
const BOX: &str = "demo.shelf.box";
const DRAWER: &str = "demo.shelf.drawer";
const TRAY: &str = "demo.shelf.tray";

#[derive(Clone, Debug, PartialEq)]
struct Photos(Vec<String>);

/// What each target took, and where each is.
#[derive(Default)]
struct Log {
    took: Vec<String>,
    over: Vec<String>,
    rects: BTreeMap<&'static str, Rect>,
}

type Shared = Arc<Mutex<Log>>;

struct Demo(Shared);

impl Plugin for Demo {
    fn id(&self) -> PluginId {
        PluginId::from_static("demo")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let shared = self.0.clone();
        ctx.panel(
            PanelSpec::new(SOURCE, "Photos", Area::StartSide),
            |ui, _| {
                let r = ui.add(egui::Label::new("Two photos").sense(egui::Sense::drag()));
                if r.drag_started() {
                    drag::start(ui.ctx(), "photos", Photos(vec!["a".into(), "b".into()]));
                }
            },
        )?
        .panel(
            PanelSpec::new(SHELF, "Shelf", Area::Center),
            move |ui, _| {
                let all = ui.allocate_response(ui.available_size(), egui::Sense::hover());
                let at =
                    |dx: f32| Rect::from_min_size(all.rect.min + vec2(dx, 20.0), vec2(60.0, 40.0));
                let rects = [
                    (BOX, at(20.0)),
                    (DRAWER, at(100.0)),
                    (TRAY, at(180.0)),
                    // The background registers last: the order must not
                    // decide which target wins.
                    (BACKGROUND, all.rect),
                ];
                let mut s = shared.lock().unwrap();
                for (id, rect) in rects {
                    s.rects.insert(id, rect);
                    let refuses = id == DRAWER;
                    let seen = drag::target::<Photos>(ui.ctx(), id, rect, |_| {
                        refuses.then(|| "the drawer is locked".to_string())
                    });
                    match seen {
                        Seen::Over { .. } => {
                            s.over.push(id.to_string());
                            if !refuses {
                                drag::verdict(
                                    ui.ctx(),
                                    id,
                                    drag::Action::Add,
                                    Some(format!("Put in {id}")),
                                );
                            }
                        }
                        Seen::Dropped(_) => s.took.push(id.to_string()),
                        _ => {}
                    }
                }
            },
        )?;
        Ok(())
    }
}

fn multi() -> (MultiWindow, Shared) {
    let shared = Shared::default();
    let s = shared.clone();
    let mut m = MultiWindow::new(move |ctx| {
        App::builder()
            .name("Demo")
            .plugins(DefaultPlugins)
            .plugin(Demo(s))
            .build(ctx)
            .unwrap()
    });
    m.root_pass();
    m.root_pass();
    (m, shared)
}

fn send(m: &mut MultiWindow, e: egui::Event) {
    m.queue(ViewportId::ROOT, e);
    m.root_pass();
}

fn button(at: Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn rect(s: &Shared, id: &str) -> Rect {
    *s.lock().unwrap().rects.get(id).expect("drawn")
}

/// Presses the photos and drags them to `to`, the button held: eight
/// moves, then two passes.
fn drag_to(m: &mut MultiWindow, to: Pos2) {
    let (from, _) = m
        .node(ViewportId::ROOT, "Two photos")
        .expect("the photos, by their accessible name");
    let from = from.center();
    send(m, egui::Event::PointerMoved(from));
    send(m, button(from, true));
    for i in 1..=8 {
        send(
            m,
            egui::Event::PointerMoved(from + (to - from) * (i as f32 / 8.0)),
        );
    }
    m.root_pass();
    m.root_pass();
}

/// Over the box on the shelf: every target taking photos is highlighted
/// (the background, the box, the tray), the locked drawer is not; the box
/// is the one under the pointer, the only one seeing the drag over it,
/// and let go, the only one taking the photos.
#[test]
fn a_drag_over_nested_targets_highlights_every_taker_and_drops_on_the_most_specific() {
    let (mut m, s) = multi();
    let to = rect(&s, BOX).center();
    drag_to(&mut m, to);
    let shown = drag::shown(m.ctx()).expect("a drag in progress");
    let mut accepting = shown.accepting.clone();
    accepting.sort();
    assert_eq!(
        accepting,
        [BACKGROUND, BOX, TRAY],
        "every taker highlighted, the refusing drawer not"
    );
    assert_eq!(shown.target.as_deref(), Some(BOX), "the most specific");
    assert_eq!(
        shown.verdict,
        Some(drag::Verdict::Takes(Some(drag::Action::Add)))
    );
    s.lock().unwrap().over.clear();
    m.root_pass();
    assert_eq!(
        s.lock().unwrap().over,
        [BOX],
        "only the box sees the drag over it, not the shelf around it"
    );
    send(&mut m, button(to, false));
    m.root_pass();
    assert_eq!(s.lock().unwrap().took, [BOX], "taken once, by the box");
    assert!(drag::shown(m.ctx()).is_none(), "the drag is over");
}

/// Over the shelf's bare background, it wins: no finer target there.
#[test]
fn a_drop_on_the_background_lands_on_the_background() {
    let (mut m, s) = multi();
    let bg = rect(&s, BACKGROUND);
    let to = Pos2::new(bg.center().x, bg.bottom() - 10.0);
    drag_to(&mut m, to);
    let shown = drag::shown(m.ctx()).expect("a drag in progress");
    assert_eq!(shown.target.as_deref(), Some(BACKGROUND));
    send(&mut m, button(to, false));
    m.root_pass();
    assert_eq!(s.lock().unwrap().took, [BACKGROUND]);
}

/// Over the locked drawer: it is the target under the pointer and
/// refuses, with its reason; not highlighted as a taker, and let go
/// there, nothing takes the photos, not even the shelf around it.
#[test]
fn a_refusing_target_is_not_highlighted_and_its_shelf_does_not_take_its_drop() {
    let (mut m, s) = multi();
    let to = rect(&s, DRAWER).center();
    drag_to(&mut m, to);
    let shown = drag::shown(m.ctx()).expect("a drag in progress");
    assert!(!shown.accepting.iter().any(|a| a == DRAWER));
    assert_eq!(shown.target.as_deref(), Some(DRAWER));
    assert_eq!(shown.verdict, Some(drag::Verdict::Refuses));
    assert_eq!(shown.hint.as_deref(), Some("the drawer is locked"));
    send(&mut m, button(to, false));
    m.root_pass();
    assert!(s.lock().unwrap().took.is_empty(), "refused, not taken");
}
