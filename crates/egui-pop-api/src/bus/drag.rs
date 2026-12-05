//! A drag across windows, on the bus (ADR 0029).
//!
//! egui keeps each window's input apart. While the button is held, the
//! system gives every pointer event to the window the drag began in
//! (Wayland's and X11's implicit grab, the capture on Windows), whose
//! pointer keeps following the drag past its edges; no other window sees
//! the drag, nor the release. egui's own drag payload lives in one
//! window's passes: it is gone before another window could take it.
//!
//! A **drag session** carries any typed payload from the window it began
//! in to the window it is let go over:
//!
//! - the source starts it ([`start`]), naming its kind; `pop.drag.start` is
//!   asked ([`DragStart`]), then `drag.started` said;
//! - each pass, the **drop targets** say where they are, by window and by
//!   id ([`target`]): over one, the target shows where the payload would
//!   go (per-frame painting, the ADR's exception: no event per pass);
//! - while the drag lasts, **every target that takes its payload is
//!   highlighted**, wherever the pointer is, so the user sees where it
//!   may go; a target that refuses it is not, until hovered (then its
//!   outline says it refuses, with its reason);
//! - targets **nest**: a panel's background and the rows or cells inside
//!   it. Under the pointer, the **most specific** one wins, the smallest
//!   that contains it (the last registered among equals), whatever the
//!   order they were registered in: only that one sees the drag over it
//!   ([`Seen::Over`]) and takes the drop, as VS Code's tree views resolve
//!   a drop by the element under the pointer, the view as the fallback
//!   (<https://code.visualstudio.com/api/references/vscode-api#TreeDragAndDropController>);
//! - let go, the payload is delivered once, to the target under the
//!   pointer: in the window it began in, or in another window, found from
//!   the screen's coordinates where the system tells where windows are;
//!   where it hides them (Wayland), the first window that sees the pointer
//!   over one of its targets once the drag lets it go takes it, within a
//!   few passes. A delivery is `pop.drag.drop` ([`DragDrop`]), then
//!   `drag.dropped`; a target that refuses it says why, in `drag.refused`
//!   with its reason, as does a drag let go over no target and taken by
//!   nobody, or cancelled (`Escape`). A source handling a drop in its own
//!   window by itself (the workbench's tabs into its areas) claims it
//!   ([`claim`]): `drag.dropped` names what took it.
//!
//! **The ghost.** A source says what goes under the pointer ([`Ghost`]:
//! the first item's thumbnail with the stack's edges and a count, or an
//! object's icon and name; [`start_with`], [`set_ghost`]); a target the
//! drag hovers says what a drop would do ([`verdict`]: an [`Action`]
//! and its title) or refuses it ([`target`]'s `refusal`). The session
//! paints both at the end of each window's pass, from the kit (the
//! `drag-ghost`, `drag-ghost-count`, `drag-verdict` and `drop-target`
//! components): the ghost beside the pointer, the verdict as a symbol on
//! its corner, the target's outline, and in a tooltip the refusal's
//! reason at once, the action's title only after a short pause (symbols
//! first). The look follows established desktops: the stacked, counted
//! ghost of macOS's Finder (Apple's Human Interface Guidelines, "Drag
//! and drop", <https://developer.apple.com/design/human-interface-guidelines/drag-and-drop>),
//! the symbol and verb under Windows Explorer's ghost
//! (`DROPDESCRIPTION`, <https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/ns-shlobj_core-dropdescription>),
//! VS Code's named list drags (<https://code.visualstudio.com/api/references/vscode-api#TreeDragAndDropController>)
//! and darktable's dragged thumbnail (`src/dtgtk/thumbtable.c`,
//! <https://github.com/darktable-org/darktable>).
//!
//! The workbench's tabs and tab groups are carried by the session too, so
//! their drags are said on the bus; their drop is the workbench's dock
//! space's (egui_stack's one drag across its windows), which ends the
//! session where it lands it, or refuses it, at a dock of another window:
//! a release the space took is never delivered to a target of the
//! session, nor said twice.

use std::any::Any;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use bus_contract::{Bus, ListenOpts, Point, PointId, PointKind};
use egui::{Context, Id, Pos2, Rect, Vec2, ViewportId};
use egui_pop_core::lock;
use serde::Serialize;
use serde_json::json;

use super::{OWNER, emit_with};
use crate::app::AppHandle;

/// How many passes a payload let go outside its window waits for another
/// window to see the pointer over one of its targets (a pass a frame while
/// it waits: about a fifth of a second), where the system hides window
/// positions.
const RELEASED_PASSES: u8 = 12;

/// The opacity of the outline of a target that takes the drag but is not
/// under the pointer: the hovered one stands out.
const CANDIDATE_OPACITY: f32 = 0.45;

/// How long a drag hovers the same target before the title of what a
/// drop would do shows beside its ghost, in seconds: the symbol says it
/// first. A refusal's reason shows at once.
const HINT_PAUSE: f64 = 0.6;

/// Where the ghost sits from the pointer, in points: below and to the
/// right, clear of the cursor.
const GHOST_OFFSET: Vec2 = Vec2::new(14.0, 16.0);

/// A drag begins: its kind and the window it began in.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct DragBegin {
    /// What is dragged, as the source names it (`tab`, `photos`).
    pub kind: String,
    /// The window it began in (`main`, an application window's id,
    /// `panel:<id>`).
    pub window: String,
}

/// A drag let go over a target that takes it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct DragDelivery {
    pub kind: String,
    /// The window it began in.
    pub source: String,
    /// The window it is delivered in.
    pub window: String,
    /// The target that takes it, by the id it registered with.
    pub target: String,
}

