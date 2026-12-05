//! Every dock area is the same component with one set of metrics
//! (`dock-area`): with a start, a centre, an end and a bottom area, the
//! top row's tab strips start at the same height and are as tall, the
//! gaps between neighbouring areas match, and the bottom area's panels
//! start where the centre's do. In the main window and in a window whose
//! middle is its centre dock (`WindowSpec::centre_dock`) alike: the
//! centre used to take egui's central-panel margin, a few points more at
//! its top than the sides'.

use std::time::{Duration, Instant};

use egui::Rect;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use egui_pop_api::windows::WindowSpec;
use egui_pop_api::workbench::Change;
use egui_pop_api::{App, Ctx, Plugin, PluginError};
use egui_pop_model::ids::{PanelId, PluginId};
use egui_pop_model::panels::{Area, PanelSpec};
use egui_pop_test::windows::MultiWindow;

const START: PanelId = PanelId::from_static("dock.start");
const CENTRE: PanelId = PanelId::from_static("dock.centre");
const END: PanelId = PanelId::from_static("dock.end");
const BOTTOM: PanelId = PanelId::from_static("dock.bottom");

/// The four panels, one per area, and their tabs' titles.
const PANELS: [(PanelId, &str, Area); 4] = [
    (START, "Start pane", Area::StartSide),
    (CENTRE, "Centre pane", Area::Center),
    (END, "End pane", Area::EndSide),
    (BOTTOM, "Bottom pane", Area::Bottom),
];

/// The button each dock draws at its tab strip's end.
const MOVE_GROUP: &str = "Move group";

/// How long a test may take to see the four tabs drawn.
const DEADLINE: Duration = Duration::from_secs(10);

struct Four;

impl Plugin for Four {
    fn id(&self) -> PluginId {
        PluginId::from_static("dock")
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        for (id, title, area) in PANELS {
            ctx.panel(PanelSpec::new(id, title, area), move |ui, _| {
                ui.label(format!("{title} body"));
            })?;
        }
        Ok(())
    }
}

/// What the check reads of a window: its four tabs (start, centre, end,
/// bottom) and its docks' "Move group" buttons.
struct Drawn {
    tabs: [Rect; 4],
    groups: Vec<Rect>,
}

/// The room between `before`'s tab strip and the tab `after` on the same
/// row: from the end of the strip (its "Move group" button) to the tab.
fn gap(drawn: &Drawn, before: Rect, after: Rect) -> f32 {
    let end = drawn
        .groups
        .iter()
        .filter(|g| (g.center().y - before.center().y).abs() < before.height())
        .filter(|g| g.left() >= before.left() && g.right() <= after.left() + 0.5)
        .map(|g| g.right())
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        end.is_finite(),
        "no tab strip end between {before:?} and {after:?}"
    );
    after.left() - end
}

/// The geometry guard, for the window named `place`.
fn check(place: &str, drawn: &Drawn) {
    let [start, centre, end, bottom] = drawn.tabs;
    for (name, tab) in [("centre", centre), ("end", end)] {
        assert!(
            (tab.top() - start.top()).abs() < 0.5,
            "{place}: the {name} area's tab strip starts at y {} and the start area's at y {}: \
             every area's tab strip starts at the same height",
            tab.top(),
            start.top()
        );
        assert!(
            (tab.height() - start.height()).abs() < 0.5,
            "{place}: the {name} area's tab is {} tall and the start area's {}",
            tab.height(),
            start.height()
        );
    }
    let left = gap(drawn, start, centre);
    let right = gap(drawn, centre, end);
    assert!(
        (left - right).abs() < 0.5,
        "{place}: the gap between the start and centre areas is {left}, between the centre and \
         end areas {right}: neighbouring areas keep the same gap"
    );
    assert!(
        (bottom.left() - centre.left()).abs() < 0.5,
        "{place}: the bottom area's panels start at x {} and the centre's at x {}: one pane margin",
        bottom.left(),
        centre.left()
    );
    assert!(
        (bottom.height() - start.height()).abs() < 0.5,
        "{place}: the bottom area's tab is {} tall and the start area's {}",
        bottom.height(),
        start.height()
    );
}

#[test]
fn the_main_windows_areas_share_one_set_of_dock_metrics() {
    let app = App::builder()
        .plugin(Four)
        .build(&egui::Context::default())
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 600.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    let deadline = Instant::now() + DEADLINE;
    let mut last = None;
    let tab = |h: &Harness<'_, App>, title: &str| {
        h.query_by_role_and_label(egui::accesskit::Role::Tab, title)
            .map(|n| n.rect())
    };
    let tabs = loop {
        h.run();
        let found: Vec<Rect> = PANELS
            .iter()
            .filter_map(|(_, title, _)| tab(&h, title))
            .collect();
        // Drawn, and where the pass before drew them (settled).
        if let Ok(tabs) = <[Rect; 4]>::try_from(found)
            && last.replace(tabs) == Some(tabs)
        {
            break tabs;
        }
        assert!(
            Instant::now() < deadline,
            "timed out: the four areas' tabs drawn"
        );
    };
    let groups = h.query_all_by_label(MOVE_GROUP).map(|n| n.rect()).collect();
    check("main window", &Drawn { tabs, groups });
}

#[test]
fn a_centre_dock_windows_areas_share_one_set_of_dock_metrics() {
    let mut m = MultiWindow::new(|ctx| App::builder().plugin(Four).build(ctx).unwrap());
    m.app().open_window(
        WindowSpec::new("activity", "Activity")
            .size([1000.0, 600.0])
            .centre_dock(true),
        |ui, _| {
            ui.label("activity content");
        },
    );
    m.root_pass();
    let v = m.app().window_viewport(&"activity".into()).unwrap();
    for (id, _, area) in PANELS {
        m.app()
            .change_workbench(Change::MoveInWindow(id, "activity".into(), area))
            .unwrap();
    }
    let deadline = Instant::now() + DEADLINE;
    let mut last = None;
    let tabs = loop {
        m.root_pass();
        m.window_pass(v);
        let found: Vec<Rect> = PANELS
            .iter()
            .filter_map(|(_, title, _)| m.node(v, title).map(|(r, _)| r))
            .collect();
        // Drawn, and where the pass before drew them (settled).
        if let Ok(tabs) = <[Rect; 4]>::try_from(found)
            && last.replace(tabs) == Some(tabs)
        {
            break tabs;
        }
        assert!(
            Instant::now() < deadline,
            "timed out: the four areas' tabs drawn in the window"
        );
    };
    let groups = m.nodes_named(v, MOVE_GROUP);
    check("centre-dock window", &Drawn { tabs, groups });
}
