//! A node graph editor over an application's graph, drawn in egui's
//! [`Scene`](egui::Scene), its pan and zoom driven by the pointer
//! profile.
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! **The application keeps the graph.** It describes its nodes, their
//! typed ports, its wires and groups through [`GraphModel`]; the editor
//! draws them and hands back what the user did as [`Edit`]s (connect,
//! disconnect, move, delete, add, a parameter changed), which the
//! application applies to its graph or not. Each edit goes through the
//! [`on_edit`](GraphEditor::on_edit) hook first: allow, veto or redirect
//! (`egui-pop-imaging` runs them as the `graph.*` steps).
//!
//! - **Pan and zoom**, as the pointer profile says (its `canvas.graph`
//!   scope, `docs/pointer-gestures.md`): by default the wheel pans,
//!   Ctrl (Cmd) and the wheel or a pinch zoom around the pointer, a
//!   drag with the middle button pans, and a double click on the canvas
//!   fits the graph; a drag with Space held always pans.
//!   [`GraphMinimap`] is the navigator's pattern: the whole graph, the
//!   part in view framed.
//! - **Levels**: the zoom picks what is drawn ([`Level`]): the
//!   overview (compact nodes, groups folded into stacks), the ports, and
//!   the detail, where each node's parameters are egui-pop sliders
//!   edited inline.
//! - **Nodes**: a click selects (Ctrl or Shift adds), a drag moves the
//!   selection (one [`Edit::Move`] at its end, snapped to the grid with
//!   [`snap`](GraphEditor::snap); Escape puts it back), the chevron or a
//!   double click on the title collapses, a slot in the title bar is the
//!   application's ([`header`](GraphEditor::header)), and so is a status
//!   drawn there ([`status`](GraphEditor::status): a short word in a tone,
//!   a colour or a theme token's colour, its detail as a tooltip, read
//!   aloud as part of the node's description). A drag on the canvas draws
//!   a rubber band.
//! - **Wires**: a drag from a port draws a wire, checked against the
//!   ports' types while it is drawn; dropped on a port that accepts it,
//!   it connects (replacing an input's wire); a drag off a connected
//!   input takes its wire along, dropped nowhere it disconnects. A click
//!   on a port, then on another, connects too.
//! - **A wire itself** answers the pointer within 6 points (12 on a touch
//!   screen), where no node or port is, at the ports and detail levels:
//!   hovered, the pointer becomes a hand and the wire is drawn thicker and
//!   lighter with its ports ringed and a tooltip naming its ends; a click
//!   selects it (and no node), Ctrl (Cmd) or Shift adds it to the nodes
//!   and wires selected; selected, it is drawn thicker in the selection's
//!   colour over a soft glow, with a larger handle near each end and its
//!   ports ringed (`graph.wire-hover.*`, `graph.wire-selected.*`). A drag on it
//!   takes its nearer end along (one of an output's several wires too):
//!   dropped on a port that accepts it, one [`Edit::Connect`] whose
//!   `replaces` holds the old wire; dropped nowhere, a disconnect. Delete
//!   removes the wires selected as one [`Edit::Disconnect`] (with nodes,
//!   one [`Edit::Delete`]); its menu disconnects it or selects the node at
//!   either end. A click on the canvas clears the selection, nodes and
//!   wires.
//! - **Groups**: a frame around the group's nodes, whose title folds
//!   them into a stack (a click on the stack unfolds it).
//! - **Keyboard** ([`GraphKeys`]): Tab goes through the nodes and their
//!   ports; on a node the arrows go to the nearest node that way and
//!   Shift with the arrows moves the selection; on a port the arrows go
//!   to the node's other ports, Enter or Space picks it as a wire's end
//!   (twice: connected), Delete disconnects it and Escape goes back to
//!   the node. After a connected input, Tab reaches each of its wires:
//!   Delete disconnects it, Enter picks its input end up and Shift+Enter
//!   its output end (then a port, as above), the menu key opens its menu,
//!   Escape goes back to the port. Delete removes the selection, Ctrl+D duplicates it,
//!   Ctrl+A selects everything, Home fits. A large graph is one Tab stop
//!   ([`TabStops`]): Tab enters and leaves it, Enter goes into a node's
//!   parts and Escape back.
//! - **Accessibility**: the canvas is a group named by its label, each
//!   node a group (role description "node") with its ports as buttons,
//!   their type and wires as the value, and each wire into an input a
//!   button after it (role description "wire", named by its two ports,
//!   its keys as the description, selected or not); refusals, wires made
//!   or removed and the wires selected are announced.
//!
//! ```
//! use egui_pop_viewport::graph::{Edge, Edit, GraphEditor, GraphModel, GraphState, Node};
//!
//! struct Pipeline {
//!     nodes: Vec<Node>,
//!     edges: Vec<Edge>,
//! }
//!
//! impl GraphModel for Pipeline {
//!     fn nodes(&self) -> Vec<Node> {
//!         self.nodes.clone()
//!     }
//!     fn edges(&self) -> Vec<Edge> {
//!         self.edges.clone()
//!     }
//! }
//!
//! fn ui(ui: &mut egui::Ui, graph: &mut Pipeline, state: &mut GraphState) {
//!     let out = GraphEditor::new(&*graph, state).snap(Some(10.0)).show(ui);
//!     for edit in out.edits {
//!         if let Edit::Connect { from, to, replaces } = edit {
//!             graph.edges.retain(|e| !replaces.contains(e));
//!             graph.edges.push(Edge::new(from, to));
//!         }
//!     }
//! }
//! ```

mod export;
mod minimap;
mod model;
mod state;
mod status;
mod wires;
#[cfg(feature = "graph-yaml")]
pub mod yaml;

use std::collections::{BTreeSet, HashMap};
use std::fmt;

use egui::accesskit::Role;
use egui::emath::TSTransform;
use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Color32, CornerRadius, FontId, Id, Key, Modifiers, Pos2, Rangef, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2,
};
use egui_pop_core::a11y::{self, Politeness};
use egui_pop_core::icon::Icon;
use egui_pop_core::pointer::DragKind;
use egui_pop_core::pointer::claim::{self, Secondary};
use egui_pop_core::slider::{self, Slider};
use egui_pop_core::state::Slot;
use egui_pop_core::strings::{self, Arg, tr, tr_args};
use egui_pop_core::tab;
use egui_pop_core::theme::Tokens;
use serde_json::{Value as Json, json};

pub use export::{ExportError, ExportOptions, ExportTheme, GraphExport};
pub use minimap::GraphMinimap;
pub use model::{
    Edge, Edit, GraphEvent, GraphModel, Group, Kind, Level, Moved, NewNode, Node, Param, Port,
    PortRef, PortType, Refusal, Request, Side, TYPE_TOKENS, check,
};
pub use state::GraphState;
pub use status::{NodeStatus, StatusColor};
pub use wires::WireStyle;

use crate::change::{Cause, Verdict};
use crate::navigation::{self, NavCommand, Overview};
use crate::strings as s;
use state::{Moving, Wire};

/// A title bar's height, in graph units.
const HEADER: f32 = 28.0;
/// A row of ports.
const ROW: f32 = 20.0;
/// Inside a node's edges.
const PAD: f32 = 6.0;
/// A node's heights in the overview, the smallest that keeps its title
/// readable at the zoom (a few steps, so the glyph cache stays small).
const OVERVIEW_H: [f32; 3] = [48.0, 64.0, 90.0];
/// A port's radius.
const PORT_R: f32 = 5.0;
/// The square a port answers the pointer in.
const PORT_HIT: f32 = 16.0;
/// How near a port a dragged wire is dropped on it.
const DROP: f32 = 14.0;
/// How near a wire (screen points) the pointer is on it.
const WIRE_HIT: f32 = 6.0;
/// As [`WIRE_HIT`], on a touch screen.
const WIRE_HIT_TOUCH: f32 = 12.0;
/// How far from each end of a wire its handles are drawn (screen points).
const HANDLE: f32 = 18.0;
/// Around a group's nodes.
const GROUP_PAD: f32 = 14.0;
/// A group's title band.
const GROUP_LABEL: f32 = 24.0;
/// The chevron's square in a title bar.
const CHEVRON: f32 = 16.0;
/// A node's width by default, in graph units.
const NODE_WIDTH: f32 = 180.0;

/// The node graph's colours, from the theme (`graph.*`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphTokens {
    pub background: Color32,
    pub grid: Color32,
    pub node: Color32,
    pub node_header: Color32,
    pub node_border: Color32,
    pub node_selected: Color32,
    pub wire: Color32,
    pub wire_preview: Color32,
    pub wire_refused: Color32,
    pub group: Color32,
    pub group_border: Color32,
    pub band: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub focus: Color32,
}

impl GraphTokens {
    pub fn of(ctx: &egui::Context) -> GraphTokens {
        let t = Tokens::of(ctx);
        let c = |path: &str, fallback: Color32| t.color(path).unwrap_or(fallback);
        GraphTokens {
            background: c("graph.background", t.surface.canvas),
            grid: c("graph.grid", t.border.default),
            node: c("graph.node", t.surface.raised),
            node_header: c("graph.node-header", t.surface.overlay),
            node_border: c("graph.node-border", t.border.default),
            node_selected: c("graph.node-selected", t.accent.default),
            wire: c("graph.wire", t.border.strong),
            wire_preview: c("graph.wire-preview", t.accent.default),
            wire_refused: c("graph.wire-refused", t.status.danger),
            group: c("graph.group", t.accent.subtle),
            group_border: c("graph.group-border", t.border.default),
            band: c("graph.band", t.accent.default),
            text: t.text.default,
            text_muted: t.text.muted,
            focus: t.focus_ring,
        }
    }

    /// A port type's colour: its token, else the plain wire's.
    pub fn type_color(&self, ctx: &egui::Context, ty: &PortType) -> Color32 {
        Tokens::of(ctx).color(&ty.color).unwrap_or(self.wire)
    }
}

/// How a hovered and a selected wire are drawn (`graph.wire-hover.*`,
/// `graph.wire-selected.*`); widths in screen points.
#[derive(Clone, Copy, Debug, PartialEq)]
struct WireLook {
    hover: Color32,
    hover_width: f32,
    selected: Color32,
    selected_width: f32,
    glow: Color32,
    glow_width: f32,
}

impl WireLook {
    fn of(ctx: &egui::Context) -> WireLook {
        let t = Tokens::of(ctx);
        let r = t.resolved();
        let d = |path: &str, fallback: f32| r.dimension(path).unwrap_or(fallback);
        let accent = t.accent.default;
        let opacity = d("graph.wire-selected.glow-opacity", 0.35).clamp(0.0, 1.0);
        WireLook {
            hover: t.color("graph.wire-hover.color").unwrap_or(t.text.strong),
            hover_width: d("graph.wire-hover.width", 3.5).max(0.5),
            selected: t.color("graph.wire-selected.color").unwrap_or(accent),
            selected_width: d("graph.wire-selected.width", 4.0).max(0.5),
            glow: t
                .color("graph.wire-selected.glow")
                .unwrap_or(accent)
                .gamma_multiply(opacity),
            glow_width: d("graph.wire-selected.glow-width", 12.0).max(0.0),
        }
    }
}

/// The node editors' keys, as data for input profiles ([`set_keys`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphKeys {
    /// Deletes the selection (on a port: disconnects it).
    pub delete: [Key; 2],
    /// With Ctrl (Cmd): duplicates the selection.
    pub duplicate: Key,
    /// With Ctrl (Cmd): selects every node.
    pub select_all: Key,
    /// Fits the graph in view.
    pub fit: Key,
    /// Held with the arrows on a node: moves the selection.
    pub nudge: Modifiers,
    /// Cancels a wire, a drag; on a port, back to its node.
    pub cancel: Key,
}

impl Default for GraphKeys {
    fn default() -> Self {
        GraphKeys {
            delete: [Key::Delete, Key::Backspace],
            duplicate: Key::D,
            select_all: Key::A,
            fit: Key::Home,
            nudge: Modifiers::SHIFT,
            cancel: Key::Escape,
        }
    }
}

const KEYS: Slot<GraphKeys> = Slot::new("viewport.graph.keys");

/// The node editors' keys in a context (the defaults until set).
pub fn keys(ctx: &egui::Context) -> GraphKeys {
    KEYS.get_or_default(ctx)
}

/// Remaps the node editors' keys in a context (an input profile).
pub fn set_keys(ctx: &egui::Context, keys: GraphKeys) {
    KEYS.set(ctx, keys);
}

type HookFn<'a> = dyn FnMut(&Edit, Cause) -> Verdict<Edit> + 'a;
type HeaderFn<'a> = dyn FnMut(&mut Ui, &Node) + 'a;
type StatusFn<'a> = dyn FnMut(&Node) -> Option<NodeStatus> + 'a;

/// How Tab goes through a graph, set with [`GraphEditor::tab_stops`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabStops {
    /// One stop from [`ONE_STOP_FROM`] nodes, a stop per part below.
    #[default]
    Auto,
    /// The graph is one Tab stop, as ARIA asks of a composite widget: Tab
    /// enters it on the node (or the canvas) focused there last and leaves it
    /// from anywhere in it; the arrows go between nodes; Enter goes into a
    /// node's parts (its chevron, ports, sliders and header), Tab and
    /// Shift+Tab go round them, Escape goes back to the node.
    One,
    /// Tab goes through the canvas, each node, its chevron, its ports and its
    /// sliders.
    Each,
}

/// From how many nodes a graph is one Tab stop with [`TabStops::Auto`].
pub const ONE_STOP_FROM: usize = 12;

/// The node graph editor.
pub struct GraphEditor<'a> {
    model: &'a dyn GraphModel,
    state: &'a mut GraphState,
    id_salt: Option<Id>,
    label: Option<String>,
    size: Option<Vec2>,
    snap: Option<f32>,
    node_width: f32,
    wires: WireStyle,
    overview_below: f32,
    detail_from: f32,
    zoom_range: Rangef,
    header: Option<Box<HeaderFn<'a>>>,
    status: Option<Box<StatusFn<'a>>>,
    hook: Option<Box<HookFn<'a>>>,
    requests: Vec<Request>,
    describe: bool,
    keep_export: bool,
    tab_stops: TabStops,
    keep_view: Option<Id>,
    overview: Overview,
    hint: bool,
}

impl fmt::Debug for GraphEditor<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GraphEditor")
            .field("label", &self.label)
            .field("snap", &self.snap)
            .field("requests", &self.requests)
            .finish_non_exhaustive()
    }
}

/// What the editor did in a frame.
#[derive(Debug)]
pub struct GraphOutput {
    /// The canvas; `changed()` when an edit was proposed.
    pub response: Response,
    /// The edits for the application to apply, after the hook.
    pub edits: Vec<Edit>,
    pub events: Vec<GraphEvent>,
    pub level: Level,
    /// Screen points per graph unit.
    pub zoom: f32,
    /// The graph as drawn, when asked ([`GraphEditor::describe`]).
    pub snapshot: Option<Json>,
    /// A copy to export, when asked ([`GraphEditor::keep_export`]).
    pub export: Option<GraphExport>,
    /// While the pointer is over it: what the pointer does with the
    /// keys held now, as the profile says, for a status line; empty
    /// otherwise.
    pub hint: String,
    /// The canvas's id for the navigation commands
    /// (`egui_pop_core::canvas::request_to`, a
    /// [`CanvasZoom`](crate::navigation::CanvasZoom)).
    pub canvas: Id,
}