/// A drag begins (`pop.drag.start`): its listeners are told, each saying what
/// it did in the value.
#[derive(Debug)]
pub struct DragStart;
impl Point for DragStart {
    const KIND: PointKind = PointKind::Request;
    const ID: PointId = PointId::new("pop.drag.start");
    type Input = DragBegin;
    type Value = Vec<String>;
}

/// A drag is delivered to a target (`pop.drag.drop`): egui-pop's listener
/// [`TARGET`] says which, first.
#[derive(Debug)]
pub struct DragDrop;
impl Point for DragDrop {
    const KIND: PointKind = PointKind::Request;
    const ID: PointId = PointId::new("pop.drag.drop");
    type Input = DragDelivery;
    type Value = Vec<String>;
}

/// The drag points, in the order [`super::order_dump`] prints them.
pub const DRAG_POINTS: [&str; 2] = [DragStart::ID.as_str(), DragDrop::ID.as_str()];

/// egui-pop's listener of `pop.drag.drop`, first: the target that took it.
pub const TARGET: &str = "pop.drag.target";

/// What a drop target sees of a drag of its payload type in a pass.
#[derive(Debug)]
#[non_exhaustive]
pub enum Seen<T> {
    /// No drag of this type, or not over the target.
    Nothing,
    /// Over it, at this point of its window.
    Over { payload: Arc<T>, at: Pos2 },
    /// Dragged out of its window where the system hides where windows are
    /// (Wayland): this window cannot tell whether the pointer is over the
    /// target until the drag lets it go. The best hint is an outline.
    Unknown(Arc<T>),
    /// Let go over it: it is the target's, now, once.
    Dropped(Arc<T>),
    /// Let go over it while it refused it: why (said on the bus).
    Refused { payload: Arc<T>, reason: String },
}

/// How a drag ended, for its source ([`ended`]).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum End {
    /// Delivered to a target of a window.
    Dropped { window: String, target: String },
    /// Let go over a target that refused it.
    Refused {
        window: String,
        target: String,
        reason: String,
    },
    /// Let go over no target: in the window it began in (`inside`), or
    /// outside every window that could tell. The source may handle it
    /// ([`claim`]).
    Left { inside: bool },
    /// Cancelled (`Escape`).
    Cancelled,
}

/// What a drag carries under the pointer: its source says it when the
/// drag starts ([`start_with`], [`set_ghost`]); the session paints it.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum Ghost {
    /// Nothing but the cursor (the workbench's tabs draw their own).
    #[default]
    None,
    /// Items with a picture (photos, files): the first one's thumbnail
    /// (its texture and size, scaled to the kit's `drag-ghost.width`; a
    /// plain frame without it), the edges of a stack behind it when more
    /// go, and how many in a badge.
    Thumbs {
        first: Option<(egui::TextureId, Vec2)>,
        count: usize,
    },
    /// One object (a keyword, a folder, an album): its icon, a name the
    /// icon registry resolves (`phosphor:tag`), and its name.
    Object { icon: String, name: String },
}

impl Ghost {
    /// Items with a picture: the first one's thumbnail (its texture and
    /// size), and how many go.
    pub fn thumbs(first: Option<(egui::TextureId, Vec2)>, count: usize) -> Ghost {
        Ghost::Thumbs { first, count }
    }

    /// One object: its icon's registry name and its name.
    pub fn object(icon: impl Into<String>, name: impl Into<String>) -> Ghost {
        Ghost::Object {
            icon: icon.into(),
            name: name.into(),
        }
    }
}

/// What a drop on a target would do, its symbol on the ghost.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Action {
    /// Puts the items in (an album, a list): a plus.
    Add,
    /// Moves them there: an arrow.
    Move,
    /// Copies them there: two sheets.
    Copy,
    /// Gives them a tag or a keyword: a tag.
    Tag,
    /// Links them, leaving them where they are: a link.
    Link,
}

impl Action {
    /// Its symbol: the icon registry's name, then a built-in icon where
    /// the registry lacks it.
    pub fn icon(self) -> (&'static str, &'static str) {
        match self {
            Action::Add => ("phosphor:plus", "plus"),
            Action::Move => ("phosphor:arrow-right", "chevron-right"),
            Action::Copy => ("phosphor:copy", "copy"),
            Action::Tag => ("phosphor:tag", "diamond"),
            Action::Link => ("phosphor:link", "asterisk"),
        }
    }
}

/// What a target the drag hovers says of it, shown on the ghost.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Verdict {
    /// It takes the drag; what a drop does, when the target says it.
    Takes(Option<Action>),
    /// It refuses it.
    Refuses,
}

impl Verdict {
    /// Its symbol: the registry's name and the built-in one.
    pub fn icon(self) -> Option<(&'static str, &'static str)> {
        match self {
            Verdict::Takes(action) => action.map(Action::icon),
            Verdict::Refuses => Some(("phosphor:prohibit", "close")),
        }
    }
}

type Payload = Arc<dyn Any + Send + Sync>;

/// A drag in progress.
struct Session {
    kind: String,
    payload: Payload,
    /// The window it began in, its viewport and its name on the bus.
    source: ViewportId,
    source_window: String,
    /// The source's pointer, in its points: it keeps following the drag
    /// past the window's edges.
    at: Pos2,
    /// The pointer left the source window.
    outside: bool,
    /// The source's top-left on the screen, in pixels, and its scale;
    /// `None` where the system hides window positions (Wayland).
    origin: Option<(Vec2, f32)>,
    /// The source's passes since the drag began.
    pass: u64,
    /// Let go outside: the source's passes left for a window to take it.
    released: Option<u8>,
    /// What goes under the pointer.
    ghost: Ghost,
}

