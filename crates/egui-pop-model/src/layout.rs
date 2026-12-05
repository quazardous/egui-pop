//! A workspace's arrangement: which panels sit in which area, in which
//! tabs and splits, which ones were detached into auxiliary windows and on
//! which screen. Saved as the `layout` document, restored at start-up,
//! repaired when it no longer matches the panels or the screens.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::doc::{Schema, same};
use crate::ids::PanelId;
use crate::panels::{Area, Panels};

/// The main application window's id in a layout: its areas, its detached
/// windows and its floating groups ([`Layout::panels_in_window`]); every
/// other window is named by its own id ([`Layout::windows`]).
pub const MAIN_WINDOW: &str = "main";

/// Tabs, splits and grids of one area.
///
/// A row or a column of more than two is saved as splits nested on their
/// second side (`b`), each `ratio` the share of `a` in its split.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Node {
    /// Panels as tabs; `active` is the shown one.
    Tabs { panels: Vec<PanelId>, active: usize },
    Split {
        vertical: bool,
        ratio: f32,
        a: Box<Node>,
        b: Box<Node>,
    },
    /// Two or more nodes in rows and columns, row by row.
    Grid {
        /// The number of columns; none for as many as the square root of
        /// the number of children, rounded up.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        columns: Option<usize>,
        /// One share per column and one per row (even when empty or when
        /// they do not match the layout).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        col_shares: Vec<f32>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        row_shares: Vec<f32>,
        children: Vec<Node>,
    },
}

impl Node {
    /// One tab.
    pub fn tab(panel: PanelId) -> Node {
        Node::Tabs {
            panels: vec![panel],
            active: 0,
        }
    }

    pub fn panels(&self) -> Vec<&PanelId> {
        match self {
            Node::Tabs { panels, .. } => panels.iter().collect(),
            Node::Split { a, b, .. } => {
                let mut v = a.panels();
                v.extend(b.panels());
                v
            }
            Node::Grid { children, .. } => children.iter().flat_map(Node::panels).collect(),
        }
    }

    /// Makes a panel the shown tab of its tabs; whether it is here.
    fn activate(&mut self, panel: &PanelId) -> bool {
        match self {
            Node::Tabs { panels, active } => match panels.iter().position(|p| p == panel) {
                Some(i) => {
                    *active = i;
                    true
                }
                None => false,
            },
            Node::Split { a, b, .. } => a.activate(panel) || b.activate(panel),
            Node::Grid { children, .. } => children.iter_mut().any(|c| c.activate(panel)),
        }
    }

    /// Adds a panel to the first tabs, shown.
    fn push(&mut self, panel: PanelId) {
        match self {
            Node::Tabs { panels, active } => {
                panels.push(panel);
                *active = panels.len() - 1;
            }
            Node::Split { a, .. } => a.push(panel),
            Node::Grid { children, .. } => {
                if let Some(first) = children.first_mut() {
                    first.push(panel);
                }
            }
        }
    }

    /// The tabs holding a panel: the other panels there and its index.
    fn tabs_of(&self, panel: &PanelId) -> Option<(Vec<PanelId>, usize)> {
        match self {
            Node::Tabs { panels, .. } => panels.iter().position(|p| p == panel).map(|i| {
                let others = panels.iter().filter(|p| *p != panel).cloned().collect();
                (others, i)
            }),
            Node::Split { a, b, .. } => a.tabs_of(panel).or_else(|| b.tabs_of(panel)),
            Node::Grid { children, .. } => children.iter().find_map(|c| c.tabs_of(panel)),
        }
    }

    /// Puts a panel back at `index` in the tabs holding one of `beside`,
    /// the shown tab kept shown; whether some tabs held one.
    fn insert_beside(&mut self, panel: &PanelId, beside: &[PanelId], index: usize) -> bool {
        match self {
            Node::Tabs { panels, active } => {
                if !panels.iter().any(|p| beside.contains(p)) {
                    return false;
                }
                let at = index.min(panels.len());
                panels.insert(at, panel.clone());
                if *active >= at && panels.len() > 1 {
                    *active += 1;
                }
                true
            }
            Node::Split { a, b, .. } => {
                a.insert_beside(panel, beside, index) || b.insert_beside(panel, beside, index)
            }
            Node::Grid { children, .. } => children
                .iter_mut()
                .any(|c| c.insert_beside(panel, beside, index)),
        }
    }

    /// Drops panels that are not in `keep`; `None` when nothing is left.
    fn retain(self, keep: &dyn Fn(&PanelId) -> bool) -> Option<Node> {
        match self {
            Node::Tabs { panels, active } => {
                let shown = panels.get(active).cloned();
                let panels: Vec<PanelId> = panels.into_iter().filter(|p| keep(p)).collect();
                if panels.is_empty() {
                    return None;
                }
                let active = shown
                    .and_then(|s| panels.iter().position(|p| *p == s))
                    .unwrap_or(0);
                Some(Node::Tabs { panels, active })
            }
            Node::Split {
                vertical,
                ratio,
                a,
                b,
            } => match (a.retain(keep), b.retain(keep)) {
                (Some(a), Some(b)) => Some(Node::Split {
                    vertical,
                    ratio: ratio.clamp(0.05, 0.95),
                    a: Box::new(a),
                    b: Box::new(b),
                }),
                (Some(n), None) | (None, Some(n)) => Some(n),
                (None, None) => None,
            },
            Node::Grid {
                columns,
                col_shares,
                row_shares,
                children,
            } => {
                let before = children.len();
                let mut children: Vec<Node> = children
                    .into_iter()
                    .filter_map(|c| c.retain(keep))
                    .collect();
                match children.len() {
                    0 => None,
                    1 => children.pop(),
                    n => {
                        // A grid that lost children lays them out evenly.
                        let kept = n == before;
                        Some(Node::Grid {
                            columns,
                            col_shares: if kept { col_shares } else { Vec::new() },
                            row_shares: if kept { row_shares } else { Vec::new() },
                            children,
                        })
                    }
                }
            }
        }
    }
}

/// A panel detached into its own window, and the panels that joined it
/// there as tabs.
///
/// Saved as the window it was before tabs (its first panel under
/// `panel`), the others under `tabs`: an application that predates them
/// reads the first panel and puts the others back as it does any panel
/// missing from a layout (docked in its default area).
///
/// ```
/// use egui_pop_model::ids::PanelId;
/// use egui_pop_model::layout::Auxiliary;
///
/// let log = PanelId::from_static("app.log");
/// let notes = PanelId::from_static("app.notes");
/// let mut w = Auxiliary::window(log.clone(), "main", [0.0, 0.0, 640.0, 480.0]);
/// w.join(notes.clone());
/// assert_eq!(w.panels().count(), 2);
/// assert_eq!(w.shown(), &notes);
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Auxiliary {
    /// The panel detached first: it names the window.
    pub panel: PanelId,
    /// The screen it was on, by name, and its position there.
    pub screen: String,
    pub rect: [f32; 4],
    /// The panels that joined the window as tabs, after `panel`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tabs: Vec<PanelId>,
    /// The shown tab: 0 for `panel`, `n` for `tabs[n - 1]`.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub shown: usize,
    /// Maximized: it opens so again, `rect` keeping its normal size.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub maximized: bool,
    /// In full screen: it opens so again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fullscreen: bool,
}

impl Auxiliary {
    /// A window showing one panel.
    pub fn window(panel: PanelId, screen: &str, rect: [f32; 4]) -> Auxiliary {
        Auxiliary {
            panel,
            screen: screen.to_string(),
            rect,
            tabs: Vec::new(),
            shown: 0,
            maximized: false,
            fullscreen: false,
        }
    }

    /// Its panels, in order.
    pub fn panels(&self) -> impl Iterator<Item = &PanelId> {
        std::iter::once(&self.panel).chain(&self.tabs)
    }

    /// Whether a panel is one of its panels.
    pub fn holds(&self, panel: &PanelId) -> bool {
        self.panels().any(|p| p == panel)
    }

    /// The panel shown.
    pub fn shown(&self) -> &PanelId {
        match self.shown.min(self.tabs.len()) {
            0 => &self.panel,
            n => &self.tabs[n - 1],
        }
    }

    /// Shows one of its tabs; whether it holds it.
    pub fn show(&mut self, panel: &PanelId) -> bool {
        let at = self.panels().position(|p| p == panel);
        if let Some(i) = at {
            self.shown = i;
        }
        at.is_some()
    }

    /// A panel joins it as its last tab, shown (already there: shown).
    pub fn join(&mut self, panel: PanelId) {
        if !self.holds(&panel) {
            self.tabs.push(panel.clone());
        }
        self.show(&panel);
    }

    /// Its panels in another order (the same panels): the shown one
    /// stays shown.
    pub fn reorder(&mut self, panels: &[PanelId]) {
        let mut now: Vec<&PanelId> = self.panels().collect();
        let mut next: Vec<&PanelId> = panels.iter().collect();
        now.sort();
        next.sort();
        if panels.is_empty() || now != next {
            return;
        }
        let shown = self.shown().clone();
        self.panel = panels[0].clone();
        self.tabs = panels[1..].to_vec();
        self.show(&shown);
    }

    /// Takes a panel out; `false` when it was its only one (the window
    /// is left as it was, to be dropped). The shown tab out, its
    /// neighbour on the right is shown, or on the left at the end.
    fn take(&mut self, panel: &PanelId) -> bool {
        let Some(i) = self.panels().position(|p| p == panel) else {
            return true;
        };
        if self.tabs.is_empty() {
            return false;
        }
        let shown = self.shown.min(self.tabs.len());
        if i == 0 {
            self.panel = self.tabs.remove(0);
        } else {
            self.tabs.remove(i - 1);
        }
        self.shown = if shown > i || (shown == i && shown > self.tabs.len()) {
            shown - 1
        } else {
            shown
        };
        true
    }
}

/// One member of a floating group: a palette, or palettes held as tabs
/// in one slot of a stack (a tab group nested in the stack, one level
/// only).
///
/// Saved as the palette it was before nesting (its first tab's `panel`),
/// the other tabs under `tabs`: an application that predates nesting
/// reads the first tab and puts the others back as it does any panel
/// missing from a layout (a palette floats again on its own).
///
/// ```
/// use egui_pop_model::ids::PanelId;
/// use egui_pop_model::layout::Member;
///
/// let tools = PanelId::from_static("app.tools");
/// let m = Member::palette(tools.clone());
/// assert!(!m.is_tabs());
/// assert_eq!(m.shown(), &tools);
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Member {
    /// The palette, or the first of its tabs.
    pub panel: PanelId,
    /// Rolled up to its header band (each member of a stack rolls up on
    /// its own; a tab group rolls up as one).
    #[serde(default, skip_serializing_if = "is_false")]
    pub rolled: bool,
    /// The panels held as tabs with `panel`, after it: empty for a
    /// palette.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tabs: Vec<PanelId>,
    /// The shown tab: 0 for `panel`, `n` for `tabs[n - 1]`.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub shown: usize,
}

