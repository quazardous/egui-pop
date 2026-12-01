//! A live tree over a source the application implements.
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! - **Lazy, asynchronous**: a branch's children are asked for the
//!   first time it is expanded ([`TreeSource::load`]); the source
//!   answers now or later, from any thread, through the [`Sink`] it is
//!   given. Meanwhile the branch shows a loading row; a failure shows
//!   the reason and a retry button.
//! - **Live**: the application inserts, removes, moves, renames or
//!   reloads nodes at any time through a [`TreeHandle`]; the selection
//!   and the expansion are keyed by node, so they survive.
//! - **Selection** (single or multiple), **keyboard** (arrows,
//!   Page Up/Down, Home/End, Left/Right to close, open or move to the
//!   parent, Space, Ctrl+A, Enter, F2, type-ahead), **drag and drop**
//!   (before, after or inside a node), **rename in place**.
//! - **Rows** are [list items](crate::item): an icon
//!   ([`TreeView::icon`]), weak text on the right ([`TreeView::trailing`]),
//!   action buttons shown on hover ([`TreeView::actions`]), indent guides
//!   ([`TreeView::guides`]) and widgets of the application's at their
//!   right end ([`TreeView::row_widgets`]) that act on their row without
//!   selecting it, and a context menu for the row clicked
//!   ([`TreeView::context_menu`], [`TreeView::context_ui`]).
//! - **Virtualised**: rows are flattened once per change and only the
//!   rows in view are built, so 100 000 nodes cost a screenful.
//! - Each moment is a step (`tree.load`, `tree.expand`, `tree.select`,
//!   `tree.drop`, `tree.rename`, `tree.activate`, `tree.context`, see
//!   [`crate::steps`]) and a [`Signal`] in the output.
//!
//! ```
//! use egui_pop_views::tree::{Node, Sink, TreeSource, TreeState, TreeView};
//!
//! /// Folders named by their path, two levels deep.
//! struct Folders;
//!
//! impl TreeSource<String> for Folders {
//!     fn load(&self, parent: Option<&String>, sink: Sink<String>) {
//!         // A real source answers from a thread.
//!         let base = parent.cloned().unwrap_or_default();
//!         let depth = base.matches('/').count();
//!         sink.deliver(
//!             (0..3)
//!                 .map(|i| {
//!                     let key = format!("{base}/{i}");
//!                     if depth < 1 { Node::branch(key, format!("Folder {i}")) } else { Node::leaf(key, format!("File {i}")) }
//!                 })
//!                 .collect(),
//!         );
//!     }
//! }
//!
//! fn ui(ui: &mut egui::Ui, state: &mut TreeState<String>) {
//!     let out = TreeView::new("folders").label("Folders").show(ui, state, &Folders);
//!     for signal in out.signals {
//!         // Apply drops and renames to the application's data...
//!         let _ = signal;
//!     }
//! }
//! ```

pub mod filter;
pub mod model;

use std::sync::{Arc, Mutex};

use crate::app_link::AppHandle;
use crate::app_link::Outcome;
use crate::shared::SelectionService;
use egui::{
    Context, Id, Modifiers, Rect, Response, Role, TextEdit, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};
#[cfg(feature = "api")]
use egui_pop_api::menus;
use egui_pop_core::icon::Source;
use egui_pop_core::kit::{KitCx, Part, State, Tone};
use egui_pop_core::strings::{self, tr, tr_args};
use egui_pop_core::theme::Tokens;
use egui_pop_model::ids::{MenuId, StepId};
use egui_pop_model::selection::SelectionItem;
use serde_json::{Value as Json, json};

pub use filter::{FilterField, Query};
pub use model::{Children, Edit, Model, Node, Position, Row};

use crate::item::{self, Disclosure, ItemAction};
use crate::nav::{self, Nav, TypeAhead};
use crate::rows::{self, Scroll};
use crate::select::{Key, Mode, Proposal, Selection};
use crate::shared;
use crate::steps::{
    self, TREE_ACTION, TREE_ACTIVATE, TREE_CONTEXT, TREE_DROP, TREE_EXPAND, TREE_LOAD, TREE_RENAME,
    TREE_SELECT,
};
use crate::strings as s;

/// What the application implements: a branch's children, on demand.
pub trait TreeSource<K: Key> {
    /// Asks for the children of `parent` (`None`: the roots). Answer
    /// through `sink` now or later, from any thread. Not called again
    /// for that branch until it is reloaded.
    fn load(&self, parent: Option<&K>, sink: Sink<K>);

    /// Whether `keys` may be dropped `position` of `target`: `Err` with
    /// the reason refuses it. Asked while dragging (a refused target is
    /// marked so) and by `tree.drop`'s default, after the step's hooks;
    /// the view's own veto ([`TreeView::can_drop`]) is asked too. By
    /// default every drop is allowed.
    fn can_drop(&self, keys: &[K], target: &K, position: Position) -> Result<(), String> {
        let _ = (keys, target, position);
        Ok(())
    }

    /// What the filter searches for a node ([`TreeState::set_filter`]):
    /// by default its plain name ([`Node::name`]). Add words the label
    /// does not show (a description, tags, a path) after the name; the
    /// row highlights what matches in its label only.
    fn match_text(&self, node: &Node<K>) -> String {
        node.name().to_string()
    }

    /// A node's item in the application-wide selection
    /// ([`TreeView::shared`]): by default its key's
    /// ([`SelectionItem::from_key`]). Give the id other widgets showing
    /// the same thing use.
    fn item(&self, key: &K) -> SelectionItem {
        SelectionItem::from_key(key)
    }
}

/// How many edits wait at most for a tree's next pass. A tree its host
/// no longer draws (a tab behind another) still receives its source's
/// and the application's edits; past this many, they are dropped and
/// the tree loads every branch again at its next pass
/// ([`TreeState::dropped`] counts them, and a `tree.overflowed` event
/// says so on the journal when the view has the application).
pub const EDITS_WAITING: usize = 4096;

struct Inbox<K> {
    edits: Vec<Edit<K>>,
    ctx: Option<Context>,
    /// Edits were dropped: every branch is loaded again.
    overflowed: bool,
    /// Edits dropped since the tree was made.
    dropped: u64,
}

/// The application's hand on a tree's view: edits from any thread,
/// applied at the next pass (which they wake).
pub struct TreeHandle<K> {
    inbox: Arc<Mutex<Inbox<K>>>,
}

impl<K> Clone for TreeHandle<K> {
    fn clone(&self) -> Self {
        Self {
            inbox: self.inbox.clone(),
        }
    }
}

impl<K> std::fmt::Debug for TreeHandle<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TreeHandle")
    }
}

impl<K> TreeHandle<K> {
    fn push(&self, edit: Edit<K>) {
        let mut inbox = self.inbox.lock().unwrap_or_else(|e| e.into_inner());
        if inbox.edits.len() >= EDITS_WAITING {
            // Not drawn for long: the waiting edits and this one give way
            // to loading everything again.
            inbox.dropped += inbox.edits.len() as u64 + 1;
            inbox.edits = Vec::new();
            inbox.overflowed = true;
        } else {
            inbox.edits.push(edit);
        }
        if let Some(ctx) = &inbox.ctx {
            ctx.request_repaint();
        }
    }

    /// A node under `parent` at `index` (`None`: last). Under a branch
    /// not loaded yet it is left out: it comes with the branch.
    pub fn insert(&self, parent: Option<K>, index: Option<usize>, node: Node<K>) {
        self.push(Edit::Insert {
            parent,
            index,
            node,
        });
    }

    /// A node and what is under it.
    pub fn remove(&self, key: K) {
        self.push(Edit::Remove(key));
    }

    /// A node to another place (a move into itself is refused).
    pub fn move_to(&self, key: K, parent: Option<K>, index: Option<usize>) {
        self.push(Edit::Move { key, parent, index });
    }