/// A target registered in a window's pass.
#[derive(Clone)]
struct Registered {
    id: String,
    rect: Rect,
    refusal: Option<String>,
    /// What a drop would do, and its title ([`verdict`]).
    action: Option<Action>,
    title: Option<String>,
}

/// The target under the pointer in a window, at the end of its last pass.
#[derive(Clone)]
struct Under {
    window: String,
    target: Registered,
    /// The source's pass it was found in.
    pass: u64,
}

/// A drop waiting for its target's call.
struct Delivered {
    window: String,
    target: String,
    payload: Payload,
    refused: Option<String>,
    /// Passes of its window begun since: one is the target's.
    passes: u8,
}

/// What a drag ended as, kept for its source until the next drag.
struct Ended {
    kind: String,
    payload: Payload,
    source: String,
    end: End,
    /// What the source said took a drop it handled itself.
    claimed: Option<String>,
    /// Said on the bus.
    said: bool,
    /// Taken by its source ([`take_ended`]).
    taken: bool,
}

/// What the bus is told at the end of a window's pass.
enum Say {
    Start(DragBegin),
    Drop(DragDelivery),
    Refused(serde_json::Value),
}

#[derive(Default)]
struct State {
    session: Option<Session>,
    /// Each window's name on the bus, by viewport, from its pass.
    windows: BTreeMap<ViewportId, String>,
    /// The targets registered in each window's pass under way.
    targets: BTreeMap<ViewportId, Vec<Registered>>,
    /// The targets each window registered in its last pass, to tell a
    /// target whether a more specific one lies under the pointer before
    /// this pass registers it.
    last_targets: BTreeMap<ViewportId, Vec<Registered>>,
    /// The target under the pointer, per window, at its last pass's end.
    under: BTreeMap<ViewportId, Under>,
    delivered: Vec<Delivered>,
    ended: Option<Ended>,
    say: Vec<Say>,
    /// The target the drag hovers, per window, and since when (the
    /// window's time): its title waits for [`HINT_PAUSE`].
    hovered: BTreeMap<ViewportId, (String, f64)>,
}

impl State {
    fn window_of(&self, v: ViewportId) -> String {
        self.windows
            .get(&v)
            .cloned()
            .unwrap_or_else(|| crate::windows::WindowId::MAIN.to_string())
    }

    /// Ends the session as `end`, said on the bus now unless the source
    /// may still claim it (let go over no target).
    fn end(&mut self, end: End) {
        let Some(s) = self.session.take() else { return };
        self.under.clear();
        match &end {
            End::Dropped { window, target } => self.say.push(Say::Drop(DragDelivery {
                kind: s.kind.clone(),
                source: s.source_window.clone(),
                window: window.clone(),
                target: target.clone(),
            })),
            End::Refused {
                window,
                target,
                reason,
            } => self.say.push(Say::Refused(json!({
                "kind": s.kind,
                "source": s.source_window,
                "window": window,
                "target": target,
                "reason": reason,
            }))),
            End::Cancelled => self.say.push(Say::Refused(json!({
                "kind": s.kind,
                "source": s.source_window,
                "window": null,
                "target": null,
                "reason": "cancelled",
            }))),
            End::Left { .. } => {}
        }
        let said = !matches!(end, End::Left { .. });
        self.ended = Some(Ended {
            kind: s.kind,
            payload: s.payload,
            source: s.source_window,
            end,
            claimed: None,
            said,
            taken: false,
        });
    }

    /// Delivers the session to `target` of `window`: taken, or refused.
    fn deliver(&mut self, window: String, target: &Registered) {
        let Some(s) = self.session.as_ref() else {
            return;
        };
        self.delivered.push(Delivered {
            window: window.clone(),
            target: target.id.clone(),
            payload: s.payload.clone(),
            refused: target.refusal.clone(),
            passes: 0,
        });
        let end = match &target.refusal {
            Some(reason) => End::Refused {
                window,
                target: target.id.clone(),
                reason: reason.clone(),
            },
            None => End::Dropped {
                window,
                target: target.id.clone(),
            },
        };
        self.end(end);
    }
}

/// The most specific of `targets` under `at`: the smallest containing it,
/// the last registered among equals (drawn over the others).
fn most_specific(targets: &[Registered], at: Pos2) -> Option<&Registered> {
    targets
        .iter()
        .enumerate()
        .filter(|(_, t)| t.rect.contains(at))
        .min_by(|(i, a), (j, b)| {
            a.rect
                .area()
                .total_cmp(&b.rect.area())
                .then_with(|| j.cmp(i))
        })
        .map(|(_, t)| t)
}

fn state(ctx: &Context) -> Arc<Mutex<State>> {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Arc<Mutex<State>>>(Id::unique("egui_pop.drag"))
            .clone()
    })
}

/// Starts a drag of `payload` in the window being drawn (`ctx`'s
/// viewport), as `kind`: a source calls it when its drag starts
/// (`Response::drag_started`). A drag still in progress is replaced.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn start<T: Any + Send + Sync>(ctx: &Context, kind: &str, payload: T) {
    start_with(ctx, kind, payload, Ghost::None);
}

/// Starts a drag of `payload` as [`start`] does, `ghost` under the
/// pointer while it lasts.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn start_with<T: Any + Send + Sync>(ctx: &Context, kind: &str, payload: T, ghost: Ghost) {
    let st = state(ctx);
    let mut st = lock(&st);
    let source = ctx.viewport_id();
    let source_window = st.window_of(source);
    let at = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(Pos2::ZERO);
    st.session = None;
    st.under.clear();
    st.ended = None;
    st.say.push(Say::Start(DragBegin {
        kind: kind.to_string(),
        window: source_window.clone(),
    }));
    st.session = Some(Session {
        kind: kind.to_string(),
        payload: Arc::new(payload),
        source,
        source_window,
        at,
        outside: false,
        origin: origin(ctx),
        pass: 0,
        released: None,
        ghost,
    });
}