impl Member {
    /// A palette, rolled down.
    pub fn palette(panel: PanelId) -> Member {
        Member {
            panel,
            rolled: false,
            tabs: Vec::new(),
            shown: 0,
        }
    }

    /// Whether it holds tabs (a tab group nested in a stack).
    pub fn is_tabs(&self) -> bool {
        !self.tabs.is_empty()
    }

    /// Its panels, in order.
    pub fn panels(&self) -> impl Iterator<Item = &PanelId> {
        std::iter::once(&self.panel).chain(&self.tabs)
    }

    /// Whether a panel is one of its panels.
    pub fn holds(&self, panel: &PanelId) -> bool {
        self.panels().any(|p| p == panel)
    }

    /// The panel shown: the palette, or its shown tab.
    pub fn shown(&self) -> &PanelId {
        match self.shown.min(self.tabs.len()) {
            0 => &self.panel,
            n => &self.tabs[n - 1],
        }
    }

    /// Shows one of its tabs; whether it holds it.
    pub fn show(&mut self, panel: &PanelId) -> bool {
        let at = self.panels().position(|p| p == panel);
        if let Some(i) = at {
            self.shown = i;
        }
        at.is_some()
    }

    /// Its panels as a list, and back.
    fn list(&self) -> Vec<PanelId> {
        self.panels().cloned().collect()
    }

    fn from_list(mut panels: Vec<PanelId>, shown: usize, rolled: bool) -> Member {
        let panel = panels.remove(0);
        Member {
            panel,
            rolled,
            shown: shown.min(panels.len()),
            tabs: panels,
        }
    }

    /// Takes one of its tabs out (not its only panel); the shown tab out,
    /// its neighbour on the right is shown, or on the left at the end.
    fn take_tab(&mut self, panel: &PanelId) -> bool {
        let mut list = self.list();
        let Some(i) = list.iter().position(|p| p == panel) else {
            return false;
        };
        if list.len() == 1 {
            return false;
        }
        list.remove(i);
        let shown = shown_after_removal(self.shown, i, list.len());
        *self = Member::from_list(list, shown, self.rolled);
        true
    }

    /// Its panels as palettes of their own (a tab group taken apart).
    fn split(self) -> Vec<Member> {
        let rolled = self.rolled;
        self.panels()
            .cloned()
            .map(|p| Member {
                rolled,
                ..Member::palette(p)
            })
            .collect()
    }
}

/// The shown index once the item at `removed` is out of a list now `len`
/// long: an earlier one shifts it left; the shown one out, its right
/// neighbour (now at its index) shows, or the left one at the end.
fn shown_after_removal(shown: usize, removed: usize, len: usize) -> usize {
    let shown = if removed < shown { shown - 1 } else { shown };
    shown.min(len.saturating_sub(1))
}

/// How the members of a floating group are laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Arrangement {
    /// One under the other, in a column.
    #[default]
    Stack,
    /// As tabs, one shown at a time.
    Tabs,
}

impl Arrangement {
    fn is_stack(&self) -> bool {
        *self == Arrangement::Stack
    }

    /// Its name in documents and arguments.
    pub fn as_str(self) -> &'static str {
        match self {
            Arrangement::Stack => "stack",
            Arrangement::Tabs => "tabs",
        }
    }
}

/// Where a palette joins another one's group: above it, below it (a
/// stack), or as a tab of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Join {
    Above,
    Below,
    Tab,
}

impl Join {
    /// Its name in step arguments.
    pub fn as_str(self) -> &'static str {
        match self {
            Join::Above => "above",
            Join::Below => "below",
            Join::Tab => "tab",
        }
    }

    /// A place from its name.
    pub fn parse(name: &str) -> Option<Join> {
        [Join::Above, Join::Below, Join::Tab]
            .into_iter()
            .find(|j| j.as_str() == name)
    }
}

/// Panels floating over the interface as one unit: a palette alone (a
/// group of one), or palettes stacked in a column or held as tabs. A
/// stack's member may itself be a tab group ([`Member::tabs`]): one level
/// of nesting, a tab group never holding a stack. The group moves, pins,
/// anchors and is resized as one; each member rolls up on its own.
///
/// Saved as the floating panel it was before groups (its first member's
/// `panel` and `rolled`, the group's `pos`, `pinned` and `anchor`), the
/// other members under `group`: an application that predates groups
/// reads the first member and floats the others again as new palettes.
/// A nested tab group is saved as its first tab with the others under
/// `tabs` (see [`Member`]).
///
/// ```
/// use egui_pop_model::ids::PanelId;
/// use egui_pop_model::layout::{Arrangement, FloatingGroup};
///
/// let tools = PanelId::from_static("app.tools");
/// let g = FloatingGroup::lone(tools.clone(), [16.0, 16.0]);
/// assert_eq!(g.panels().collect::<Vec<_>>(), [&tools]);
/// assert_eq!(g.arrangement, Arrangement::Stack);
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "GroupDoc", into = "GroupDoc")]
pub struct FloatingGroup {
    /// Its members, in order (never empty): top to bottom in a stack,
    /// start to end as tabs.
    pub members: Vec<Member>,
    pub arrangement: Arrangement,
    /// The shown member of tabs.
    pub active: usize,
    /// Its top-left corner, in points from the workbench's top-left.
    pub pos: [f32; 2],
    /// Pinned: it stays where it is and in sight (not dragged, not
    /// hidden with the others, not faded).
    pub pinned: bool,
    /// The workbench edges it sticks to: set when it is dropped on them,
    /// kept as the window is resized or the layout restored.
    pub anchor: Anchor,
    /// Its size, in points, once the user resized it (its frame, bands
    /// included); `None`: sized by its content.
    pub size: Option<[f32; 2]>,
}

/// A floating group as saved (see [`FloatingGroup`]).
#[derive(Clone, Serialize, Deserialize)]
struct GroupDoc {
    panel: PanelId,
    pos: [f32; 2],
    #[serde(default, skip_serializing_if = "is_false")]
    rolled: bool,
    /// The first member's other tabs, when it is a nested tab group.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tabs: Vec<PanelId>,
    /// The first member's shown tab.
    #[serde(default, skip_serializing_if = "is_zero")]
    shown: usize,
    #[serde(default, skip_serializing_if = "is_false")]
    pinned: bool,
    #[serde(default, skip_serializing_if = "Anchor::is_none")]
    anchor: Anchor,
    /// The other members, after the first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    group: Vec<Member>,
    #[serde(default, skip_serializing_if = "Arrangement::is_stack")]
    arrangement: Arrangement,
    #[serde(default, skip_serializing_if = "is_zero")]
    active: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    size: Option<[f32; 2]>,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

impl From<GroupDoc> for FloatingGroup {
    fn from(d: GroupDoc) -> Self {
        let mut members = vec![Member {
            panel: d.panel,
            rolled: d.rolled,
            tabs: d.tabs,
            shown: d.shown,
        }];
        members.extend(d.group);
        let mut g = FloatingGroup {
            members,
            arrangement: d.arrangement,
            active: d.active,
            pos: d.pos,
            pinned: d.pinned,
            anchor: d.anchor,
            size: d.size,
        };
        g.tidy();
        g
    }
}

impl From<FloatingGroup> for GroupDoc {
    fn from(g: FloatingGroup) -> Self {
        let mut members = g.members.into_iter();
        let first = members.next().expect("a floating group has a member");
        GroupDoc {
            panel: first.panel,
            pos: g.pos,
            rolled: first.rolled,
            tabs: first.tabs,
            shown: first.shown,
            pinned: g.pinned,
            anchor: g.anchor,
            group: members.collect(),
            arrangement: g.arrangement,
            active: g.active,
            size: g.size,
        }
    }
}

impl FloatingGroup {
    /// A palette floating alone at `pos`.
    pub fn lone(panel: PanelId, pos: [f32; 2]) -> FloatingGroup {
        FloatingGroup {
            members: vec![Member::palette(panel)],
            arrangement: Arrangement::Stack,
            active: 0,
            pos,
            pinned: false,
            anchor: Anchor::default(),
            size: None,
        }
    }

    /// Where the `n`th palette opens when it has no place yet: down and
    /// right from the workbench's top-left, one step each.
    pub fn cascade(n: usize) -> [f32; 2] {
        let at = 16.0 + 28.0 * (n % 8) as f32;
        [at, at]
    }

    /// Its panels, in order (a nested tab group's tabs in their order).
    pub fn panels(&self) -> impl Iterator<Item = &PanelId> {
        self.members.iter().flat_map(Member::panels)
    }

    /// Whether a panel is one of its panels.
    pub fn holds(&self, panel: &PanelId) -> bool {
        self.members.iter().any(|m| m.holds(panel))
    }

    /// The member holding a panel (a nested tab group for any of its
    /// tabs).
    pub fn member(&self, panel: &PanelId) -> Option<&Member> {
        self.members.iter().find(|m| m.holds(panel))
    }

    /// The member holding a panel, to change it.
    pub fn member_mut(&mut self, panel: &PanelId) -> Option<&mut Member> {
        self.members.iter_mut().find(|m| m.holds(panel))
    }

    /// Whether the member holding a panel is rolled up (`false` for a
    /// panel not in it).
    pub fn rolled(&self, panel: &PanelId) -> bool {
        self.member(panel).is_some_and(|m| m.rolled)
    }

    /// Its first member's first panel: the one that names it in steps.
    pub fn lead(&self) -> &PanelId {
        &self.members[0].panel
    }

    /// The member shown: the active tab, or the first of a stack (its
    /// shown tab, for a nested tab group).
    pub fn shown(&self) -> &PanelId {
        let i = match self.arrangement {
            Arrangement::Tabs => self.active.min(self.members.len() - 1),
            Arrangement::Stack => 0,
        };
        self.members[i].shown()
    }

