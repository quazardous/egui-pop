//! Each application window's own workbench: a centre, start and end side
//! areas and a bottom area around the window's content, each holding
//! panels as tabs and splits, as the main window's areas do
//! (`Layout::windows`, saved with the layout).
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! A window with no panel in its areas draws its content alone, as
//! before. Once a panel is placed in one of its areas, the window draws
//! its start and end sides and its bottom around its content, and the
//! panels of its centre beside it; each area is a dock of the window's
//! own `egui_stack` space, so its tabs reorder, split and move between
//! the window's areas by drag and drop. Each tab's menu is the panel
//! menu, as in the main window.
//!
//! # Where a panel opens (rule A)
//!
//! `pop.panel.open` carries the window it was asked from (`origin`): a
//! menu, a command or a key fills it in with the window it runs in. A
//! closed panel opened again goes, in this order:
//!
//! 1. where the application sends it: `pop.panel.home` answers a window
//!    (its network's home window, say), where it goes back to its last
//!    place when that was there, else docks in its own area;
//! 2. back to its last place, when that window is shown;
//! 3. in the window it was asked from, in its own area (its declared
//!    `area`);
//! 4. that window gone, in the main window while it shows the shell, else
//!    in the first window shown.
//!
//! Never in a window closed, nor in the main window while another
//! window's content holds it.

use std::collections::HashMap;

use egui::{Id, Ui};
use egui_pop_model::ids::PanelId;
use egui_pop_model::layout::Node;
use egui_pop_model::panels::Area;
use egui_stack::{DockArea, DockSpace, NodeIndex, TabViewer};
use serde_json::Value as Json;

use super::{area_name, area_rules, empty_dock, panel_menu, read, to_dock};
use crate::app::AppHandle;
use crate::windows::WindowId;

/// Where a panel opening was asked from, and where the application sends
/// it (`pop.panel.home`), by window id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OpenFrom {
    /// The window the ask came from.
    pub origin: Option<String>,
    /// The window the application chose.
    pub home: Option<String>,
}

impl OpenFrom {
    /// Read from a step's arguments (`origin`, `home`); without an
    /// `origin`, the window the change runs in.
    pub(crate) fn of(app: &AppHandle, args: &Json) -> OpenFrom {
        let text = |key: &str| args.get(key).and_then(Json::as_str).map(str::to_string);
        OpenFrom {
            origin: text("origin").or_else(|| Some(current_window(app))),
            home: text("home"),
        }
    }
}

/// The window a change runs in: the one its command was asked in, else
/// the window worked in last (a detached panel's counts as the main
/// window's).
pub(crate) fn current_window(app: &AppHandle) -> String {
    app.window_of_group(app.current_window_group()).to_string()
}

/// An application window's areas as drawn: the space and the areas it was
/// projected from.
pub(crate) struct WindowSpace {
    areas: Vec<(Area, Node)>,
    space: DockSpace<PanelId>,
}

/// The areas a window draws, in drawing order.
const DRAWN: [Area; 4] = [Area::StartSide, Area::EndSide, Area::Bottom, Area::Center];

fn window_space(window: &str, areas: &[(Area, Node)]) -> DockSpace<PanelId> {
    let states = DRAWN.into_iter().map(|area| {
        let state = areas
            .iter()
            .find(|(a, _)| *a == area)
            .map_or_else(empty_dock, |(_, node)| to_dock(node));
        (area_name(area).to_owned(), area_rules(), state)
    });
    DockSpace::from_states(states).with_id(Id::unique(("egui_pop.window_space", window)))
}

/// The areas of a space, as the layout keeps them.
fn read_space(space: &DockSpace<PanelId>) -> Vec<(Area, Node)> {
    let mut out = Vec::new();
    for area in Area::ALL {
        if let Some(tree) = space.dock(area_name(area))
            && !tree.is_empty()
            && let Some(node) = read(tree, NodeIndex::root())
        {
            out.push((area, node));
        }
    }
    out
}