/// Gives the drag in progress its ghost (a source that knows it only
/// once the drag started: its thumbnail loaded, its count known).
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn set_ghost(ctx: &Context, ghost: Ghost) {
    if let Some(s) = lock(&state(ctx)).session.as_mut() {
        s.ghost = ghost;
    }
}

/// What a drop on the target `id` (registered this pass by [`target`],
/// which returned [`Seen::Over`]) would do, and its title: its symbol on
/// the ghost at once, its title beside it after a short pause. A target
/// that refuses the drag says why through [`target`]'s `refusal`.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn verdict(ctx: &Context, id: &str, action: Action, title: Option<String>) {
    let st = state(ctx);
    let mut st = lock(&st);
    let viewport = ctx.viewport_id();
    if let Some(t) = st
        .targets
        .get_mut(&viewport)
        .and_then(|ts| ts.iter_mut().rev().find(|t| t.id == id))
    {
        t.action = Some(action);
        t.title = title;
    }
}

/// The payload of the drag in progress, when it is a `T`.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn payload<T: Any + Send + Sync>(ctx: &Context) -> Option<Arc<T>> {
    let st = state(ctx);
    let st = lock(&st);
    st.session
        .as_ref()
        .and_then(|s| s.payload.clone().downcast::<T>().ok())
}

/// Whether a drag is in progress (held, or let go and waiting for a
/// window to take it).
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn active(ctx: &Context) -> bool {
    lock(&state(ctx)).session.is_some()
}

/// Whether the drag in progress was let go and waits for another window
/// to see the pointer.
pub(crate) fn waiting(ctx: &Context) -> bool {
    lock(&state(ctx))
        .session
        .as_ref()
        .is_some_and(|s| s.released.is_some())
}

/// Where the pointer of the drag of a `T` in progress (held, or let go and
/// waiting for a window to take it) is in the window being drawn (`ctx`'s
/// viewport), in its points, when it can be known.
pub(crate) fn pointer_here<T: Any + Send + Sync>(ctx: &Context) -> Option<Pos2> {
    let st = state(ctx);
    let st = lock(&st);
    let s = st.session.as_ref().filter(|s| s.payload.is::<T>())?;
    pointer_in(s, ctx)
}

/// How the last drag of a `T` ended, and its payload, while no other drag
/// began: for its source, to handle a drop over no target itself.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn ended<T: Any + Send + Sync>(ctx: &Context) -> Option<(Arc<T>, End)> {
    let st = state(ctx);
    let st = lock(&st);
    let e = st.ended.as_ref().filter(|e| !e.taken)?;
    Some((e.payload.clone().downcast::<T>().ok()?, e.end.clone()))
}

/// Takes how the last drag of a `T` ended: [`ended`], once.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn take_ended<T: Any + Send + Sync>(ctx: &Context) -> Option<(Arc<T>, End)> {
    let st = state(ctx);
    let mut st = lock(&st);
    let e = st.ended.as_mut().filter(|e| !e.taken)?;
    let payload = e.payload.clone().downcast::<T>().ok()?;
    e.taken = true;
    Some((payload, e.end.clone()))
}

/// The source handled a drag let go over no target ([`End::Left`]): `what`
/// took it (the workbench's areas), said as the target of `drag.dropped`.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn claim(ctx: &Context, what: &str) {
    let st = state(ctx);
    let mut st = lock(&st);
    if let Some(e) = st.ended.as_mut().filter(|e| !e.said) {
        e.claimed = Some(what.to_string());
    }
}

/// A drop the workbench's dock space took, or refused at a target of its
/// own (a tab or a tab group let go over a dock of another window): the
/// drag of a `T` in progress, or the one just let go over no target of
/// the session and not said yet, ends there, delivered to no target of
/// the session (the claim rule: a release the space took is never
/// delivered twice). `drag.dropped` names the window and the target the
/// space took it in; `drag.refused` the reason, when refused.
pub(crate) fn taken<T: Any + Send + Sync>(
    ctx: &Context,
    window: &str,
    target: &str,
    refusal: Option<String>,
) {
    let st = state(ctx);
    let mut st = lock(&st);
    let end = match refusal {
        Some(reason) => End::Refused {
            window: window.to_string(),
            target: target.to_string(),
            reason,
        },
        None => End::Dropped {
            window: window.to_string(),
            target: target.to_string(),
        },
    };
    if st.session.as_ref().is_some_and(|s| s.payload.is::<T>()) {
        st.end(end);
        return;
    }
    let Some(e) = st
        .ended
        .as_mut()
        .filter(|e| !e.said && e.payload.is::<T>() && matches!(e.end, End::Left { .. }))
    else {
        return;
    };
    e.said = true;
    let say = match &end {
        End::Refused {
            window,
            target,
            reason,
        } => Say::Refused(json!({
            "kind": e.kind,
            "source": e.source,
            "window": window,
            "target": target,
            "reason": reason,
        })),
        _ => Say::Drop(DragDelivery {
            kind: e.kind.clone(),
            source: e.source.clone(),
            window: window.to_string(),
            target: target.to_string(),
        }),
    };
    e.end = end;
    st.say.push(say);
}

/// The window's top-left on the screen, in pixels, and its scale, where
/// the system tells it.
fn origin(ctx: &Context) -> Option<(Vec2, f32)> {
    let ppp = ctx.pixels_per_point();
    ctx.input(|i| i.viewport().inner_rect)
        .map(|r| (r.min.to_vec2() * ppp, ppp))
}