    /// Shows a panel: the tab it is in a group of tabs, or its tab in a
    /// nested tab group; whether it is one of its panels.
    pub fn show(&mut self, panel: &PanelId) -> bool {
        let Some(i) = self.members.iter().position(|m| m.holds(panel)) else {
            return false;
        };
        if self.arrangement == Arrangement::Tabs {
            self.active = i;
        }
        self.members[i].show(panel)
    }

    /// A palette alone, not grouped with others.
    pub fn is_lone(&self) -> bool {
        self.members.len() == 1 && !self.members[0].is_tabs()
    }

    /// Keeps its fields consistent: nested tab groups only in a stack, a
    /// stack of one tab group made a group of tabs, the active tab
    /// inside, and a palette alone a plain stack.
    fn tidy(&mut self) {
        if self.arrangement == Arrangement::Tabs && self.members.iter().any(Member::is_tabs) {
            // Tabs hold palettes: a nested tab group's tabs join them.
            let shown = self.shown().clone();
            let members = std::mem::take(&mut self.members);
            self.members = members.into_iter().flat_map(Member::split).collect();
            self.active = self
                .members
                .iter()
                .position(|m| m.panel == shown)
                .unwrap_or(0);
        }
        if self.members.len() == 1 && self.members[0].is_tabs() {
            // A stack of one tab group: the group's tabs.
            let m = self.members.remove(0);
            self.active = m.shown.min(m.tabs.len());
            self.members = m.split();
            self.arrangement = Arrangement::Tabs;
        }
        for m in &mut self.members {
            m.shown = m.shown.min(m.tabs.len());
        }
        if self.members.len() <= 1 {
            self.arrangement = Arrangement::Stack;
            self.active = 0;
        } else if self.arrangement == Arrangement::Stack {
            self.active = 0;
        } else {
            self.active = self.active.min(self.members.len() - 1);
        }
    }

    /// Takes a panel out, if it is in: out of its nested tab group, or a
    /// member out. The shown tab out, its neighbour on the right is
    /// shown, or the one on the left when it was the last.
    fn take(&mut self, panel: &PanelId) -> Option<Member> {
        let i = self.members.iter().position(|m| m.holds(panel))?;
        let out = if self.members[i].take_tab(panel) {
            Member {
                rolled: self.members[i].rolled,
                ..Member::palette(panel.clone())
            }
        } else {
            let m = self.members.remove(i);
            self.active = shown_after_removal(self.active, i, self.members.len());
            m
        };
        self.tidy();
        Some(out)
    }

    /// Takes out the member holding a panel, whole (a nested tab group
    /// with its tabs).
    fn take_member(&mut self, panel: &PanelId) -> Option<Member> {
        let i = self.members.iter().position(|m| m.holds(panel))?;
        let m = self.members.remove(i);
        self.active = shown_after_removal(self.active, i, self.members.len());
        self.tidy();
        Some(m)
    }

    /// Keeps only the panels `keep` says, in their members; members left
    /// empty go.
    fn retain_panels(&mut self, keep: impl Fn(&PanelId) -> bool) {
        let was = self.shown().clone();
        let members = std::mem::take(&mut self.members);
        for m in members {
            let shown = m.shown().clone();
            let list: Vec<PanelId> = m.panels().filter(|p| keep(p)).cloned().collect();
            if list.is_empty() {
                continue;
            }
            let at = list.iter().position(|p| *p == shown).unwrap_or(0);
            self.members.push(Member::from_list(list, at, m.rolled));
        }
        if self.members.is_empty() {
            return;
        }
        self.active = self.members.iter().position(|m| m.holds(&was)).unwrap_or(0);
        self.tidy();
    }
}

/// Which workbench edge a floating panel sticks to, on one axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorEdge {
    /// None: it keeps its place from the workbench's top-left, clamped
    /// inside.
    #[default]
    None,
    /// The left edge (x) or the top edge (y).
    Start,
    /// The right edge (x) or the bottom edge (y).
    End,
}

impl AnchorEdge {
    fn is_none(&self) -> bool {
        *self == AnchorEdge::None
    }
}

/// The workbench edges a floating panel sticks to, horizontally and
/// vertically, and its distance to each: when the workbench changes size,
/// an anchored edge keeps that distance.
///
/// ```
/// use egui_pop_model::layout::{Anchor, AnchorEdge};
///
/// let right = Anchor { x: AnchorEdge::End, ..Anchor::default() };
/// assert!(!right.is_none());
/// assert!(Anchor::default().is_none());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Anchor {
    #[serde(default, skip_serializing_if = "AnchorEdge::is_none")]
    pub x: AnchorEdge,
    #[serde(default, skip_serializing_if = "AnchorEdge::is_none")]
    pub y: AnchorEdge,
    /// The distance to the anchored edge on each axis, in points (zero on
    /// an axis that is not anchored).
    #[serde(default)]
    pub offset: [f32; 2],
}

impl Anchor {
    /// Anchored on neither axis.
    pub fn is_none(&self) -> bool {
        self.x.is_none() && self.y.is_none()
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// Where a side area lies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Placement {
    /// Beside the centre, taking its room (the default).
    #[default]
    Beside,
    /// Over the centre, with a shadow; its folded strip keeps the room in
    /// the layout, so the centre keeps its width.
    Over,
}

impl Placement {
    /// Its name in documents and arguments.
    pub fn as_str(self) -> &'static str {
        match self {
            Placement::Beside => "beside",
            Placement::Over => "over",
        }
    }

    /// A placement from its name.
    pub fn parse(name: &str) -> Option<Placement> {
        [Placement::Beside, Placement::Over]
            .into_iter()
            .find(|p| p.as_str() == name)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub areas: Vec<(Area, Node)>,
    #[serde(default)]
    pub auxiliary: Vec<Auxiliary>,
    /// Panels the user closed: not put back as new ones are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden: Vec<PanelId>,
    /// Areas folded to their strip: their panels stay, unshown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub folded: Vec<Area>,
    /// Side areas lying over the centre ([`Placement::Over`]): their
    /// folded strip keeps their room, the centre its width.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub over: Vec<Area>,
    /// The width each panel was given as a flyout over the centre, out
    /// of its folded side area's strip, in points.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub flyouts: BTreeMap<PanelId, f32>,
    /// Panels floating over the interface (palettes), each group as one
    /// unit (a palette alone is a group of one).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub floating: Vec<FloatingGroup>,
    /// Groups docked whole in an area (their members there as tabs),
    /// kept so that floating one of them out again gives the group back.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub docked_groups: Vec<FloatingGroup>,
    /// The place each closed panel had when it closed ([`Layout::hide`]),
    /// where opening it puts it back ([`Layout::last_place`]); kept only
    /// for panels in `hidden`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub closed: BTreeMap<PanelId, DormantPlace>,
    /// The instances of panels declared with several
    /// (`PanelSpec::instances`): each `<kind>#<n>` open, its title when
    /// renamed and the application's payload for it; the panel declared
    /// (instance 1) only when it holds a payload. A layout saved without
    /// them reads as one with none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instances: Vec<PanelInstance>,
    /// The areas of the application windows other than the main one, each
    /// window's own workbench ([`WindowAreas`]); `areas` are the main
    /// window's. A layout saved before them reads as one with none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub windows: Vec<WindowAreas>,
}

/// An application window's own areas: its centre, start and end sides and
/// bottom, each with its tabs and splits, as the main window has them
/// ([`Layout::windows`]).
///
/// ```
/// use egui_pop_model::ids::PanelId;
/// use egui_pop_model::layout::Layout;
/// use egui_pop_model::panels::Area;
///
/// let notices = PanelId::from_static("app.notices");
/// let mut layout = Layout::default();
/// layout.place_in_window(&notices, "library", Area::Bottom);
/// assert_eq!(layout.window_place(&notices), Some(("library", Area::Bottom)));
/// assert!(layout.shows(&notices));
/// assert_eq!(layout.area_of(&notices), None);
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowAreas {
    /// The window's id, as the application opened it.
    pub window: String,
    pub areas: Vec<(Area, Node)>,
    /// Its areas folded to their strip (a side area) or out of sight (the
    /// bottom), as the main window's [`Layout::folded`]. A layout saved
    /// before them reads as one with none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub folded: Vec<Area>,
}

impl WindowAreas {
    /// Every panel in the window's areas.
    pub fn panels(&self) -> impl Iterator<Item = &PanelId> {
        self.areas.iter().flat_map(|(_, n)| n.panels())
    }
}

/// An instance of a panel declared with several ([`Layout::instances`]).
///
/// ```
/// use egui_pop_model::ids::PanelId;
/// use egui_pop_model::layout::{Layout, PanelInstance};
///
/// let kind = PanelId::new("app.gallery").unwrap();
/// let mut layout = Layout::default();
/// let second = layout.next_instance(&kind);
/// assert_eq!(second.as_str(), "app.gallery#2");
/// layout.instances.push(PanelInstance::new(second.clone()).payload(serde_json::json!({ "filter": "red" })));
/// assert_eq!(layout.next_instance(&kind).as_str(), "app.gallery#3");
/// assert_eq!(layout.instance(&second).unwrap().payload["filter"], "red");
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PanelInstance {
    /// Its id, `<kind>#<n>` (the kind alone for instance 1).
    pub id: PanelId,
    /// Its title when renamed; its kind's title and number otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What the application keeps for it (opaque here): handed back as
    /// it was saved.
    #[serde(default, skip_serializing_if = "Json::is_null")]
    pub payload: Json,
}

impl PanelInstance {
    pub fn new(id: PanelId) -> Self {
        Self {
            id,
            title: None,
            payload: Json::Null,
        }
    }

    /// With a payload.
    pub fn payload(mut self, payload: Json) -> Self {
        self.payload = payload;
        self
    }

    /// With a title of its own.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// A layout as saved: the layout, and the places of panels no longer
/// declared (their plugin is off, ADR 0028), kept so that a panel
/// declared again goes back where it was ([`Layout::repair_dormant`]).
/// Its document is the layout's (`schema`), the places under `dormant`:
/// a layout saved without them reads as one with none.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedLayout {
    #[serde(flatten)]
    pub layout: Layout,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dormant: Vec<Dormant>,
}

/// The place a panel no longer declared had ([`SavedLayout::dormant`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dormant {
    pub panel: PanelId,
    pub place: DormantPlace,
}