    pub fn rename(&self, key: K, label: impl Into<String>) {
        self.push(Edit::Rename {
            key,
            label: label.into(),
        });
    }

    /// A node's label, name and kind.
    pub fn update(&self, node: Node<K>) {
        self.push(Edit::Update(node));
    }

    /// Loads a branch again (`None`: the roots); its children stay on
    /// screen until the new ones come.
    pub fn reload(&self, parent: Option<K>) {
        self.push(Edit::Reload(parent));
    }

    /// Sets a branch's children directly (a source that replaced the
    /// `tree.load` step answers this way).
    pub fn set_children(&self, parent: Option<K>, result: Result<Vec<Node<K>>, String>) {
        self.push(Edit::Children {
            parent,
            ticket: None,
            result,
        });
    }
}

/// Where a source answers one request.
#[derive(Debug)]
pub struct Sink<K> {
    handle: TreeHandle<K>,
    parent: Option<K>,
    ticket: u64,
}

impl<K> Sink<K> {
    /// The branch asked for (`None`: the roots).
    pub fn parent(&self) -> Option<&K> {
        self.parent.as_ref()
    }

    /// The branch's children, in order.
    pub fn deliver(self, children: Vec<Node<K>>) {
        self.answer(Ok(children));
    }

    /// The branch could not be loaded.
    pub fn fail(self, reason: impl Into<String>) {
        self.answer(Err(reason.into()));
    }

    fn answer(self, result: Result<Vec<Node<K>>, String>) {
        self.handle.push(Edit::Children {
            parent: self.parent,
            ticket: Some(self.ticket),
            result,
        });
    }
}

#[derive(Clone, Debug)]
struct Renaming<K> {
    key: K,
    text: String,
    focus: bool,
}

#[derive(Clone, Debug)]
struct Drag<K> {
    keys: Vec<K>,
    /// The drop the pointer points at (refused ones too: their step
    /// says why).
    target: Option<(K, Position)>,
}

/// A tree's state between passes: the cache, the selection, where it is
/// scrolled.
pub struct TreeState<K: Key> {
    model: Model<K>,
    selection: Selection<K>,
    inbox: Arc<Mutex<Inbox<K>>>,
    scroll: Scroll,
    type_ahead: TypeAhead,
    renaming: Option<Renaming<K>>,
    drag: Option<Drag<K>>,
    /// The row last right-clicked, and the node its menu is for.
    context: Option<(K, K)>,
    /// A selection waiting for nodes not loaded yet.
    pending: Option<(Vec<K>, Option<K>)>,
    /// A node to bring into view at the next pass.
    reveal: Option<K>,
    /// The filter as typed, and its words.
    filter: String,
    query: Query,
    /// The query changed since the matches were last computed.
    filter_fresh: bool,
    /// The model's version the matches were computed for.
    filtered_at: Option<u64>,
    /// The filter field drawn with the tree, if any.
    pub(crate) field: Option<Id>,
    /// The field takes the focus at its next draw.
    pub(crate) field_focus: bool,
    /// The tree takes the focus at its next draw.
    pub(crate) focus_tree: bool,
    /// The flattening last reported to agents.
    pub(crate) reported: Option<u64>,
    /// The shared selection's revision and the model's version last
    /// followed.
    seen: Option<(u64, u64)>,
}

impl<K: Key> Default for TreeState<K> {
    fn default() -> Self {
        Self {
            model: Model::default(),
            selection: Selection::default(),
            inbox: Arc::new(Mutex::new(Inbox {
                edits: Vec::new(),
                ctx: None,
                overflowed: false,
                dropped: 0,
            })),
            scroll: Scroll::default(),
            type_ahead: TypeAhead::default(),
            renaming: None,
            drag: None,
            context: None,
            pending: None,
            reveal: None,
            filter: String::new(),
            query: Query::default(),
            filter_fresh: false,
            filtered_at: None,
            field: None,
            field_focus: false,
            focus_tree: false,
            reported: None,
            seen: None,
        }
    }
}

impl<K: Key> std::fmt::Debug for TreeState<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TreeState")
            .field("nodes", &self.model.len())
            .field("rows", &self.model.rows_now().len())
            .field("selection", &self.selection)
            .finish()
    }
}

impl<K: Key> TreeState<K> {
    pub fn new() -> Self {
        Self::default()
    }

    /// The application's hand on the view: edits from any thread.
    pub fn handle(&self) -> TreeHandle<K> {
        TreeHandle {
            inbox: self.inbox.clone(),
        }
    }

    pub fn selection(&self) -> &Selection<K> {
        &self.selection
    }

    /// Sets the selection without running a step (restoring a saved
    /// state, following another view). Nodes the view has not loaded yet
    /// (under a branch not opened, or still loading) are queued: the
    /// selection takes each as it loads, and once all have come the
    /// cursor's row is brought into view. Open their ancestors
    /// ([`TreeState::set_expanded`]) so that they load. The user
    /// selecting, or another call, drops what was queued.
    pub fn set_selection(&mut self, keys: impl IntoIterator<Item = K>, cursor: Option<K>) {
        self.pending = Some((keys.into_iter().collect(), cursor));
        self.settle(false);
    }

    /// The selection queued by [`TreeState::set_selection`] for nodes
    /// not loaded yet.
    pub fn pending_selection(&self) -> Option<(&[K], Option<&K>)> {
        self.pending
            .as_ref()
            .map(|(k, c)| (k.as_slice(), c.as_ref()))
    }

    /// What the view knows: nodes, children, expansion, rows.
    pub fn model(&self) -> &Model<K> {
        &self.model
    }

    /// Opens or closes a branch without running a step (restoring a
    /// saved state).
    pub fn set_expanded(&mut self, key: &K, expanded: bool) {
        self.model.set_expanded(key, expanded);
    }

    /// Starts renaming a node in place, from its plain name
    /// ([`Node::name`]).
    pub fn rename(&mut self, key: &K) {
        if let Some(n) = self.model.node(key) {
            self.renaming = Some(Renaming {
                key: key.clone(),
                text: n.name().to_string(),
                focus: true,
            });
        }
    }

    /// Brings a node's row into view at the next pass, if its row is
    /// there by then (open its ancestors first).
    pub fn reveal(&mut self, key: &K) {
        self.reveal = Some(key.clone());
    }

    /// Filters the tree (empty: no filter), from its next draw: the nodes
    /// matching every word ([the filter](crate::tree::filter) says how) show with their
    /// ancestors, the rest is hidden, and the cursor goes to the first
    /// match when its row hides. A [`FilterField`] types it.
    pub fn set_filter(&mut self, text: impl Into<String>) {
        let text = text.into();
        if text != self.filter {
            self.query = Query::new(&text);
            self.filter = text;
            self.filter_fresh = true;
        }
    }

    /// The filter as typed.
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// While the tree filters: how many nodes match, and how many it has
    /// loaded.
    pub fn filter_count(&self) -> Option<(usize, usize)> {
        self.model.matches().map(|n| (n, self.model.len()))
    }

    /// Computes the matches again when the query or the nodes changed;
    /// returns whether the query did.
    fn refilter(&mut self, source: &dyn TreeSource<K>) -> bool {
        let fresh = std::mem::take(&mut self.filter_fresh);
        if !fresh && self.filtered_at == Some(self.model.version()) {
            return false;
        }
        self.filtered_at = Some(self.model.version());
        let matched = (!self.query.is_empty()).then(|| {
            self.model
                .nodes()
                .filter(|n| self.query.matches(&source.match_text(n)))
                .map(|n| n.key.clone())
                .collect()
        });
        self.model.set_matches(matched, fresh);
        if fresh {
            self.model.rows();
            let cursor = self.selection.cursor().cloned();
            if self.query.is_empty() {
                // Back to the whole tree: where the cursor was.
                self.reveal = cursor;
            } else if cursor.as_ref().and_then(|c| self.row_of(c)).is_none() {
                let first = self
                    .model
                    .rows_now()
                    .iter()
                    .filter_map(Row::key)
                    .find(|k| self.model.is_match(k))
                    .cloned();
                if let Some(k) = &first {
                    self.reveal = Some(k.clone());
                }
                if first.is_some() {
                    self.selection.set_cursor(first);
                }
            }
        }
        fresh
    }

