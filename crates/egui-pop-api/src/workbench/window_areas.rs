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
//! # Its chrome
//!
//! As in the main window: a side area folds to a strip (its grip
//! unfolds it, an icon per panel opens that panel as a flyout over the
//! window's content) and the bottom folds out of sight
//! (`AppHandle::fold_window_area`, saved in `WindowAreas::folded`); zen
//! mode on one of its panels draws that panel alone in the window; each
//! area and the window's content are F6 regions.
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
//!    `area`, unless the application answers `pop.panel.home_area`);
//! 4. that window gone, in the main window while it shows the shell, else
//!    in the first window shown.
//!
//! Never in a window closed, nor in the main window while another
//! window's content holds it.

use std::collections::HashMap;

use egui::{Id, Rect, Ui};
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
    /// The area the application chose (`pop.panel.home_area`), over the
    /// panel's declared one.
    pub area: Option<Area>,
}

impl OpenFrom {
    /// Read from a step's arguments (`origin`, `home`); without an
    /// `origin`, the window the change runs in.
    pub(crate) fn of(app: &AppHandle, args: &Json) -> OpenFrom {
        let text = |key: &str| args.get(key).and_then(Json::as_str).map(str::to_string);
        OpenFrom {
            origin: text("origin").or_else(|| Some(current_window(app))),
            home: text("home"),
            area: text("home_area").as_deref().and_then(super::area_from),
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
    // Zen mode on one of its panels: that panel alone, its areas and
    // content not drawn (and not changed).
    let alone = app.workbench_mut().zen_in_app_window(window.as_str());
    if let Some(panel) = alone {
        super::show_alone(app, ui, &panel);
        return;
    }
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
    let folded = app
        .workbench_mut()
        .layout
        .window_areas(window.as_str())
        .map(|w| w.folded.clone())
        .unwrap_or_default();
    let has = |area: Area| areas.iter().any(|(a, _)| *a == area);
    let open = |area: Area| has(area) && !folded.contains(&area);
    let strip = |area: Area| {
        matches!(area, Area::StartSide | Area::EndSide) && has(area) && folded.contains(&area)
    };
    let salt = |area: Area| Id::unique(("egui_pop.window_area", window.as_str(), area_name(area)));
    let mut viewer = WindowViewer { app };
    let mut dock = |ui: &mut Ui, space: &mut DockSpace<PanelId>, area: Area| {
        let region = egui_pop_core::focus::Region::new(
            format!("region.window.{}", area_name(area)),
            super::rank_of(area),
        )
        // A panel of text alone holds the focus itself (`region_panel`).
        .holding(true);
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
    let kit = egui_pop_core::kit::Kit::of(ui.ctx());
    let strip_width = strip_breadth(ui.ctx(), &kit);
    let mut strips = Vec::new();
    for area in [Area::StartSide, Area::EndSide] {
        if !strip(area) {
            continue;
        }
        let panel = if area == Area::StartSide {
            egui::Panel::left(salt(area).with("strip"))
        } else {
            egui::Panel::right(salt(area).with("strip"))
        };
        let r = panel
            .resizable(false)
            .exact_size(strip_width)
            // The strip's cells run to its edges.
            .frame(egui::Frame::side_top_panel(ui.style()).inner_margin(0.0))
            .show(ui, |ui| window_strip(app, ui, &kit, window.as_str(), area));
        strips.push((area, r.response.rect));
    }
    if open(Area::StartSide) {
        egui::Panel::left(salt(Area::StartSide))
            .resizable(true)
            .default_size((size.x * 0.22).max(160.0))
            .show(ui, |ui| dock(ui, &mut drawn.space, Area::StartSide));
    }
    if open(Area::EndSide) {
        egui::Panel::right(salt(Area::EndSide))
            .resizable(true)
            .default_size((size.x * 0.22).max(160.0))
            .show(ui, |ui| dock(ui, &mut drawn.space, Area::EndSide));
    }
    if open(Area::Bottom) {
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
    let centre = egui::CentralPanel::default()
        .show(ui, |ui| {
            let region = egui_pop_core::focus::Region::new(
                "region.window.content",
                super::rank_of(Area::Center),
            );
            egui_pop_core::focus::region(ui, &region, content);
        })
        .response
        .rect;
    // A folded side's panel shown as a flyout, over the content next to
    // its strip.
    let flyout = app.workbench_mut().flyout.clone();
    if let Some(panel) = flyout {
        let place = app
            .workbench_mut()
            .layout
            .window_place(&panel)
            .map(|(w, a)| (w.to_string(), a));
        if let Some((_, area)) = place.filter(|(w, _)| w == window.as_str())
            && let Some((_, rect)) = strips.iter().find(|(a, _)| *a == area)
        {
            show_flyout(app, ui, &kit, &panel, area, *rect, centre);
        }
    }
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

/// A strip's breadth: the kit's grip, widened to an icon's cell.
fn strip_breadth(ctx: &egui::Context, kit: &egui_pop_core::kit::Kit) -> f32 {
    let grip = kit.area_strip.data.width.max(1.0);
    let t = egui_pop_core::theme::Tokens::of(ctx);
    grip.max(t.size.icon_inline + 2.0 * t.space.s)
}

/// A folded side area's strip in an application window: a grip that
/// unfolds the area, then an icon per panel, a click opening the panel as
/// a flyout over the window's content, as in the main window.
fn window_strip(
    app: &AppHandle,
    ui: &mut Ui,
    kit: &egui_pop_core::kit::Kit,
    window: &str,
    area: Area,
) {
    let ctx = ui.ctx().clone();
    let t = egui_pop_core::theme::Tokens::of(&ctx);
    let rect = ui.max_rect();
    let cell = rect.width();
    let name = egui_pop_core::strings::tr_args(
        &ctx,
        &crate::strings::WORKBENCH_UNFOLD,
        &[("area", &super::area_text(&ctx, area))],
    );
    let grip = Rect::from_min_size(rect.min, egui::vec2(cell, cell));
    let icon = if super::on_left(area, app.workbench_mut().flipped) {
        egui_pop_core::icon::Icon::ChevronRight
    } else {
        egui_pop_core::icon::Icon::ChevronLeft
    };
    let id = Id::unique(("egui_pop.window_strip_grip", window, super::area_name(area)));
    let unfold = ui.interact(grip, id, egui::Sense::click());
    let label = name.clone();
    unfold.widget_info(move || egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    let state = egui_pop_core::kit::State::from_response(&unfold);
    let color = kit.activity_bar_item.style(state).text;
    let glyph = Rect::from_center_size(
        grip.center(),
        egui::vec2(t.size.icon_inline, t.size.icon_inline),
    );
    egui_pop_core::icon::Source::from(icon).paint(ui, glyph, color);
    if unfold.has_focus() {
        egui_pop_core::focus::own_ring(&unfold.ctx, unfold.id);
    }
    if unfold.on_hover_text(&name).clicked() {
        app.fold_window_area(window, area, false);
    }
    let panels: Vec<PanelId> = {
        let wb = app.workbench_mut();
        let areas = wb.layout.window_areas(window);
        let node = areas.and_then(|w| w.areas.iter().find(|(a, _)| *a == area));
        node.map(|(_, n)| n.panels().into_iter().cloned().collect())
            .unwrap_or_default()
    };
    let mut top = grip.bottom() + t.space.xs;
    for p in panels.iter().filter(|p| super::drawable(app, p)) {
        let at = Rect::from_min_size(egui::pos2(rect.left(), top), egui::vec2(cell, cell));
        if at.bottom() > rect.bottom() {
            break;
        }
        super::strip_icon(app, ui, kit, area, p, at, false, false);
        top += cell + t.space.xs;
    }
}

/// A folded side's panel shown alone over the window's content, next to
/// its strip (`strip`), as the main window's flyout: closed by Escape or
/// a press away (the overlay stack), its band's pin unfolding the area.
fn show_flyout(
    app: &AppHandle,
    ui: &mut Ui,
    kit: &egui_pop_core::kit::Kit,
    panel: &PanelId,
    area: Area,
    strip: Rect,
    centre: Rect,
) {
    let width = app
        .workbench_mut()
        .layout
        .flyouts
        .get(panel)
        .copied()
        .unwrap_or(240.0)
        .clamp(48.0, centre.width().max(48.0));
    let rect = if strip.center().x <= centre.center().x {
        Rect::from_min_size(
            egui::pos2(strip.right(), centre.top()),
            egui::vec2(width, centre.height()),
        )
    } else {
        Rect::from_min_size(
            egui::pos2(strip.left() - width, centre.top()),
            egui::vec2(width, centre.height()),
        )
    };
    let layer = egui::LayerId::new(
        egui::Order::Middle,
        Id::unique(("egui_pop.window_flyout", panel.as_str())),
    );
    let mut over = ui.new_child(
        egui::UiBuilder::new()
            .layer_id(layer)
            .id_salt(("egui_pop.window_flyout", panel.as_str()))
            .max_rect(rect),
    );
    over.painter()
        .rect_filled(rect, 0.0, over.visuals().window_fill);
    over.painter().rect_stroke(
        rect,
        0.0,
        over.visuals().window_stroke,
        egui::StrokeKind::Inside,
    );
    if !super::flyout_body(app, &mut over, kit, (area, strip.width()), panel) {
        app.change_workbench(super::Change::Flyout(panel.clone(), false));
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

/// The panel F6 gives the keyboard to in an application window's area
/// region (`region.window.<area>`) when nothing there takes the focus:
/// the area's shown tab, in the window worked in.
pub(crate) fn region_panel(app: &AppHandle, region: &str) -> Option<PanelId> {
    let area = super::area_from(region.strip_prefix("region.window.")?)?;
    let window = current_window(app);
    let wb = app.workbench_mut();
    let w = wb.layout.window_areas(&window)?;
    let (_, node) = w.areas.iter().find(|(a, _)| *a == area)?;
    first_shown(node).cloned()
}

/// The shown tab of a node's first tab group.
fn first_shown(node: &Node) -> Option<&PanelId> {
    match node {
        Node::Tabs { panels, active } => panels.get(*active).or(panels.first()),
        Node::Split { a, b, .. } => first_shown(a).or_else(|| first_shown(b)),
        Node::Grid { children, .. } => children.iter().find_map(first_shown),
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