impl<'a> GraphEditor<'a> {
    pub fn new(model: &'a dyn GraphModel, state: &'a mut GraphState) -> GraphEditor<'a> {
        GraphEditor {
            model,
            state,
            id_salt: None,
            label: None,
            size: None,
            snap: None,
            node_width: NODE_WIDTH,
            wires: WireStyle::Curves,
            overview_below: 0.55,
            detail_from: 0.9,
            // upstream: text blurs in a Scene zoomed past 100 % (docs/upstream.md).
            zoom_range: Rangef::new(0.05, 1.5),
            header: None,
            status: None,
            hook: None,
            requests: Vec::new(),
            describe: false,
            keep_export: false,
            tab_stops: TabStops::Auto,
            keep_view: None,
            overview: Overview::WhenNeeded,
            hint: true,
        }
    }

    /// Keeps the view across sessions under `id` (egui's persisted
    /// memory, saved with the application's): the graph opens where it
    /// was left instead of fitted.
    pub fn keep_view(mut self, id: impl std::hash::Hash + fmt::Debug) -> Self {
        self.keep_view = Some(Id::unique(id));
        self
    }

    /// When the overview (a minimap in the bottom-right corner) shows:
    /// when the graph is much larger than the view by default.
    pub fn overview(mut self, policy: Overview) -> Self {
        self.overview = policy;
        self
    }

    /// Whether the one-time navigation hint shows on the graph's first
    /// use (on by default; once seen, never again on this installation).
    pub fn hint(mut self, on: bool) -> Self {
        self.hint = on;
        self
    }

    /// Tells two editors in one `Ui` apart.
    pub fn id_salt(mut self, salt: impl std::hash::Hash + fmt::Debug) -> Self {
        self.id_salt = Some(Id::unique(salt));
        self
    }

    /// The accessible name (default "Node graph").
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The size in points (default: what is available).
    pub fn size(mut self, size: Vec2) -> Self {
        self.size = Some(size);
        self
    }

    /// Snaps moved and added nodes to a grid of this many graph units
    /// (and draws it); `None` (the default) moves freely.
    pub fn snap(mut self, grid: Option<f32>) -> Self {
        self.snap = grid.filter(|g| *g > 0.0);
        self
    }

    /// A node's width in graph units (default 180).
    pub fn node_width(mut self, width: f32) -> Self {
        self.node_width = width.max(80.0);
        self
    }

    /// How wires are drawn (default [`WireStyle::Curves`]).
    /// [`WireStyle::Orthogonal`] routes them around the nodes; the
    /// routes are kept in the [`GraphState`] and computed again only
    /// when the layout changes.
    pub fn wires(mut self, style: WireStyle) -> Self {
        self.wires = style;
        self
    }

    /// The zooms where the levels change: below `overview_below` the
    /// overview, from `detail_from` the detail (defaults 0.55 and 0.9).
    pub fn levels(mut self, overview_below: f32, detail_from: f32) -> Self {
        self.overview_below = overview_below;
        self.detail_from = detail_from.max(overview_below);
        self
    }

    /// How far the zoom goes (default 0.05 to 1.5; text blurs above 1).
    pub fn zoom_range(mut self, range: impl Into<Rangef>) -> Self {
        self.zoom_range = range.into();
        self
    }

    /// The application's slot in each title bar, at its right end (a
    /// status, a toggle), in the ports and detail views.
    pub fn header(mut self, header: impl FnMut(&mut Ui, &Node) + 'a) -> Self {
        self.header = Some(Box::new(header));
        self
    }

    /// Each node's status, drawn small at its title bar's right end (left
    /// of the [`header`](GraphEditor::header) slot), in the ports and
    /// detail views: its text in its colour, its detail as a tooltip.
    /// `None` draws none. The status (text and detail) is part of the
    /// node's accessible description at every level.
    pub fn status(mut self, status: impl FnMut(&Node) -> Option<NodeStatus> + 'a) -> Self {
        self.status = Some(Box::new(status));
        self
    }

    /// Sees each edit before it is handed back: allow, veto or redirect
    /// (another edit). A slider's drag frames come too (`done: false`).
    pub fn on_edit(mut self, hook: impl FnMut(&Edit, Cause) -> Verdict<Edit> + 'a) -> Self {
        self.hook = Some(Box::new(hook));
        self
    }

    /// Requests done at this frame, as if by the user (an agent's
    /// command, a menu of the application's).
    pub fn requests(mut self, requests: impl IntoIterator<Item = Request>) -> Self {
        self.requests.extend(requests);
        self
    }

    /// Puts the graph as drawn in [`GraphOutput::snapshot`] (for agents
    /// and the debug bridge; see [`describe`]).
    pub fn describe(mut self, on: bool) -> Self {
        self.describe = on;
        self
    }

    /// How Tab goes through the graph: one stop for a large graph by default,
    /// see [`TabStops`].
    pub fn tab_stops(mut self, stops: TabStops) -> Self {
        self.tab_stops = stops;
        self
    }

    /// Puts a copy of the graph as drawn in [`GraphOutput::export`], to
    /// export later (an agent's `graph.export`); see [`GraphExport`].
    pub fn keep_export(mut self, on: bool) -> Self {
        self.keep_export = on;
        self
    }

    /// The graph as this editor would draw it, ready to export (its
    /// wire style and node width, the state's selection, collapsed nodes
    /// and folded groups, the theme's colours).
    pub fn export(&self, ctx: &egui::Context) -> GraphExport {
        GraphExport::capture(ctx, self.model, self.state)
            .wires(self.wires)
            .node_width(self.node_width)
    }

    /// The graph as an SVG image, drawn from the model and the layout
    /// (not from the screen): the same graph and options give the same
    /// text. See [`GraphExport::svg`].
    pub fn export_svg(&self, ctx: &egui::Context, options: &ExportOptions) -> String {
        self.export(ctx).svg(options)
    }

    /// The wheel, a scroll and a pinch over the graph, as the profile
    /// says: zoom around the pointer, or pan. Takes the wheel when the
    /// pointer is over the graph. Whether the view moved.
    fn wheel(&mut self, ui: &Ui, outer: Rect, g: &crate::gestures::ViewGestures) -> bool {
        use crate::gestures::ViewAction;
        let ctx = ui.ctx();
        if !self.state.has_view() {
            return false;
        }
        if !ui.rect_contains_pointer(outer) {
            let touch = navigation::touch_pan(ctx, outer);
            if touch == Vec2::ZERO {
                return false;
            }
            let zoom = zoom_of(outer.size(), self.state.view, self.zoom_range);
            self.state.pan(-touch / zoom.max(1e-6));
            return true;
        }
        let inputs = egui_pop_core::pointer::wheel_inputs(ctx);
        // The scene would scroll with egui's smoothed wheel: never.
        ctx.input_mut(|i| i.smooth_scroll_delta = Vec2::ZERO);
        let Some(at) = ctx.input(|i| i.pointer.latest_pos()) else {
            return false;
        };
        let speed = ctx.options(|o| o.input_options.scroll_zoom_speed);
        let mut moved = false;
        for input in &inputs {
            let zoom = zoom_of(outer.size(), self.state.view, self.zoom_range);
            // The graph point under the pointer (the scene fits the view
            // in `outer`, centred).
            let around = self.state.view.center() + (at - outer.center()) / zoom.max(1e-6);
            match g.wheel_action(input) {
                ViewAction::Zoom | ViewAction::ZoomFree => {
                    let factor = if input.zoom != 1.0 {
                        input.zoom
                    } else {
                        (speed * input.along_y()).exp()
                    };
                    let to = self.zoom_range.clamp(zoom * factor);
                    if to != zoom {
                        self.state.zoom_by(to / zoom, around);
                        moved = true;
                    }
                }
                a @ (ViewAction::Pan | ViewAction::PanX | ViewAction::PanY) => {
                    let d = match a {
                        ViewAction::PanX => vec2(input.along_x(), 0.0),
                        ViewAction::PanY => vec2(0.0, input.along_y()),
                        _ => input.delta,
                    };
                    self.state.pan(-d / zoom.max(1e-6));
                    moved = true;
                }
                _ => {}
            }
        }
        // Two fingers on a touch screen: the graph follows them.
        let touch = navigation::touch_pan(ctx, outer);
        if touch != Vec2::ZERO {
            let zoom = zoom_of(outer.size(), self.state.view, self.zoom_range);
            self.state.pan(-touch / zoom.max(1e-6));
            moved = true;
        }
        // What the graph used is not the nodes' (a slider stepped by
        // the wheel's modifiers keeps its wheel when the graph has none).
        if moved {
            egui_pop_core::pointer::take_wheel(ctx);
        }
        moved
    }

    /// Does a navigation command (`docs/design/navigation.md`).
    fn navigate(&mut self, c: NavCommand, outer: Rect, nodes: &[Node]) {
        if !self.state.has_view() {
            if matches!(c, NavCommand::Fit | NavCommand::FrameSelection) {
                self.state.fit = true;
            }
            return;
        }
        let zoom = zoom_of(outer.size(), self.state.view, self.zoom_range);
        let center = self.state.view.center();
        let zoom_to = |state: &mut GraphState, to: f32| {
            let to = self.zoom_range.clamp(to);
            if to > 0.0 && zoom > 0.0 {
                state.zoom_by(to / zoom, center);
            }
        };
        match c {
            NavCommand::Fit => self.state.fit = true,
            NavCommand::FrameSelection => {
                let selected: Vec<Node> = nodes
                    .iter()
                    .filter(|n| self.state.selection.contains(&n.id))
                    .cloned()
                    .collect();
                if selected.is_empty() {
                    self.state.fit = true;
                } else {
                    self.state.view = fit_rect(&selected, self.node_width);
                }
            }
            NavCommand::ZoomIn => zoom_to(self.state, zoom * ZOOM_STEP),
            NavCommand::ZoomOut => zoom_to(self.state, zoom / ZOOM_STEP),
            NavCommand::Zoom100 => zoom_to(self.state, 1.0),
            NavCommand::ZoomTo(p) => zoom_to(self.state, p as f32 / 100.0),
            NavCommand::Pan(d) => {
                let step = self.state.view.size() * PAN_STEP;
                self.state.pan(d.vec() * step);
            }
            NavCommand::Hand => {}
        }
    }

    /// The level a zoom shows.
    fn level_at(&self, zoom: f32) -> Level {
        if zoom < self.overview_below {
            Level::Overview
        } else if zoom >= self.detail_from {
            Level::Detail
        } else {
            Level::Ports
        }
    }

    /// Draws the editor; says what the user asked for.
    pub fn show(mut self, ui: &mut Ui) -> GraphOutput {
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(self.id_salt.unwrap_or(Id::unique("egui_pop_graph")));
        let nodes = self.model.nodes();
        let edges = self.model.edges();
        let groups = self.model.groups();
        let size = self.size.unwrap_or_else(|| ui.available_size());
        let outer = Rect::from_min_size(ui.available_rect_before_wrap().min, size);

        let mut requests = std::mem::take(&mut self.state.requests);
        requests.append(&mut self.requests);
        let mut edits = Vec::new();
        let mut events = Vec::new();
        let before_selection = self.state.selection.clone();
        // Wires gone from the graph are no longer selected.
        self.state.selected_edges.retain(|e| edges.contains(e));
        let before_wires = self.state.selected_edges.clone();

        // Requests: selections and views first, edits once checked.
        let base = Base {
            model: self.model,
            nodes: &nodes,
            edges: &edges,
        };
        for r in requests {
            match r {
                Request::Select(list) => {
                    self.state.selection = list
                        .into_iter()
                        .filter(|n| nodes.iter().any(|m| m.id == *n))
                        .collect();
                }
                Request::SelectWires(list) => {
                    self.state.selected_edges =
                        list.into_iter().filter(|e| edges.contains(e)).collect();
                }
                Request::Fit => self.state.fit = true,
                Request::Level(level) => {
                    if self.state.has_view() {
                        let now = zoom_of(outer.size(), self.state.view, self.zoom_range);
                        let want = match level {
                            Level::Overview => self.overview_below * 0.7,
                            Level::Ports => (self.overview_below + self.detail_from) / 2.0,
                            Level::Detail => self.detail_from.max(1.0).min(self.zoom_range.max),
                        };
                        let c = self.state.view.center();
                        self.state.zoom_by(want / now.max(1e-6), c);
                    }
                }
                Request::Focus(node) => {
                    if let Some(n) = nodes.iter().find(|n| n.id == node) {
                        ctx.memory_mut(|m| m.request_focus(node_id(id, &n.id)));
                        let r = Rect::from_min_size(
                            pos2(n.pos[0], n.pos[1]),
                            vec2(self.node_width, HEADER),
                        );
                        self.state.center_on(r.center());
                    }
                }
                Request::Edit(e) => {
                    let e = match e {
                        Edit::Connect { from, to, replaces } => {
                            let a = (from.clone(), Side::Output);
                            let b = (to.clone(), Side::Input);
                            // The wires it names that are there: a
                            // reconnection, as one edit.
                            let moved: Vec<Edge> =
                                replaces.into_iter().filter(|e| edges.contains(e)).collect();
                            match base.connect(&a, &b, &moved) {
                                Ok(e) => e,
                                Err(Refusal::Exists) => continue,
                                Err(refusal) => {
                                    refuse(&ctx, &base, &a.0, &b.0, &refusal, &mut events);
                                    continue;
                                }
                            }
                        }
                        e => e,
                    };
                    propose(&mut self.hook, e, Cause::Command, &mut edits);
                }
            }
        }

        if let Some(key) = self.keep_view
            && !self.state.has_view()
            && let Some(view) = navigation::load_view(&ctx, key)
        {
            self.state.view = view;
        }
        let had_view = self.state.has_view();
        let start_view = self.state.view;
        let hovered = ui.rect_contains_pointer(outer)
            && !self
                .state
                .overview_rect
                .is_some_and(|r| ui.rect_contains_pointer(r));
        for c in navigation::commands(&ctx, id, hovered, self.state.had_focus) {
            self.navigate(c, outer, &nodes);
        }
        let gestures = crate::gestures::graph_gestures(&ctx);
        if self.wheel(ui, outer, &gestures) {
            ctx.request_repaint();
        }
        if self.state.fit || !self.state.has_view() {
            self.state.view = fit_rect(&nodes, self.node_width);
            self.state.fit = false;
        }
        let zoom = zoom_of(outer.size(), self.state.view, self.zoom_range);
        egui_pop_core::canvas::set_zoom(&ctx, id, zoom);
        let level = self.level_at(zoom);
        if self.state.level != Some(level) {
            if self.state.level.is_some() {
                events.push(GraphEvent::Level(level));
            }
            self.state.level = Some(level);
        }

        self.state.node_width = self.node_width;
        if self.state.wire_style != self.wires {
            self.state.wire_style = self.wires;
            self.state.routes.clear();
        }
        let label = self.label.clone().unwrap_or_else(|| tr(&ctx, &s::GRAPH));
        let one_stop = match self.tab_stops {
            TabStops::One => true,
            TabStops::Each => false,
            TabStops::Auto => nodes.len() >= ONE_STOP_FROM,
        };
        let statuses: HashMap<String, NodeStatus> = match self.status.as_mut() {
            Some(f) => nodes
                .iter()
                .filter_map(|n| f(n).map(|s| (n.id.clone(), s)))
                .collect(),
            None => HashMap::new(),
        };
        let shown = self.state.view;
        let mut view = shown;
        let overview_rect = self.state.overview_rect;
        let mut cx = Cx {
            ctx: ctx.clone(),
            id,
            t: GraphTokens::of(&ctx),
            look: WireLook::of(&ctx),
            keys: keys(&ctx),
            base,
            groups: &groups,
            level,
            zoom,
            node_width: self.node_width,
            snap: self.snap,
            state: &mut *self.state,
            hook: &mut self.hook,
            header: &mut self.header,
            statuses: &statuses,
            edits: &mut edits,
            events: &mut events,
            lay: Layout::default(),
            focused: None,
            to_global: TSTransform::IDENTITY,
            reveal: None,
            gestures,
            one_stop,
            pan_drag: pan_drag(ui, outer, overview_rect, &gestures),
            paths: Vec::new(),
            hover: None,
        };
        // The scene draws; the profile moves it (above and in `canvas`):
        // its zoom held where it is, its own pan off, the wheel taken.
        let scene = egui::Scene::new()
            .zoom_range(Rangef::point(zoom))
            .drag_pan_buttons(egui::containers::DragPanButtons::empty())
            .sense(Sense::click_and_drag());
        let mut draw = |ui: &mut Ui| {
            ui.scope_builder(UiBuilder::new().max_rect(outer), |ui| {
                scene.show(ui, &mut view, |ui| cx.content(ui))
            })
        };
        let inner = if one_stop {
            let name = format!("graph:{id:?}");
            tab::roving(ui, &name, tab::Axis::Own, draw)
        } else {
            draw(ui)
        };
        let mut response = inner.inner.response;
        cx.canvas(&response, &label);
        let wire_hovered = cx.hover.is_some() && response.hovered();
        if wire_hovered {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        cx.state.over_canvas = response.hovered();
        let reveal = cx.reveal.take();
        let visible = cx.lay.visible;
        let node_focused = cx.focused.is_some();
        drop(cx);
        // The scene's rect changes only by its own (rounding); a pan by a
        // drag (`canvas`) already moved the state's view and stays.
        if view != shown && self.state.view == shown {
            self.state.view = view;
        }
        if let Some(r) = reveal
            && !visible.contains_rect(r)
        {
            self.state.center_on(r.center());
        }
        self.state.had_focus = response.has_focus() || node_focused;
        // The navigation model's overlays: the overview, hand mode's
        // indicator, the one-time hint.
        let panned = had_view && self.state.view != start_view;
        self.state.overview_rect = None;
        let (bounds, visible) = (self.state.drawn.bounds, self.state.drawn.visible);
        if self.overview.shows(bounds, visible) {
            let w = (outer.width() * 0.25).clamp(120.0, 240.0);
            let size = vec2(w, (w * 2.0 / 3.0).round());
            let r = Rect::from_min_size(outer.right_bottom() - size - vec2(8.0, 8.0), size);
            if outer.contains_rect(r) {
                // Above the scene's own layer, where the nodes are: a
                // click on the overview is the overview's. Under a
                // window over the canvas.
                navigation::canvas_overlay(ui, id.with("overview"), r.min, |ui| {
                    GraphMinimap::new(self.state).size(size).show(ui);
                });
                self.state.overview_rect = Some(r);
            }
        }
        navigation::indicator(ui, outer, &response);
        if self.hint {
            navigation::hint(ui, id, outer, "graph", &response, panned);
        }
        if let Some(key) = self.keep_view {
            navigation::save_view(&ctx, key, self.state.view);
        }

        if self.state.selection != before_selection {
            events.push(GraphEvent::Selection(
                self.state.selection.iter().cloned().collect(),
            ));
        }
        if self.state.selected_edges != before_wires {
            let count = self.state.selected_edges.len();
            a11y::announce(
                &ctx,
                strings::tr_with(&ctx, &s::GRAPH_WIRES_SELECTED, &[("count", count.into())]),
                Politeness::Polite,
            );
            events.push(GraphEvent::WireSelection(
                self.state.selected_edges.iter().cloned().collect(),
            ));
        }
        if !edits.is_empty() {
            response.mark_changed();
        }
        let snapshot = self
            .describe
            .then(|| describe(self.model, &nodes, &edges, self.state));
        let export = self.keep_export.then(|| {
            let theme = ExportTheme::of_nodes(&ctx, &nodes);
            GraphExport::from_parts(self.model, nodes, edges, groups, self.state, theme).faces(
                egui_pop_core::fonts::installed_faces(&ctx, egui_pop_core::fonts::Role::Ui)
                    .unwrap_or_default(),
            )
        });
        let hint = if response.hovered() {
            let hint = if wire_hovered {
                tr(&ctx, &s::GRAPH_WIRE_HINT)
            } else {
                crate::gestures::hint(&ctx, egui_pop_core::model::pointer::SCOPE_GRAPH)
            };
            egui_pop_core::pointer::show_hint(&ctx, &hint);
            hint
        } else {
            String::new()
        };
        GraphOutput {
            response,
            edits,
            events,
            level,
            zoom,
            snapshot,
            export,
            hint,
            canvas: id,
        }
    }
}