    /// Whether a node is being renamed.
    pub fn renaming(&self) -> Option<&K> {
        self.renaming.as_ref().map(|r| &r.key)
    }

    /// Selects what is known of the queued selection; once all of it
    /// is known, it is no longer queued (and its cursor is brought into
    /// view if `reveal`).
    fn settle(&mut self, reveal: bool) {
        let Some((keys, cursor)) = &self.pending else {
            return;
        };
        let model = &self.model;
        let known: Vec<K> = keys.iter().filter(|k| model.contains(k)).cloned().collect();
        let at = cursor.clone().filter(|c| model.contains(c));
        let complete = known.len() == keys.len() && at.is_some() == cursor.is_some();
        self.selection.set(known, at.clone());
        if complete {
            self.pending = None;
            if reveal {
                self.reveal = at;
            }
        }
    }

    /// Edits dropped since the tree was made: they waited past
    /// [`EDITS_WAITING`] while the tree was not drawn, and every branch
    /// was loaded again instead.
    pub fn dropped(&self) -> u64 {
        self.inbox.lock().unwrap_or_else(|e| e.into_inner()).dropped
    }

    /// Edits waiting for the next pass (at most [`EDITS_WAITING`]).
    pub fn waiting(&self) -> usize {
        self.inbox
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .edits
            .len()
    }

    /// Applies the edits waiting (loading every branch again when edits
    /// were dropped); returns whether there were any.
    fn drain(&mut self) -> bool {
        let (edits, overflowed) = {
            let mut inbox = self.inbox.lock().unwrap_or_else(|e| e.into_inner());
            (
                std::mem::take(&mut inbox.edits),
                std::mem::take(&mut inbox.overflowed),
            )
        };
        if overflowed {
            self.model.reload_all();
        }
        let any = !edits.is_empty() || overflowed;
        let cursor_at = self
            .selection
            .cursor()
            .and_then(|c| self.row_of(c))
            .unwrap_or(0);
        for e in edits {
            self.model.apply(e);
        }
        if any {
            let model = &self.model;
            let had_cursor = self.selection.cursor().is_some();
            self.selection.retain(|k| model.contains(k));
            // Nodes a queued selection waited for may have come.
            let queued = self.pending.is_some();
            self.settle(true);
            if self
                .renaming
                .as_ref()
                .is_some_and(|r| !self.model.contains(&r.key))
            {
                self.renaming = None;
            }
            // The cursor's node went: the cursor stays where it was.
            if had_cursor && !queued && self.selection.cursor().is_none() {
                let rows = self.model.rows();
                let near = (0..rows.len())
                    .map(|d| cursor_at.saturating_sub(d).min(rows.len() - 1))
                    .find_map(|i| rows[i].key().cloned());
                self.selection.set_cursor(near);
            }
        }
        any
    }

    fn row_of(&self, key: &K) -> Option<usize> {
        self.model
            .rows_now()
            .iter()
            .position(|r| r.key() == Some(key))
    }
}

/// What happened in a tree this pass.
#[derive(Clone, Debug, PartialEq)]
pub enum Signal<K> {
    /// A branch's children were asked for (`None`: the roots).
    Load {
        key: Option<K>,
    },
    Expand {
        key: K,
        expanded: bool,
    },
    Select {
        keys: Vec<K>,
        cursor: Option<K>,
    },
    /// Nodes dropped; the view moved them, the application moves them in
    /// its data.
    Drop {
        keys: Vec<K>,
        target: K,
        position: Position,
    },
    /// A node renamed (`from` and `to` are plain names, [`Node::name`]);
    /// the view shows the new name (a node with a name of its own keeps
    /// its label until the application updates it), the application
    /// renames it in its data.
    Rename {
        key: K,
        from: String,
        to: String,
    },
    /// A leaf opened (Enter, double click).
    Activate {
        key: K,
    },
    /// A row's context menu opened (a right click), for that node; the
    /// selection is left as it is.
    Context {
        key: K,
    },
    /// A step was vetoed.
    Vetoed {
        step: StepId,
        reason: String,
    },
}

/// What [`TreeView::show`] returns.
#[derive(Debug)]
pub struct TreeOutput<K> {
    /// The tree as one focusable widget.
    pub response: Response,
    pub signals: Vec<Signal<K>>,
}

enum Action<K> {
    Load(Option<K>),
    Expand(K, bool),
    Select(Proposal<K>),
    Drop(Vec<K>, K, Position),
    Rename(K, String),
    Activate(K),
}

/// What draws a row's icon.
type IconFn<'a, K> = Box<dyn Fn(&Node<K>) -> Option<Source> + 'a>;
/// What allows a drop, or refuses it with the reason.
type Allows<'a, K> = dyn Fn(&[K], &K, Position) -> Result<(), String> + 'a;
/// What refuses a drop at the call site.
type DropFn<'a, K> = Box<Allows<'a, K>>;
/// What adds a row's widgets, or fills its context menu.
type RowFn<'a, K> = Box<dyn FnMut(&mut Ui, &Node<K>) + 'a>;
/// What gives a row's trailing text.
type TrailingFn<'a, K> = Box<dyn Fn(&Node<K>) -> Option<String> + 'a>;
/// What gives a row's action buttons.
type ActionsFn<'a, K> = Box<dyn Fn(&Node<K>) -> Vec<ItemAction> + 'a>;
/// What follows an action clicked on a row.
type OnActionFn<'a, K> = Box<dyn FnMut(&K, &str) + 'a>;

/// A row's context menu.
enum ContextMenu<'a, K> {
    /// Declared, with its commands.
    #[cfg_attr(
        not(feature = "api"),
        allow(dead_code, reason = "only the api feature builds declared menus")
    )]
    Declared(&'a AppHandle, MenuId),
    /// Drawn by the application.
    Ui(RowFn<'a, K>),
}

/// The tree widget.
///
/// Need (data): a tree, lazy and keyboard-driven.
pub struct TreeView<'a, K: Key> {
    id: String,
    label: Option<String>,
    mode: Mode,
    app: Option<&'a AppHandle>,
    drag_drop: bool,
    rename: bool,
    activate_on_click: bool,
    height: Option<f32>,
    icon: Option<IconFn<'a, K>>,
    guides: bool,
    trailing: Option<TrailingFn<'a, K>>,
    actions: Option<ActionsFn<'a, K>>,
    on_action: Option<OnActionFn<'a, K>>,
    row_widgets: Option<RowFn<'a, K>>,
    context: Option<ContextMenu<'a, K>>,
    can_drop: Option<DropFn<'a, K>>,
    shared: Option<&'a SelectionService>,
}

impl<K: Key> std::fmt::Debug for TreeView<'_, K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TreeView")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("mode", &self.mode)
            .field("app", &self.app.is_some())
            .field("drag_drop", &self.drag_drop)
            .field("rename", &self.rename)
            .field("activate_on_click", &self.activate_on_click)
            .field("height", &self.height)
            .field("icon", &self.icon.is_some())
            .field("guides", &self.guides)
            .field("trailing", &self.trailing.is_some())
            .field("actions", &self.actions.is_some())
            .field("on_action", &self.on_action.is_some())
            .field("row_widgets", &self.row_widgets.is_some())
            .field("context", &self.context.is_some())
            .field("can_drop", &self.can_drop.is_some())
            .field("shared", &self.shared.is_some())
            .finish()
    }
}