/// Where a dormant panel was.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum DormantPlace {
    /// Docked in an area: at `index` in the tabs it shared with `beside`.
    Docked {
        area: Area,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        beside: Vec<PanelId>,
        #[serde(default)]
        index: usize,
    },
    /// Detached in a window on a screen, at `rect`.
    Window { screen: String, rect: [f32; 4] },
    /// Floating over the interface, its group's corner at `pos`.
    Floating { pos: [f32; 2] },
    /// Closed by the user.
    Hidden,
    /// Docked in an area of an application window other than the main
    /// one ([`Layout::windows`]): at `index` in the tabs it shared with
    /// `beside`.
    #[serde(rename = "in_window")]
    InWindow {
        window: String,
        area: Area,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        beside: Vec<PanelId>,
        #[serde(default)]
        index: usize,
    },
}

impl DormantPlace {
    /// The application window the place is in: `None` for the main
    /// window's (its areas, its detached panels and its floating ones).
    pub fn window(&self) -> Option<&str> {
        match self {
            DormantPlace::InWindow { window, .. } => Some(window),
            _ => None,
        }
    }
}

/// Keeps a gone panel's place, once, with its note.
fn keep_place(
    dormant: &mut Vec<Dormant>,
    notes: &mut Vec<String>,
    panel: &PanelId,
    place: DormantPlace,
) {
    if dormant.iter().any(|d| d.panel == *panel) {
        return;
    }
    notes.push(format!(
        "panel `{panel}` is not declared: its place is kept"
    ));
    dormant.push(Dormant {
        panel: panel.clone(),
        place,
    });
}

/// The `layout` document. Version 2 named the areas by start and end
/// (`start_side`) instead of primary and secondary; version 3 gave each
/// application window areas of its own (`windows`), none in an older one.
pub fn schema() -> Schema {
    Schema::new("layout", 3)
        .migration(0, same)
        .migration(1, rename_areas)
        .migration(2, no_window_areas)
}

/// A layout from before each window had its areas: every panel in the
/// main window's, as it was.
fn no_window_areas(mut json: Json) -> Result<Json, String> {
    if let Some(doc) = json.as_object_mut() {
        doc.entry("windows")
            .or_insert_with(|| Json::Array(Vec::new()));
    }
    Ok(json)
}

fn rename_areas(mut json: Json) -> Result<Json, String> {
    let rename = |name: &str| {
        match name {
            "editors" => "center",
            "primary_side_bar" => "start_side",
            "secondary_side_bar" => "end_side",
            "bottom_panel" => "bottom",
            other => other,
        }
        .to_string()
    };
    if let Some(areas) = json.get_mut("areas").and_then(Json::as_array_mut) {
        for pair in areas {
            if let Some(name) = pair.get(0).and_then(Json::as_str).map(rename) {
                pair[0] = Json::String(name);
            }
        }
    }
    Ok(json)
}

impl Layout {
    /// Every declared panel in its default area, as tabs.
    pub fn default_for(panels: &Panels) -> Layout {
        let mut areas: Vec<(Area, Node)> = Vec::new();
        let mut hidden = Vec::new();
        let mut floating = Vec::new();
        for p in panels.all() {
            if !p.open {
                hidden.push(p.id.clone());
                continue;
            }
            if p.palette {
                floating.push(FloatingGroup::lone(
                    p.id.clone(),
                    FloatingGroup::cascade(floating.len()),
                ));
                continue;
            }
            match areas.iter_mut().find(|(a, _)| *a == p.area) {
                Some((_, Node::Tabs { panels, .. })) => panels.push(p.id.clone()),
                _ => areas.push((p.area, Node::tab(p.id.clone()))),
            }
        }
        areas.sort_by_key(|(a, _)| *a);
        Layout {
            areas,
            auxiliary: Vec::new(),
            hidden,
            folded: Vec::new(),
            over: Vec::new(),
            flyouts: BTreeMap::new(),
            floating,
            docked_groups: Vec::new(),
            closed: BTreeMap::new(),
            instances: Vec::new(),
            windows: Vec::new(),
        }
    }

    /// Where a side area lies (the centre and the bottom area always
    /// lie beside).
    pub fn placement(&self, area: Area) -> Placement {
        if self.over.contains(&area) {
            Placement::Over
        } else {
            Placement::Beside
        }
    }

    /// Lays a side area over the centre or beside it.
    pub fn set_placement(&mut self, area: Area, placement: Placement) {
        self.over.retain(|a| *a != area);
        if placement == Placement::Over {
            self.over.push(area);
        }
    }

    /// Every panel placed, docked, detached or floating.
    pub fn placed(&self) -> Vec<&PanelId> {
        let mut v: Vec<&PanelId> = self.areas.iter().flat_map(|(_, n)| n.panels()).collect();
        v.extend(self.auxiliary.iter().flat_map(|a| a.panels()));
        v.extend(self.floating.iter().flat_map(|g| g.panels()));
        v.extend(self.windows.iter().flat_map(WindowAreas::panels));
        v
    }

    /// An application window's areas, if it has any.
    pub fn window_areas(&self, window: &str) -> Option<&WindowAreas> {
        self.windows.iter().find(|w| w.window == window)
    }

    /// Whether an application window's area is folded
    /// ([`WindowAreas::folded`]).
    pub fn window_folded(&self, window: &str, area: Area) -> bool {
        self.window_areas(window)
            .is_some_and(|w| w.folded.contains(&area))
    }

    /// Folds an application window's area (`true`) or unfolds it; a
    /// window without areas has nothing to fold. `false` when nothing
    /// changed.
    ///
    /// ```
    /// use egui_pop_model::ids::PanelId;
    /// use egui_pop_model::layout::Layout;
    /// use egui_pop_model::panels::Area;
    ///
    /// let outline = PanelId::from_static("app.outline");
    /// let mut layout = Layout::default();
    /// layout.place_in_window(&outline, "library", Area::StartSide);
    /// assert!(layout.fold_in_window("library", Area::StartSide, true));
    /// assert!(layout.window_folded("library", Area::StartSide));
    /// assert!(layout.shows(&outline));
    /// ```
    pub fn fold_in_window(&mut self, window: &str, area: Area, folded: bool) -> bool {
        let Some(w) = self.windows.iter_mut().find(|w| w.window == window) else {
            return false;
        };
        let was = w.folded.contains(&area);
        w.folded.retain(|a| *a != area);
        if folded {
            w.folded.push(area);
            w.folded.sort();
        }
        was != folded
    }

    /// The application window (other than the main one) a panel is docked
    /// in, and its area there.
    pub fn window_place(&self, panel: &PanelId) -> Option<(&str, Area)> {
        self.windows.iter().find_map(|w| {
            w.areas
                .iter()
                .find(|(_, n)| n.panels().contains(&panel))
                .map(|(a, _)| (w.window.as_str(), *a))
        })
    }

    /// Every panel an application window holds: for [`MAIN_WINDOW`] those
    /// in its areas, its detached windows and its floating groups; for
    /// another, those docked in its own areas ([`Layout::windows`]).
    ///
    /// ```
    /// use egui_pop_model::ids::PanelId;
    /// use egui_pop_model::layout::{Layout, MAIN_WINDOW};
    /// use egui_pop_model::panels::Area;
    ///
    /// let [tree, log] = [PanelId::from_static("app.tree"), PanelId::from_static("app.log")];
    /// let mut layout = Layout::default();
    /// layout.place(&tree, Area::StartSide);
    /// layout.place_in_window(&log, "activity", Area::Bottom);
    /// assert_eq!(layout.panels_in_window(MAIN_WINDOW), [&tree]);
    /// assert_eq!(layout.panels_in_window("activity"), [&log]);
    /// ```
    pub fn panels_in_window(&self, window: &str) -> Vec<&PanelId> {
        if window == MAIN_WINDOW {
            let mut v: Vec<&PanelId> = self.areas.iter().flat_map(|(_, n)| n.panels()).collect();
            v.extend(self.auxiliary.iter().flat_map(|a| a.panels()));
            v.extend(self.floating.iter().flat_map(|g| g.panels()));
            v
        } else {
            self.window_areas(window)
                .map(|w| w.panels().collect())
                .unwrap_or_default()
        }
    }

    /// The application window a closed panel belongs to: the one its
    /// last place was in, the main window without one.
    fn closed_in(&self, panel: &PanelId) -> &str {
        self.closed
            .get(panel)
            .and_then(DormantPlace::window)
            .unwrap_or(MAIN_WINDOW)
    }