/// What a zoom in or out multiplies the zoom by.
const ZOOM_STEP: f32 = 1.25;
/// A pan by key moves the view by this part of its size.
const PAN_STEP: f32 = 0.1;

/// The button of a drag that pans the graph this pass: one pressed on
/// the graph (not on its overview, nor on a window above it), moving,
/// that the profile pans with, or a primary drag in hand mode or with
/// Space held. Read before the graph's
/// widgets, so a node, a port or a wire under the pointer does not take
/// the drag for its own.
fn pan_drag(
    ui: &Ui,
    outer: Rect,
    overview: Option<Rect>,
    g: &crate::gestures::ViewGestures,
) -> Option<egui::PointerButton> {
    let ctx = ui.ctx();
    let order = ui.layer_id().order;
    let space = navigation::primary_pans(ctx);
    if navigation::touching(ctx) {
        // Two fingers pan (`wheel`); the first one's drag is not a pan.
        return None;
    }
    ctx.input(|i| {
        let p = &i.pointer;
        let origin = p.press_origin()?;
        if !p.is_decidedly_dragging()
            || !outer.contains(origin)
            || overview.is_some_and(|r| r.contains(origin))
        {
            return None;
        }
        [
            egui::PointerButton::Primary,
            egui::PointerButton::Secondary,
            egui::PointerButton::Middle,
            egui::PointerButton::Extra1,
            egui::PointerButton::Extra2,
        ]
        .into_iter()
        .find(|&b| {
            p.button_down(b)
                && (g.drag_pans(b, i.modifiers) || (space && b == egui::PointerButton::Primary))
        })
    })
    .filter(|_| {
        ctx.layer_id_at(ctx.input(|i| i.pointer.press_origin()).unwrap_or_default())
            .is_none_or(|l| l.order == order)
    })
}

/// Screen points per graph unit when `view` is fitted in `size` (as
/// egui's `Scene` does).
fn zoom_of(size: Vec2, view: Rect, range: Rangef) -> f32 {
    if view.width() <= 0.0 || view.height() <= 0.0 {
        return 1.0;
    }
    range.clamp((size / view.size()).min_elem())
}

/// Around every node, with a margin.
fn fit_rect(nodes: &[Node], width: f32) -> Rect {
    let mut r = Rect::NOTHING;
    for n in nodes {
        r = r.union(Rect::from_min_size(
            pos2(n.pos[0], n.pos[1]),
            vec2(width, HEADER + ROW * 3.0),
        ));
    }
    if !r.is_positive() {
        r = Rect::from_min_size(Pos2::ZERO, vec2(width * 3.0, width * 2.0));
    }
    r.expand(40.0)
}

/// The edit as the hook leaves it, kept.
fn propose(hook: &mut Option<Box<HookFn<'_>>>, edit: Edit, cause: Cause, edits: &mut Vec<Edit>) {
    match hook.as_mut().map_or(Verdict::Allow, |h| h(&edit, cause)) {
        Verdict::Allow => edits.push(edit),
        Verdict::Veto => {}
        Verdict::Redirect(e) => edits.push(e),
    }
}

/// Why a wire is refused, in words.
fn reason(ctx: &egui::Context, r: &Refusal) -> String {
    match r {
        Refusal::Types { from, to } => {
            tr_args(ctx, &s::GRAPH_TYPES_DIFFER, &[("from", from), ("to", to)])
        }
        Refusal::SameNode => tr(ctx, &s::GRAPH_SAME_NODE),
        Refusal::SameSide => tr(ctx, &s::GRAPH_SAME_SIDE),
        Refusal::Exists => tr(ctx, &s::GRAPH_EXISTS),
        Refusal::Other(text) => text.clone(),
    }
}

/// Reports a refused wire: an event and an announcement.
fn refuse(
    ctx: &egui::Context,
    base: &Base<'_>,
    from: &PortRef,
    to: &PortRef,
    refusal: &Refusal,
    events: &mut Vec<GraphEvent>,
) {
    let why = reason(ctx, refusal);
    a11y::announce(
        ctx,
        tr_args(
            ctx,
            &s::GRAPH_REFUSED,
            &[
                ("from", &base.port_name(ctx, from)),
                ("to", &base.port_name(ctx, to)),
                ("reason", &why),
            ],
        ),
        Politeness::Assertive,
    );
    events.push(GraphEvent::Refused {
        from: from.clone(),
        to: to.clone(),
        reason: why,
    });
}

fn node_id(id: Id, node: &str) -> Id {
    id.with(("node", node))
}

fn port_id(id: Id, port: &PortRef, side: Side) -> Id {
    id.with(("port", &port.node, &port.port, side))
}

/// The graph and the application's checks.
#[derive(Clone, Copy)]
struct Base<'g> {
    model: &'g dyn GraphModel,
    nodes: &'g [Node],
    edges: &'g [Edge],
}

impl<'g> Base<'g> {
    fn node(&self, id: &str) -> Option<&'g Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    fn port(&self, p: &PortRef, side: Side) -> Option<(&'g Node, &'g Port)> {
        let n = self.node(&p.node)?;
        Some((n, n.port(side, &p.port)?))
    }

    /// "Blur, input Image" (or the ids when the port is gone).
    fn port_name(&self, ctx: &egui::Context, p: &PortRef) -> String {
        for side in [Side::Output, Side::Input] {
            if let Some((n, port)) = self.port(p, side) {
                return port_label(ctx, n, port, side);
            }
        }
        format!("{}.{}", p.node, p.port)
    }

    /// The wires at a port.
    fn wires_at(&self, p: &PortRef, side: Side) -> Vec<Edge> {
        self.edges
            .iter()
            .filter(|e| match side {
                Side::Input => e.to == *p,
                Side::Output => e.from == *p,
            })
            .cloned()
            .collect()
    }

    /// Whether a wire from `a` may end at `b` (either way round).
    fn check(&self, a: &(PortRef, Side), b: &(PortRef, Side)) -> Result<(), Refusal> {
        if a.1 == b.1 {
            return Err(Refusal::SameSide);
        }
        let (out, inp) = if a.1 == Side::Output { (a, b) } else { (b, a) };
        let from = self
            .port(&out.0, Side::Output)
            .ok_or_else(|| Refusal::Other(format!("no output `{}`", out.0.port)))?;
        let to = self
            .port(&inp.0, Side::Input)
            .ok_or_else(|| Refusal::Other(format!("no input `{}`", inp.0.port)))?;
        if from.0.id == to.0.id {
            return Err(Refusal::SameNode);
        }
        self.model.can_connect(from, to)
    }

    /// The edit a wire from `a` to `b` makes (`detached`: the wires whose
    /// end it moves).
    fn connect(
        &self,
        a: &(PortRef, Side),
        b: &(PortRef, Side),
        detached: &[Edge],
    ) -> Result<Edit, Refusal> {
        self.check(a, b)?;
        let (out, inp) = if a.1 == Side::Output { (a, b) } else { (b, a) };
        let mut replaces: Vec<Edge> = detached.to_vec();
        let multiple = self
            .port(&inp.0, Side::Input)
            .is_some_and(|(_, p)| p.multiple);
        if !multiple {
            for e in self.wires_at(&inp.0, Side::Input) {
                if !replaces.contains(&e) {
                    replaces.push(e);
                }
            }
        }
        let edge = Edge::new(out.0.clone(), inp.0.clone());
        replaces.retain(|e| *e != edge);
        if replaces.is_empty() && self.edges.contains(&edge) {
            return Err(Refusal::Exists);
        }
        Ok(Edit::Connect {
            from: edge.from,
            to: edge.to,
            replaces,
        })
    }
}

/// A port's accessible name: "Blur, input Image".
fn port_label(ctx: &egui::Context, node: &Node, port: &Port, side: Side) -> String {
    let key = match side {
        Side::Input => &s::GRAPH_PORT_INPUT,
        Side::Output => &s::GRAPH_PORT_OUTPUT,
    };
    tr_args(ctx, key, &[("node", &node.title), ("port", &port.label)])
}

/// A box drawn: a node, or a group folded into a stack.
#[derive(Clone, Debug)]
struct Placed {
    rect: Rect,
    /// The node's index, or `None` for a stack.
    node: Option<usize>,
    /// A stack's group index.
    group: Option<usize>,
    collapsed: bool,
}

/// Where everything is this frame.
#[derive(Clone, Debug)]
struct Layout {
    boxes: Vec<Placed>,
    /// Each node's box index (`None`: not drawn; in a stack, the
    /// stack's).
    box_of: Vec<Option<usize>>,
    /// Ports' centres, by node index, side and port index.
    ports: HashMap<(usize, Side, usize), Pos2>,
    /// The frames of unfolded groups: group index and rect (title band
    /// included).
    frames: Vec<(usize, Rect)>,
    /// The part of the graph in view.
    visible: Rect,
}

impl Default for Layout {
    fn default() -> Self {
        Layout {
            boxes: Vec::new(),
            box_of: Vec::new(),
            ports: HashMap::new(),
            frames: Vec::new(),
            visible: Rect::NOTHING,
        }
    }
}