impl<'a, K: Key> TreeView<'a, K> {
    /// A tree named `id` in steps and signals.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: None,
            mode: Mode::Single,
            app: None,
            drag_drop: false,
            rename: false,
            activate_on_click: false,
            height: None,
            icon: None,
            guides: false,
            trailing: None,
            actions: None,
            on_action: None,
            row_widgets: None,
            context: None,
            can_drop: None,
            shared: None,
        }
    }

    /// Its accessible name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn mode(mut self, mode: Mode) -> Self {
        self.mode = mode;
        self
    }

    /// Runs its moments as steps of this application.
    #[cfg(feature = "api")]
    pub fn app(mut self, app: &'a AppHandle) -> Self {
        self.app = Some(app);
        self
    }

    /// Binds the tree to the application-wide selection
    /// (`egui_pop_api::selection`, the service under `SELECTION`): its
    /// loaded nodes ([`TreeSource::item`]) show selected and hovered when
    /// they are so anywhere, and what it selects (still through
    /// `tree.select`) goes there: a plain click or move replaces the whole
    /// selection, Ctrl changes only the tree's items. The tree is then in
    /// the selection's focus surface, where Alt+Left and Alt+Right walk
    /// its history.
    #[cfg(feature = "api")]
    pub fn shared(mut self, selection: &'a SelectionService) -> Self {
        self.shared = Some(selection);
        self
    }

    /// Nodes may be dragged and dropped (`tree.drop` decides).
    pub fn drag_drop(mut self, on: bool) -> Self {
        self.drag_drop = on;
        self
    }

    /// Refuses drops here, in addition to the source's
    /// ([`TreeSource::can_drop`]) and to `tree.drop`'s hooks: `Err` with
    /// the reason. A refused target is marked while dragging; dropped
    /// there, `tree.drop`'s default refuses it and the output carries
    /// [`Signal::Vetoed`] with the reason.
    pub fn can_drop(
        mut self,
        allow: impl Fn(&[K], &K, Position) -> Result<(), String> + 'a,
    ) -> Self {
        self.can_drop = Some(Box::new(allow));
        self
    }

    /// Whether the source and the view allow a drop.
    fn allows(
        &self,
        source: &dyn TreeSource<K>,
        keys: &[K],
        target: &K,
        position: Position,
    ) -> Result<(), String> {
        source.can_drop(keys, target, position)?;
        match &self.can_drop {
            Some(allow) => allow(keys, target, position),
            None => Ok(()),
        }
    }

    /// Nodes may be renamed in place (F2).
    pub fn rename(mut self, on: bool) -> Self {
        self.rename = on;
        self
    }

    /// A click acts as Enter does: a leaf opens (`tree.activate`), a
    /// branch opens or closes. For a tree that navigates, whose rows are
    /// its links; the second click of a double click adds nothing.
    pub fn activate_on_click(mut self, on: bool) -> Self {
        self.activate_on_click = on;
        self
    }

    /// Its height (default: what is available).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Each row's icon, between the triangle and the label (`None`: no
    /// icon on that row), drawn in the row's text colour at the inline
    /// icon size. A name of the icon vocabulary is given with
    /// `Source::named` (`"folder"`, `"phosphor:image"`); the icon each row
    /// shows is reported to agents (the `icons` collector's `drawn`).
    pub fn icon(mut self, icon: impl Fn(&Node<K>) -> Option<Source> + 'a) -> Self {
        self.icon = Some(Box::new(icon));
        self
    }

    /// Draws a guide down each row for each of its levels (the kit's
    /// `list-guide`).
    pub fn guides(mut self, on: bool) -> Self {
        self.guides = on;
        self
    }

    /// Each row's weak text on its right (a count, a type; `None`: none),
    /// in the row's muted tone, before its actions and widgets.
    pub fn trailing(mut self, text: impl Fn(&Node<K>) -> Option<String> + 'a) -> Self {
        self.trailing = Some(Box::new(text));
        self
    }

    /// Each row's action buttons (a visibility eye, remove), right to left
    /// before its widgets: shown on the row under the pointer, the
    /// selected rows and the cursor's row while the tree has the focus,
    /// pinned ones always. A click runs `tree.action`, then
    /// [`TreeView::on_action`]; it does not select the row. Tab from the
    /// tree reaches the cursor's buttons ([the keyboard](crate::item#keyboard)),
    /// and screen readers find them on the row as custom actions.
    pub fn actions(mut self, actions: impl Fn(&Node<K>) -> Vec<ItemAction> + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// Called with the row's key and the action's id when an action
    /// button was clicked and `tree.action` was not vetoed.
    pub fn on_action(mut self, act: impl FnMut(&K, &str) + 'a) -> Self {
        self.on_action = Some(Box::new(act));
        self
    }

    /// Widgets at each row's right end, added right to left (a
    /// visibility toggle, a lock): they act on their row without
    /// selecting it, and the label is cut before them. Called for the
    /// rows in view only, in an `Ui` whose ids are the row's own.
    pub fn row_widgets(mut self, widgets: impl FnMut(&mut Ui, &Node<K>) + 'a) -> Self {
        self.row_widgets = Some(Box::new(widgets));
        self
    }

    /// A declared menu (`Ctx::menu_item`, commands) opened on a row's
    /// right click, for that row: `{"tree": id, "key": key}` is merged
    /// into its commands' arguments and seen by their `when` clauses as
    /// `args.key`, whatever is selected. It runs `tree.context`, then
    /// `menu.open`.
    #[cfg(feature = "api")]
    pub fn context_menu(mut self, app: &'a AppHandle, menu: MenuId) -> Self {
        self.context = Some(ContextMenu::Declared(app, menu));
        self
    }

    /// A context menu the application draws, opened on a row's right
    /// click and given that row's node, whatever is selected. It runs
    /// `tree.context`.
    pub fn context_ui(mut self, menu: impl FnMut(&mut Ui, &Node<K>) + 'a) -> Self {
        self.context = Some(ContextMenu::Ui(Box::new(menu)));
        self
    }

    /// Draws the tree; runs what the user did as steps.
    pub fn show(
        self,
        ui: &mut Ui,
        state: &mut TreeState<K>,
        source: &dyn TreeSource<K>,
    ) -> TreeOutput<K> {
        shared::surface(ui, self.shared.is_some(), |ui| {
            // With a filter field, its keys are bound on the tree's surface.
            if state.field.is_some() {
                egui_pop_core::focus::scope(ui, filter::SURFACE, &[], |ui| {
                    self.draw(ui, state, source)
                })
            } else {
                self.draw(ui, state, source)
            }
        })
    }

    fn draw(
        mut self,
        ui: &mut Ui,
        state: &mut TreeState<K>,
        source: &dyn TreeSource<K>,
    ) -> TreeOutput<K> {
        let id = Id::unique(("egui_pop_views::tree", &self.id));
        state
            .inbox
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .ctx
            .get_or_insert_with(|| ui.ctx().clone());
        let mut signals = Vec::new();
        let overflowed = state
            .inbox
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .overflowed;
        state.drain();
        if overflowed && let Some(app) = self.app {
            // Not drawn for long, it dropped edits: agents see it.
            app.publish(
                "egui_pop.tree",
                None,
                "tree.overflowed",
                json!({ "tree": self.id, "dropped": state.dropped() }),
            );
        }
        // Branches shown expanded and never loaded are asked for, once.
        for _ in 0..4 {
            let wanted = state.model.take_wanted();
            if wanted.is_empty() {
                break;
            }
            for parent in wanted {
                self.run(state, source, Action::Load(parent), &mut signals);
            }
            state.drain();
        }
        if state.refilter(source)
            && let Some((n, total)) = state.filter_count()
        {
            egui_pop_core::a11y::announce(
                ui.ctx(),
                strings::tr_with(
                    ui.ctx(),
                    &s::TREE_FILTER_ANNOUNCE,
                    &[("count", n.into()), ("total", total.into())],
                ),
                egui_pop_core::a11y::Politeness::Polite,
            );
        }

        if let Some(service) = self.shared {
            let version = state.model.version();
            let TreeState {
                model,
                selection,
                seen,
                ..
            } = &mut *state;
            shared::follow(
                service,
                selection,
                seen,
                version,
                model.nodes().map(|n| (n.key.clone(), source.item(&n.key))),
            );
        }
        egui_pop_core::focus::reads_keys(ui.ctx(), id, &nav::READS);
        let focused = ui.memory(|m| m.has_focus(id));
        // Ctrl+F or `/` (`tree.filter`) asked for the field.
        if focused && state.field.is_some() && filter::take_request(ui.ctx()) {
            state.field_focus = true;
            ui.ctx().request_repaint();
        }
        let focus_tree = std::mem::take(&mut state.focus_tree);
        let mut actions = Vec::new();
        let row_h = rows::height(ui);
        if focused && state.renaming.is_none() {
            self.keys(ui, state, row_h, &mut actions);
        }

        if let Some(key) = state.reveal.take() {
            state.model.rows();
            state.scroll.reveal = state.row_of(&key);
        }
        let label = self.label.clone().unwrap_or_else(|| tr(ui.ctx(), &s::TREE));
        let icon = self.icon.take();
        let trailing = self.trailing.take();
        let item_actions = self.actions.take();
        let focused_id = ui.memory(|m| m.focused());
        // The cursor row's actions, drawn after the tree takes its place
        // in the Tab order; the actions clicked.
        let mut late = None;
        let mut clicked: Vec<(K, String)> = Vec::new();
        let mut row_widgets = self.row_widgets.take();
        let mut context_menu = self.context.take();
        let tree = self.id.as_str();
        let app = self.app;
        state.model.rows();
        let TreeState {
            model,
            selection,
            scroll,
            renaming,
            drag,
            context,
            query,
            ..
        } = state;
        let count = model.rows_now().len();
        // A filter that matches nothing says so in a row.
        let no_match = count == 0 && model.is_filtered();
        let shown = if no_match { 1 } else { count };
        let mut take_focus = false;
        let shared = self.shared;
        let mut hovering: Option<SelectionItem> = None;
        let mut cursor_row = None;
        let (_, response, inner) = rows::show(
            ui,
            id,
            &label,
            Role::Tree,
            scroll,
            shown,
            row_h,
            self.height,
            |ui, visible| {
                let indent = ui.spacing().indent;
                let pointer = ui.input(|i| i.pointer.interact_pos());
                for i in visible.range.clone() {
                    let rect = (visible.rect_of)(i);
                    if no_match {
                        pseudo(ui, rect, rect.left() + indent, |ui| {
                            ui.weak(tr(ui.ctx(), &s::TREE_FILTER_NONE));
                        });
                        continue;
                    }
                    let row = model.rows_now()[i].clone();
                    let depth = row.depth();
                    let x = rect.left() + depth as f32 * indent;
                    match row {
                        Row::Node { key, .. } => {
                            let node = match model.node(&key) {
                                Some(n) => n.clone(),
                                None => continue,
                            };
                            let r = ui.interact(rect, id.with(("row", &key)), rows::ROW_SENSE);
                            // The context menu key opens the cursor row's menu.
                            let by_key = focused
                                && context_menu.is_some()
                                && selection.cursor() == Some(&key)
                                && egui_pop_core::pointer::claim::menu_key(ui.ctx(), true);
                            if by_key || egui_pop_core::pointer::claim::opens_context_menu(&r) {
                                *context = open_context(app, tree, &key, &mut signals);
                            }
                            // The menu, for the node the step settled on.
                            if let Some((_, target)) =
                                context.as_ref().filter(|(row, _)| *row == key)
                            {
                                match context_menu.as_mut() {
                                    #[cfg(not(feature = "api"))]
                                    Some(ContextMenu::Declared(app, _)) => match **app {},
                                    #[cfg(feature = "api")]
                                    Some(ContextMenu::Declared(app, menu)) => {
                                        menus::context_menu_opened(
                                            &r,
                                            app,
                                            menu,
                                            json!({ "tree": tree, "key": target }),
                                            by_key,
                                        );
                                    }
                                    Some(ContextMenu::Ui(add)) => {
                                        if let Some(n) = model.node(target) {
                                            egui_pop_core::pointer::claim::context_menu_opened(
                                                &r,
                                                by_key,
                                                |ui| add(ui, n),
                                            );
                                        }
                                    }
                                    None => {}
                                }
                            }
                            let selected = selection.contains(&key);
                            let cursor = (focused && selection.cursor() == Some(&key))
                                || r.context_menu_opened();
                            if focused && selection.cursor() == Some(&key) {
                                cursor_row = Some(r.id);
                            }
                            let mut hovered = r.contains_pointer() && drag.is_none();
                            // Hovered here, or the same item hovered elsewhere.
                            if let Some(service) = shared {
                                let item = source.item(&key);
                                if hovered {
                                    hovering = Some(item);
                                } else {
                                    hovered = service.is_hovered(&item);
                                }
                            }
                            let row_state = rows::state(
                                selected,
                                hovered,
                                cursor && egui_pop_core::focus::ring_shown(ui.ctx()),
                            );
                            let source = icon.as_ref().and_then(|f| f(&node));
                            let row_actions =
                                item_actions.as_ref().map(|f| f(&node)).unwrap_or_default();
                            let action_focused = focused_id.is_some_and(|f| {
                                (0..row_actions.len()).any(|k| item::action_id(r.id, k) == f)
                            });
                            let at_cursor =
                                selection.cursor() == Some(&key) && (focused || action_focused);
                            let revealed =
                                (r.contains_pointer() && drag.is_none()) || selected || at_cursor;
                            let placed = item::Frame {
                                kit: visible.kit,
                                state: row_state,
                                depth,
                                guides: self.guides,
                                disclosure: if node.branch {
                                    Disclosure::branch(model.is_open(&key))
                                } else {
                                    Disclosure::Leaf
                                },
                                handle: false,
                                icon: source.as_ref(),
                            }
                            .paint(ui, rect, revealed);
                            let color = placed.color;
                            let toggle = placed.toggle.unwrap_or(rect);
                            if let Some(name) = source.as_ref().and_then(Source::icon_name) {
                                egui_pop_core::icon::registry::record(
                                    ui.ctx(),
                                    "tree",
                                    &node.label,
                                    name,
                                );
                            }
                            let left = placed.left;
                            // The row's widgets, from the right end; the
                            // label stops before them.
                            let mut right = rect.right();
                            if let Some(add) = row_widgets.as_mut() {
                                let mut child = ui.new_child(
                                    UiBuilder::new()
                                        .id_salt(("row_widgets", &key))
                                        .max_rect(Rect::from_min_max(
                                            pos2(left, rect.top()),
                                            rect.max,
                                        ))
                                        .layout(egui::Layout::right_to_left(egui::Align::Center)),
                                );
                                add(&mut child, &node);
                                let used = child.min_rect();
                                if used.width() > 0.0 {
                                    right = used.left() - ui.spacing().item_spacing.x;
                                }
                            }
                            // Its actions, before the widgets; the
                            // cursor's come after the tree in the Tab
                            // order.
                            let shown: Vec<usize> = (0..row_actions.len())
                                .filter(|&k| revealed || row_actions[k].is_pinned())
                                .collect();
                            let spots = item::action_rects(ui, rect, right, shown.len());
                            if let Some(last) = spots.last() {
                                right = last.left();
                            }
                            if at_cursor && !shown.is_empty() {
                                late = Some((
                                    key.clone(),
                                    r.id,
                                    row_state,
                                    shown
                                        .iter()
                                        .map(|&k| row_actions[k].clone())
                                        .collect::<Vec<_>>(),
                                    shown.clone(),
                                    spots.clone(),
                                ));
                            } else {
                                for (&k, spot) in shown.iter().zip(&spots) {
                                    let a = &row_actions[k];
                                    let id = item::action_id(r.id, k);
                                    if item::action_button(ui, visible.kit, id, *spot, a, row_state)
                                        .clicked()
                                    {
                                        clicked.push((key.clone(), a.id().to_string()));
                                    }
                                }
                            }
                            if let Some(text) = trailing.as_ref().and_then(|f| f(&node)) {
                                right = item::paint_trailing(
                                    ui,
                                    visible.kit,
                                    row_state,
                                    rect,
                                    left,
                                    right,
                                    &text,
                                );
                            }
                            let text_rect = Rect::from_min_max(
                                pos2(left, rect.top()),
                                pos2(right.max(left), rect.bottom()),
                            );
                            let editing = renaming.as_ref().is_some_and(|r| r.key == key);
                            let mut elided = false;
                            if editing {
                                let ren = renaming.as_mut().expect("renaming");
                                let mut child = ui.new_child(
                                    UiBuilder::new()
                                        .max_rect(text_rect.shrink2(vec2(0.0, 1.0)))
                                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                                );
                                let edit = child.add(
                                    TextEdit::singleline(&mut ren.text)
                                        .id(id.with("rename"))
                                        .desired_width(text_rect.width() - 4.0),
                                );
                                egui_pop_core::a11y::name(
                                    &edit,
                                    Role::TextInput,
                                    &tr_args(ui.ctx(), &s::RENAME, &[("name", node.name())]),
                                );
                                if ren.focus {
                                    edit.request_focus();
                                    ren.focus = false;
                                } else if edit.lost_focus() {
                                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                        actions.push(Action::Rename(key.clone(), ren.text.clone()));
                                    }
                                    *renaming = None;
                                    take_focus = true;
                                }
                            } else {
                                let font = egui::TextStyle::Body.resolve(ui.style());
                                let hits = if model.is_filtered() {
                                    query.positions(&node.label)
                                } else {
                                    Vec::new()
                                };
                                elided = if hits.is_empty() {
                                    item::paint_label(ui, rect, left, right, &node.label, color)
                                } else {
                                    // What matches, in the row's accent tone,
                                    // underlined (as the palette marks it).
                                    let strong = visible
                                        .kit
                                        .list_item
                                        .style_toned(Tone::Accent, row_state)
                                        .text;
                                    let job = filter::highlighted(
                                        &node.label,
                                        &hits,
                                        font,
                                        color,
                                        strong,
                                    );
                                    item::paint_label_job(ui, rect, left, right, job, color)
                                };
                            }
                            let name = node.label.clone();
                            r.widget_info(move || {
                                WidgetInfo::selected(Role::Button, true, selected, &name)
                            });
                            // A folder says whether it is open: a screen
                            // reader reads "expanded" or "collapsed".
                            if node.branch {
                                let open = model.is_open(&key);
                                ui.ctx()
                                    .accesskit_node_builder(r.id, |n| n.set_expanded(open));
                            }
                            let r = if elided {
                                item::full_label_tip(r, &node.label)
                            } else {
                                r
                            };
                            let labels: Vec<String> =
                                row_actions.iter().map(|a| a.label().to_string()).collect();
                            item::custom_actions(ui, r.id, &labels);
                            if let Some(a) =
                                item::requested_action(ui, r.id).and_then(|k| row_actions.get(k))
                            {
                                clicked.push((key.clone(), a.id().to_string()));
                            }
                            let double = r.double_clicked();
                            if double && self.activate_on_click {
                                // The first click did it.
                            } else if double {
                                if node.branch {
                                    actions.push(Action::Expand(key.clone(), !model.is_open(&key)));
                                } else {
                                    actions.push(Action::Activate(key.clone()));
                                }
                            } else if r.clicked() {
                                take_focus = true;
                                let on_toggle = pointer.is_some_and(|p| toggle.contains(p));
                                if node.branch && on_toggle {
                                    actions.push(Action::Expand(key.clone(), !model.is_open(&key)));
                                } else if let Some(j) = node_index(model, i) {
                                    let nodes = model.node_rows();
                                    let key_at = |j: usize| {
                                        model.rows_now()[nodes[j]]
                                            .key()
                                            .cloned()
                                            .expect("a node row")
                                    };
                                    let mods = ui.input(|i| i.modifiers);
                                    actions.push(Action::Select(selection.click(
                                        self.mode,
                                        nodes.len(),
                                        &key_at,
                                        j,
                                        mods,
                                    )));
                                    if self.activate_on_click {
                                        actions.push(if node.branch {
                                            Action::Expand(key.clone(), !model.is_open(&key))
                                        } else {
                                            Action::Activate(key.clone())
                                        });
                                    }
                                }
                            }
                            if self.drag_drop && r.drag_started() && renaming.is_none() {
                                let keys = if selected && self.mode == Mode::Multiple {
                                    // In the order they are shown.
                                    model
                                        .node_rows()
                                        .iter()
                                        .filter_map(|&j| model.rows_now()[j].key())
                                        .filter(|k| selection.contains(k))
                                        .cloned()
                                        .collect()
                                } else {
                                    vec![key.clone()]
                                };
                                *drag = Some(Drag { keys, target: None });
                            }
                        }
                        Row::Loading { .. } => {
                            pseudo(ui, rect, x + indent, |ui| {
                                ui.weak(tr(ui.ctx(), &s::LOADING));
                            });
                        }
                        Row::Empty { .. } => {
                            pseudo(ui, rect, x + indent, |ui| {
                                ui.weak(tr(ui.ctx(), &s::EMPTY));
                            });
                        }
                        Row::Failed { parent, reason, .. } => {
                            pseudo(ui, rect, x + indent, |ui| {
                                ui.colored_label(
                                    Tokens::of(ui.ctx()).status.danger,
                                    tr_args(ui.ctx(), &s::FAILED, &[("reason", &reason)]),
                                );
                                if ui.small_button(tr(ui.ctx(), &strings::RETRY)).clicked() {
                                    actions.push(Action::Load(parent.clone()));
                                }
                            });
                        }
                    }
                }
                if let Some(d) = drag.as_mut() {
                    let allows = |keys: &[K], target: &K, position: Position| {
                        self.allows(source, keys, target, position)
                    };
                    dragging(ui, d, model, &visible, pointer, indent, row_h, &allows);
                }
            },
        );
        rows::active_row(ui, response.id, cursor_row);
        // The cursor's actions, after the tree in the Tab order: Tab from
        // the tree reaches them, Tab from the last leaves the tree.
        if let Some((key, row, row_state, row_actions, shown, spots)) = late {
            // In `ui` itself: a child `Ui` would move the ids of what
            // follows whenever the buttons come and go.
            let kit = egui_pop_core::kit::Kit::of(ui.ctx());
            for ((a, &k), spot) in row_actions.iter().zip(&shown).zip(&spots) {
                if !inner.contains_rect(*spot) {
                    continue;
                }
                if item::action_button(ui, &kit, item::action_id(row, k), *spot, a, row_state)
                    .clicked()
                {
                    clicked.push((key.clone(), a.id().to_string()));
                }
            }
        }
        // A drag ends: dropped where it points, or nowhere.
        if let Some(d) = drag.as_ref() {
            let (released, down) =
                ui.input(|i| (i.pointer.primary_released(), i.pointer.primary_down()));
            let inside = ui
                .input(|i| i.pointer.interact_pos())
                .is_some_and(|p| inner.contains(p));
            if released || !down {
                if released
                    && inside
                    && let Some((target, position)) = d.target.clone()
                {
                    actions.push(Action::Drop(d.keys.clone(), target, position));
                }
                *drag = None;
            } else if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                // Near an edge, the view scrolls.
                let edge = row_h;
                let max = (count as f32 * row_h - inner.height()).max(0.0);
                if p.y < inner.top() + edge && scroll.offset > 0.0 {
                    scroll.to = Some((scroll.offset - row_h / 2.0).max(0.0));
                } else if p.y > inner.bottom() - edge && scroll.offset < max {
                    scroll.to = Some((scroll.offset + row_h / 2.0).min(max));
                }
                if scroll.to.is_some() {
                    ui.ctx().request_repaint();
                }
            }
        }
        if take_focus || focus_tree {
            response.request_focus();
        }
        if let Some(service) = shared {
            service.hover(&self.id, hovering.as_ref());
        }
        let ran = !actions.is_empty();
        let before = state.selection.keys().to_vec();
        let first = signals.len();
        for a in actions {
            self.run(state, source, a, &mut signals);
        }
        if let Some(service) = shared
            && let Some(Signal::Select { keys, .. }) = signals[first..]
                .iter()
                .rev()
                .find(|s| matches!(s, Signal::Select { .. }))
        {
            let keep_others = ui.input(|i| i.modifiers.command);
            shared::write(service, &self.id, &before, keys, keep_others, &|k| {
                source.item(k)
            });
            state.seen = Some((service.revision(), state.model.version()));
        }
        if ran {
            state.drain();
            ui.ctx().request_repaint();
        }
        for (key, action) in clicked {
            let outcome = steps::run(
                self.app,
                &TREE_ACTION,
                json!({ "tree": self.id, "key": key, "action": action }),
                |_| Ok(Json::Null),
            );
            match outcome {
                Outcome::Done(Ok(_)) => {
                    if let Some(act) = self.on_action.as_mut() {
                        act(&key, &action);
                    }
                }
                Outcome::Done(Err(reason)) | Outcome::Vetoed { reason, .. } => {
                    signals.push(Signal::Vetoed {
                        step: TREE_ACTION,
                        reason,
                    })
                }
            }
            ui.ctx().request_repaint();
        }
        filter::report(ui.ctx(), &self.id, state);
        TreeOutput { response, signals }
    }

    /// The keys of a focused tree.
    fn keys(&self, ui: &Ui, state: &mut TreeState<K>, row_h: f32, actions: &mut Vec<Action<K>>) {
        let keys = nav::read(ui);
        if keys.is_empty() {
            return;
        }
        let model = &mut state.model;
        model.rows();
        let nodes = model.node_rows().to_vec();
        let rows = model.rows_now();
        let key_at = |j: usize| rows[nodes[j]].key().cloned().expect("a node row");
        let cursor = state
            .selection
            .cursor()
            .and_then(|c| nodes.iter().position(|&i| rows[i].key() == Some(c)));
        let page = rows::page(&state.scroll, row_h);
        let now = ui.input(|i| i.time);
        for (k, mods) in keys {
            let mut go = |j: usize, mods: Modifiers, actions: &mut Vec<Action<K>>| {
                actions.push(Action::Select(state.selection.move_to(
                    self.mode,
                    nodes.len(),
                    &key_at,
                    j,
                    mods,
                )));
                state.scroll.reveal = Some(nodes[j]);
            };
            match k {
                Nav::Up | Nav::Down | Nav::PageUp | Nav::PageDown | Nav::Home | Nav::End => {
                    if let Some(j) = nav::target(&k, cursor, nodes.len(), page) {
                        go(j, mods, actions);
                    }
                }
                Nav::Left | Nav::Right => {
                    let Some(c) = cursor else { continue };
                    let key = key_at(c);
                    let Some(node) = model.node(&key) else {
                        continue;
                    };
                    let open = node.branch && model.is_open(&key);
                    match (k, open) {
                        (Nav::Left, true) => actions.push(Action::Expand(key, false)),
                        (Nav::Left, false) => {
                            if let Some(Some(p)) = model.parent(&key)
                                && let Some(j) =
                                    nodes.iter().position(|&i| rows[i].key() == Some(p))
                            {
                                go(j, Modifiers::NONE, actions);
                            }
                        }
                        (_, false) if node.branch => actions.push(Action::Expand(key, true)),
                        (_, true) => {
                            // The first child shown (a filter may hide some).
                            if let Some(j) = model.loaded(Some(&key)).and_then(|v| {
                                v.iter().find_map(|first| {
                                    nodes.iter().position(|&i| rows[i].key() == Some(first))
                                })
                            }) {
                                go(j, Modifiers::NONE, actions);
                            }
                        }
                        _ => {}
                    }
                }
                Nav::Space => {
                    if mods.command {
                        if let Some(p) = state.selection.toggle_cursor(self.mode) {
                            actions.push(Action::Select(p));
                        }
                    } else if let Some(c) = cursor {
                        go(c, Modifiers::NONE, actions);
                    }
                }
                Nav::All if self.mode == Mode::Multiple => {
                    actions.push(Action::Select(state.selection.all(nodes.len(), &key_at)));
                }
                Nav::Activate => {
                    let Some(c) = cursor else { continue };
                    let key = key_at(c);
                    match model.node(&key) {
                        Some(n) if n.branch => {
                            actions.push(Action::Expand(key.clone(), !model.is_open(&key)))
                        }
                        Some(_) => actions.push(Action::Activate(key)),
                        None => {}
                    }
                }
                Nav::Rename if self.rename => {
                    if let Some(c) = cursor
                        && let Some(n) = model.node(&key_at(c))
                    {
                        state.renaming = Some(Renaming {
                            key: n.key.clone(),
                            text: n.name().to_string(),
                            focus: true,
                        });
                        return;
                    }
                }
                Nav::Text(t) => {
                    let search = state.type_ahead.push(&t, now).to_string();
                    let label_at = |j: usize| {
                        model
                            .node(&key_at(j))
                            .map(|n| n.name().to_string())
                            .unwrap_or_default()
                    };
                    if let Some(j) = nav::find(&search, cursor, nodes.len(), &label_at) {
                        go(j, Modifiers::NONE, actions);
                    }
                }
                _ => {}
            }
        }
    }

    /// Runs one action as its step.
    fn run(
        &self,
        state: &mut TreeState<K>,
        source: &dyn TreeSource<K>,
        action: Action<K>,
        signals: &mut Vec<Signal<K>>,
    ) {
        let tree = self.id.as_str();
        let (step, outcome, signal) = match action {
            Action::Load(parent) => {
                let ticket = state.model.begin_load(parent.as_ref());
                let handle = state.handle();
                let asked = parent.clone();
                let outcome = steps::run(
                    self.app,
                    &TREE_LOAD,
                    json!({ "tree": tree, "key": parent }),
                    |args| {
                        let parent: Option<K> = parse(&args["key"])?;
                        let ticket = if parent == asked {
                            ticket
                        } else {
                            state.model.begin_load(parent.as_ref())
                        };
                        source.load(
                            parent.as_ref(),
                            Sink {
                                handle,
                                parent: parent.clone(),
                                ticket,
                            },
                        );
                        Ok(json!("loading"))
                    },
                );
                if let Some(reason) = outcome.vetoed() {
                    state.model.fail(parent.as_ref(), reason);
                }
                (TREE_LOAD, outcome, Signal::Load { key: parent })
            }
            // While filtering, a branch opens or closes for the filter
            // only: the fold the tree keeps, and its step, wait.
            Action::Expand(key, expanded) if state.model.is_filtered() => {
                state.model.set_open(&key, expanded);
                return;
            }
            Action::Expand(key, expanded) => {
                let mut done = (key.clone(), expanded);
                let outcome = steps::run(
                    self.app,
                    &TREE_EXPAND,
                    json!({ "tree": tree, "key": key, "expanded": expanded }),
                    |args| {
                        let key: K = parse(&args["key"])?;
                        let expanded = args["expanded"].as_bool().unwrap_or(expanded);
                        state.model.set_expanded(&key, expanded);
                        done = (key, expanded);
                        Ok(Json::Bool(expanded))
                    },
                );
                (
                    TREE_EXPAND,
                    outcome,
                    Signal::Expand {
                        key: done.0,
                        expanded: done.1,
                    },
                )
            }
            Action::Select(p) => {
                // The user's selection wins over one still queued.
                state.pending = None;
                let mut done = p.clone();
                let selection = &mut state.selection;
                let outcome = steps::run(self.app, &TREE_SELECT, p.args("tree", tree), |args| {
                    done = p.from_args(args)?;
                    selection.apply(done.clone());
                    Ok(json!(done.keys.len()))
                });
                (
                    TREE_SELECT,
                    outcome,
                    Signal::Select {
                        keys: done.keys,
                        cursor: done.cursor,
                    },
                )
            }
            Action::Drop(keys, target, position) => {
                let mut done = (keys.clone(), target.clone(), position);
                let model = &mut state.model;
                let allows = |keys: &[K], target: &K, position: Position| {
                    self.allows(source, keys, target, position)
                };
                let outcome = steps::run(
                    self.app,
                    &TREE_DROP,
                    json!({ "tree": tree, "keys": keys, "target": target, "position": position }),
                    |args| {
                        let keys: Vec<K> = parse(&args["keys"])?;
                        let target: K = parse(&args["target"])?;
                        let position: Position = parse(&args["position"])?;
                        allows(&keys, &target, position)?;
                        drop_into(model, &keys, &target, position)?;
                        done = (keys, target, position);
                        Ok(json!(done.0.len()))
                    },
                );
                (
                    TREE_DROP,
                    outcome,
                    Signal::Drop {
                        keys: done.0,
                        target: done.1,
                        position: done.2,
                    },
                )
            }
            Action::Rename(key, to) => {
                let Some(node) = state.model.node(&key).cloned() else {
                    return;
                };
                let from = node.name().to_string();
                if to.trim().is_empty() || to == from {
                    return;
                }
                let mut done = to.clone();
                let model = &mut state.model;
                let outcome = steps::run(
                    self.app,
                    &TREE_RENAME,
                    json!({ "tree": tree, "key": key, "from": from, "to": to }),
                    |args| {
                        let to = args["to"].as_str().ok_or("`to` is not a text")?.to_string();
                        // A node with a name of its own keeps its label
                        // (decorations the application rebuilds) until
                        // the application updates it.
                        let mut renamed = node;
                        match &mut renamed.name {
                            Some(name) => *name = to.clone(),
                            None => renamed.label = to.clone(),
                        }
                        model.apply(Edit::Update(renamed));
                        done = to;
                        Ok(json!(done))
                    },
                );
                (
                    TREE_RENAME,
                    outcome,
                    Signal::Rename {
                        key,
                        from,
                        to: done,
                    },
                )
            }
            Action::Activate(key) => {
                let outcome = steps::run(
                    self.app,
                    &TREE_ACTIVATE,
                    json!({ "tree": tree, "key": key }),
                    |_| Ok(Json::Null),
                );
                (TREE_ACTIVATE, outcome, Signal::Activate { key })
            }
        };
        match outcome {
            Outcome::Done(Ok(_)) => signals.push(signal),
            Outcome::Done(Err(reason)) | Outcome::Vetoed { reason, .. } => {
                signals.push(Signal::Vetoed { step, reason })
            }
        }
    }
}