/// Where the session's pointer is in the window being drawn (`ctx`), in
/// its points, when it can be known: the window's own pointer; in the
/// source window, the drag's; in another window, the drag's carried over
/// the screen when both windows know where they are (not on Wayland).
fn pointer_in(s: &Session, ctx: &Context) -> Option<Pos2> {
    if let Some(p) = ctx.input(|i| i.pointer.hover_pos()) {
        return Some(p);
    }
    if ctx.viewport_id() == s.source {
        return Some(s.at);
    }
    let (origin, ppp) = s.origin?;
    let inner = ctx.input(|i| i.viewport().inner_rect)?;
    let screen = origin + s.at.to_vec2() * ppp;
    Some((screen / ctx.pixels_per_point() - inner.min.to_vec2()).to_pos2())
}

/// A drop target for a payload of type `T`, in the window being drawn
/// (`ctx`'s viewport), by its `id` (unique in its window) and its `rect`:
/// what it sees of a drag this pass. `refusal` says why it does not take
/// a payload, asked each pass while one is dragged: a target that takes
/// it is highlighted, wherever the pointer is.
///
/// Targets nest: under the pointer, only the most specific (the
/// smallest containing it) sees [`Seen::Over`] and takes the drop; the
/// others around it see [`Seen::Nothing`], still highlighted as taking
/// the drag.
///
/// A drop is delivered to the target once: as [`Seen::Dropped`] (or
/// [`Seen::Refused`]) in the pass it is let go over it, or in this
/// window's next pass when the release was resolved before the target
/// was drawn (in another window, from the screen's coordinates).
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn target<T: Any + Send + Sync>(
    ctx: &Context,
    id: &str,
    rect: Rect,
    refusal: impl FnOnce(&T) -> Option<String>,
) -> Seen<T> {
    let st = state(ctx);
    let mut st = lock(&st);
    let viewport = ctx.viewport_id();
    let window = st.window_of(viewport);
    // A drop already resolved for this target.
    if let Some(i) = st
        .delivered
        .iter()
        .position(|d| d.window == window && d.target == id && d.payload.is::<T>())
    {
        let d = st.delivered.remove(i);
        let Ok(payload) = d.payload.downcast::<T>() else {
            return Seen::Nothing;
        };
        return match d.refused {
            Some(reason) => Seen::Refused { payload, reason },
            None => Seen::Dropped(payload),
        };
    }
    let Some(s) = st.session.as_ref() else {
        return Seen::Nothing;
    };
    let Ok(payload) = s.payload.clone().downcast::<T>() else {
        return Seen::Nothing;
    };
    let pointer = pointer_in(s, ctx);
    let own = viewport == s.source;
    let Some(pointer) = pointer else {
        return if s.outside && !own {
            Seen::Unknown(payload)
        } else {
            Seen::Nothing
        };
    };
    let released = s.released.is_some();
    let registered = Registered {
        id: id.to_string(),
        rect,
        refusal: refusal(&payload),
        action: None,
        title: None,
    };
    if !rect.contains(pointer) {
        // Not under the pointer: highlighted while it lasts, when it
        // takes the drag.
        if !released {
            st.targets.entry(viewport).or_default().push(registered);
        }
        return Seen::Nothing;
    }
    let at = pointer;
    // A more specific target under the pointer, this pass or the last:
    // it takes the drag, this one is only highlighted.
    let inner = |ts: Option<&Vec<Registered>>| {
        ts.into_iter()
            .flatten()
            .any(|t| t.id != id && t.rect.contains(at) && t.rect.area() < rect.area())
    };
    if !released && (inner(st.targets.get(&viewport)) || inner(st.last_targets.get(&viewport))) {
        st.targets.entry(viewport).or_default().push(registered);
        return Seen::Nothing;
    }
    // Let go outside its window, where no window could tell it was under
    // the pointer: the first that sees it over a target takes it.
    if released && ctx.input(|i| i.pointer.hover_pos()).is_some() {
        st.deliver(window, &registered);
        let d = st.delivered.pop().expect("just delivered");
        return match d.refused {
            Some(reason) => Seen::Refused { payload, reason },
            None => Seen::Dropped(payload),
        };
    }
    if released {
        return Seen::Nothing;
    }
    st.targets.entry(viewport).or_default().push(registered);
    Seen::Over { payload, at }
}