    /// This layout with one application window's part taken from `from`,
    /// every other window left as it is here: what a change made to one
    /// window (a place switched in it) puts in.
    ///
    /// The part of [`MAIN_WINDOW`] is its areas, its detached windows,
    /// its floating groups and what goes with them (folded and overlaid
    /// areas, flyouts, docked groups); another window's part is its own
    /// areas. A panel this layout shows in another window stays there:
    /// `from` cannot take it, show it or close it. Closed panels follow
    /// the window they were closed in, and instances the window that
    /// holds them.
    ///
    /// ```
    /// use egui_pop_model::ids::PanelId;
    /// use egui_pop_model::layout::{Layout, MAIN_WINDOW};
    /// use egui_pop_model::panels::Area;
    ///
    /// let [tree, log] = [PanelId::from_static("app.tree"), PanelId::from_static("app.log")];
    /// // Shown: the log docked in a second window.
    /// let mut shown = Layout::default();
    /// shown.place(&tree, Area::StartSide);
    /// shown.place_in_window(&log, "activity", Area::Bottom);
    /// // A place's layout for the main window, which had the log there.
    /// let mut place = Layout::default();
    /// place.place(&tree, Area::EndSide);
    /// place.place(&log, Area::Bottom);
    /// let merged = shown.with_window_from(&place, MAIN_WINDOW);
    /// assert_eq!(merged.area_of(&tree), Some(Area::EndSide));
    /// assert_eq!(merged.window_place(&log), Some(("activity", Area::Bottom)));
    /// assert_eq!(merged.area_of(&log), None);
    /// ```
    pub fn with_window_from(&self, from: &Layout, window: &str) -> Layout {
        let elsewhere: BTreeSet<PanelId> = {
            let here: BTreeSet<&PanelId> = self.panels_in_window(window).into_iter().collect();
            self.placed()
                .into_iter()
                .filter(|p| !here.contains(p))
                .cloned()
                .collect()
        };
        let mut out = self.clone();
        if window == MAIN_WINDOW {
            // The main window's part alone, cut of what other windows show.
            let mut part = Layout {
                areas: from.areas.clone(),
                auxiliary: from.auxiliary.clone(),
                folded: from.folded.clone(),
                over: from.over.clone(),
                flyouts: from.flyouts.clone(),
                floating: from.floating.clone(),
                docked_groups: from.docked_groups.clone(),
                ..Layout::default()
            };
            for p in &elsewhere {
                part.remove(p);
                part.flyouts.remove(p);
                for g in &mut part.docked_groups {
                    g.take(p);
                }
            }
            part.docked_groups.retain(|g| g.panels().count() > 1);
            out.areas = part.areas;
            out.auxiliary = part.auxiliary;
            out.folded = part.folded;
            out.over = part.over;
            out.flyouts = part.flyouts;
            out.floating = part.floating;
            out.docked_groups = part.docked_groups;
        } else {
            let taken = from.window_areas(window).cloned().and_then(|w| {
                let mut part = Layout {
                    windows: vec![w],
                    ..Layout::default()
                };
                for p in &elsewhere {
                    part.remove(p);
                }
                part.windows.pop()
            });
            let at = out.windows.iter().position(|w| w.window == window);
            match (at, taken) {
                (Some(at), Some(w)) => out.windows[at] = w,
                (Some(at), None) => {
                    out.windows.remove(at);
                }
                (None, Some(w)) => out.windows.push(w),
                (None, None) => {}
            }
        }
        // Closed panels: those of the other windows as they are here, the
        // window's own as `from` has them; never one shown.
        let shown: BTreeSet<PanelId> = out.placed().into_iter().cloned().collect();
        let mut hidden: Vec<PanelId> = Vec::new();
        let mut closed: BTreeMap<PanelId, DormantPlace> = BTreeMap::new();
        let kept = self.hidden.iter().filter(|p| self.closed_in(p) != window);
        let taken = from.hidden.iter().filter(|p| from.closed_in(p) == window);
        for (p, layout) in kept.map(|p| (p, self)).chain(taken.map(|p| (p, from))) {
            if shown.contains(p) || hidden.contains(p) {
                continue;
            }
            hidden.push(p.clone());
            if let Some(place) = layout.closed.get(p) {
                closed.insert(p.clone(), place.clone());
            }
        }
        out.hidden = hidden;
        out.closed = closed;
        // Instances: those another window holds (or closed there) as they
        // are here, the others as `from` has them.
        let mut instances: Vec<PanelInstance> = self
            .instances
            .iter()
            .filter(|i| {
                elsewhere.contains(&i.id)
                    || (self.hidden.contains(&i.id) && self.closed_in(&i.id) != window)
            })
            .cloned()
            .collect();
        for i in &from.instances {
            if !instances.iter().any(|k| k.id == i.id) {
                instances.push(i.clone());
            }
        }
        out.instances = instances;
        out
    }

    /// Docks a panel in an area of an application window other than the
    /// main one (taken out of where it was, opened if closed), as the
    /// shown tab of the area's first tabs.
    pub fn place_in_window(&mut self, panel: &PanelId, window: &str, area: Area) {
        self.remove(panel);
        self.hidden.retain(|h| h != panel);
        let at = match self.windows.iter().position(|w| w.window == window) {
            Some(at) => at,
            None => {
                self.windows.push(WindowAreas {
                    window: window.to_string(),
                    areas: Vec::new(),
                    folded: Vec::new(),
                });
                self.windows.len() - 1
            }
        };
        let areas = &mut self.windows[at].areas;
        match areas.iter_mut().find(|(a, _)| *a == area) {
            Some((_, node)) => {
                node.push(panel.clone());
                node.activate(panel);
            }
            None => {
                areas.push((area, Node::tab(panel.clone())));
                areas.sort_by_key(|(a, _)| *a);
            }
        }
    }

    /// Sets an application window's areas as drawn (its tabs reordered,
    /// split, moved between its areas); empty areas are dropped, and the
    /// window with them when it has none left.
    pub fn set_window_areas(&mut self, window: &str, areas: Vec<(Area, Node)>) {
        let folded = self
            .window_areas(window)
            .map(|w| w.folded.clone())
            .unwrap_or_default();
        self.windows.retain(|w| w.window != window);
        if !areas.is_empty() {
            self.windows.push(WindowAreas {
                window: window.to_string(),
                areas,
                folded,
            });
            self.windows.sort_by(|a, b| a.window.cmp(&b.window));
        }
    }

    /// The window a detached panel is in, if it is detached (alone or
    /// as one of its tabs).
    pub fn window_of(&self, panel: &PanelId) -> Option<&Auxiliary> {
        self.auxiliary.iter().find(|a| a.holds(panel))
    }

    /// Moves a panel into the window holding `window` (a panel of it), as
    /// its last tab, shown; taken out of where it was, opened if closed.
    /// A panel in that window already is only shown.
    pub fn join_window(&mut self, panel: &PanelId, window: &PanelId) -> Result<(), String> {
        if !self.auxiliary.iter().any(|a| a.holds(window)) {
            return Err(format!("`{window}` is in no window"));
        }
        if self.window_of(panel).is_some_and(|a| a.holds(window)) {
            if let Some(a) = self.auxiliary.iter_mut().find(|a| a.holds(panel)) {
                a.show(panel);
            }
            return Ok(());
        }
        self.remove(panel);
        self.hidden.retain(|h| h != panel);
        // `window` may have named the window `panel` left: still there,
        // as `remove` keeps a window's other panels.
        let a = (self.auxiliary.iter_mut())
            .find(|a| a.holds(window))
            .ok_or_else(|| format!("`{window}` is in no window"))?;
        a.join(panel.clone());
        Ok(())
    }

    /// The tab group holding a docked or detached panel: its panels in
    /// order and the index of the shown one (an area's tabs holding it,
    /// or its window's tabs).
    ///
    /// ```
    /// use egui_pop_model::ids::PanelId;
    /// use egui_pop_model::layout::{Layout, Node};
    /// use egui_pop_model::panels::Area;
    ///
    /// let [a, b] = [PanelId::from_static("app.a"), PanelId::from_static("app.b")];
    /// let mut layout = Layout::default();
    /// layout.areas.push((Area::Bottom, Node::Tabs { panels: vec![a.clone(), b.clone()], active: 1 }));
    /// assert_eq!(layout.group_of(&a), Some((vec![a, b], 1)));
    /// ```
    pub fn group_of(&self, panel: &PanelId) -> Option<(Vec<PanelId>, usize)> {
        if let Some(a) = self.window_of(panel) {
            let shown = a.shown.min(a.tabs.len());
            return Some((a.panels().cloned().collect(), shown));
        }
        fn find(n: &Node, panel: &PanelId) -> Option<(Vec<PanelId>, usize)> {
            match n {
                Node::Tabs { panels, active } => panels
                    .contains(panel)
                    .then(|| (panels.clone(), (*active).min(panels.len() - 1))),
                Node::Split { a, b, .. } => find(a, panel).or_else(|| find(b, panel)),
                Node::Grid { children, .. } => children.iter().find_map(|c| find(c, panel)),
            }
        }
        self.areas.iter().find_map(|(_, n)| find(n, panel))
    }

    /// Moves the tab group holding `panel` ([`Layout::group_of`]) into
    /// the window holding `window`, after its tabs, in order; the group's
    /// shown panel is shown there. A group already in that window stays.
    pub fn join_window_group(&mut self, panel: &PanelId, window: &PanelId) -> Result<(), String> {
        let (panels, shown) = self
            .group_of(panel)
            .ok_or_else(|| format!("`{panel}` is in no tab group"))?;
        for p in &panels {
            self.join_window(p, window)?;
        }
        if let Some(a) = self.auxiliary.iter_mut().find(|a| a.holds(window)) {
            a.show(&panels[shown]);
        }
        Ok(())
    }

    /// Moves the tab group holding `panel` ([`Layout::group_of`]) into a
    /// window of its own at `rect` on `screen`, in order, its shown panel
    /// shown. A group that is a window already stays.
    pub fn detach_group(
        &mut self,
        panel: &PanelId,
        screen: &str,
        rect: [f32; 4],
    ) -> Result<(), String> {
        if self.window_of(panel).is_some() {
            return Ok(());
        }
        let (panels, shown) = self
            .group_of(panel)
            .ok_or_else(|| format!("`{panel}` is in no tab group"))?;
        for p in &panels {
            self.remove(p);
            self.hidden.retain(|h| h != p);
        }
        let mut a = Auxiliary::window(panels[0].clone(), screen, rect);
        a.tabs = panels[1..].to_vec();
        a.shown = shown;
        self.auxiliary.push(a);
        Ok(())
    }

    /// Floats the docked tab group holding `panel` ([`Layout::group_of`])
    /// over the interface at `pos`, whole: one floating group of tabs, in
    /// order, its shown tab shown. The panels floated.
    ///
    /// ```
    /// use egui_pop_model::ids::PanelId;
    /// use egui_pop_model::layout::{Arrangement, Layout, Node};
    /// use egui_pop_model::panels::Area;
    ///
    /// let [a, b] = [PanelId::from_static("app.a"), PanelId::from_static("app.b")];
    /// let mut layout = Layout::default();
    /// layout.areas.push((Area::Bottom, Node::Tabs { panels: vec![a.clone(), b.clone()], active: 1 }));
    /// assert_eq!(layout.float_tabs(&a, [8.0, 8.0]).unwrap(), [a.clone(), b.clone()]);
    /// let g = layout.floating_of(&a).unwrap();
    /// assert_eq!(g.arrangement, Arrangement::Tabs);
    /// assert_eq!(g.shown(), &b);
    /// assert_eq!(layout.area_of(&a), None);
    /// ```
    pub fn float_tabs(&mut self, panel: &PanelId, pos: [f32; 2]) -> Result<Vec<PanelId>, String> {
        if self.area_of(panel).is_none() {
            return Err(format!("`{panel}` is not docked"));
        }
        let (panels, shown) = self
            .group_of(panel)
            .ok_or_else(|| format!("`{panel}` is in no tab group"))?;
        for p in &panels {
            self.remove(p);
            self.hidden.retain(|h| h != p);
        }
        self.docked_groups
            .retain(|g| !panels.iter().any(|p| g.holds(p)));
        let mut group = FloatingGroup::lone(panels[0].clone(), pos);
        group.members = panels.iter().cloned().map(Member::palette).collect();
        if panels.len() > 1 {
            group.arrangement = Arrangement::Tabs;
        }
        group.active = shown;
        group.tidy();
        self.floating.push(group);
        Ok(panels)
    }

    /// The group a floating panel floats in, if it floats.
    pub fn floating_of(&self, panel: &PanelId) -> Option<&FloatingGroup> {
        self.floating.iter().find(|g| g.holds(panel))
    }