/// Draws an application window's content inside its areas, when it has
/// panels in them; its content alone otherwise.
pub(crate) fn show(app: &AppHandle, ui: &mut Ui, window: &WindowId, content: impl FnOnce(&mut Ui)) {
    let areas = app
        .workbench_mut()
        .layout
        .window_areas(window.as_str())
        .map(|w| w.areas.clone());
    let Some(areas) = areas.filter(|a| !a.is_empty()) else {
        app.workbench_mut().window_spaces.remove(window.as_str());
        content(ui);
        return;
    };
    // The space as drawn last pass, projected again when the layout
    // changed since.
    let mut drawn = app.workbench_mut().window_spaces.remove(window.as_str());
    if drawn.as_ref().is_none_or(|d| d.areas != areas) {
        drawn = Some(WindowSpace {
            space: window_space(window.as_str(), &areas),
            areas: areas.clone(),
        });
    }
    let Some(mut drawn) = drawn else { return };
    let has = |area: Area| areas.iter().any(|(a, _)| *a == area);
    let salt = |area: Area| Id::unique(("egui_pop.window_area", window.as_str(), area_name(area)));
    let mut viewer = WindowViewer { app };
    let mut dock = |ui: &mut Ui, space: &mut DockSpace<PanelId>, area: Area| {
        let region = egui_pop_core::focus::Region::new(
            format!("region.window.{}", area_name(area)),
            super::rank_of(area),
        );
        egui_pop_core::focus::region(ui, &region, |ui| {
            DockArea::dock(space, area_name(area))
                .id(salt(area))
                .show_close_buttons(false)
                .show_add_buttons(false)
                .show_leaf_close_all_buttons(false)
                .show_leaf_collapse_buttons(false)
                .show_inside(ui, &mut viewer);
        });
    };
    let size = ui.available_size();
    if has(Area::StartSide) {
        egui::Panel::left(salt(Area::StartSide))
            .resizable(true)
            .default_size((size.x * 0.22).max(160.0))
            .show(ui, |ui| dock(ui, &mut drawn.space, Area::StartSide));
    }
    if has(Area::EndSide) {
        egui::Panel::right(salt(Area::EndSide))
            .resizable(true)
            .default_size((size.x * 0.22).max(160.0))
            .show(ui, |ui| dock(ui, &mut drawn.space, Area::EndSide));
    }
    if has(Area::Bottom) {
        egui::Panel::bottom(salt(Area::Bottom))
            .resizable(true)
            .default_size((size.y * 0.3).max(120.0))
            .show(ui, |ui| dock(ui, &mut drawn.space, Area::Bottom));
    }
    if has(Area::Center) {
        // The window's content keeps the start of the middle, its centre's
        // panels beside it.
        egui::Panel::right(salt(Area::Center))
            .resizable(true)
            .default_size(ui.available_width() * 0.5)
            .show(ui, |ui| dock(ui, &mut drawn.space, Area::Center));
    }
    egui::CentralPanel::default().show(ui, content);
    // What the docks changed (a tab moved, split, reordered), into the
    // layout; unless a step changed the window's areas while they drew.
    let now = read_space(&drawn.space);
    let mut wb = app.workbench_mut();
    let current = (wb.layout.window_areas(window.as_str())).map(|w| w.areas.clone());
    if current.as_ref() == Some(&areas) && now != areas {
        wb.layout.set_window_areas(window.as_str(), now.clone());
        drawn.areas = now;
        drop(wb);
        app.note_layout("workbench.window_areas");
        return;
    }
    if current.as_ref() == Some(&areas) {
        wb.window_spaces.insert(window.to_string(), drawn);
    }
}

/// The panels of a window's areas, as tabs: each drawn by its panel, its
/// menu the panel menu.
struct WindowViewer<'a> {
    app: &'a AppHandle,
}

impl TabViewer for WindowViewer<'_> {
    type Tab = PanelId;

    fn id(&mut self, tab: &mut PanelId) -> Id {
        Id::unique(("egui_pop.window_panel", tab.as_str()))
    }

    fn title(&mut self, tab: &mut PanelId) -> egui::WidgetText {
        self.app.panel_title(&self.app.egui(), tab).into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut PanelId) {
        self.app.show_panel(ui, tab);
    }

    fn on_tab_button(&mut self, tab: &mut PanelId, response: &egui::Response) {
        let title = self.app.panel_title(&response.ctx, tab);
        egui_pop_core::a11y::name(response, egui::Role::Tab, &title);
    }

    fn context_menu(&mut self, ui: &mut Ui, tab: &mut PanelId, _path: egui_stack::TabPath) {
        panel_menu::show(ui, self.app, tab);
    }

    fn allowed_in_windows(&self, _tab: &mut PanelId) -> bool {
        false
    }
}

/// The panels each window's areas hold, by window id, as an agent reads
/// them.
pub fn panels_by_window(app: &AppHandle) -> HashMap<String, Vec<(Area, Vec<PanelId>)>> {
    let wb = app.workbench_mut();
    wb.layout
        .windows
        .iter()
        .map(|w| {
            let areas = (w.areas.iter())
                .map(|(a, n)| (*a, n.panels().into_iter().cloned().collect()))
                .collect();
            (w.window.clone(), areas)
        })
        .collect()
}