/// A window's pass begins (`window`: its name on the bus). In the window
/// a drag began in: its pointer followed; let go, the drag is delivered
/// to the target found under the pointer in the last passes (in this
/// window when it is let go inside it, else in the window the screen's
/// coordinates place it in), else waits a few passes for another window
/// to see the pointer; `Escape` cancels it.
pub(crate) fn begin_pass(ctx: &Context, window: &str) {
    let st = state(ctx);
    let mut st = lock(&st);
    let viewport = ctx.viewport_id();
    st.windows.insert(viewport, window.to_string());
    st.targets.remove(&viewport);
    if st.session.is_none() {
        st.last_targets.clear();
    }
    // Drops their target did not take in a whole pass of their window:
    // forgotten.
    st.delivered.retain_mut(|d| {
        if d.window != window {
            return true;
        }
        d.passes += 1;
        d.passes < 2
    });
    let escape = egui_pop_core::focus::cancel_pressed(ctx, egui::Key::Escape);
    let (latest, released, down) = ctx.input(|i| {
        (
            i.pointer.latest_pos(),
            i.pointer.any_released(),
            i.pointer.any_down(),
        )
    });
    let viewport_rect = ctx.input(|i| i.viewport_rect());
    let here = origin(ctx);
    let (pass, outside) = {
        let Some(s) = st.session.as_mut().filter(|s| s.source == viewport) else {
            return;
        };
        s.pass += 1;
        match s.released {
            Some(0) => None,
            Some(n) => {
                s.released = Some(n - 1);
                ctx.request_repaint();
                return;
            }
            None => {
                if let Some(p) = latest {
                    s.at = p;
                }
                s.outside = !viewport_rect.contains(s.at);
                s.origin = here;
                Some((s.pass, s.outside))
            }
        }
        .unwrap_or((0, true))
    };
    if pass == 0 {
        // Let go outside, and no window took it in time.
        st.end(End::Left { inside: false });
        return;
    }
    if escape {
        st.end(End::Cancelled);
        return;
    }
    if !released && down {
        return;
    }
    let fresh = |u: &&Under| u.pass + 1 >= pass;
    let under = if outside {
        st.under
            .iter()
            .filter(|(v, _)| **v != viewport)
            .map(|(_, u)| u)
            .find(fresh)
            .cloned()
    } else {
        st.under.get(&viewport).filter(fresh).cloned()
    };
    match under {
        Some(u) => {
            st.deliver(u.window, &u.target);
            ctx.request_repaint();
        }
        // No other window to see the pointer.
        None if outside && st.windows.len() <= 1 => st.end(End::Left { inside: false }),
        None if outside => {
            if let Some(s) = st.session.as_mut() {
                s.released = Some(RELEASED_PASSES);
            }
            ctx.request_repaint();
        }
        None => st.end(End::Left { inside: true }),
    }
}

/// A window's pass ends: the target under the pointer in it kept for the
/// release (the last registered: drawn over the others), and what the
/// bus is to be told said.
pub(crate) fn end_pass(app: &AppHandle, ctx: &Context) {
    let st = state(ctx);
    let say = {
        let mut st = lock(&st);
        let viewport = ctx.viewport_id();
        let window = st.window_of(viewport);
        let targets = st.targets.remove(&viewport).unwrap_or_default();
        let found = st.session.as_ref().and_then(|s| {
            let at = pointer_in(s, ctx)?;
            let t = most_specific(&targets, at)?;
            Some(Under {
                window,
                target: t.clone(),
                pass: s.pass,
            })
        });
        // What goes under the pointer in this window, painted once the
        // state is let go.
        let now = ctx.input(|i| i.time);
        let hovered = found.as_ref().map(|u| u.target.id.clone());
        match &hovered {
            Some(id) if st.hovered.get(&viewport).is_some_and(|(h, _)| h == id) => {}
            Some(id) => {
                st.hovered.insert(viewport, (id.clone(), now));
            }
            None => {
                st.hovered.remove(&viewport);
            }
        }
        let since = st.hovered.get(&viewport).map(|(_, t)| now - *t);
        let shown = st
            .session
            .as_ref()
            .filter(|s| s.released.is_none())
            .and_then(|s| {
                let at = pointer_in(s, ctx)?;
                Some(Shown {
                    at,
                    ghost: s.ghost.clone(),
                    over: found.as_ref().map(|u| u.target.clone()),
                    accepting: targets
                        .iter()
                        .filter(|t| t.refusal.is_none())
                        .map(|t| (t.id.clone(), t.rect))
                        .collect(),
                    since,
                })
            });
        egui_pop_core::pointer::set_ghost_shown(
            ctx,
            st.session.as_ref().is_some_and(|s| s.ghost != Ghost::None),
        );
        if st.session.is_some() {
            st.last_targets.insert(viewport, targets);
        } else {
            st.last_targets.clear();
        }
        match found {
            Some(u) => {
                st.under.insert(viewport, u);
            }
            None => {
                st.under.remove(&viewport);
            }
        }
        // A drag let go over no target, in the source's pass: what the
        // source claimed, or nobody.
        let source_pass = st
            .ended
            .as_ref()
            .is_some_and(|e| !e.said && st.window_of(viewport) == e.source);
        let said = if source_pass && let Some(e) = st.ended.as_mut() {
            e.said = true;
            let inside = matches!(e.end, End::Left { inside: true });
            let say = match e.claimed.clone() {
                Some(what) => Say::Drop(DragDelivery {
                    kind: e.kind.clone(),
                    source: e.source.clone(),
                    window: if inside {
                        e.source.clone()
                    } else {
                        String::new()
                    },
                    target: what,
                }),
                None => Say::Refused(json!({
                    "kind": e.kind,
                    "source": e.source,
                    "window": if inside { json!(e.source) } else { json!(null) },
                    "target": null,
                    "reason": if inside {
                        "nothing takes it here"
                    } else {
                        "let go outside every window"
                    },
                })),
            };
            Some(say)
        } else {
            None
        };
        st.say.extend(said);
        (std::mem::take(&mut st.say), shown)
    };
    let (say, shown) = say;
    if let Some(shown) = shown {
        shown.paint(ctx);
    }
    for s in say {
        match s {
            Say::Start(begin) => {
                let did = emit_with::<DragStart>(app, begin.clone(), Vec::new());
                app.publish(
                    "egui_pop",
                    None,
                    "drag.started",
                    json!({ "kind": begin.kind, "window": begin.window, "did": did }),
                );
            }
            Say::Drop(d) => {
                let did = emit_with::<DragDrop>(app, d.clone(), Vec::new());
                app.publish(
                    "egui_pop",
                    None,
                    "drag.dropped",
                    json!({
                        "kind": d.kind,
                        "source": d.source,
                        "window": d.window,
                        "target": d.target,
                        "did": did,
                    }),
                );
            }
            Say::Refused(data) => {
                log::info!(target: "egui_pop", "drag refused: {data}");
                app.publish("egui_pop", None, "drag.refused", data);
            }
        }
    }
}