    /// The group a floating panel floats in, to change it.
    pub fn floating_mut(&mut self, panel: &PanelId) -> Option<&mut FloatingGroup> {
        self.floating.iter_mut().find(|g| g.holds(panel))
    }

    /// Floats a panel over the interface at `pos` (taken out of where it
    /// was, opened if it was closed); a panel floating already moves
    /// there with its group, keeping its state. A panel docked with the
    /// group it was docked in whole ([`Layout::dock_group`]) floats with
    /// the members still docked beside it: the group comes back.
    pub fn float(&mut self, panel: &PanelId, pos: [f32; 2]) {
        if let Some(g) = self.floating_mut(panel) {
            g.pos = pos;
            return;
        }
        let area = self.area_of(panel);
        let mut group = FloatingGroup::lone(panel.clone(), pos);
        if let Some(i) = self.docked_groups.iter().position(|g| g.holds(panel)) {
            let mut was = self.docked_groups.remove(i);
            was.retain_panels(|p| p == panel || (area.is_some() && self.area_of(p) == area));
            if was.panels().count() > 1 {
                was.show(panel);
                was.pos = pos;
                was.anchor = Anchor::default();
                group = was;
                group.tidy();
            }
        }
        for p in group.panels() {
            self.remove(p);
            self.hidden.retain(|h| h != p);
        }
        self.floating.push(group);
    }

    /// Moves floating panels into the group of another floating panel,
    /// `into`, and says where:
    ///
    /// - [`Join::Above`] or [`Join::Below`] it: the group is then a stack.
    ///   Beside a group of tabs, the tabs stay tabs, as one member of the
    ///   stack (a nested tab group).
    /// - [`Join::Tab`]: as tabs of it, the first of them shown. In a group
    ///   of tabs or with a palette alone, the group turns to tabs; on a
    ///   member of a stack, that member alone becomes a tab group.
    ///
    /// A nested tab group whose tabs all move keeps them, unless it joins
    /// as tabs; each moved member keeps whether it is rolled up; groups
    /// left empty go.
    pub fn group(&mut self, panels: &[PanelId], into: &PanelId, at: Join) -> Result<(), String> {
        if panels.is_empty() {
            return Err("no panel to group".into());
        }
        if panels.contains(into) {
            return Err(format!("`{into}` cannot join its own group"));
        }
        for p in panels {
            if self.floating_of(p).is_none() {
                return Err(format!("`{p}` does not float"));
            }
        }
        if self.floating_of(into).is_none() {
            return Err(format!("`{into}` does not float"));
        }
        let mut moving: Vec<Member> = Vec::new();
        // A whole group of tabs moving: one tab group, its tabs kept.
        while let Some(i) = self.floating.iter().position(|g| {
            g.arrangement == Arrangement::Tabs
                && !g.holds(into)
                && g.panels().all(|p| panels.contains(p))
        }) {
            let g = self.floating.remove(i);
            let rolled = g.members.get(g.active).is_some_and(|m| m.rolled);
            let list = g.panels().cloned().collect();
            moving.push(Member::from_list(list, g.active, rolled));
        }
        for p in panels {
            if moving.iter().any(|m| m.holds(p)) {
                continue;
            }
            let Some(g) = self.floating_mut(p) else {
                continue;
            };
            let whole = g
                .member(p)
                .is_some_and(|m| m.is_tabs() && m.panels().all(|q| panels.contains(q)));
            let m = if whole { g.take_member(p) } else { g.take(p) };
            moving.extend(m);
        }
        self.floating.retain(|g| !g.members.is_empty());
        let g = self.floating_mut(into).expect("checked above");
        let mut i = g.members.iter().position(|m| m.holds(into)).unwrap_or(0);
        match at {
            Join::Above | Join::Below => {
                if g.arrangement == Arrangement::Tabs {
                    // Beside tabs: they stay tabs, one member of the stack.
                    let rolled = g.members.get(g.active).is_some_and(|m| m.rolled);
                    let list = g.members.iter().map(|m| m.panel.clone()).collect();
                    g.members = vec![Member::from_list(list, g.active, rolled)];
                    g.arrangement = Arrangement::Stack;
                    g.active = 0;
                    i = 0;
                }
                let first = if at == Join::Above { i } else { i + 1 };
                for (k, m) in moving.into_iter().enumerate() {
                    g.members.insert(first + k, m);
                }
            }
            Join::Tab if g.arrangement == Arrangement::Stack && g.members.len() > 1 => {
                // On a member of a stack: that member holds the tabs.
                let m = &mut g.members[i];
                let mut list = m.list();
                let at = list.iter().position(|p| p == into).unwrap_or(0) + 1;
                let new: Vec<PanelId> = moving.iter().flat_map(|m| m.list()).collect();
                list.splice(at..at, new);
                *m = Member::from_list(list, at, m.rolled);
            }
            Join::Tab => {
                let first = i + 1;
                let flat: Vec<Member> = moving.into_iter().flat_map(Member::split).collect();
                for (k, m) in flat.into_iter().enumerate() {
                    g.members.insert(first + k, m);
                }
                g.arrangement = Arrangement::Tabs;
                g.active = first;
            }
        }
        g.tidy();
        Ok(())
    }

    /// Takes a floating panel out of its group, alone at `pos` (it keeps
    /// whether it is rolled up); out of a nested tab group, the group's
    /// other tabs stay.
    pub fn ungroup(&mut self, panel: &PanelId, pos: [f32; 2]) -> Result<(), String> {
        let g = self
            .floating_mut(panel)
            .ok_or_else(|| format!("`{panel}` does not float"))?;
        if g.is_lone() {
            return Err(format!("`{panel}` is not in a group"));
        }
        let m = g.take(panel).expect("held");
        let mut lone = FloatingGroup::lone(m.panel, pos);
        lone.members[0].rolled = m.rolled;
        self.floating.push(lone);
        Ok(())
    }

    /// Takes the tab group a floating panel is a tab of, nested in a
    /// stack, out of the stack whole: a group of tabs at `pos`. A palette
    /// that is not in a nested tab group comes out alone, as
    /// [`Layout::ungroup`] takes it.
    pub fn ungroup_tabs(&mut self, panel: &PanelId, pos: [f32; 2]) -> Result<(), String> {
        let g = self
            .floating_mut(panel)
            .ok_or_else(|| format!("`{panel}` does not float"))?;
        if !g.member(panel).is_some_and(Member::is_tabs) || g.members.len() < 2 {
            return self.ungroup(panel, pos);
        }
        let m = g.take_member(panel).expect("held");
        let mut tabs = FloatingGroup::lone(m.panel.clone(), pos);
        tabs.members = vec![m];
        tabs.tidy();
        self.floating.push(tabs);
        Ok(())
    }

    /// Docks every member of a floating panel's group in an area, as
    /// tabs, the group's shown member shown; the group is kept
    /// ([`Layout::docked_groups`]) so that floating one of them out
    /// again gives it back. The panels docked.
    pub fn dock_group(&mut self, panel: &PanelId, area: Area) -> Vec<PanelId> {
        let Some(i) = self.floating.iter().position(|g| g.holds(panel)) else {
            self.place(panel, area);
            return vec![panel.clone()];
        };
        let group = self.floating.remove(i);
        let panels: Vec<PanelId> = group.panels().cloned().collect();
        for p in &panels {
            self.place(p, area);
        }
        self.activate(group.shown());
        self.docked_groups
            .retain(|g| !panels.iter().any(|p| g.holds(p)));
        if !group.is_lone() {
            self.docked_groups.push(group);
        }
        panels
    }

    /// The area a panel is docked in, if it is.
    pub fn area_of(&self, panel: &PanelId) -> Option<Area> {
        self.areas
            .iter()
            .find(|(_, n)| n.panels().contains(&panel))
            .map(|(a, _)| *a)
    }

    /// Whether a panel is docked or detached, and not closed.
    pub fn shows(&self, panel: &PanelId) -> bool {
        !self.hidden.contains(panel) && self.placed().contains(&panel)
    }

    /// Takes a panel out of its area, its window or its float (out of
    /// its group, the others staying together; it stays known: not
    /// closed). Whether it was placed.
    pub fn remove(&mut self, panel: &PanelId) -> bool {
        let before = self.placed().len();
        let areas = std::mem::take(&mut self.areas);
        self.areas = areas
            .into_iter()
            .filter_map(|(a, n)| n.retain(&|p: &PanelId| p != panel).map(|n| (a, n)))
            .collect();
        self.auxiliary.retain_mut(|x| x.take(panel));
        for g in &mut self.floating {
            g.take(panel);
        }
        self.floating.retain(|g| !g.members.is_empty());
        for w in &mut self.windows {
            let areas = std::mem::take(&mut w.areas);
            w.areas = areas
                .into_iter()
                .filter_map(|(a, n)| n.retain(&|p: &PanelId| p != panel).map(|n| (a, n)))
                .collect();
        }
        self.windows.retain(|w| !w.areas.is_empty());
        self.placed().len() != before
    }

    /// Docks a panel in an area (taken out of where it was), as the
    /// shown tab of the area's first tabs.
    pub fn place(&mut self, panel: &PanelId, area: Area) {
        self.remove(panel);
        self.hidden.retain(|h| h != panel);
        match self.areas.iter_mut().find(|(a, _)| *a == area) {
            Some((_, node)) => node.push(panel.clone()),
            None => {
                self.areas.push((area, Node::tab(panel.clone())));
                self.areas.sort_by_key(|(a, _)| *a);
            }
        }
    }

    /// Where a docked panel is: its area, the other panels of its tabs
    /// and its index among them (a [`DormantPlace::Docked`]); `None` when
    /// it is not docked.
    ///
    /// ```
    /// use egui_pop_model::ids::PanelId;
    /// use egui_pop_model::layout::{DormantPlace, Layout, Node};
    /// use egui_pop_model::panels::Area;
    ///
    /// let [a, b] = [PanelId::from_static("app.a"), PanelId::from_static("app.b")];
    /// let mut layout = Layout::default();
    /// layout.areas.push((Area::Bottom, Node::Tabs { panels: vec![a.clone(), b.clone()], active: 0 }));
    /// let place = layout.docked_place(&b).unwrap();
    /// assert_eq!(place, DormantPlace::Docked { area: Area::Bottom, beside: vec![a.clone()], index: 1 });
    /// layout.float(&b, [0.0, 0.0]);
    /// layout.dock_at(&b, &place);
    /// assert_eq!(layout.group_of(&b), Some((vec![a, b], 1)));
    /// ```
    pub fn docked_place(&self, panel: &PanelId) -> Option<DormantPlace> {
        self.areas.iter().find_map(|(area, n)| {
            n.tabs_of(panel)
                .map(|(beside, index)| DormantPlace::Docked {
                    area: *area,
                    beside,
                    index,
                })
        })
    }