/// One frame of the editor.
struct Cx<'a, 'g, 'h> {
    ctx: egui::Context,
    id: Id,
    t: GraphTokens,
    look: WireLook,
    keys: GraphKeys,
    base: Base<'g>,
    groups: &'g [Group],
    level: Level,
    zoom: f32,
    node_width: f32,
    snap: Option<f32>,
    state: &'a mut GraphState,
    hook: &'a mut Option<Box<HookFn<'h>>>,
    header: &'a mut Option<Box<HeaderFn<'h>>>,
    /// Each node's status, by id ([`GraphEditor::status`]).
    statuses: &'g HashMap<String, NodeStatus>,
    edits: &'a mut Vec<Edit>,
    events: &'a mut Vec<GraphEvent>,
    lay: Layout,
    /// The node with the keyboard focus, by index.
    focused: Option<usize>,
    to_global: TSTransform,
    /// A rect to bring into view (what gained the focus).
    reveal: Option<Rect>,
    /// The pointer profile's gestures on the graph.
    gestures: crate::gestures::ViewGestures,
    /// The graph is one Tab stop ([`TabStops`]).
    one_stop: bool,
    /// The button of a drag that pans the view this pass, wherever it
    /// started on the graph (a node, a port, a wire, the canvas): the
    /// profile's panning drags, and any primary drag with Space held.
    pan_drag: Option<egui::PointerButton>,
    /// The wires that answer the pointer this frame, as drawn (graph
    /// units): not in the overview, nor into a stack.
    paths: Vec<(Edge, Vec<Pos2>)>,
    /// The wire under the pointer.
    hover: Option<Edge>,
}