/// What a window last painted of a drag ([`shown`]): its ghost, the
/// verdict of the target it hovered (its id) and its hint, for tests and
/// agents.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct GhostShown {
    pub ghost: Ghost,
    pub verdict: Option<Verdict>,
    pub target: Option<String>,
    /// Every target of the window that takes the drag, highlighted, by
    /// the id it registered with, in the order they registered: the one
    /// under the pointer among them.
    pub accepting: Vec<String>,
    /// What its tooltip says, or will once the pause is over: the
    /// refusal's reason, or the title of what a drop would do.
    pub hint: Option<String>,
}

/// The ghost the window being drawn (`ctx`'s viewport) showed at the end
/// of its last pass, while a drag is in progress; `None` once it ended.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn shown(ctx: &Context) -> Option<GhostShown> {
    if !active(ctx) {
        return None;
    }
    ctx.data(|d| d.get_temp::<Arc<GhostShown>>(Id::unique("egui_pop.drag.shown")))
        .map(|s| (*s).clone())
}

/// What a window paints of the drag at the end of its pass.
struct Shown {
    at: Pos2,
    ghost: Ghost,
    over: Option<Registered>,
    /// The targets of the window that take the drag, highlighted: their
    /// ids and rectangles.
    accepting: Vec<(String, Rect)>,
    /// How long the drag has hovered that target, in seconds.
    since: Option<f64>,
}

impl Shown {
    fn paint(self, ctx: &Context) {
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            Id::unique("egui_pop.drag.ghost"),
        ));
        let verdict = self.over.as_ref().map(|t| match t.refusal {
            Some(_) => Verdict::Refuses,
            None => Verdict::Takes(t.action),
        });
        // Every target that takes the drag, faint; the one under the
        // pointer, plain.
        let over = self.over.as_ref().map(|t| t.id.as_str());
        let mut faint = painter.clone();
        faint.multiply_opacity(CANDIDATE_OPACITY);
        for (id, rect) in &self.accepting {
            if Some(id.as_str()) != over {
                paint_target(&faint, *rect, false);
            }
        }
        if let Some(t) = &self.over {
            paint_target(&painter, t.rect, t.refusal.is_some());
        }
        ctx.data_mut(|d| {
            d.insert_temp(
                Id::unique("egui_pop.drag.shown"),
                Arc::new(GhostShown {
                    ghost: self.ghost.clone(),
                    verdict,
                    target: self.over.as_ref().map(|t| t.id.clone()),
                    accepting: self.accepting.iter().map(|(id, _)| id.clone()).collect(),
                    hint: self
                        .over
                        .as_ref()
                        .and_then(|t| t.refusal.clone().or_else(|| t.title.clone())),
                }),
            );
        });
        let ghost = paint_ghost(&painter, self.at, &self.ghost, verdict);
        // The reason at once; the title once the symbol had its moment.
        let hint = self.over.as_ref().and_then(|t| match &t.refusal {
            Some(reason) => Some(reason.clone()),
            None => t
                .title
                .clone()
                .filter(|_| self.since.is_some_and(|s| s >= HINT_PAUSE)),
        });
        if let Some(text) = hint {
            paint_hint(&painter, ghost, self.at, &text);
        } else if self.over.as_ref().is_some_and(|t| t.title.is_some()) {
            let left = HINT_PAUSE - self.since.unwrap_or(0.0);
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left.max(0.0)));
        }
    }
}

/// Paints the outline of a drop target the drag hovers, from the kit's
/// `drop-target`: at rest where it takes the drag, `disabled` where not.
fn paint_target(painter: &egui::Painter, rect: Rect, refused: bool) {
    use egui_pop_core::kit::{Kit, KitCx, Part, State};
    let kit = Kit::of(painter.ctx());
    kit.drop_target.paint(
        &KitCx {
            painter,
            ppp: painter.ctx().pixels_per_point(),
        },
        &Part {
            rect: rect.expand(1.0),
            room: rect,
            state: State::REST.with(State::DISABLED, refused),
            label: None,
        },
    );
}