    /// Where a panel docked in an application window other than the main
    /// one is (a [`DormantPlace::InWindow`]); `None` when it is not there.
    pub fn in_window_place(&self, panel: &PanelId) -> Option<DormantPlace> {
        self.windows.iter().find_map(|w| {
            w.areas.iter().find_map(|(area, n)| {
                n.tabs_of(panel)
                    .map(|(beside, index)| DormantPlace::InWindow {
                        window: w.window.clone(),
                        area: *area,
                        beside,
                        index,
                    })
            })
        })
    }

    /// Docks a panel at a place [`Layout::docked_place`] gave (taken out of
    /// where it is, opened if closed), shown: at its index in the tabs
    /// holding one of the panels it was beside, else in its area's first
    /// tabs. A place that is not [`DormantPlace::Docked`] changes nothing;
    /// whether it was docked.
    pub fn dock_at(&mut self, panel: &PanelId, place: &DormantPlace) -> bool {
        if let DormantPlace::InWindow {
            window,
            area,
            beside,
            index,
        } = place
        {
            self.remove(panel);
            self.hidden.retain(|h| h != panel);
            let beside_one = self
                .windows
                .iter_mut()
                .filter(|w| w.window == *window)
                .flat_map(|w| w.areas.iter_mut())
                .any(|(a, n)| *a == *area && n.insert_beside(panel, beside, *index));
            if !beside_one {
                self.place_in_window(panel, window, *area);
            }
            self.activate(panel);
            return true;
        }
        let DormantPlace::Docked {
            area,
            beside,
            index,
        } = place
        else {
            return false;
        };
        self.remove(panel);
        self.hidden.retain(|h| h != panel);
        let beside_one = self
            .areas
            .iter_mut()
            .any(|(a, n)| *a == *area && n.insert_beside(panel, beside, *index));
        if !beside_one {
            self.place(panel, *area);
        }
        self.activate(panel);
        true
    }

    /// Docks a panel in the tabs holding `into`, after them and shown
    /// (taken out of where it is: floating, detached or docked, opened if
    /// closed). `into` is docked; a panel already there is only shown.
    ///
    /// ```
    /// use egui_pop_model::ids::PanelId;
    /// use egui_pop_model::layout::{Layout, Node};
    /// use egui_pop_model::panels::Area;
    ///
    /// let [a, b] = [PanelId::from_static("app.a"), PanelId::from_static("app.b")];
    /// let mut layout = Layout::default();
    /// layout.areas.push((Area::Bottom, Node::tab(a.clone())));
    /// layout.float(&b, [0.0, 0.0]);
    /// layout.join_tabs(&b, &a).unwrap();
    /// assert_eq!(layout.group_of(&b), Some((vec![a, b], 1)));
    /// ```
    pub fn join_tabs(&mut self, panel: &PanelId, into: &PanelId) -> Result<(), String> {
        if panel == into {
            return Err(format!("`{panel}` cannot join its own tabs"));
        }
        let Some(area) = self.area_of(into) else {
            return Err(format!("`{into}` is not docked"));
        };
        let same = self
            .areas
            .iter()
            .find_map(|(_, n)| n.tabs_of(into))
            .is_some_and(|(others, _)| others.contains(panel));
        if !same {
            self.remove(panel);
            self.hidden.retain(|h| h != panel);
            let into = [into.clone()];
            let inserted = self
                .areas
                .iter_mut()
                .any(|(a, n)| *a == area && n.insert_beside(panel, &into, usize::MAX));
            if !inserted {
                self.place(panel, area);
            }
        }
        self.activate(panel);
        Ok(())
    }

    /// Where a panel is: docked (its area, the tabs beside it and its
    /// index, [`Layout::docked_place`]), detached (its window's screen and
    /// rectangle) or floating (its group's corner); `None` when it is not
    /// placed.
    ///
    /// ```
    /// use egui_pop_model::ids::PanelId;
    /// use egui_pop_model::layout::{DormantPlace, Layout};
    ///
    /// let tools = PanelId::from_static("app.tools");
    /// let mut layout = Layout::default();
    /// layout.float(&tools, [16.0, 24.0]);
    /// assert_eq!(layout.place_of(&tools), Some(DormantPlace::Floating { pos: [16.0, 24.0] }));
    /// ```
    pub fn place_of(&self, panel: &PanelId) -> Option<DormantPlace> {
        if let Some(place) = self.docked_place(panel) {
            return Some(place);
        }
        if let Some(place) = self.in_window_place(panel) {
            return Some(place);
        }
        if let Some(a) = self.window_of(panel) {
            return Some(DormantPlace::Window {
                screen: a.screen.clone(),
                rect: a.rect,
            });
        }
        self.floating_of(panel)
            .map(|g| DormantPlace::Floating { pos: g.pos })
    }

    /// The place a closed panel had when it closed ([`Layout::hide`]):
    /// `None` when it is open, or closed with no place known.
    ///
    /// ```
    /// use egui_pop_model::ids::PanelId;
    /// use egui_pop_model::layout::{DormantPlace, Layout, Node};
    /// use egui_pop_model::panels::Area;
    ///
    /// let [a, b] = [PanelId::from_static("app.a"), PanelId::from_static("app.b")];
    /// let mut layout = Layout::default();
    /// layout.areas.push((Area::Bottom, Node::Tabs { panels: vec![a.clone(), b.clone()], active: 1 }));
    /// layout.hide(&b);
    /// let place = layout.last_place(&b).cloned().unwrap();
    /// assert_eq!(place, DormantPlace::Docked { area: Area::Bottom, beside: vec![a.clone()], index: 1 });
    /// layout.dock_at(&b, &place);
    /// assert_eq!(layout.group_of(&b), Some((vec![a, b], 1)));
    /// ```
    pub fn last_place(&self, panel: &PanelId) -> Option<&DormantPlace> {
        self.hidden
            .contains(panel)
            .then(|| self.closed.get(panel))
            .flatten()
    }

    /// An instance's record ([`Layout::instances`]).
    pub fn instance(&self, id: &PanelId) -> Option<&PanelInstance> {
        self.instances.iter().find(|i| i.id == *id)
    }

    /// An instance's record, made (without payload) when it has none.
    pub fn instance_mut(&mut self, id: &PanelId) -> &mut PanelInstance {
        let at = match self.instances.iter().position(|i| i.id == *id) {
            Some(at) => at,
            None => {
                self.instances.push(PanelInstance::new(id.clone()));
                self.instances.len() - 1
            }
        };
        &mut self.instances[at]
    }

    /// The instances of `kind` this layout knows (open, closed or kept
    /// for a panel no longer declared), the panel declared included when
    /// placed or closed, in number order.
    pub fn instances_of(&self, kind: &PanelId) -> Vec<PanelId> {
        let kind = kind.kind();
        let mut out: Vec<PanelId> = self
            .instances
            .iter()
            .map(|i| &i.id)
            .chain(self.placed())
            .chain(self.hidden.iter())
            .filter(|p| p.kind() == kind)
            .cloned()
            .collect();
        out.sort_by_key(PanelId::instance_number);
        out.dedup();
        out
    }

    /// The id a new instance of `kind` takes: the number after the
    /// highest this layout knows, from 2.
    pub fn next_instance(&self, kind: &PanelId) -> PanelId {
        let n = self
            .instances_of(kind)
            .iter()
            .map(PanelId::instance_number)
            .max()
            .unwrap_or(1)
            .max(1)
            + 1;
        // A kind's id leaves room for `#<n>`: the shared syntax holds.
        kind.instance(n).unwrap_or_else(|_| kind.kind())
    }

    /// Drops an instance (`<kind>#<n>`): out of where it is, its record
    /// and payload gone, not kept closed (closing the panel declared
    /// keeps its place, [`Layout::hide`]). Whether it was known.
    pub fn drop_instance(&mut self, id: &PanelId) -> bool {
        let placed = self.remove(id);
        for g in &mut self.docked_groups {
            g.take(id);
        }
        self.docked_groups.retain(|g| g.panels().count() > 1);
        let hidden = self.hidden.contains(id);
        self.hidden.retain(|h| h != id);
        self.closed.remove(id);
        self.flyouts.remove(id);
        let before = self.instances.len();
        self.instances.retain(|i| i.id != *id);
        placed || hidden || before != self.instances.len()
    }

    /// Closes a panel: out of its area or window, and kept closed, its
    /// place kept for when it opens again ([`Layout::last_place`]).
    pub fn hide(&mut self, panel: &PanelId) {
        if let Some(place) = self.place_of(panel) {
            self.closed.insert(panel.clone(), place);
        }
        self.remove(panel);
        for g in &mut self.docked_groups {
            g.take(panel);
        }
        self.docked_groups.retain(|g| g.panels().count() > 1);
        if !self.hidden.contains(panel) {
            self.hidden.push(panel.clone());
        }
    }

    /// Makes a docked panel the shown tab of its tabs; whether it is
    /// docked.
    pub fn activate(&mut self, panel: &PanelId) -> bool {
        self.areas.iter_mut().any(|(_, n)| n.activate(panel))
            || self.auxiliary.iter_mut().any(|a| a.show(panel))
            || self
                .windows
                .iter_mut()
                .flat_map(|w| w.areas.iter_mut())
                .any(|(_, n)| n.activate(panel))
    }