impl Cx<'_, '_, '_> {
    fn propose(&mut self, edit: Edit, cause: Cause) {
        propose(self.hook, edit, cause, self.edits);
    }

    /// Gives an accessible node its bounds on screen: egui gives those
    /// of the scene's layer, before its transform.
    // upstream: AccessKit bounds ignore layer transforms (docs/upstream.md).
    fn bounds(&self, id: Id, rect: Rect) {
        let r = self.to_global * rect;
        self.ctx.accesskit_node_builder(id, |node| {
            node.set_bounds(egui::accesskit::Rect {
                x0: r.min.x.into(),
                y0: r.min.y.into(),
                x1: r.max.x.into(),
                y1: r.max.y.into(),
            });
        });
    }

    /// The pointer, in graph units.
    fn pointer(&self) -> Option<Pos2> {
        self.ctx
            .input(|i| i.pointer.latest_pos())
            .map(|p| self.to_global.inverse() * p)
    }

    /// Whether a group is folded into a stack at this level.
    fn folded(&self, group: &str) -> bool {
        if self.level == Level::Overview {
            !self.state.unfolded.contains(group)
        } else {
            self.state.folded.contains(group)
        }
    }

    fn toggle_fold(&mut self, group: &str) {
        let set = if self.level == Level::Overview {
            &mut self.state.unfolded
        } else {
            &mut self.state.folded
        };
        if !set.remove(group) {
            set.insert(group.to_string());
        }
    }

    /// A node's place, moved with the drag under way.
    fn pos_of(&self, n: &Node) -> Pos2 {
        let p = pos2(n.pos[0], n.pos[1]);
        match &self.state.moving {
            Some(m) if m.nodes.iter().any(|(id, _)| *id == n.id) => p + m.offset,
            _ => p,
        }
    }

    /// Lays the graph out.
    fn layout(&mut self) {
        let base = self.base;
        let folded: Vec<bool> = self.groups.iter().map(|g| self.folded(&g.id)).collect();
        let params = |i: usize| base.model.params(&base.nodes[i].id).len();
        let pos = |n: &Node| self.pos_of(n);
        let mut lay = lay_out(&LayoutIn {
            nodes: base.nodes,
            groups: self.groups,
            folded: &folded,
            collapsed: &self.state.collapsed,
            level: self.level,
            node_width: self.node_width,
            overview_h: self.overview_h(),
            param_h: param_h(&self.ctx),
            params: &params,
            pos: &pos,
        });
        lay.visible = self.lay.visible;
        self.lay = lay;
    }

    /// Where a port is drawn, by reference.
    fn port_pos(&self, p: &PortRef, side: Side) -> Option<Pos2> {
        port_at(self.base.nodes, &self.lay, p, side)
    }

    /// Whether ports are drawn and answer.
    fn ports_shown(&self, b: &Placed) -> bool {
        self.level != Level::Overview && b.node.is_some() && !b.collapsed
    }

    /// The scene's content.
    fn content(&mut self, ui: &mut Ui) {
        self.to_global = self
            .ctx
            .layer_transform_to_global(ui.layer_id())
            .unwrap_or(TSTransform::IDENTITY);
        self.lay.visible = ui.clip_rect();
        self.layout();
        let painter = ui.painter().clone();
        painter.rect_filled(self.lay.visible, 0.0, self.t.background);
        self.paint_grid(&painter);
        self.groups_ui(ui, &painter);
        self.paint_wires(&painter);
        for b in 0..self.lay.boxes.len() {
            let placed = self.lay.boxes[b].clone();
            match placed.node {
                Some(i) => self.node_ui(ui, &painter, &placed, i),
                None => self.stack_ui(ui, &painter, &placed),
            }
        }
        self.paint_wire_ends(&painter);
        self.wire_ui(ui, &painter);
        if let Some([a, b]) = self.state.band {
            let r = Rect::from_two_pos(a, b);
            painter.rect_filled(r, 0.0, self.t.band.gamma_multiply(0.12));
            painter.rect_stroke(
                r,
                0.0,
                Stroke::new(1.0 / self.zoom, self.t.band),
                StrokeKind::Inside,
            );
        }
        self.state.drawn = state::Drawn {
            boxes: self
                .lay
                .boxes
                .iter()
                .map(|b| {
                    let sel = b
                        .node
                        .is_some_and(|i| self.state.selection.contains(&self.base.nodes[i].id));
                    (b.rect, sel)
                })
                .collect(),
            bounds: self
                .lay
                .boxes
                .iter()
                .fold(Rect::NOTHING, |r, b| r.union(b.rect)),
            visible: self.lay.visible,
            zoom: self.zoom,
            routes: std::mem::take(&mut self.state.drawn.routes),
        };
    }

    fn paint_grid(&self, painter: &egui::Painter) {
        let mut g = self.snap.unwrap_or(24.0);
        while g * self.zoom < 10.0 {
            g *= 4.0;
        }
        let v = self.lay.visible;
        let stroke = Stroke::new(1.0 / self.zoom, self.t.grid.gamma_multiply(0.5));
        let mut x = (v.left() / g).floor() * g;
        while x <= v.right() {
            painter.vline(x, v.y_range(), stroke);
            x += g;
        }
        let mut y = (v.top() / g).floor() * g;
        while y <= v.bottom() {
            painter.hline(v.x_range(), y, stroke);
            y += g;
        }
    }

    /// A wire's stroke width in graph units: about two points on screen.
    fn wire_width(&self) -> f32 {
        (2.0 / self.zoom).clamp(1.5, 12.0)
    }

    fn bezier(&self, painter: &egui::Painter, a: Pos2, b: Pos2, color: Color32) {
        painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
            export::curve(a, b),
            false,
            Color32::TRANSPARENT,
            Stroke::new(self.wire_width(), color),
        ));
    }

    /// A wire from an output at `a` to an input at `b`, in the graph's
    /// style; an orthogonal one is a rough elbow (the wire being drawn).
    fn wire_line(&self, painter: &egui::Painter, a: Pos2, b: Pos2, color: Color32) {
        let stroke = Stroke::new(self.wire_width(), color);
        match self.state.wire_style {
            WireStyle::Curves => self.bezier(painter, a, b, color),
            WireStyle::Straight => {
                painter.line_segment([a, b], stroke);
            }
            WireStyle::Orthogonal => {
                painter.add(egui::Shape::line(wires::elbow(a, b).to_vec(), stroke));
            }
        }
    }

    fn paint_wires(&mut self, painter: &egui::Painter) {
        let detached = self.state.wire.as_ref().and_then(|w| w.detached.clone());
        let drawn: Vec<(Edge, Pos2, Pos2, Color32)> = wires_drawn(
            self.base.nodes,
            self.base.edges,
            &self.lay,
            detached.as_ref(),
        )
        .into_iter()
        .map(|(e, a, b)| {
            let color = self
                .base
                .port(&e.from, Side::Output)
                .map_or(self.t.wire, |(_, p)| self.t.type_color(&self.ctx, &p.ty));
            (e.clone(), a, b, color)
        })
        .collect();
        self.state.drawn.routes.clear();
        let routes = if self.state.wire_style == WireStyle::Orthogonal {
            // Around every box drawn (nodes and stacks), cached by layout.
            let boxes: Vec<Rect> = self.lay.boxes.iter().map(|b| b.rect).collect();
            let ends: Vec<(Pos2, Pos2)> = drawn.iter().map(|&(_, a, b, _)| (a, b)).collect();
            self.state.routes.routes(&boxes, &ends).to_vec()
        } else {
            Vec::new()
        };
        // Each wire as a line of points, to draw and to hit.
        let lines: Vec<Vec<Pos2>> = drawn
            .iter()
            .enumerate()
            .map(|(k, &(_, a, b, _))| match self.state.wire_style {
                WireStyle::Orthogonal => routes.get(k).cloned().unwrap_or_else(|| vec![a, b]),
                WireStyle::Straight => vec![a, b],
                WireStyle::Curves => flatten(export::curve(a, b)),
            })
            .collect();
        self.paths = drawn
            .iter()
            .zip(&lines)
            .filter(|((e, ..), _)| self.wire_answers(e))
            .map(|((e, ..), line)| (e.clone(), line.clone()))
            .collect();
        // The wire under the pointer, when nothing else is under way.
        let idle = self.state.wire.is_none()
            && self.state.moving.is_none()
            && self.state.band.is_none()
            && self.ctx.dragged_id().is_none();
        self.hover = None;
        if idle
            && self.state.over_canvas
            && let Some(p) = self.pointer()
            && self.lay.visible.contains(p)
        {
            self.hover = self.wire_at(p).map(|(e, _)| e);
        }
        let width = self.wire_width();
        let look = self.look;
        // Screen points to graph units, held near the plain wire's bounds.
        let px = |w: f32| (w / self.zoom.max(1e-3)).clamp(w * 0.75, w * 6.0);
        for ((edge, a, b, color), line) in drawn.into_iter().zip(lines) {
            let selected = self.state.selected_edges.contains(&edge);
            let hovered = self.hover.as_ref() == Some(&edge);
            if selected && look.glow_width > 0.0 {
                // A soft glow under the wire: seen however short it is.
                painter.add(egui::Shape::line(
                    line.clone(),
                    Stroke::new(px(look.glow_width), look.glow),
                ));
            }
            // Selected: the selection's colour and width; hovered: its own
            // colour lightened, thicker.
            let (w, color) = match (selected, hovered) {
                (true, false) => (px(look.selected_width), look.selected),
                (true, true) => (
                    px(look.selected_width.max(look.hover_width)),
                    look.selected.lerp_to_gamma(look.hover, 0.25),
                ),
                (false, true) => (px(look.hover_width), color.lerp_to_gamma(look.hover, 0.5)),
                (false, false) => (width, color),
            };
            if self.state.wire_style == WireStyle::Curves {
                painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                    export::curve(a, b),
                    false,
                    Color32::TRANSPARENT,
                    Stroke::new(w, color),
                ));
            } else {
                painter.add(egui::Shape::line(line.clone(), Stroke::new(w, color)));
            }
            if self.state.wire_style == WireStyle::Orthogonal {
                self.state.drawn.routes.push((edge, line));
            }
        }
    }

    /// Whether a wire answers the pointer and the keyboard: between two
    /// nodes whose ports are drawn, or collapsed, not into a stack nor in
    /// the overview.
    fn wire_answers(&self, e: &Edge) -> bool {
        if self.level == Level::Overview {
            return false;
        }
        let shown = |node: &str| {
            self.base
                .nodes
                .iter()
                .position(|n| n.id == node)
                .and_then(|i| self.lay.box_of[i])
                .is_some_and(|b| self.lay.boxes[b].node.is_some())
        };
        shown(&e.from.node) && shown(&e.to.node)
    }

    /// The wire near a point (graph units), and whether the point is
    /// nearer its output end: within 6 points on screen (12 on a touch
    /// screen), where no node or port is.
    fn wire_at(&self, p: Pos2) -> Option<(Edge, bool)> {
        if self.lay.boxes.iter().any(|b| b.rect.contains(p)) {
            return None;
        }
        let near_port = self.lay.ports.iter().any(|(&(i, _, _), &at)| {
            self.lay.box_of[i].is_some_and(|b| self.ports_shown(&self.lay.boxes[b]))
                && Rect::from_center_size(at, Vec2::splat(PORT_HIT)).contains(p)
        });
        if near_port {
            return None;
        }
        let touch = self.ctx.input(|i| i.has_touch_screen());
        let reach = if touch { WIRE_HIT_TOUCH } else { WIRE_HIT } / self.zoom.max(1e-3);
        let mut best: Option<(f32, usize, bool)> = None;
        for (k, (_, line)) in self.paths.iter().enumerate() {
            if let Some((d, along)) = distance_along(line, p)
                && d <= reach
                && best.is_none_or(|(bd, ..)| d < bd)
            {
                best = Some((d, k, along < 0.5));
            }
        }
        best.map(|(_, k, out)| (self.paths[k].0.clone(), out))
    }

    /// A wire's line as drawn this frame.
    fn path_of(&self, e: &Edge) -> Option<&[Pos2]> {
        self.paths
            .iter()
            .find(|(x, _)| x == e)
            .map(|(_, l)| l.as_slice())
    }

    /// Over the nodes: the hovered wire's ports ringed, and on the hovered
    /// and selected wires a handle near each end (a drag there moves that
    /// end).
    fn paint_wire_ends(&self, painter: &egui::Painter) {
        let r = 3.5 / self.zoom.max(0.25);
        let handle = HANDLE / self.zoom.max(1e-3);
        for (e, line) in &self.paths {
            let hovered = self.hover.as_ref() == Some(e);
            let selected = self.state.selected_edges.contains(e);
            if !hovered && !selected {
                continue;
            }
            let color = if selected {
                self.look.selected
            } else {
                self.base
                    .port(&e.from, Side::Output)
                    .map_or(self.t.wire, |(_, p)| self.t.type_color(&self.ctx, &p.ty))
            };
            // Its two ports ringed, wider and thicker when selected.
            let (ring, ring_w) = if selected {
                (PORT_R + 4.0, 2.5)
            } else {
                (PORT_R + 3.0, 2.0)
            };
            for (p, side) in [(&e.from, Side::Output), (&e.to, Side::Input)] {
                if let Some(at) = self.port_pos(p, side) {
                    painter.circle_stroke(
                        at,
                        ring,
                        Stroke::new(ring_w / self.zoom.max(0.5), color),
                    );
                }
            }
            for at in [point_along(line, handle), point_along_back(line, handle)] {
                if selected {
                    // Larger, filled with the selection's colour, a ring
                    // of the node's colour around it.
                    painter.circle(
                        at,
                        r * 1.6,
                        color,
                        Stroke::new(1.5 / self.zoom.max(0.5), self.t.node),
                    );
                } else {
                    painter.circle(
                        at,
                        r,
                        self.t.node,
                        Stroke::new(1.5 / self.zoom.max(0.5), color),
                    );
                }
            }
        }
    }

    /// The nodes of a group.
    fn members(&self, g: usize) -> Vec<String> {
        let id = &self.groups[g].id;
        self.base
            .nodes
            .iter()
            .filter(|n| n.group.as_deref() == Some(id.as_str()))
            .map(|n| n.id.clone())
            .collect()
    }

    /// Starts moving these nodes.
    fn start_move(&mut self, nodes: Vec<String>) {
        let nodes = nodes
            .into_iter()
            .filter_map(|id| {
                let n = self.base.node(&id)?;
                Some((id, n.pos))
            })
            .collect();
        self.state.moving = Some(Moving {
            nodes,
            offset: Vec2::ZERO,
        });
    }

    /// A drag of a box or a frame: moves, then one edit at its end.
    fn drag_move(&mut self, ui: &Ui, r: &Response) {
        if r.dragged_by(egui::PointerButton::Primary) && self.state.moving.is_some() {
            egui_pop_core::pointer::hold_drag_cursor(&self.ctx, DragKind::Move);
        } else if !r.dragged() {
            egui_pop_core::pointer::drag_cursor(r, DragKind::Move);
        }
        if r.dragged_by(egui::PointerButton::Primary)
            && let Some(m) = &mut self.state.moving
        {
            m.offset += r.drag_delta();
        }
        if r.drag_stopped() {
            let cancelled = egui_pop_core::focus::cancel_pressed(ui.ctx(), self.keys.cancel);
            if let Some(m) = self.state.moving.take()
                && !cancelled
                && m.offset != Vec2::ZERO
            {
                let moves = m
                    .nodes
                    .into_iter()
                    .map(|(node, from)| Moved {
                        to: self.snapped(pos2(from[0], from[1]) + m.offset),
                        node,
                        from,
                    })
                    .collect();
                self.propose(Edit::Move { moves }, Cause::Drag);
            }
        }
    }

    fn snapped(&self, p: Pos2) -> [f32; 2] {
        match self.snap {
            Some(g) => [(p.x / g).round() * g, (p.y / g).round() * g],
            None => [p.x, p.y],
        }
    }

    fn groups_ui(&mut self, ui: &mut Ui, painter: &egui::Painter) {
        let radius = CornerRadius::same(6);
        for (g, r) in self.lay.frames.clone() {
            painter.rect_filled(r, radius, self.t.group.gamma_multiply(0.45));
            painter.rect_stroke(
                r,
                radius,
                Stroke::new(1.0 / self.zoom.max(0.5), self.t.group_border),
                StrokeKind::Inside,
            );
            let band = Rect::from_min_size(r.min, vec2(r.width(), GROUP_LABEL));
            let label = self.groups[g].label.clone();
            painter.text(
                band.left_center() + vec2(PAD + 2.0, 0.0),
                egui::Align2::LEFT_CENTER,
                &label,
                FontId::proportional(Tokens::of(&self.ctx).font.small),
                self.t.text_muted,
            );
            let gid = self.id.with(("group", &self.groups[g].id));
            let resp = ui.interact(band, gid, Sense::click_and_drag());
            let name = tr_args(&self.ctx, &s::GRAPH_FOLD, &[("group", &label)]);
            a11y::name(&resp, egui::Role::Button, &name);
            self.bounds(gid, band);
            if resp.has_focus() {
                egui_pop_core::focus::own_ring(&resp.ctx, resp.id);
                self.ring(painter, band);
            }
            if resp.clicked() {
                let id = self.groups[g].id.clone();
                self.toggle_fold(&id);
            }
            if resp.drag_started_by(egui::PointerButton::Primary) && self.pan_drag.is_none() {
                let members = self.members(g);
                self.start_move(members);
            }
            self.drag_move(ui, &resp);
        }
    }

    /// The focus ring around a part, only while the focus is visible
    /// ([`egui_pop_core::focus::ring_shown`]).
    fn ring(&self, painter: &egui::Painter, r: Rect) {
        if !egui_pop_core::focus::ring_shown(&self.ctx) {
            return;
        }
        painter.rect_stroke(
            r.expand(3.0 / self.zoom),
            CornerRadius::same(7),
            Stroke::new(2.0 / self.zoom.max(0.25), self.t.focus),
            StrokeKind::Outside,
        );
    }

    /// A title, cut to its width, at a size readable at this zoom.
    fn title(&self, painter: &egui::Painter, rect: Rect, text: &str, size: f32, color: Color32) {
        let mut job =
            LayoutJob::simple_singleline(text.to_string(), FontId::proportional(size), color);
        job.wrap = TextWrapping {
            max_width: rect.width().max(1.0),
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('…'),
        };
        let galley = painter.layout_job(job);
        let pos = pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
        painter.galley(pos, galley, color);
    }

    /// A node's height in the overview.
    fn overview_h(&self) -> f32 {
        overview_height(Tokens::of(&self.ctx).font.body, self.zoom)
    }

    /// The title's font size: in the overview, near half the node's
    /// height (readable when zoomed out), else the body's.
    fn title_size(&self) -> f32 {
        if self.level == Level::Overview {
            (self.overview_h() * 0.45).round()
        } else {
            Tokens::of(&self.ctx).font.body
        }
    }

    fn stack_ui(&mut self, ui: &mut Ui, painter: &egui::Painter, b: &Placed) {
        let Some(g) = b.group else { return };
        let r = b.rect;
        let radius = CornerRadius::same(6);
        // The stack's depth: two edges behind.
        for k in [2.0, 1.0] {
            let off = vec2(6.0, 6.0) * k;
            painter.rect_filled(r.translate(off), radius, self.t.node_header);
            painter.rect_stroke(
                r.translate(off),
                radius,
                Stroke::new(1.0 / self.zoom.max(0.5), self.t.node_border),
                StrokeKind::Inside,
            );
        }
        painter.rect_filled(r, radius, self.t.node);
        let members = self.members(g);
        let selected = members.iter().any(|m| self.state.selection.contains(m));
        painter.rect_stroke(
            r,
            radius,
            Stroke::new(
                if selected { 2.0 } else { 1.0 } / self.zoom.max(0.5),
                if selected {
                    self.t.node_selected
                } else {
                    self.t.node_border
                },
            ),
            StrokeKind::Inside,
        );
        let label = self.groups[g].label.clone();
        let count = members.len().to_string();
        let size = self.title_size();
        let badge = format!("+{count}");
        let text_r = Rect::from_min_max(
            r.min + vec2(PAD * 2.0, 0.0),
            pos2(r.right() - PAD * 2.0 - size * 2.0, r.max.y),
        );
        self.title(painter, text_r, &label, size, self.t.text);
        painter.text(
            r.right_center() - vec2(PAD * 2.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            badge,
            FontId::proportional(size * 0.85),
            self.t.text_muted,
        );
        let sid = self.id.with(("stack", &self.groups[g].id));
        let resp = ui.interact(r, sid, Sense::click_and_drag());
        let name = strings::tr_with(
            &self.ctx,
            &s::GRAPH_UNFOLD,
            &[("group", Arg::Str(&label)), ("count", members.len().into())],
        );
        a11y::name(&resp, egui::Role::Button, &name);
        let role = tr(&self.ctx, &s::GRAPH_ROLE_STACK);
        self.ctx.accesskit_node_builder(sid, |node| {
            node.set_role_description(role);
        });
        self.bounds(sid, r);
        if resp.has_focus() {
            egui_pop_core::focus::own_ring(&resp.ctx, resp.id);
            self.ring(painter, r);
        }
        if resp.clicked() {
            let id = self.groups[g].id.clone();
            self.toggle_fold(&id);
        }
        if resp.drag_started_by(egui::PointerButton::Primary) && self.pan_drag.is_none() {
            self.start_move(members);
        }
        self.drag_move(ui, &resp);
    }

    fn node_ui(&mut self, ui: &mut Ui, painter: &egui::Painter, b: &Placed, i: usize) {
        let base = self.base;
        let n = &base.nodes[i];
        let r = b.rect;
        let selected = self.state.selection.contains(&n.id);
        let radius = CornerRadius::same(6);
        let header = Rect::from_min_size(
            r.min,
            vec2(
                r.width(),
                if self.level == Level::Overview {
                    r.height()
                } else {
                    HEADER
                },
            ),
        );
        painter.rect_filled(r, radius, self.t.node);
        if self.level != Level::Overview {
            painter.rect_filled(
                header,
                CornerRadius {
                    nw: 6,
                    ne: 6,
                    sw: if b.collapsed { 6 } else { 0 },
                    se: if b.collapsed { 6 } else { 0 },
                },
                self.t.node_header,
            );
        }
        // The colour of what it gives, as a band on the left.
        if let Some(p) = n.outputs.first().or(n.inputs.first()) {
            let band = Rect::from_min_size(r.min, vec2(4.0, header.height()));
            painter.rect_filled(
                band,
                CornerRadius {
                    nw: 6,
                    sw: if self.level == Level::Overview || b.collapsed {
                        6
                    } else {
                        0
                    },
                    ne: 0,
                    se: 0,
                },
                self.t.type_color(&self.ctx, &p.ty),
            );
        }
        painter.rect_stroke(
            r,
            radius,
            Stroke::new(
                if selected { 2.5 } else { 1.0 } / self.zoom.max(0.5),
                if selected {
                    self.t.node_selected
                } else {
                    self.t.node_border
                },
            ),
            StrokeKind::Inside,
        );

        // The node: a click selects, a drag moves the selection.
        let nid = node_id(self.id, &n.id);
        let resp = ui.interact(r, nid, Sense::click_and_drag());
        let wires = base.edges.iter().filter(|e| e.touches(&n.id)).count();
        let value = strings::tr_with(
            &self.ctx,
            &s::GRAPH_NODE_VALUE,
            &[
                ("inputs", n.inputs.len().into()),
                ("outputs", n.outputs.len().into()),
                ("wires", wires.into()),
            ],
        );
        let enabled = ui.is_enabled();
        let title = n.title.clone();
        resp.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Unknown, enabled, &title);
            info.current_text_value = Some(value.clone());
            info.selected = Some(selected);
            info
        });
        let role = tr(&self.ctx, &s::GRAPH_ROLE_NODE);
        let status = self.statuses.get(&n.id).map(NodeStatus::description);
        self.ctx.accesskit_node_builder(nid, |node| {
            node.set_role(Role::Group);
            node.set_role_description(role);
            node.set_selected(selected);
            if let Some(status) = status {
                node.set_description(status);
            }
        });
        self.bounds(nid, r);
        if resp.has_focus() {
            egui_pop_core::focus::own_ring(&resp.ctx, resp.id);
            self.focused = Some(i);
            self.ring(painter, r);
            lock_keys(ui, nid, false);
        }
        if resp.gained_focus() {
            self.reveal = Some(r);
        }
        if resp.clicked() {
            resp.request_focus();
            self.click_select(ui, &n.id);
            if self.state.wire.as_ref().is_some_and(|w| !w.by_pointer) {
                self.state.wire = None;
            }
        }
        if resp.double_clicked() && self.level != Level::Overview {
            self.toggle_collapsed(&n.id);
        }
        if resp.drag_started_by(egui::PointerButton::Primary) && self.pan_drag.is_none() {
            if !selected {
                self.state.selection = BTreeSet::from([n.id.clone()]);
            }
            let list = self.state.selection.iter().cloned().collect();
            self.start_move(list);
        }
        self.drag_move(ui, &resp);
        self.node_menu(&resp, n);
        if self.one_stop {
            // Its parts: Enter goes into them, Escape back.
            let name = format!("graph-node:{nid:?}");
            tab::parts(ui, &name, nid, |ui| {
                self.node_parts(ui, painter, b, i, header);
            });
        } else {
            self.node_parts(ui, painter, b, i, header);
        }
    }

    /// A node's parts: its title bar's chevron and slot, its ports, its
    /// parameters.
    fn node_parts(
        &mut self,
        ui: &mut Ui,
        painter: &egui::Painter,
        b: &Placed,
        i: usize,
        header: Rect,
    ) {
        let base = self.base;
        let n = &base.nodes[i];
        let r = b.rect;
        let nid = node_id(self.id, &n.id);
        // The title bar: the chevron, the title, the application's slot.
        let mut text_left = r.left() + PAD * 2.0;
        if self.level != Level::Overview {
            let c = Rect::from_center_size(
                pos2(r.left() + PAD + CHEVRON / 2.0 + 2.0, header.center().y),
                Vec2::splat(CHEVRON),
            );
            let icon = if b.collapsed {
                Icon::ChevronRight
            } else {
                Icon::ChevronDown
            };
            let cid = nid.with("chevron");
            let cr = ui.interact(c, cid, Sense::click());
            icon.paint(
                painter,
                c,
                if cr.hovered() {
                    self.t.text
                } else {
                    self.t.text_muted
                },
            );
            let key = if b.collapsed {
                &s::GRAPH_EXPAND
            } else {
                &s::GRAPH_COLLAPSE
            };
            a11y::name(
                &cr,
                egui::Role::Button,
                &tr_args(&self.ctx, key, &[("node", &n.title)]),
            );
            self.bounds(cid, c);
            if cr.has_focus() {
                egui_pop_core::focus::own_ring(&cr.ctx, cr.id);
                self.ring(painter, c);
            }
            if cr.clicked() {
                self.toggle_collapsed(&n.id);
            }
            text_left = c.right() + PAD;
        }
        let slot_w = if self.header.is_some() && self.level != Level::Overview {
            72.0
        } else {
            0.0
        };
        let mut title_right = header.right() - PAD - slot_w;
        if self.level != Level::Overview
            && let Some(status) = self.statuses.get(&n.id)
        {
            title_right = self.status_ui(ui, painter, nid, status, text_left, title_right, header);
        }
        let title_r = Rect::from_min_max(
            pos2(text_left, header.top()),
            pos2(title_right, header.bottom()),
        );
        self.title(painter, title_r, &n.title, self.title_size(), self.t.text);
        if slot_w > 0.0
            && let Some(h) = self.header.as_mut()
        {
            let slot = Rect::from_min_max(
                pos2(header.right() - PAD - slot_w, header.top()),
                pos2(header.right() - PAD, header.bottom()),
            );
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(slot)
                    .id_salt(("header", &n.id))
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
                |ui| h(ui, n),
            );
        }

        if !self.ports_shown(b) {
            return;
        }
        self.ports_ui(ui, painter, i, r);
        if self.level == Level::Detail {
            self.params_ui(ui, i, r);
        }
    }

    /// A node's status at the right end of its title bar, up to
    /// `right`, never past half the room from `left`: its text small in
    /// its colour, elided, its detail (or its whole text when elided) as
    /// a tooltip. Gives where the title ends.
    #[allow(
        clippy::too_many_arguments,
        reason = "independent inputs of one drawing or step; a struct would bundle them for this call only"
    )]
    fn status_ui(
        &self,
        ui: &mut Ui,
        painter: &egui::Painter,
        nid: Id,
        status: &NodeStatus,
        left: f32,
        right: f32,
        header: Rect,
    ) -> f32 {
        let tokens = Tokens::of(&self.ctx);
        let color = status.color.resolve(&tokens);
        let room = ((right - left) / 2.0).max(0.0);
        let mut job = LayoutJob::simple_singleline(
            status.text.clone(),
            FontId::proportional(tokens.font.small),
            color,
        );
        job.wrap = TextWrapping {
            max_width: room.max(1.0),
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('…'),
        };
        let galley = painter.layout_job(job);
        let w = galley.size().x;
        let rect = Rect::from_min_max(pos2(right - w, header.top()), pos2(right, header.bottom()));
        painter.galley(
            pos2(rect.left(), header.center().y - galley.size().y / 2.0),
            galley.clone(),
            color,
        );
        let elided = galley.rows.iter().any(|r| r.ends_with_newline) || {
            let full = painter.layout_no_wrap(
                status.text.clone(),
                FontId::proportional(tokens.font.small),
                color,
            );
            full.size().x > w + 0.5
        };
        let tip = match (&status.detail, elided) {
            (Some(d), true) => Some(format!("{}: {d}", status.text)),
            (Some(d), false) => Some(d.clone()),
            (None, true) => Some(status.text.clone()),
            (None, false) => None,
        };
        if let Some(tip) = tip {
            let r = ui.interact(rect, nid.with("status"), Sense::hover());
            r.on_hover_text(tip);
        }
        rect.left() - PAD
    }

    fn click_select(&mut self, ui: &Ui, node: &str) {
        let m = ui.input(|i| i.modifiers);
        if m.command || m.shift {
            if !self.state.selection.remove(node) {
                self.state.selection.insert(node.to_string());
            }
        } else {
            self.state.selection = BTreeSet::from([node.to_string()]);
            self.state.selected_edges.clear();
        }
    }

    /// A click on a wire: selects it alone, or with Ctrl (Cmd) or Shift
    /// adds it to the selection (or takes it out).
    fn click_wire(&mut self, e: &Edge, add: bool) {
        if add {
            if !self.state.selected_edges.remove(e) {
                self.state.selected_edges.insert(e.clone());
            }
        } else {
            self.state.selection.clear();
            self.state.selected_edges = BTreeSet::from([e.clone()]);
        }
    }

    /// Picks a wire's end up, as a wire being drawn from its other end: its
    /// output end (`output`) or its input end.
    fn pick_end(&mut self, e: &Edge, output: bool, by_pointer: bool) {
        let (from, side) = if output {
            (e.to.clone(), Side::Input)
        } else {
            (e.from.clone(), Side::Output)
        };
        self.state.wire = Some(Wire {
            from,
            side,
            by_pointer,
            detached: Some(e.clone()),
        });
        let (f, t) = self.wire_ends(e);
        let key = if output {
            &s::GRAPH_WIRE_OUTPUT_PICKED
        } else {
            &s::GRAPH_WIRE_INPUT_PICKED
        };
        a11y::announce(
            &self.ctx,
            tr_args(&self.ctx, key, &[("from", &f), ("to", &t)]),
            Politeness::Polite,
        );
    }

    /// A wire's tooltip: "Load · Image to Blur · Image".
    fn wire_tip(&self, e: &Edge) -> String {
        let part = |p: &PortRef, side: Side| match self.base.port(p, side) {
            Some((n, q)) => (n.title.clone(), q.label.clone()),
            None => (p.node.clone(), p.port.clone()),
        };
        let (a, b) = (part(&e.from, Side::Output), part(&e.to, Side::Input));
        tr_args(
            &self.ctx,
            &s::GRAPH_WIRE_TIP,
            &[
                ("from_node", &a.0),
                ("from_port", &a.1),
                ("to_node", &b.0),
                ("to_port", &b.1),
            ],
        )
    }

    /// A connected input's wire as a part of its node, after the port: the
    /// keyboard reaches it, an assistive technology names it. Delete
    /// disconnects it, Enter picks its input end up and Shift+Enter its
    /// output end, Escape goes back to the port.
    fn wire_stop(&mut self, ui: &mut Ui, painter: &egui::Painter, e: &Edge, port: Id, at: Pos2) {
        let wid = self.id.with(("wire", e));
        // Not under the pointer: the canvas answers it on the wire.
        let resp = ui.interact(
            Rect::from_center_size(at, Vec2::splat(1.0)),
            wid,
            Sense::focusable_noninteractive(),
        );
        let (f, t) = self.wire_ends(e);
        let name = tr_args(&self.ctx, &s::GRAPH_WIRE_NAME, &[("from", &f), ("to", &t)]);
        let selected = self.state.selected_edges.contains(e);
        let enabled = ui.is_enabled();
        resp.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Button, enabled, &name);
            info.selected = Some(selected);
            info
        });
        let role = tr(&self.ctx, &s::GRAPH_ROLE_WIRE);
        let keys = tr(&self.ctx, &s::GRAPH_WIRE_KEYS);
        self.ctx.accesskit_node_builder(wid, |node| {
            node.set_role_description(role);
            node.set_description(keys);
            node.set_selected(selected);
        });
        let line = self.path_of(e).map(<[Pos2]>::to_vec);
        let bounds = line
            .as_ref()
            .map_or(Rect::from_center_size(at, Vec2::splat(PORT_HIT)), |l| {
                Rect::from_points(l)
            });
        self.bounds(wid, bounds);
        if resp.gained_focus() {
            self.reveal = Some(bounds);
        }
        if !resp.has_focus() {
            return;
        }
        egui_pop_core::focus::own_ring(&resp.ctx, resp.id);
        if let Some(l) = line.filter(|_| egui_pop_core::focus::ring_shown(&resp.ctx)) {
            painter.add(egui::Shape::line(
                l,
                Stroke::new(self.wire_width() * 2.5, self.t.focus),
            ));
        }
        lock_keys(ui, wid, true);
        let k = self.keys;
        let (delete, output, input, cancel) = ui.input_mut(|i| {
            // Shift+Enter first: a plain Enter's pattern takes it too.
            let output = i.consume_key(Modifiers::SHIFT, Key::Enter);
            (
                k.delete
                    .iter()
                    .any(|key| i.consume_key(Modifiers::NONE, *key)),
                output,
                !output && i.consume_key(Modifiers::NONE, Key::Enter),
                i.consume_key(Modifiers::NONE, k.cancel),
            )
        });
        if delete {
            self.disconnect(vec![e.clone()], Cause::Key);
            ui.memory_mut(|m| m.request_focus(port));
        } else if input || output {
            self.pick_end(e, output, false);
        } else if cancel && self.state.wire.take().is_none() {
            ui.memory_mut(|m| m.request_focus(port));
        }
        let _ = claim::context_menu(&resp, |ui| self.wire_menu_items(ui, e));
    }

    /// A wire's ports' names.
    fn wire_ends(&self, e: &Edge) -> (String, String) {
        let name = |p: &PortRef, side: Side| match self.base.port(p, side) {
            Some((n, q)) => port_label(&self.ctx, n, q, side),
            None => format!("{}.{}", p.node, p.port),
        };
        (name(&e.from, Side::Output), name(&e.to, Side::Input))
    }

    /// Removes wires: one edit, announced.
    fn disconnect(&mut self, edges: Vec<Edge>, cause: Cause) {
        if edges.is_empty() {
            return;
        }
        for e in &edges {
            let (f, t) = self.wire_ends(e);
            a11y::announce(
                &self.ctx,
                tr_args(
                    &self.ctx,
                    &s::GRAPH_DISCONNECTED,
                    &[("from", &f), ("to", &t)],
                ),
                Politeness::Polite,
            );
        }
        self.propose(Edit::Disconnect { edges }, cause);
    }

    /// A wire's menu: disconnect it, select the node at either end.
    fn wire_menu_items(&mut self, ui: &mut Ui, e: &Edge) {
        let ctx = self.ctx.clone();
        if ui.button(tr(&ctx, &s::GRAPH_DISCONNECT)).clicked() {
            self.disconnect(vec![e.clone()], Cause::Command);
            ui.close();
        }
        for (key, node) in [
            (&s::GRAPH_SELECT_SOURCE, &e.from.node),
            (&s::GRAPH_SELECT_DESTINATION, &e.to.node),
        ] {
            if ui.button(tr(&ctx, key)).clicked() {
                self.state.selection = BTreeSet::from([node.clone()]);
                self.state.selected_edges.clear();
                ui.close();
            }
        }
    }

    fn toggle_collapsed(&mut self, node: &str) {
        if !self.state.collapsed.remove(node) {
            self.state.collapsed.insert(node.to_string());
        }
    }

    fn node_menu(&mut self, resp: &Response, n: &Node) {
        let ctx = self.ctx.clone();
        let mut chosen = None;
        let _ = claim::context_menu(resp, |ui| {
            if ui.button(tr(&ctx, &s::GRAPH_DUPLICATE)).clicked() {
                chosen = Some(0);
                ui.close();
            }
            if ui.button(tr(&ctx, &s::GRAPH_DELETE)).clicked() {
                chosen = Some(1);
                ui.close();
            }
        });
        if let Some(c) = chosen {
            if !self.state.selection.contains(&n.id) {
                self.state.selection = BTreeSet::from([n.id.clone()]);
                self.state.selected_edges.clear();
            }
            if c == 0 {
                self.duplicate(Cause::Command);
            } else {
                self.delete(Cause::Command);
            }
        }
    }

    fn ports_ui(&mut self, ui: &mut Ui, painter: &egui::Painter, i: usize, r: Rect) {
        let base = self.base;
        let n = &base.nodes[i];
        let small = FontId::proportional(Tokens::of(&self.ctx).font.small);
        let order: Vec<(Side, usize)> = (0..n.inputs.len())
            .map(|k| (Side::Input, k))
            .chain((0..n.outputs.len()).map(|k| (Side::Output, k)))
            .collect();
        for (o, &(side, k)) in order.iter().enumerate() {
            let port = match side {
                Side::Input => &n.inputs[k],
                Side::Output => &n.outputs[k],
            };
            let Some(&at) = self.lay.ports.get(&(i, side, k)) else {
                continue;
            };
            let pref = PortRef::new(n.id.clone(), port.id.clone());
            let color = self.t.type_color(&self.ctx, &port.ty);
            // While a wire is drawn: lit where it may end, dimmed where
            // it may not.
            let fit = self.state.wire.as_ref().map(|w| {
                w.from == pref && w.side == side
                    || base
                        .check(&(w.from.clone(), w.side), &(pref.clone(), side))
                        .is_ok()
            });
            let fill = if fit == Some(false) {
                color.gamma_multiply(0.3)
            } else {
                color
            };
            let wired = !base.wires_at(&pref, side).is_empty();
            painter.circle(
                at,
                PORT_R,
                if wired { fill } else { self.t.node },
                Stroke::new(1.5, fill),
            );
            if fit == Some(true) {
                painter.circle_stroke(at, PORT_R + 3.0, Stroke::new(1.5, self.t.wire_preview));
            }
            let (text_at, align) = match side {
                Side::Input => (at + vec2(PORT_R + 5.0, 0.0), egui::Align2::LEFT_CENTER),
                Side::Output => (at - vec2(PORT_R + 5.0, 0.0), egui::Align2::RIGHT_CENTER),
            };
            painter.text(
                text_at,
                align,
                &port.label,
                small.clone(),
                self.t.text_muted,
            );

            let pid = port_id(self.id, &pref, side);
            let hit = Rect::from_center_size(at, Vec2::splat(PORT_HIT));
            let pr = ui.interact(hit, pid, Sense::click_and_drag());
            let name = port_label(&self.ctx, n, port, side);
            let value = strings::tr_with(
                &self.ctx,
                &s::GRAPH_PORT_VALUE,
                &[
                    ("type", Arg::Str(&port.ty.name)),
                    ("wires", base.wires_at(&pref, side).len().into()),
                ],
            );
            let enabled = ui.is_enabled();
            pr.widget_info(|| {
                let mut info = egui::WidgetInfo::labeled(egui::Role::Button, enabled, &name);
                info.current_text_value = Some(value.clone());
                info
            });
            let role = tr(
                &self.ctx,
                match side {
                    Side::Input => &s::GRAPH_ROLE_INPUT,
                    Side::Output => &s::GRAPH_ROLE_OUTPUT,
                },
            );
            self.ctx.accesskit_node_builder(pid, |node| {
                node.set_role_description(role);
            });
            self.bounds(pid, hit);
            if pr.hovered() && self.state.wire.is_none() {
                painter.circle_stroke(at, PORT_R + 3.0, Stroke::new(1.0, color));
            }
            if pr.has_focus() {
                egui_pop_core::focus::own_ring(&pr.ctx, pr.id);
                if egui_pop_core::focus::ring_shown(&pr.ctx) {
                    painter.circle_stroke(
                        at,
                        PORT_R + 4.0,
                        Stroke::new(2.0 / self.zoom.max(0.25), self.t.focus),
                    );
                }
                lock_keys(ui, pid, true);
                self.port_keys(ui, i, &order, o, &pref, side);
            }
            if pr.gained_focus() {
                self.reveal = Some(r);
            }
            if pr.drag_started_by(egui::PointerButton::Primary) && self.pan_drag.is_none() {
                self.start_wire(&pref, side, port.multiple, true);
            }
            egui_pop_core::pointer::drag_cursor(&pr, DragKind::Carry);
            if pr.clicked() {
                self.click_port(&pref, side, &name);
            }
            self.port_menu(&pr, &pref, side);
            if side == Side::Input {
                for e in base.wires_at(&pref, side) {
                    if self.wire_answers(&e) {
                        self.wire_stop(ui, painter, &e, pid, at);
                    }
                }
            }
        }
    }

    /// A drag begins at a port: a wire from it, or the wire of a
    /// connected single input, taken off it.
    fn start_wire(&mut self, p: &PortRef, side: Side, multiple: bool, by_pointer: bool) {
        let mut wire = Wire {
            from: p.clone(),
            side,
            by_pointer,
            detached: None,
        };
        if side == Side::Input
            && !multiple
            && let Some(e) = self.base.wires_at(p, side).into_iter().next()
        {
            wire.from = e.from.clone();
            wire.side = Side::Output;
            wire.detached = Some(e);
        }
        self.state.wire = Some(wire);
    }

    /// A click on a port (or Enter, Space, an assistive technology's
    /// click): begins a wire, or ends the one begun.
    fn click_port(&mut self, p: &PortRef, side: Side, name: &str) {
        match self.state.wire.take() {
            Some(w) if w.from == *p && w.side == side => {}
            Some(w) if !w.by_pointer => self.finish_wire(&w, p, side, Cause::Click),
            _ => {
                self.state.wire = Some(Wire {
                    from: p.clone(),
                    side,
                    by_pointer: false,
                    detached: None,
                });
                a11y::announce(
                    &self.ctx,
                    tr_args(&self.ctx, &s::GRAPH_WIRE_STARTED, &[("port", name)]),
                    Politeness::Polite,
                );
            }
        }
    }

    /// Ends a wire at a port: an edit, or a refusal.
    fn finish_wire(&mut self, w: &Wire, p: &PortRef, side: Side, cause: Cause) {
        let a = (w.from.clone(), w.side);
        let b = (p.clone(), side);
        match self.base.connect(&a, &b, w.detached.as_slice()) {
            Ok(edit) => {
                if let Edit::Connect { from, to, .. } = &edit {
                    let (f, t) = self.wire_ends(&Edge::new(from.clone(), to.clone()));
                    a11y::announce(
                        &self.ctx,
                        tr_args(&self.ctx, &s::GRAPH_CONNECTED, &[("from", &f), ("to", &t)]),
                        Politeness::Polite,
                    );
                }
                self.propose(edit, cause);
            }
            // The same wire again: nothing to do.
            Err(Refusal::Exists) => {}
            Err(refusal) => {
                let (from, to) = if a.1 == Side::Output {
                    (a.0, b.0)
                } else {
                    (b.0, a.0)
                };
                refuse(&self.ctx, &self.base, &from, &to, &refusal, self.events);
            }
        }
    }

    fn port_menu(&mut self, pr: &Response, p: &PortRef, side: Side) {
        let wires = self.base.wires_at(p, side);
        if wires.is_empty() {
            return;
        }
        let ctx = self.ctx.clone();
        let mut chosen = false;
        let _ = claim::context_menu(pr, |ui| {
            if ui.button(tr(&ctx, &s::GRAPH_DISCONNECT)).clicked() {
                chosen = true;
                ui.close();
            }
        });
        if chosen {
            self.propose(Edit::Disconnect { edges: wires }, Cause::Command);
        }
    }

    /// Keys on a focused port: the arrows go through the node's ports,
    /// Escape cancels a wire or goes back to the node, Delete
    /// disconnects.
    fn port_keys(
        &mut self,
        ui: &Ui,
        i: usize,
        order: &[(Side, usize)],
        o: usize,
        p: &PortRef,
        side: Side,
    ) {
        let base = self.base;
        let n = &base.nodes[i];
        let (next, prev, cancel, delete) = ui.input_mut(|inp| {
            let next = inp.consume_key(Modifiers::NONE, Key::ArrowDown)
                || inp.consume_key(Modifiers::NONE, Key::ArrowRight);
            let prev = inp.consume_key(Modifiers::NONE, Key::ArrowUp)
                || inp.consume_key(Modifiers::NONE, Key::ArrowLeft);
            let cancel = inp.consume_key(Modifiers::NONE, self.keys.cancel);
            let delete = self
                .keys
                .delete
                .iter()
                .any(|k| inp.consume_key(Modifiers::NONE, *k));
            (next, prev, cancel, delete)
        });
        let len = order.len();
        let go = if next {
            Some((o + 1) % len)
        } else if prev {
            Some((o + len - 1) % len)
        } else {
            None
        };
        if let Some(t) = go {
            let (s2, k) = order[t];
            let port = match s2 {
                Side::Input => &n.inputs[k],
                Side::Output => &n.outputs[k],
            };
            let target = port_id(self.id, &PortRef::new(n.id.clone(), port.id.clone()), s2);
            ui.memory_mut(|m| m.request_focus(target));
        }
        if cancel && self.state.wire.take().is_none() {
            ui.memory_mut(|m| m.request_focus(node_id(self.id, &n.id)));
        }
        if delete {
            let wires = base.wires_at(p, side);
            if !wires.is_empty() {
                self.propose(Edit::Disconnect { edges: wires }, Cause::Key);
            }
        }
    }

    fn params_ui(&mut self, ui: &mut Ui, i: usize, r: Rect) {
        let base = self.base;
        let n = &base.nodes[i];
        let rows = n.inputs.len().max(n.outputs.len());
        let h = param_h(&self.ctx);
        let mut y = r.top() + HEADER + rows as f32 * ROW;
        for p in base.model.params(&n.id) {
            let row = Rect::from_min_size(
                pos2(r.left() + PAD * 2.0, y + 2.0),
                vec2(r.width() - PAD * 4.0, h - 4.0),
            );
            y += h;
            let mut v = p.value;
            let hook = &mut *self.hook;
            let node = n.id.clone();
            let param = p.id.clone();
            let out = ui
                .scope_builder(
                    UiBuilder::new()
                        .max_rect(row)
                        .id_salt(("param", &n.id, &p.id)),
                    |ui| {
                        let mut sl = Slider::new(&mut v, &p.label, p.range.clone());
                        if let Some(step) = p.step {
                            sl = sl.step(step);
                        }
                        if let Some(u) = &p.unit {
                            sl = sl.unit(u);
                        }
                        if let Some(d) = p.default {
                            sl = sl.default(d);
                        }
                        sl.on_change(|c: &slider::Change| {
                            let edit = Edit::Param {
                                node: node.clone(),
                                param: param.clone(),
                                from: c.from,
                                to: c.to,
                                done: c.done,
                            };
                            let cause = Cause::of_slider(c.cause);
                            match hook.as_mut().map_or(Verdict::Allow, |h| h(&edit, cause)) {
                                Verdict::Allow => slider::Verdict::Go,
                                Verdict::Veto => slider::Verdict::Veto,
                                Verdict::Redirect(Edit::Param { to, .. }) => {
                                    slider::Verdict::Redirect(to)
                                }
                                Verdict::Redirect(_) => slider::Verdict::Veto,
                            }
                        })
                        .show(ui)
                    },
                )
                .inner;
            self.bounds(out.response.id, out.response.rect);
            for c in out.changes {
                // Already through the hook.
                self.edits.push(Edit::Param {
                    node: n.id.clone(),
                    param: p.id.clone(),
                    from: c.from,
                    to: c.to,
                    done: c.done,
                });
            }
        }
    }

    /// The wire being drawn, and its end.
    fn wire_ui(&mut self, ui: &Ui, painter: &egui::Painter) {
        let Some(w) = self.state.wire.clone() else {
            return;
        };
        if egui_pop_core::focus::cancel_pressed(ui.ctx(), self.keys.cancel) {
            self.state.wire = None;
            return;
        }
        let Some(start) = self.port_pos(&w.from, w.side) else {
            self.state.wire = None;
            return;
        };
        let pointer = self.pointer();
        let target = pointer.and_then(|p| self.port_near(p));
        let color = match &target {
            Some((q, side))
                if self
                    .base
                    .check(&(w.from.clone(), w.side), &(q.clone(), *side))
                    .is_err() =>
            {
                self.t.wire_refused
            }
            _ => self.t.wire_preview,
        };
        let hovering = ui.rect_contains_pointer(self.lay.visible);
        if let Some(p) = pointer
            && (w.by_pointer || hovering)
        {
            let end = target
                .as_ref()
                .and_then(|(q, side)| self.port_pos(q, *side))
                .unwrap_or(p);
            let (a, b) = if w.side == Side::Output {
                (start, end)
            } else {
                (end, start)
            };
            self.wire_line(painter, a, b, color);
        }
        if w.by_pointer && ui.input(|i| i.pointer.any_released()) {
            self.state.wire = None;
            match target {
                Some((q, side)) if q != w.from || side != w.side => {
                    self.finish_wire(&w, &q, side, Cause::Drag);
                }
                Some(_) => {}
                None => {
                    if let Some(e) = w.detached {
                        self.propose(Edit::Disconnect { edges: vec![e] }, Cause::Drag);
                    }
                }
            }
        }
    }

    /// The port under a point, if one is near enough.
    fn port_near(&self, p: Pos2) -> Option<(PortRef, Side)> {
        let mut best: Option<(f32, PortRef, Side)> = None;
        for (&(i, side, k), &at) in &self.lay.ports {
            let Some(b) = self.lay.box_of[i] else {
                continue;
            };
            if !self.ports_shown(&self.lay.boxes[b]) {
                continue;
            }
            let d = at.distance(p);
            if d <= DROP && best.as_ref().is_none_or(|(bd, _, _)| d < *bd) {
                let n = &self.base.nodes[i];
                let port = match side {
                    Side::Input => &n.inputs[k],
                    Side::Output => &n.outputs[k],
                };
                best = Some((d, PortRef::new(n.id.clone(), port.id.clone()), side));
            }
        }
        best.map(|(_, q, s)| (q, s))
    }

    fn duplicate(&mut self, cause: Cause) {
        let off = self.snap.unwrap_or(10.0).max(10.0) * 2.0;
        let nodes: Vec<NewNode> = self
            .state
            .selection
            .iter()
            .filter_map(|id| self.base.node(id))
            .map(|n| NewNode {
                kind: n.kind.clone(),
                at: self.snapped(pos2(n.pos[0] + off, n.pos[1] + off)),
                copy_of: Some(n.id.clone()),
            })
            .collect();
        if !nodes.is_empty() {
            self.propose(Edit::Add { nodes }, cause);
        }
    }

    /// Deletes the selection: the nodes with their wires and the wires
    /// selected, one edit (a `Disconnect` when only wires are selected).
    fn delete(&mut self, cause: Cause) {
        let nodes: Vec<String> = self
            .state
            .selection
            .iter()
            .filter(|id| self.base.node(id).is_some())
            .cloned()
            .collect();
        let wires: Vec<Edge> = self
            .base
            .edges
            .iter()
            .filter(|e| self.state.selected_edges.contains(e))
            .cloned()
            .collect();
        if nodes.is_empty() {
            self.disconnect(wires, cause);
            return;
        }
        let edges = self
            .base
            .edges
            .iter()
            .filter(|e| nodes.iter().any(|n| e.touches(n)) || wires.contains(e))
            .cloned()
            .collect();
        self.propose(Edit::Delete { nodes, edges }, cause);
    }

    /// The canvas: its name, the rubber band, a click, a double click,
    /// its menu, and the keys on it or on a node.
    fn canvas(&mut self, response: &Response, label: &str) {
        let ctx = self.ctx.clone();
        let value = strings::tr_with(
            &ctx,
            &s::GRAPH_VALUE,
            &[
                ("nodes", self.base.nodes.len().into()),
                ("wires", self.base.edges.len().into()),
                (
                    "level",
                    Arg::Str(&tr(
                        &ctx,
                        match self.level {
                            Level::Overview => &s::GRAPH_LEVEL_OVERVIEW,
                            Level::Ports => &s::GRAPH_LEVEL_PORTS,
                            Level::Detail => &s::GRAPH_LEVEL_DETAIL,
                        },
                    )),
                ),
            ],
        );
        let label = label.to_string();
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Unknown, true, &label);
            info.current_text_value = Some(value.clone());
            info
        });
        ctx.accesskit_node_builder(response.id, |node| node.set_role(Role::Group));
        self.bounds(response.id, self.lay.visible);
        let to_scene = self.to_global.inverse();
        let pointer = ctx.input(|i| i.pointer.latest_pos()).map(|p| to_scene * p);
        let modifiers = ctx.input(|i| i.modifiers);
        // A drag the profile pans with, from anywhere on the graph (a
        // widget on the graph that claims the secondary drag keeps it).
        let panning = self.pan_drag.is_some_and(|b| {
            !(b == egui::PointerButton::Secondary
                && claim::claimed(&ctx, Secondary::Drag).is_some())
        });
        if panning {
            let delta = ctx.input(|i| i.pointer.delta());
            self.state.pan(-delta / self.zoom.max(1e-6));
        } else if response.drag_started_by(egui::PointerButton::Primary)
            && let Some(p) = pointer
        {
            // On a wire, its nearer end follows; elsewhere a rubber band.
            let origin = ctx
                .input(|i| i.pointer.press_origin())
                .map_or(p, |o| to_scene * o);
            match self.wire_at(origin) {
                Some((e, output)) => self.pick_end(&e, output, true),
                None => self.state.band = Some([p, p]),
            }
        }
        if let Some(band) = &mut self.state.band
            && let Some(p) = pointer
        {
            band[1] = p;
        }
        // The canvas's drags keep their cursor wherever the pointer goes.
        if panning {
            egui_pop_core::pointer::hold_drag_cursor(&ctx, DragKind::Pan);
        } else if response.dragged() {
            if self.state.band.is_some() {
                egui_pop_core::pointer::hold_drag_cursor(&ctx, DragKind::Select);
            } else if self.state.wire.as_ref().is_some_and(|w| w.by_pointer) {
                egui_pop_core::pointer::hold_drag_cursor(&ctx, DragKind::Carry);
            }
        }
        if response.drag_stopped()
            && let Some([a, b]) = self.state.band.take()
        {
            let r = Rect::from_two_pos(a, b);
            let add = ctx.input(|i| i.modifiers.shift || i.modifiers.command);
            if !add {
                self.state.selection.clear();
                self.state.selected_edges.clear();
            }
            for placed in &self.lay.boxes {
                if !placed.rect.intersects(r) {
                    continue;
                }
                match (placed.node, placed.group) {
                    (Some(i), _) => {
                        self.state.selection.insert(self.base.nodes[i].id.clone());
                    }
                    (None, Some(g)) => {
                        let members = self.members(g);
                        self.state.selection.extend(members);
                    }
                    _ => {}
                }
            }
        }
        if response.clicked() {
            response.request_focus();
            let add = ctx.input(|i| i.modifiers.shift || i.modifiers.command);
            match self.hover.clone() {
                Some(e) => self.click_wire(&e, add),
                None if !add => {
                    self.state.selection.clear();
                    self.state.selected_edges.clear();
                }
                None => {}
            }
            self.state.wire = None;
        }
        if let Some(e) = &self.hover
            && response.hovered()
        {
            let tip = self.wire_tip(e);
            egui::Tooltip::always_open(
                ctx.clone(),
                response.layer_id,
                response.id.with("wire-tip"),
                egui::PopupAnchor::Pointer,
            )
            .show(|ui| ui.label(tip));
        }
        if response.double_clicked()
            && self
                .gestures
                .double_click_action(egui::PointerButton::Primary, modifiers)
                == crate::gestures::ViewAction::Fit
        {
            self.state.fit = true;
        }
        for b in [
            egui::PointerButton::Middle,
            egui::PointerButton::Extra1,
            egui::PointerButton::Extra2,
        ] {
            if response.clicked_by(b)
                && self.gestures.click_action(b, modifiers) == crate::gestures::ViewAction::Fit
            {
                self.state.fit = true;
            }
        }
        if claim::opens_context_menu(response) {
            self.state.menu_at = pointer;
            // On a wire, its menu.
            self.state.menu_wire = if response.secondary_clicked() {
                self.hover.clone()
            } else {
                None
            };
        }
        let kinds = self.base.model.kinds();
        if let Some(e) = self.state.menu_wire.clone() {
            let _ = claim::context_menu(response, |ui| self.wire_menu_items(ui, &e));
        } else if !kinds.is_empty() {
            let mut chosen = None;
            let _ = claim::context_menu(response, |ui| {
                ui.label(tr(&ctx, &s::GRAPH_ADD_NODE));
                for k in &kinds {
                    if ui.button(&k.title).clicked() {
                        chosen = Some(k.id.clone());
                        ui.close();
                    }
                }
            });
            if let Some(kind) = chosen {
                let at = self
                    .state
                    .menu_at
                    .unwrap_or_else(|| self.lay.visible.center());
                self.propose(
                    Edit::Add {
                        nodes: vec![NewNode {
                            kind,
                            at: self.snapped(at),
                            copy_of: None,
                        }],
                    },
                    Cause::Command,
                );
            }
        }
        if response.has_focus() {
            ctx.memory_mut(|m| {
                m.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                );
            });
            let arrow = ctx.input_mut(|i| {
                [
                    Key::ArrowLeft,
                    Key::ArrowRight,
                    Key::ArrowUp,
                    Key::ArrowDown,
                ]
                .into_iter()
                .any(|k| i.consume_key(Modifiers::NONE, k))
            });
            if arrow {
                // Into the graph: the node nearest the view's centre.
                let c = self.lay.visible.center();
                if let Some(i) = self.nearest(c, None) {
                    ctx.memory_mut(|m| m.request_focus(node_id(self.id, &self.base.nodes[i].id)));
                }
            }
        }
        if response.has_focus() || self.focused.is_some() {
            self.graph_keys();
        }
    }

    /// The node nearest a point (that way from it, when a direction is
    /// given), other than the one there.
    fn nearest(&self, from: Pos2, dir: Option<Vec2>) -> Option<usize> {
        let mut best: Option<(f32, usize)> = None;
        for b in &self.lay.boxes {
            let Some(i) = b.node else { continue };
            let d = b.rect.center() - from;
            if d.length() < 1.0 && dir.is_some() {
                continue;
            }
            let score = match dir {
                Some(dir) => {
                    let along = d.dot(dir);
                    if along <= 0.0 {
                        continue;
                    }
                    let across = (d - dir * along).length();
                    along + 2.0 * across
                }
                None => d.length(),
            };
            if best.is_none_or(|(s, _)| score < s) {
                best = Some((score, i));
            }
        }
        best.map(|(_, i)| i)
    }

    /// The keys on the canvas or on a node.
    fn graph_keys(&mut self) {
        let ctx = self.ctx.clone();
        let k = self.keys;
        let (delete, duplicate, all, fit) = ctx.input_mut(|i| {
            (
                k.delete
                    .iter()
                    .any(|key| i.consume_key(Modifiers::NONE, *key)),
                i.consume_key(Modifiers::COMMAND, k.duplicate),
                i.consume_key(Modifiers::COMMAND, k.select_all),
                i.consume_key(Modifiers::NONE, k.fit),
            )
        });
        let base = self.base;
        if let Some(i) = self.focused {
            let id = &base.nodes[i].id;
            if (delete || duplicate) && !self.state.selection.contains(id) {
                self.state.selection = BTreeSet::from([id.clone()]);
            }
            // The arrows: Shift moves the selection, alone they go to
            // the nearest node that way.
            let dirs = [
                (Key::ArrowLeft, vec2(-1.0, 0.0)),
                (Key::ArrowRight, vec2(1.0, 0.0)),
                (Key::ArrowUp, vec2(0.0, -1.0)),
                (Key::ArrowDown, vec2(0.0, 1.0)),
            ];
            for (key, dir) in dirs {
                let nudged = ctx.input_mut(|inp| inp.consume_key(k.nudge, key));
                if nudged {
                    if !self.state.selection.contains(id) {
                        self.state.selection = BTreeSet::from([id.clone()]);
                    }
                    let step = self.snap.unwrap_or(10.0);
                    let moves = self
                        .state
                        .selection
                        .iter()
                        .filter_map(|s| base.node(s))
                        .map(|n| Moved {
                            node: n.id.clone(),
                            from: n.pos,
                            to: self.snapped(pos2(n.pos[0], n.pos[1]) + dir * step),
                        })
                        .collect();
                    self.propose(Edit::Move { moves }, Cause::Key);
                    continue;
                }
                if ctx.input_mut(|inp| inp.consume_key(Modifiers::NONE, key)) {
                    let from = self.lay.box_of[i].map(|b| self.lay.boxes[b].rect.center());
                    if let Some(from) = from
                        && let Some(t) = self.nearest(from, Some(dir))
                    {
                        let target = node_id(self.id, &base.nodes[t].id);
                        ctx.memory_mut(|m| m.request_focus(target));
                    }
                }
            }
        }
        if delete {
            self.delete(Cause::Key);
        }
        if duplicate {
            self.duplicate(Cause::Key);
        }
        if all {
            self.state.selection = base.nodes.iter().map(|n| n.id.clone()).collect();
        }
        if fit {
            self.state.fit = true;
        }
    }
}

