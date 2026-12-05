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
//! panels of its centre beside it.
//! A window opened with `WindowSpec::centre_dock` has no content:
//! its centre is the whole middle, drawn even empty (a target for a tab
//! dropped there), as the main window's. Each area is a dock of the
//! workbench's one `egui_stack` space, which the main window's areas and
//! every window's share (`in-window:<window>:<area>`): its tabs reorder,
//! split and move between the window's areas by drag and drop, and a tab
//! dragged into another window's area lands there, its new place saved
//! with the layout (the space's drag spans the windows,
//! `DockSpace::dragging`). An area keeps out the panels the main window's
//! area of that name keeps out. Each tab's menu is the panel menu, as in
//! the main window.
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
//!    (its topology's home window, say), where it goes back to its last
//!    place when that was there, else docks in its own area;
//! 2. back to its last place, when that window is shown;
//! 3. in the window it was asked from, in its own area (its declared
//!    `area`, unless the application answers `pop.panel.home_area`);
//! 4. that window gone, in the main window while it shows the shell, else
//!    in the first window shown.
//!
//! Never in a window closed, nor in the main window while another
//! window's content holds it.

use std::collections::{BTreeMap, HashMap};

use egui::{Id, Rect, Ui};
use egui_pop_model::ids::PanelId;
use egui_pop_model::layout::{Node, WindowAreas};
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

/// The areas a window draws, in drawing order.
const DRAWN: [Area; 4] = [Area::StartSide, Area::EndSide, Area::Bottom, Area::Center];

/// What a window area's dock name starts with: `in-window:<window>:<area>`.
const DOCK_PREFIX: &str = "in-window:";

/// The name of an application window's area's dock in the workbench's
/// space.
pub(crate) fn dock_name(window: &str, area: Area) -> String {
    format!("{DOCK_PREFIX}{window}:{}", area_name(area))
}

/// The window and the area a dock of the space stands for, when it is an
/// application window's area.
pub(crate) fn dock_place(name: &str) -> Option<(&str, Area)> {
    let (window, area) = name.strip_prefix(DOCK_PREFIX)?.rsplit_once(':')?;
    Some((window, super::area_from(area)?))
}

/// Adds each application window's areas to the workbench's space, a dock
/// per area (an empty one kept, a target for a tab dropped there): the
/// windows' docks share the main window's drag, so a tab moves from one
/// window's area to another's as between the main window's areas.
pub(crate) fn add_docks(space: &mut DockSpace<PanelId>, windows: &[WindowAreas]) {
    for w in windows {
        for area in DRAWN {
            let name = dock_name(&w.window, area);
            if space.has_dock(&name) {
                continue;
            }
            let node = w.areas.iter().find(|(a, _)| *a == area).map(|(_, n)| n);
            add_dock(space, &name, node);
        }
    }
}

/// Adds a window area's dock to the space, holding `node`, empty without.
fn add_dock(space: &mut DockSpace<PanelId>, name: &str, node: Option<&Node>) {
    let mut state = node.map_or_else(empty_dock, to_dock);
    let tree = std::mem::take(state.main_surface_mut());
    space.add_dock_tree(name, area_rules(), tree);
}

/// Each application window's areas, read back from the space, by window
/// id: a window whose docks are all empty has none.
pub(crate) fn read_docks(space: &DockSpace<PanelId>) -> BTreeMap<String, Vec<(Area, Node)>> {
    let mut out: BTreeMap<String, Vec<(Area, Node)>> = BTreeMap::new();
    for name in space.dock_names() {
        let Some((window, area)) = dock_place(name) else {
            continue;
        };
        let areas = out.entry(window.to_owned()).or_default();
        if let Some(tree) = space.dock(name)
            && !tree.is_empty()
            && let Some(node) = read(tree, NodeIndex::root())
        {
            areas.push((area, node));
        }
    }
    for areas in out.values_mut() {
        areas.sort_by_key(|(a, _)| *a);
    }
    out
}