    /// The shown panels of an area, in order (the shown tab of each
    /// tabs node).
    pub fn active_in(&self, area: Area) -> Vec<&PanelId> {
        fn walk<'a>(n: &'a Node, out: &mut Vec<&'a PanelId>) {
            match n {
                Node::Tabs { panels, active } => {
                    if let Some(p) = panels.get(*active) {
                        out.push(p);
                    }
                }
                Node::Split { a, b, .. } => {
                    walk(a, out);
                    walk(b, out);
                }
                Node::Grid { children, .. } => {
                    for c in children {
                        walk(c, out);
                    }
                }
            }
        }
        let mut out = Vec::new();
        for (a, n) in &self.areas {
            if *a == area {
                walk(n, &mut out);
            }
        }
        out
    }

    /// Brings a saved layout in line with today's panels and screens:
    /// panels no longer declared leave it, new ones go to their default
    /// area, so do panels in an area they may no longer be in, a window on
    /// a screen that is gone comes back docked. Says what it changed.
    /// [`Layout::repair_dormant`] also keeps the places of the panels
    /// that leave.
    pub fn repair(self, panels: &Panels, screens: &[&str]) -> (Layout, Vec<String>) {
        let (layout, notes) = self.repair_with(None, panels, screens);
        (layout.layout, notes)
    }

    /// [`Layout::repair`], keeping the places of panels no longer declared
    /// (ADR 0028): `dormant`, the places kept so far, comes back with
    /// those of the panels leaving now; a panel declared again goes back
    /// to its place (docked at its index beside the same tabs, detached,
    /// floating, or closed) instead of to its default area.
    pub fn repair_dormant(
        self,
        dormant: Vec<Dormant>,
        panels: &Panels,
        screens: &[&str],
    ) -> (SavedLayout, Vec<String>) {
        self.repair_with(Some(dormant), panels, screens)
    }

    /// The repair, keeping places when given the places kept so far.
    fn repair_with(
        self,
        kept: Option<Vec<Dormant>>,
        panels: &Panels,
        screens: &[&str],
    ) -> (SavedLayout, Vec<String>) {
        let mut notes = Vec::new();
        let known = |id: &PanelId| panels.get(id.as_str()).is_some();
        let keeping = kept.is_some();
        // Places kept: those of panels declared again come back below.
        let (mut back, mut dormant): (Vec<Dormant>, Vec<Dormant>) = kept
            .unwrap_or_default()
            .into_iter()
            .partition(|d| known(&d.panel));
        let keep_dormant = |dormant: &mut Vec<Dormant>,
                            notes: &mut Vec<String>,
                            panel: &PanelId,
                            place: DormantPlace| {
            if keeping {
                keep_place(dormant, notes, panel, place);
            } else {
                notes.push(format!("panel `{panel}` no longer exists"));
            }
        };
        let mut auxiliary = Vec::new();
        let mut redock = Vec::new();
        for mut a in self.auxiliary {
            let place = DormantPlace::Window {
                screen: a.screen.clone(),
                rect: a.rect,
            };
            for p in a.panels().filter(|p| !known(p)) {
                keep_dormant(&mut dormant, &mut notes, p, place.clone());
            }
            let gone: Vec<PanelId> = a.panels().filter(|p| !known(p)).cloned().collect();
            if gone.len() == a.panels().count() {
                continue;
            }
            for p in &gone {
                a.take(p);
            }
            if !screens.contains(&a.screen.as_str()) {
                for p in a.panels() {
                    notes.push(format!("screen `{}` is gone: `{p}` docked back", a.screen));
                }
                redock.extend(a.panels().cloned());
            } else {
                auxiliary.push(a);
            }
        }
        let mut floating = Vec::new();
        for mut g in self.floating {
            let mut keep = Vec::new();
            for p in g.panels() {
                match panels.get(p.as_str()) {
                    None => keep_dormant(
                        &mut dormant,
                        &mut notes,
                        p,
                        DormantPlace::Floating { pos: g.pos },
                    ),
                    Some(spec) if !spec.floatable => {
                        notes.push(format!(
                            "`{p}` no longer floats: docked in its default area"
                        ));
                        redock.push(p.clone());
                    }
                    Some(_) => keep.push(p.clone()),
                }
            }
            g.retain_panels(|p| keep.contains(p));
            if !g.members.is_empty() {
                floating.push(g);
            }
        }
        let docked_groups: Vec<FloatingGroup> = self
            .docked_groups
            .into_iter()
            .filter_map(|mut g| {
                g.retain_panels(|p| known(p));
                (g.panels().count() > 1).then_some(g)
            })
            .collect();
        let mut areas: Vec<(Area, Node)> = Vec::new();
        for (area, node) in self.areas {
            for p in node.panels() {
                match panels.get(p.as_str()) {
                    None => {
                        let (beside, index) = node.tabs_of(p).unwrap_or_default();
                        keep_dormant(
                            &mut dormant,
                            &mut notes,
                            p,
                            DormantPlace::Docked {
                                area,
                                beside,
                                index,
                            },
                        );
                    }
                    Some(spec) if !spec.allows(area) => {
                        notes.push(format!(
                            "`{p}` cannot be in {}: moved to its default area",
                            area.name()
                        ));
                        redock.push(p.clone());
                    }
                    Some(_) => {}
                }
            }
            let allowed = |id: &PanelId| panels.get(id.as_str()).is_some_and(|s| s.allows(area));
            if let Some(n) = node.retain(&allowed) {
                areas.push((area, n));
            }
        }
        // Each application window's areas, as the main window's: panels
        // no longer declared leave them (their place kept), panels their
        // rules keep out of an area go to their default one.
        let mut windows = Vec::new();
        for w in self.windows {
            let mut kept_areas = Vec::new();
            for (area, node) in w.areas {
                for p in node.panels() {
                    match panels.get(p.as_str()) {
                        None => {
                            let (beside, index) = node.tabs_of(p).unwrap_or_default();
                            keep_dormant(
                                &mut dormant,
                                &mut notes,
                                p,
                                DormantPlace::InWindow {
                                    window: w.window.clone(),
                                    area,
                                    beside,
                                    index,
                                },
                            );
                        }
                        Some(spec) if !spec.allows(area) => {
                            notes.push(format!(
                                "`{p}` cannot be in {} of window `{}`: moved to its default area",
                                area.name(),
                                w.window
                            ));
                            redock.push(p.clone());
                        }
                        Some(_) => {}
                    }
                }
                let allowed =
                    |id: &PanelId| panels.get(id.as_str()).is_some_and(|s| s.allows(area));
                if let Some(n) = node.retain(&allowed) {
                    kept_areas.push((area, n));
                }
            }
            if !kept_areas.is_empty() {
                windows.push(WindowAreas {
                    window: w.window,
                    areas: kept_areas,
                    folded: w.folded,
                });
            }
        }
        for h in self.hidden.iter().filter(|h| !known(h)) {
            keep_dormant(&mut dormant, &mut notes, h, DormantPlace::Hidden);
        }
        let hidden: Vec<PanelId> = self.hidden.into_iter().filter(|h| known(h)).collect();
        let mut layout = Layout {
            areas,
            auxiliary,
            hidden: hidden.clone(),
            // The centre never folds.
            folded: self
                .folded
                .into_iter()
                .filter(|a| *a != Area::Center)
                .collect(),
            flyouts: self
                .flyouts
                .into_iter()
                .filter(|(p, w)| known(p) && w.is_finite() && *w > 0.0)
                .collect(),
            over: self
                .over
                .into_iter()
                .filter(|a| matches!(a, Area::StartSide | Area::EndSide))
                .collect(),
            floating,
            docked_groups,
            // The places of panels still closed and declared.
            closed: self
                .closed
                .into_iter()
                .filter(|(p, _)| hidden.contains(p))
                .collect(),
            // An instance stays while it is declared, and while its kind
            // is not (its place kept with the dormant ones); a kind
            // declared again with one instance drops the others.
            instances: self
                .instances
                .into_iter()
                .filter(|i| known(&i.id) || !known(&i.id.kind()))
                .collect(),
            windows,
        };
        let placed: Vec<PanelId> = layout.placed().into_iter().cloned().collect();
        for p in panels.all() {
            if placed.contains(&p.id) || hidden.contains(&p.id) {
                continue;
            }
            // Declared again: back in the place it had.
            let mut area = p.area;
            if let Some(i) = back.iter().position(|d| d.panel == p.id) {
                let came_back = || format!("panel `{}` is back in its place", p.id);
                match back.remove(i).place {
                    DormantPlace::Hidden => {
                        notes.push(came_back());
                        layout.hidden.push(p.id.clone());
                        continue;
                    }
                    DormantPlace::InWindow {
                        window,
                        area: was,
                        beside,
                        index,
                    } if p.allows(was) => {
                        notes.push(came_back());
                        layout.dock_at(
                            &p.id,
                            &DormantPlace::InWindow {
                                window,
                                area: was,
                                beside,
                                index,
                            },
                        );
                        continue;
                    }
                    DormantPlace::Floating { pos } if p.floatable => {
                        notes.push(came_back());
                        layout.float(&p.id, pos);
                        continue;
                    }
                    DormantPlace::Window { screen, rect } if screens.contains(&screen.as_str()) => {
                        notes.push(came_back());
                        layout
                            .auxiliary
                            .push(Auxiliary::window(p.id.clone(), &screen, rect));
                        continue;
                    }
                    DormantPlace::Docked {
                        area: was,
                        beside,
                        index,
                    } if p.allows(was) => {
                        notes.push(came_back());
                        let beside_one = layout
                            .areas
                            .iter_mut()
                            .any(|(a, n)| *a == was && n.insert_beside(&p.id, &beside, index));
                        if beside_one {
                            continue;
                        }
                        area = was;
                    }
                    _ => notes.push(format!(
                        "panel `{}` cannot go back to its place: placed in its default area",
                        p.id
                    )),
                }
                // Not new: docked, open, as it was.
                redock.push(p.id.clone());
            }
            if !p.open && !redock.contains(&p.id) {
                layout.hidden.push(p.id.clone());
                continue;
            }
            if !redock.contains(&p.id) {
                if p.palette {
                    notes.push(format!("new palette `{}` floats", p.id));
                    let pos = FloatingGroup::cascade(layout.floating.len());
                    layout.float(&p.id, pos);
                    continue;
                }
                notes.push(format!("new panel `{}` placed in its default area", p.id));
            }
            match layout.areas.iter_mut().find(|(a, _)| *a == area) {
                Some((_, Node::Tabs { panels, .. })) => panels.push(p.id.clone()),
                Some((_, node)) => {
                    let old = std::mem::replace(node, Node::tab(p.id.clone()));
                    *node = Node::Split {
                        vertical: false,
                        ratio: 0.7,
                        a: Box::new(old),
                        b: Box::new(Node::tab(p.id.clone())),
                    };
                }
                None => layout.areas.push((area, Node::tab(p.id.clone()))),
            }
        }
        layout.areas.sort_by_key(|(a, _)| *a);
        (SavedLayout { layout, dormant }, notes)
    }

    /// The document's text.
    pub fn to_json(&self) -> String {
        schema().save(self).expect("layouts serialize")
    }

    /// Reads a layout document of any known version.
    pub fn from_json(text: &str) -> Result<Layout, String> {
        schema()
            .load(text)
            .map(|l| l.value)
            .map_err(|e| format!("layout: {e}"))
    }
}