/// What a layout is made from.
struct LayoutIn<'a> {
    nodes: &'a [Node],
    groups: &'a [Group],
    /// Whether each group is folded into a stack, by index.
    folded: &'a [bool],
    collapsed: &'a BTreeSet<String>,
    level: Level,
    node_width: f32,
    /// A node's height in the overview.
    overview_h: f32,
    /// A parameter row's height.
    param_h: f32,
    /// A node's number of parameters, by index (asked at the detail
    /// level only).
    params: &'a dyn Fn(usize) -> usize,
    /// Where a node is drawn (its top-left corner).
    pos: &'a dyn Fn(&Node) -> Pos2,
}

/// Lays a graph out: its boxes (stacks first, then nodes), its ports and
/// the frames of its unfolded groups. The part in view is left empty.
fn lay_out(input: &LayoutIn<'_>) -> Layout {
    let nodes = input.nodes;
    let mut lay = Layout {
        box_of: vec![None; nodes.len()],
        ..Layout::default()
    };
    let group_index = |id: &str| -> Option<usize> { input.groups.iter().position(|g| g.id == id) };
    // Stacks: one box per folded group with members, where its
    // first-placed member is.
    let mut stack_box: HashMap<usize, usize> = HashMap::new();
    for (i, n) in nodes.iter().enumerate() {
        let Some(g) = n.group.as_deref().and_then(group_index) else {
            continue;
        };
        if !input.folded[g] {
            continue;
        }
        let p = (input.pos)(n);
        let b = *stack_box.entry(g).or_insert_with(|| {
            lay.boxes.push(Placed {
                rect: Rect::from_min_size(p, Vec2::ZERO),
                node: None,
                group: Some(g),
                collapsed: true,
            });
            lay.boxes.len() - 1
        });
        let r = &mut lay.boxes[b].rect;
        r.min = r.min.min(p);
        lay.box_of[i] = Some(b);
    }
    let stack_h = if input.level == Level::Overview {
        input.overview_h
    } else {
        HEADER + ROW
    };
    for b in &mut lay.boxes {
        b.rect = Rect::from_min_size(b.rect.min, vec2(input.node_width, stack_h));
    }
    for (i, n) in nodes.iter().enumerate() {
        if lay.box_of[i].is_some() {
            continue;
        }
        let collapsed = input.collapsed.contains(&n.id);
        let rows = n.inputs.len().max(n.outputs.len());
        let params = if input.level == Level::Detail && !collapsed {
            (input.params)(i)
        } else {
            0
        };
        let h = match input.level {
            Level::Overview => input.overview_h,
            _ if collapsed => HEADER,
            _ => HEADER + rows as f32 * ROW + params as f32 * input.param_h + PAD,
        };
        let rect = Rect::from_min_size((input.pos)(n), vec2(input.node_width, h));
        lay.boxes.push(Placed {
            rect,
            node: Some(i),
            group: None,
            collapsed,
        });
        lay.box_of[i] = Some(lay.boxes.len() - 1);
    }
    // Ports: on their rows, or at the box's sides when it is
    // compact.
    for (i, n) in nodes.iter().enumerate() {
        let Some(b) = lay.box_of[i] else { continue };
        let placed = &lay.boxes[b];
        let r = placed.rect;
        let compact = placed.node.is_none() || placed.collapsed || input.level == Level::Overview;
        for (side, list) in [(Side::Input, &n.inputs), (Side::Output, &n.outputs)] {
            let x = if side == Side::Input {
                r.left()
            } else {
                r.right()
            };
            for k in 0..list.len() {
                let y = if compact {
                    r.center().y
                } else {
                    r.top() + HEADER + (k as f32 + 0.5) * ROW
                };
                lay.ports.insert((i, side, k), pos2(x, y));
            }
        }
    }
    // Frames around unfolded groups.
    for (g, group) in input.groups.iter().enumerate() {
        if input.folded[g] {
            continue;
        }
        let mut r = Rect::NOTHING;
        for (i, n) in nodes.iter().enumerate() {
            if n.group.as_deref() == Some(group.id.as_str())
                && let Some(b) = lay.box_of[i]
            {
                r = r.union(lay.boxes[b].rect);
            }
        }
        if r.is_positive() {
            let mut r = r.expand(GROUP_PAD);
            r.min.y -= GROUP_LABEL;
            lay.frames.push((g, r));
        }
    }
    lay
}