/// Draws an application window's content inside its areas, when it has
/// panels in them; its content alone otherwise. A window whose middle is
/// its centre dock (`WindowSpec::centre_dock`) draws its areas always,
/// its centre in the whole middle, and never its content.
pub(crate) fn show(app: &AppHandle, ui: &mut Ui, window: &WindowId, content: impl FnOnce(&mut Ui)) {
    let centre_dock = app.window_centre_dock(window);
    // Zen mode on one of its panels: that panel alone, its areas and
    // content not drawn (and not changed).
    let alone = app.workbench_mut().zen_in_app_window(window.as_str());
    if let Some(panel) = alone {
        super::show_alone(app, ui, &panel);
        return;
    }
    // The window's areas as the space holds them now (a tab dropped in
    // since, from any window).
    let areas = {
        let mut wb = app.workbench_mut();
        wb.read_back();
        wb.layout
            .window_areas(window.as_str())
            .map(|w| w.areas.clone())
    };
    let areas = areas.unwrap_or_default();
    if areas.is_empty() && !centre_dock {
        content(ui);
        return;
    }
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
    // The window's docks keep their drag state apart from the other
    // windows' (egui's memory is shared by all viewports), as egui_stack's
    // native floats do; the space's session carries the drag across.
    let area_id = super::space_id().with(("egui_pop.app_window", window.as_str()));
    // Each area is a dock of the workbench's space, which every window
    // shares: one drag across them all (`DockSpace::dragging`).
    let mut dock = |ui: &mut Ui, area: Area| {
        let region = egui_pop_core::focus::Region::new(
            format!("region.window.{}", area_name(area)),
            super::rank_of(area),
        )
        // A panel of text alone holds the focus itself (`region_panel`).
        .holding(true);
        let Some(mut space) = app.workbench_mut().take_space() else {
            return;
        };
        let name = dock_name(window.as_str(), area);
        if centre_dock && area == Area::Center && !space.has_dock(&name) {
            // Its centre, empty, kept a target for a tab dropped there
            // (the space projected again has no dock for a window
            // without panels).
            add_dock(&mut space, &name, None);
        }
        if space.has_dock(&name) {
            egui_pop_core::focus::region(ui, &region, |ui| {
                DockArea::dock(&mut space, &name)
                    .id(area_id)
                    .show_close_buttons(false)
                    .show_add_buttons(false)
                    .show_leaf_close_all_buttons(false)
                    .show_leaf_collapse_buttons(false)
                    .show_inside(ui, &mut viewer);
            });
        }
        app.workbench_mut().put_space(space);
    };
    let size = ui.available_size();
    let kit = egui_pop_core::kit::Kit::of(ui.ctx());
    let strip_width = strip_breadth(ui.ctx(), &kit);
    // Every area's frame has the same margins (`dock-area`), the centre's
    // as the sides' and the bottom's, so their tab strips start at the
    // same height and the gaps between them match, as in the main window.
    let side_frame =
        egui::Frame::side_top_panel(ui.style()).inner_margin(kit.dock_area_margin(false));
    let centre_frame =
        egui::Frame::central_panel(ui.style()).inner_margin(kit.dock_area_margin(false));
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
    for area in [Area::StartSide, Area::EndSide] {
        if !open(area) {
            continue;
        }
        let panel = if area == Area::StartSide {
            egui::Panel::left(salt(area))
        } else {
            egui::Panel::right(salt(area))
        };
        side_panel(app, panel, &areas, area, size.x)
            .frame(side_frame)
            .show(ui, |ui| dock(ui, area));
    }
    if open(Area::Bottom) {
        egui::Panel::bottom(salt(Area::Bottom))
            .resizable(true)
            .default_size((size.y * 0.3).max(120.0))
            .frame(side_frame)
            .show(ui, |ui| dock(ui, Area::Bottom));
    }
    let centre = if centre_dock {
        // The centre dock is the whole middle, as in the main window; the
        // window has no content of its own.
        drop(content);
        let empty = !has(Area::Center);
        egui::CentralPanel::default()
            .frame(centre_frame)
            .show(ui, |ui| {
                let rect = ui.max_rect();
                dock(ui, Area::Center);
                if empty {
                    empty_centre(ui, rect);
                }
            })
            .response
            .rect
    } else {
        if has(Area::Center) {
            // The window's content keeps the start of the middle, its
            // centre's panels beside it.
            egui::Panel::right(salt(Area::Center))
                .resizable(true)
                .default_size(ui.available_width() * 0.5)
                .frame(side_frame)
                .show(ui, |ui| dock(ui, Area::Center));
        }
        egui::CentralPanel::default()
            .show(ui, |ui| {
                let region = egui_pop_core::focus::Region::new(
                    "region.window.content",
                    super::rank_of(Area::Center),
                );
                egui_pop_core::focus::region(ui, &region, content);
            })
            .response
            .rect
    };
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
    // What the docks changed (a tab moved, split, reordered, dropped in
    // from another window or taken out to one), into the layout, saved.
    let mut wb = app.workbench_mut();
    wb.read_back();
    let now = wb.layout.window_areas(window.as_str()).map(|w| &w.areas);
    let changed = now.map_or(!areas.is_empty(), |now| *now != areas);
    drop(wb);
    if changed {
        app.note_layout("workbench.window_areas");
    }
    // A tab dropped in, out of or between the windows' areas: its step.
    super::settle_area_moves(app);
}

/// A side area's egui panel sized as the main window's side areas are
/// (`Workbench::area_sizes`): never narrower than the largest least size
/// of its panels (`PanelSpec::min_size`, or the one the application set,
/// `AppBuilder::shell_panel_min_size`, `AppHandle::set_shell_panel_min_size`),
/// never wider than a largest size the application set, first as wide as
/// the largest `PanelSpec::default_size` (else a share of the window).
fn side_panel(
    app: &AppHandle,
    panel: egui::Panel,
    areas: &[(Area, Node)],
    area: Area,
    across: f32,
) -> egui::Panel {
    let panels: Vec<PanelId> = areas
        .iter()
        .filter(|(a, _)| *a == area)
        .flat_map(|(_, node)| node.panels().into_iter().cloned())
        .collect();
    let (min, default, max) = app
        .workbench_mut()
        .area_sizes(&panels, &app.shell_bounds(), across);
    let default = if default > 0.0 {
        default
    } else {
        (across * 0.22).max(160.0)
    };
    let max = max.max(min);
    // The default first: egui lowers the least size to it.
    let mut panel = panel.resizable(true).default_size(default.clamp(min, max));
    if min > 0.0 {
        panel = panel.min_size(min);
    }
    if max.is_finite() {
        panel = panel.max_size(max);
    }
    panel
}

/// An empty centre dock says so, to the eye and to a screen reader, as the
/// main window's empty centre does, over its dock (which keeps the whole
/// middle, a target for a tab dropped there).
fn empty_centre(ui: &mut Ui, rect: Rect) {
    let text = egui_pop_core::strings::tr(ui.ctx(), &crate::strings::WORKBENCH_DROP_HERE);
    let mut over = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    over.centered_and_justified(|ui| {
        ui.add(egui::Label::new(egui::RichText::new(text).weak()).selectable(false));
    });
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