/// Paints a drag's ghost beside the pointer at `at`, from the kit (its
/// `drag-ghost`, `drag-ghost-count` and `drag-verdict` components), with
/// `verdict`'s symbol on its corner; the rectangle it took. The session
/// calls it each pass of the window the pointer is in; a page showing
/// ghosts (a gallery) may call it too.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn paint_ghost(
    painter: &egui::Painter,
    at: Pos2,
    ghost: &Ghost,
    verdict: Option<Verdict>,
) -> Rect {
    use egui_pop_core::kit::{Kit, KitCx, Part, State};
    let ctx = painter.ctx();
    let kit = Kit::of(ctx);
    let tokens = egui_pop_core::theme::Tokens::of(ctx);
    let data = &kit.drag_ghost.data;
    let mut faded = painter.clone();
    faded.multiply_opacity(data.opacity);
    let cx = KitCx {
        painter: &faded,
        ppp: ctx.pixels_per_point(),
    };
    let origin = at + GHOST_OFFSET;
    let rect = match ghost {
        Ghost::None => Rect::from_min_size(origin, Vec2::ZERO),
        Ghost::Thumbs { first, count } => {
            let side = data.width.max(16.0);
            let size = first
                .map(|(_, s)| s)
                .filter(|s| s.x > 0.0 && s.y > 0.0)
                .map_or(Vec2::splat(side), |s| s * (side / s.x.max(s.y)));
            let rect = Rect::from_min_size(origin, size);
            // The stack's edges behind the first, at most two.
            for i in (1..=(*count).saturating_sub(1).min(2)).rev() {
                let shift = Vec2::splat(data.offset * i as f32);
                kit.drag_ghost.paint(
                    &cx,
                    &Part {
                        rect: rect.translate(shift),
                        room: rect,
                        state: State::REST,
                        label: None,
                    },
                );
            }
            kit.drag_ghost.paint(
                &cx,
                &Part {
                    rect,
                    room: rect,
                    state: State::REST,
                    label: None,
                },
            );
            if let Some((texture, _)) = first {
                let inner = rect.shrink(kit.drag_ghost.border_room(cx.ppp));
                faded.image(
                    *texture,
                    inner,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            }
            if *count > 1 {
                let font = egui::FontId::proportional(tokens.font.small);
                let galley = ctx.fonts_mut(|f| {
                    f.layout_no_wrap(count.to_string(), font, egui::Color32::PLACEHOLDER)
                });
                let badge = &kit.drag_ghost_count;
                let size = badge.measure(galley.size());
                let r = Rect::from_center_size(rect.right_top(), size);
                badge.paint_part(
                    &KitCx {
                        painter,
                        ppp: cx.ppp,
                    },
                    &Part {
                        rect: r,
                        room: r,
                        state: State::REST,
                        label: Some(&galley),
                    },
                );
            }
            rect.expand2(Vec2::splat(data.offset * 2.0))
        }
        Ghost::Object { icon, name } => {
            let font = egui::FontId::proportional(tokens.font.body);
            let galley =
                ctx.fonts_mut(|f| f.layout_no_wrap(name.clone(), font, egui::Color32::PLACEHOLDER));
            let h = data.height.max(galley.size().y);
            let icon_side = h - data.padding_x;
            let w = data.padding_x * 3.0 + icon_side + galley.size().x;
            let rect = Rect::from_min_size(origin, Vec2::new(w, h));
            let style = *kit.drag_ghost.style(State::REST);
            kit.drag_ghost.paint(
                &cx,
                &Part {
                    rect,
                    room: rect,
                    state: State::REST,
                    label: None,
                },
            );
            let icon_rect = Rect::from_min_size(
                Pos2::new(
                    rect.left() + data.padding_x,
                    rect.center().y - icon_side / 2.0,
                ),
                Vec2::splat(icon_side),
            );
            egui_pop_core::icon::registry::resolve(icon, "drag ghost")
                .unwrap_or(egui_pop_core::icon::PLACEHOLDER)
                .paint(&faded, icon_rect, style.text);
            faded.galley(
                Pos2::new(
                    icon_rect.right() + data.padding_x,
                    rect.center().y - galley.size().y / 2.0,
                ),
                galley,
                style.text,
            );
            rect
        }
    };
    if let Some((name, builtin)) = verdict.and_then(Verdict::icon) {
        let badge = &kit.drag_verdict;
        let side = badge.data.height.max(12.0);
        // On a thumbnail's corner; after an object's chip, clear of its
        // name.
        let centre = match ghost {
            Ghost::Object { .. } => Pos2::new(rect.right() + side / 2.0 + 2.0, rect.center().y),
            _ => Pos2::new(rect.right(), rect.bottom()),
        };
        let r = Rect::from_center_size(centre, Vec2::splat(side));
        let refused = verdict == Some(Verdict::Refuses);
        let state = State::REST.with(State::DISABLED, refused);
        badge.paint(
            &KitCx {
                painter,
                ppp: cx.ppp,
            },
            &Part {
                rect: r,
                room: r,
                state,
                label: None,
            },
        );
        let icon = egui_pop_core::icon::registry::lookup(name)
            .or_else(|| egui_pop_core::icon::Icon::by_name(builtin))
            .unwrap_or(egui_pop_core::icon::PLACEHOLDER);
        icon.paint(painter, r.shrink(side * 0.2), badge.style(state).text);
    }
    rect
}

/// Paints what a drop would do, or why not, under the ghost: the kit's
/// `tooltip`, as a hover's.
fn paint_hint(painter: &egui::Painter, ghost: Rect, at: Pos2, text: &str) {
    use egui_pop_core::kit::{Kit, KitCx, Part, State};
    let ctx = painter.ctx();
    let kit = Kit::of(ctx);
    let tokens = egui_pop_core::theme::Tokens::of(ctx);
    let font = egui::FontId::proportional(tokens.font.body);
    let galley =
        ctx.fonts_mut(|f| f.layout_no_wrap(text.to_string(), font, egui::Color32::PLACEHOLDER));
    let tip = &kit.tooltip;
    let pad = Vec2::new(tip.data.padding_x, tip.data.padding_y);
    let top = ghost.bottom().max(at.y) + tip.data.offset.max(4.0);
    let rect = Rect::from_min_size(Pos2::new(ghost.left(), top), galley.size() + pad * 2.0);
    tip.paint_part(
        &KitCx {
            painter,
            ppp: ctx.pixels_per_point(),
        },
        &Part {
            rect,
            room: rect.shrink2(pad),
            state: State::REST,
            label: Some(&galley),
        },
    );
}

/// Registers egui-pop's listener of `pop.drag.drop`.
pub(super) fn install(kernel: &dyn Bus) {
    let listened = kernel.listen::<DragDrop>(
        TARGET,
        ListenOpts::new().owner(OWNER).priority(1000),
        |d, did| {
            did.push(format!("{TARGET}: `{}` in `{}`", d.target, d.window));
            Ok(())
        },
    );
    debug_assert!(listened.is_ok(), "{listened:?}");
}