/// Where a port is laid out, by reference.
fn port_at(nodes: &[Node], lay: &Layout, p: &PortRef, side: Side) -> Option<Pos2> {
    let i = nodes.iter().position(|n| n.id == p.node)?;
    let n = &nodes[i];
    let k = match side {
        Side::Input => n.inputs.iter().position(|q| q.id == p.port)?,
        Side::Output => n.outputs.iter().position(|q| q.id == p.port)?,
    };
    lay.ports.get(&(i, side, k)).copied()
}

/// The wires drawn in a layout, with their ends (an output, then an
/// input): none inside one stack, one where several join the same two
/// points (between stacks); `skip` is the wire being dragged off.
fn wires_drawn<'e>(
    nodes: &[Node],
    edges: &'e [Edge],
    lay: &Layout,
    skip: Option<&Edge>,
) -> Vec<(&'e Edge, Pos2, Pos2)> {
    let box_of = |node: &str| -> Option<usize> {
        let i = nodes.iter().position(|n| n.id == node)?;
        lay.box_of[i]
    };
    let mut drawn = Vec::new();
    let mut seen: BTreeSet<[i64; 4]> = BTreeSet::new();
    for e in edges {
        if skip == Some(e) {
            continue;
        }
        let (Some(a), Some(b)) = (
            port_at(nodes, lay, &e.from, Side::Output),
            port_at(nodes, lay, &e.to, Side::Input),
        ) else {
            continue;
        };
        // Inside one stack, or drawn twice between stacks.
        let from_box = box_of(&e.from.node);
        let same_box = from_box.is_some() && from_box == box_of(&e.to.node);
        let key = [a.x, a.y, b.x, b.y].map(|v| (v * 4.0).round() as i64);
        if same_box || !seen.insert(key) {
            continue;
        }
        drawn.push((e, a, b));
    }
    drawn
}