/// Runs `tree.context` for a right-clicked row: the row and the node
/// its menu is for, unless vetoed.
fn open_context<K: Key>(
    app: Option<&AppHandle>,
    tree: &str,
    key: &K,
    signals: &mut Vec<Signal<K>>,
) -> Option<(K, K)> {
    let mut target = key.clone();
    let outcome = steps::run(
        app,
        &TREE_CONTEXT,
        json!({ "tree": tree, "key": key }),
        |args| {
            target = parse(&args["key"])?;
            Ok(Json::Bool(true))
        },
    );
    match outcome {
        Outcome::Done(Ok(_)) => {
            signals.push(Signal::Context {
                key: target.clone(),
            });
            Some((key.clone(), target))
        }
        Outcome::Done(Err(reason)) | Outcome::Vetoed { reason, .. } => {
            signals.push(Signal::Vetoed {
                step: TREE_CONTEXT,
                reason,
            });
            None
        }
    }
}

fn parse<T: serde::de::DeserializeOwned>(v: &Json) -> Result<T, String> {
    serde_json::from_value(v.clone()).map_err(|e| e.to_string())
}

/// The position of row `row` among the node rows.
fn node_index<K: Key>(model: &Model<K>, row: usize) -> Option<usize> {
    model.node_rows().binary_search(&row).ok()
}

