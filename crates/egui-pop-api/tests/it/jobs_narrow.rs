//! The jobs list in a narrow panel: each row keeps its actions apart
//! from its title and state (cut with an ellipsis), and folds them into
//! one "…" menu when they leave too little room; every action stays
//! reachable by its accessible name.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use egui::accesskit::{Rect, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_pop_api::bus::JobRowsAsk;
use egui_pop_api::jobs::JobsPlugin;
use egui_pop_api::jobs_centre;
use egui_pop_api::{App, Ctx, Plugin, PluginError};
use egui_pop_model::commands::CommandSpec;
use egui_pop_model::ids::{CommandId, PluginId};
use egui_pop_model::job_rows::{JobRow, RowAction, RowActionKind, RowState};
use egui_pop_model::jobs::JobEventKind;
use serde_json::{Value as Json, json};

const SHOW: CommandId = CommandId::from_static("imports.show");

/// A plugin owning the command the rows' actions run, counting its runs.
struct Imports(Arc<AtomicUsize>);

impl Plugin for Imports {
    fn id(&self) -> PluginId {
        PluginId::from_static("imports")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let runs = self.0.clone();
        ctx.command(
            CommandSpec::new(SHOW, "Show an import", "Imports"),
            move |_| {
                runs.fetch_add(1, Ordering::SeqCst);
                Ok(Json::Null)
            },
        )?;
        Ok(())
    }
}

/// The rows' titles and each one's actions, as assistive technologies
/// name them.
const ACTIONS: &[(&str, &[&str])] = &[
    ("Import 412 photos from the card", &["Cancel", "Pause"]),
    (
        "Import 3 photos from the phone",
        &["Dismiss", "Retry", "Details"],
    ),
    ("Sync with the NAS", &["Retry", "Details"]),
];

fn harness(width: f32) -> Harness<'static, App> {
    harness_counting(width, Arc::default())
}

fn harness_counting(width: f32, runs: Arc<AtomicUsize>) -> Harness<'static, App> {
    let app = App::builder()
        .plugin(JobsPlugin::default())
        .plugin(Imports(runs))
        .build(&egui::Context::default())
        .unwrap();
    let h = app.handle().clone();
    h.publish_job(
        "host",
        JobEventKind::Started,
        json!({ "id": "card", "title": ACTIONS[0].0, "total": 412, "pausable": true }),
    );
    h.publish_job(
        "host",
        JobEventKind::Started,
        json!({ "id": "phone", "title": ACTIONS[1].0, "total": 3 }),
    );
    h.publish_job(
        "host",
        JobEventKind::Finished,
        json!({ "id": "phone", "outcome": "failed", "actions": [
            { "title": "Details", "command": SHOW.as_str(), "args": { "id": "phone" } },
        ] }),
    );
    let row = JobRow::new("nas", ACTIONS[2].0, RowState::Waiting)
        .action(RowAction::new(RowActionKind::Retry, SHOW.as_str()))
        .action(RowAction::new(RowActionKind::Open, SHOW.as_str()).title("Details"));
    h.request_job_rows(JobRowsAsk::new("imports", "Network", "imports", vec![row]));
    let mut harness = Harness::builder()
        .with_size(egui::vec2(width, 600.0))
        .build_ui_state(
            |ui, app: &mut App| {
                app.logic(&ui.ctx().clone());
                let h = app.handle().clone();
                jobs_centre::show(ui, &h);
            },
            app,
        );
    harness.run();
    harness
}

/// Whether two boxes share more than a hairline.
fn overlap(a: &Rect, b: &Rect) -> bool {
    let w = a.x1.min(b.x1) - a.x0.max(b.x0);
    let h = a.y1.min(b.y1) - a.y0.max(b.y0);
    w > 0.5 && h > 0.5
}

/// Every text against every button: none drawn over another.
fn assert_apart(h: &Harness<'static, App>, width: f32) {
    let boxes = |role: Role| -> Vec<(String, Rect)> {
        h.query_all_by_role(role)
            .filter_map(|n| {
                let node = n.accesskit_node();
                Some((node.label().unwrap_or_default(), node.bounding_box()?))
            })
            .collect()
    };
    let texts = boxes(Role::Label);
    let buttons = boxes(Role::Button);
    assert!(!texts.is_empty() && !buttons.is_empty());
    for (text, t) in &texts {
        for (button, b) in &buttons {
            assert!(
                !overlap(t, b),
                "at {width} points, the text {text:?} {t:?} is under the button {button:?} {b:?}"
            );
        }
    }
}

/// Each action by its name: a button of the row, or an entry of its
/// "…" menu.
fn assert_reachable(h: &mut Harness<'static, App>, width: f32) {
    for (title, actions) in ACTIONS {
        for action in *actions {
            let name = format!("{action}: {title}");
            if h.query_by_label(&name).is_none() {
                let menu = format!("Actions: {title}");
                let Some(more) = h.query_by_label(&menu) else {
                    panic!("at {width} points, neither {name:?} nor {menu:?} is drawn");
                };
                more.click_accesskit();
                h.run();
            }
            let node = h.get_by_label(&name);
            assert_eq!(node.accesskit_node().role(), Role::Button, "{name}");
            h.key_press(egui::Key::Escape);
            h.run();
        }
    }
}

#[test]
fn a_rows_actions_never_cover_its_title_and_stay_reachable() {
    for width in [200.0, 360.0, 720.0] {
        let mut h = harness(width);
        assert_apart(&h, width);
        assert_reachable(&mut h, width);
    }
}

#[test]
fn a_narrow_row_folds_its_actions_into_one_menu_and_a_wide_one_does_not() {
    let narrow = harness(200.0);
    assert!(
        narrow
            .query_by_label("Actions: Sync with the NAS")
            .is_some()
    );
    assert!(narrow.query_by_label("Retry: Sync with the NAS").is_none());
    let wide = harness(720.0);
    assert!(wide.query_by_label("Actions: Sync with the NAS").is_none());
    assert!(wide.query_by_label("Retry: Sync with the NAS").is_some());
}

#[test]
fn a_folded_action_runs_from_the_menu() {
    let runs = Arc::new(AtomicUsize::new(0));
    let mut h = harness_counting(200.0, runs.clone());
    h.get_by_label("Actions: Sync with the NAS")
        .click_accesskit();
    h.run();
    h.get_by_label("Details: Sync with the NAS")
        .click_accesskit();
    h.run();
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    // The menu closed once it ran.
    assert!(h.query_by_label("Details: Sync with the NAS").is_none());
}