/// A node's height in the overview at a zoom: the smallest that keeps
/// its title (`body` points) readable.
fn overview_height(body: f32, zoom: f32) -> f32 {
    let want = body * 1.8 / zoom.max(0.01);
    OVERVIEW_H
        .into_iter()
        .find(|h| *h >= want)
        .unwrap_or(OVERVIEW_H[2])
}

/// A parameter row's height.
fn param_h(ctx: &egui::Context) -> f32 {
    ctx.global_style().spacing.interact_size.y + 4.0
}

/// A cubic Bézier curve as a line of points.
fn flatten(c: [Pos2; 4]) -> Vec<Pos2> {
    const STEPS: usize = 24;
    (0..=STEPS)
        .map(|k| {
            let t = k as f32 / STEPS as f32;
            let u = 1.0 - t;
            let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            pos2(
                w[0] * c[0].x + w[1] * c[1].x + w[2] * c[2].x + w[3] * c[3].x,
                w[0] * c[0].y + w[1] * c[1].y + w[2] * c[2].y + w[3] * c[3].y,
            )
        })
        .collect()
}

/// How far a point is from a line of points, and where along it the
/// nearest point is (0 at its start, 1 at its end).
fn distance_along(line: &[Pos2], p: Pos2) -> Option<(f32, f32)> {
    let total: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut best: Option<(f32, f32)> = None;
    let mut walked = 0.0;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let len = ab.length();
        let t = if len > 0.0 {
            ((p - a).dot(ab) / (len * len)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = p.distance(a + ab * t);
        if best.is_none_or(|(bd, _)| d < bd) {
            let along = if total > 0.0 {
                (walked + len * t) / total
            } else {
                0.0
            };
            best = Some((d, along));
        }
        walked += len;
    }
    best
}

/// The point `dist` along a line from its start (its end, if shorter).
fn point_along(line: &[Pos2], dist: f32) -> Pos2 {
    let mut left = dist;
    for w in line.windows(2) {
        let len = w[0].distance(w[1]);
        if len >= left && len > 0.0 {
            return w[0] + (w[1] - w[0]) * (left / len);
        }
        left -= len;
    }
    line.last().copied().unwrap_or(Pos2::ZERO)
}

/// The point `dist` along a line from its end.
fn point_along_back(line: &[Pos2], dist: f32) -> Pos2 {
    let back: Vec<Pos2> = line.iter().rev().copied().collect();
    point_along(&back, dist)
}

/// Keeps the arrows (and Escape, on a port) on a focused part of the
/// graph: egui would move the focus, or drop it.
fn lock_keys(ui: &Ui, id: Id, escape: bool) {
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            id,
            egui::EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                escape,
                ..Default::default()
            },
        );
    });
}

/// The graph as drawn: nodes (place, ports and their wires, group,
/// collapsed, selected, parameters), wires, groups, the selection (nodes,
/// and wires as `selected_edges`), the
/// view and the level; the wire style, and each wire's route when it is
/// orthogonal. What `graph.read` answers.
pub fn describe(
    model: &dyn GraphModel,
    nodes: &[Node],
    edges: &[Edge],
    state: &GraphState,
) -> Json {
    let port = |p: &Port| {
        json!({
            "id": p.id,
            "label": p.label,
            "type": p.ty.name,
            "multiple": p.multiple,
        })
    };
    let v = state.drawn.visible;
    json!({
        "nodes": nodes
            .iter()
            .map(|n| json!({
                "id": n.id,
                "kind": n.kind,
                "title": n.title,
                "pos": [n.pos[0], n.pos[1]],
                "group": n.group,
                "collapsed": state.collapsed.contains(&n.id),
                "selected": state.selection.contains(&n.id),
                "inputs": n.inputs.iter().map(port).collect::<Vec<_>>(),
                "outputs": n.outputs.iter().map(port).collect::<Vec<_>>(),
                "params": model
                    .params(&n.id)
                    .iter()
                    .map(|p| json!({ "id": p.id, "label": p.label, "value": p.value }))
                    .collect::<Vec<_>>(),
            }))
            .collect::<Vec<_>>(),
        "edges": edges.iter().map(Edge::to_json).collect::<Vec<_>>(),
        "groups": model
            .groups()
            .iter()
            .map(|g| json!({
                "id": g.id,
                "label": g.label,
                "folded": state.folded.contains(&g.id),
                "unfolded": state.unfolded.contains(&g.id),
            }))
            .collect::<Vec<_>>(),
        "kinds": model
            .kinds()
            .iter()
            .map(|k| json!({ "id": k.id, "title": k.title }))
            .collect::<Vec<_>>(),
        "selection": state.selection.iter().collect::<Vec<_>>(),
        "selected_edges": state.selected_edges.iter().map(Edge::to_json).collect::<Vec<_>>(),
        "level": state.level.map(Level::name),
        "zoom": state.drawn.zoom,
        "visible": [v.min.x, v.min.y, v.max.x, v.max.y],
        "wiring": state.wire.as_ref().map(|w| json!({ "from": w.from.to_json(), "side": w.side.name() })),
        "wires": state.wire_style.name(),
        "routes": state
            .drawn
            .routes
            .iter()
            .map(|(e, points)| json!({
                "edge": e.to_json(),
                "points": points.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>(),
            }))
            .collect::<Vec<_>>(),
    })
}

/// The number of a zoom in percent, as the interface writes numbers.
pub(crate) fn zoom_text(ctx: &egui::Context, zoom: f32) -> String {
    strings::number(ctx, f64::from(zoom) * 100.0, 0)
}