/// Moves dropped nodes in the view's model.
fn drop_into<K: Key>(
    model: &mut Model<K>,
    keys: &[K],
    target: &K,
    position: Position,
) -> Result<(), String> {
    if keys.iter().any(|k| model.is_within(target, k)) {
        return Err("a node cannot go into itself".into());
    }
    if !model.contains(target) {
        return Err("the target is gone".into());
    }
    model.move_many(keys, target, position);
    Ok(())
}

/// Tracks the drop target under the pointer and marks it with the kit's
/// `tree-drop-marker`, `disabled` and with a "not allowed" pointer when
/// the source or the view refuses it.
#[allow(
    clippy::too_many_arguments,
    reason = "independent inputs of one drawing or step; a struct would bundle them for this call only"
)]
fn dragging<K: Key>(
    ui: &Ui,
    d: &mut Drag<K>,
    model: &Model<K>,
    visible: &rows::Visible<'_>,
    pointer: Option<egui::Pos2>,
    indent: f32,
    row_h: f32,
    allows: &Allows<'_, K>,
) {
    d.target = None;
    egui_pop_core::pointer::hold_drag_cursor(ui.ctx(), egui_pop_core::pointer::DragKind::Carry);
    let Some(p) = pointer else { return };
    let Some(i) = visible
        .range
        .clone()
        .find(|&i| (visible.rect_of)(i).contains(p))
    else {
        return;
    };
    let Row::Node { key, depth } = &model.rows_now()[i] else {
        return;
    };
    let Some(node) = model.node(key) else { return };
    if d.keys.iter().any(|k| model.is_within(key, k)) {
        return;
    }
    let rect = (visible.rect_of)(i);
    let f = (p.y - rect.top()) / row_h;
    let position = if node.branch {
        if f < 0.25 {
            Position::Before
        } else if f > 0.75 {
            Position::After
        } else {
            Position::Inside
        }
    } else if f < 0.5 {
        Position::Before
    } else {
        Position::After
    };
    let refused = allows(&d.keys, key, position).is_err();
    if refused {
        ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
    }
    let x = rect.left() + (*depth as f32 + 1.0) * indent;
    // Around the row, or a line (a part with no height) between rows.
    let at = match position {
        Position::Inside => rect.shrink(1.0),
        Position::Before => Rect::from_min_max(pos2(x, rect.top()), rect.right_top()),
        Position::After => Rect::from_min_max(pos2(x, rect.bottom()), rect.max),
    };
    visible.kit.tree_drop_marker.paint(
        &KitCx {
            painter: ui.painter(),
            ppp: ui.ctx().pixels_per_point(),
        },
        &Part {
            rect: at,
            room: at,
            state: State::REST.with(State::DISABLED, refused),
            label: None,
        },
    );
    d.target = Some((key.clone(), position));
}

/// A row that is not a node: loading, empty, failed.
fn pseudo(ui: &mut Ui, rect: Rect, x: f32, add: impl FnOnce(&mut Ui)) {
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_max(pos2(x, rect.top()), rect.max))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    add(&mut child);
}
