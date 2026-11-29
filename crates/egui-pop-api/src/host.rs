//! The host: the application's kernel, which egui-pop wraps (ADR 0010).
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! egui-pop keeps the interface's part: command declarations (name,
//! keys, `when`, menus) feeding the menus, the palette, the keymap and the
//! traces; focus, overlays, layout, theme and interface settings. The
//! application's part goes through a [`Host`]:
//!
//! - [`Host::dispatch`] runs a command, now or later ([`Reply`]), so a
//!   long or remote command never holds a frame;
//! - an event journal ([`Host::publish`], [`Host::since`],
//!   [`Host::last_seq`]): each event has a sequence number, a source and
//!   a cause, and tests and the debug bridge read it since a sequence
//!   number instead of sleeping. A host keeps it in a [`Journal`] it
//!   hands out ([`Host::journal`]), or on its own bus (it answers
//!   `publish`, `since` and `last_seq` itself), or not at all: egui-pop
//!   then keeps one in memory, as `LocalHost` does. When the
//!   application's bus offers the contract's journal and the host keeps
//!   none of its own (`LocalHost` keeps none then), the journal is the
//!   bus's: one per process (`crate::bus::HOST_JOURNAL`);
//! - the value store holding settings ([`Host::store`]);
//! - the owner of the application's histories ([`Host::history`], ADR
//!   0014): its scopes, their steps and labels ("Undo exposure change"),
//!   undo, redo and jump. egui-pop owns the keys, the commands and the
//!   steps around them (`edit.undo`, `edit.redo`, `edit.jump`, ADR 0011)
//!   and routes Ctrl+Z by focus; the owner says what an undo is. The
//!   default undoes the store's application history;
//! - a [`Waker`] the host calls from any thread when something changed
//!   ([`Host::set_waker`]);
//! - where the workbench's layout is kept ([`Host::layout_document`]):
//!   one document by default, a workspace's own, or none (the host keeps
//!   it);
//! - the owner of the context stack ([`Host::contexts`]): the kernel's,
//!   or egui-pop's `LocalContexts` by default;
//! - the owner of the clipboard ([`Host::clipboard`]): the kernel's, or
//!   egui-pop's `LocalClipboard` by default; and the history groups a
//!   paste is made in ([`Host::begin_group`], [`Host::end_group`]): the
//!   store's by default.
//!
//! [`LocalHost`] is the default: commands run in-process on the
//! interface thread (their handlers given to `Ctx::command`), the journal
//! is kept in memory. An application with its own kernel implements
//! `Host`, declares its commands with `Ctx::declare` and gives the host
//! to `AppBuilder::host`.
//!
//! ```
//! use egui_pop_api::host::{self, Dispatch, Host, Journal, Reply, Waker};
//! use egui_pop_api::{App, Ctx, Plugin, PluginError};
//! use egui_pop_model::commands::{CommandSpec, Origin};
//! use egui_pop_model::ids::{CommandId, PluginId};
//!
//! /// A kernel elsewhere: answers later, from another thread.
//! #[derive(Default)]
//! struct Remote {
//!     journal: Journal,
//!     store: egui_pop_core::binding::SharedStore,
//!     waker: Waker,
//! }
//!
//! impl Host for Remote {
//!     fn dispatch(&mut self, d: &Dispatch<'_>) -> Reply {
//!         let (pending, resolver) = host::pending();
//!         let waker = self.waker.clone();
//!         let n = d.args.as_i64().unwrap_or(0);
//!         std::thread::spawn(move || {
//!             resolver.resolve(Ok(serde_json::json!(n * 2)));
//!             waker.wake();
//!         })
//!         .join()
//!         .unwrap();
//!         Reply::Later(pending)
//!     }
//!     fn journal(&self) -> Option<&Journal> { Some(&self.journal) }
//!     fn journal_mut(&mut self) -> Option<&mut Journal> { Some(&mut self.journal) }
//!     fn store(&self) -> egui_pop_core::binding::SharedStore { self.store.clone() }
//!     fn set_waker(&mut self, waker: Waker) { self.waker = waker; }
//! }
//!
//! struct Doubler;
//! impl Plugin for Doubler {
//!     fn id(&self) -> PluginId { PluginId::from_static("doubler") }
//!     fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
//!         ctx.declare(CommandSpec::new(CommandId::from_static("doubler.go"), "Double", "Demo"))?;
//!         Ok(())
//!     }
//! }
//!
//! let mut app = App::builder().host(Remote::default()).plugin(Doubler)
//!     .build(&egui::Context::default()).unwrap();
//! let go = CommandId::from_static("doubler.go");
//! assert!(matches!(app.run(&go, serde_json::json!(21), Origin::User), Reply::Later(_)));
//! assert!(app.handle().running(&go));
//! app.settle();
//! assert_eq!(app.handle().history().last().unwrap().result, Ok(serde_json::json!(42)));
//! ```

use std::collections::VecDeque;
use std::fmt;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use egui_pop_core::binding::SharedStore;
use egui_pop_core::lock;
use egui_pop_model::commands::Origin;
use egui_pop_model::ids::{CommandId, OwnerId};
use egui_pop_model::values::{GestureId, Store};
use egui_pop_model::when::WhenContext;
use serde::Serialize;
use serde_json::Value as Json;

use crate::app::{AppHandle, Call, CommandFn};

/// A position in the journal: events are numbered from 1, in order.
pub type Seq = u64;

/// Something that happened, as the journal keeps it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Event {
    pub seq: Seq,
    /// Who did it: `user`, `agent:<name>`, a plugin, the host.
    pub source: String,
    /// The event it follows from (a command's dispatch for its result).
    pub cause: Option<Seq>,
    /// What happened: `command.dispatched`, `command.done`,
    /// `command.failed`, or the application's own names.
    pub name: String,
    pub data: Json,
}

/// How many events a [`Journal`] keeps by default.
pub const JOURNAL: usize = 1024;

/// Events in order, the oldest dropped past a capacity.
#[derive(Clone, Debug)]
pub struct Journal {
    events: VecDeque<Event>,
    next: Seq,
    capacity: usize,
}

impl Default for Journal {
    fn default() -> Self {
        Self::with_capacity(JOURNAL)
    }
}

impl Journal {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            events: VecDeque::new(),
            next: 1,
            capacity: capacity.max(1),
        }
    }

    /// Appends an event; returns its sequence number.
    pub fn publish(&mut self, source: &str, cause: Option<Seq>, name: &str, data: Json) -> Seq {
        let seq = self.next;
        self.next += 1;
        if self.events.len() == self.capacity {
            self.events.pop_front();
        }
        self.events.push_back(Event {
            seq,
            source: source.into(),
            cause,
            name: name.into(),
            data,
        });
        seq
    }

    /// The events after `seq` still kept, oldest first (`since(0)`: all).
    pub fn since(&self, seq: Seq) -> Vec<Event> {
        self.events
            .iter()
            .filter(|e| e.seq > seq)
            .cloned()
            .collect()
    }

    /// The last sequence number given (0: none yet).
    pub fn last(&self) -> Seq {
        self.next - 1
    }
}

/// Wakes the interface (asks for a frame) from any thread.
#[derive(Clone)]
pub struct Waker(Arc<dyn Fn() + Send + Sync>);

impl Waker {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Self {
        Self(Arc::new(wake))
    }

    pub fn wake(&self) {
        (self.0)();
    }
}

impl Default for Waker {
    /// Wakes nothing (before the application gives its own).
    fn default() -> Self {
        Self::new(|| {})
    }
}

impl fmt::Debug for Waker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Waker")
    }
}

type Slot = Arc<Mutex<Option<Result<Json, String>>>>;

/// A result to come, held by the interface.
#[derive(Clone, Debug)]
pub struct Pending(Slot);

/// Gives a [`Pending`] its result, from any thread.
#[derive(Debug)]
pub struct Resolver(Slot);

/// A result to come and the way to give it.
pub fn pending() -> (Pending, Resolver) {
    let slot: Slot = Arc::default();
    (Pending(slot.clone()), Resolver(slot))
}

impl Pending {
    /// The result, once given (taken once).
    pub fn take(&self) -> Option<Result<Json, String>> {
        lock(&self.0).take()
    }
}

impl Resolver {
    pub fn resolve(self, result: Result<Json, String>) {
        *lock(&self.0) = Some(result);
    }
}

/// What a dispatch gives back.
#[derive(Debug)]
pub enum Reply {
    /// The result, now.
    Done(Result<Json, String>),
    /// The result comes later; the command shows as running until then.
    Later(Pending),
}

impl Reply {
    /// The result if it is there now.
    pub fn now(self) -> Option<Result<Json, String>> {
        match self {
            Reply::Done(r) => Some(r),
            Reply::Later(_) => None,
        }
    }
}

impl PartialEq for Reply {
    /// Two results now compare by value; results to come never equal.
    fn eq(&self, other: &Self) -> bool {
        matches!((self, other), (Reply::Done(a), Reply::Done(b)) if a == b)
    }
}

/// A command handed to the host.
pub struct Dispatch<'a> {
    pub command: &'a CommandId,
    pub args: &'a Json,
    pub origin: &'a Origin,
    /// The context it runs in (its `when` held there).
    pub context: &'a WhenContext,
    /// Its `command.dispatched` event: the cause of its result.
    pub seq: Seq,
    pub app: &'a AppHandle,
    local: Option<&'a CommandFn>,
    /// Who declared it: the scope its in-process handler writes as.
    owner: Option<&'a OwnerId>,
    deferred: bool,
}

impl fmt::Debug for Dispatch<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Dispatch")
            .field("command", self.command)
            .field("args", self.args)
            .field("origin", self.origin)
            .field("seq", &self.seq)
            .field("local", &self.local.is_some())
            .finish_non_exhaustive()
    }
}

impl<'a> Dispatch<'a> {
    pub(crate) fn new(
        command: &'a CommandId,
        args: &'a Json,
        origin: &'a Origin,
        context: &'a WhenContext,
        seq: Seq,
        app: &'a AppHandle,
        local: Option<&'a CommandFn>,
    ) -> Self {
        Self {
            command,
            args,
            origin,
            context,
            seq,
            app,
            local,
            owner: None,
            deferred: false,
        }
    }

    /// Its handler runs after the dispatch.
    pub(crate) fn deferring(mut self, deferred: bool) -> Self {
        self.deferred = deferred;
        self
    }

    /// Whether this command's in-process handler runs after the dispatch
    /// returns rather than inside it: its run calls the host itself
    /// (undo and redo, `history.*`, the context stack's and the
    /// clipboard's commands), which the dispatch holds. `run_local`
    /// approves it and answers `null` at once; the interface then runs
    /// the handler and the command's result is the handler's. A host
    /// refuses such a command as any other, by answering an error
    /// without calling `run_local`.
    pub fn deferred(&self) -> bool {
        self.deferred
    }

    /// Who declared it.
    pub(crate) fn owned_by(mut self, owner: Option<&'a OwnerId>) -> Self {
        self.owner = owner;
        self
    }

    /// The plugin that declared it, if one did.
    pub fn owner(&self) -> Option<&OwnerId> {
        self.owner
    }

    /// Whether a plugin gave this command an in-process handler.
    pub fn has_local(&self) -> bool {
        self.local.is_some()
    }

    /// Runs the in-process handler, if there is one, as the plugin that
    /// declared the command: what it writes to the store is written in
    /// that plugin's scope (`egui_pop_model::values::enter_scope`).
    pub fn run_local(&self) -> Option<Result<Json, String>> {
        self.local.map(|h| {
            let _scope = self.owner.map(egui_pop_model::values::enter_scope);
            h(&Call {
                args: self.args,
                origin: self.origin,
                app: self.app,
            })
        })
    }
}

/// The application's kernel, as the interface sees it.
pub trait Host {
    /// Runs a command (its `when` already holds in `d.context`).
    fn dispatch(&mut self, d: &Dispatch<'_>) -> Reply;

    /// The host's journal, when it keeps one in memory (`LocalHost`
    /// does). `None` (the default): the host answers `publish`, `since`
    /// and `last_seq` from its own bus, or keeps no journal and egui-pop
    /// keeps one.
    fn journal(&self) -> Option<&Journal> {
        None
    }

    /// The host's journal, to append to.
    fn journal_mut(&mut self) -> Option<&mut Journal> {
        None
    }

    /// Appends an event to the host's journal; its sequence number, or
    /// `None` when the host keeps no journal (egui-pop's in-memory one
    /// keeps the event then).
    fn publish(&mut self, source: &str, cause: Option<Seq>, name: &str, data: Json) -> Option<Seq> {
        self.journal_mut()
            .map(|j| j.publish(source, cause, name, data))
    }

    /// The events after `seq`, oldest first; `None` when the host keeps
    /// no journal.
    fn since(&self, seq: Seq) -> Option<Vec<Event>> {
        self.journal().map(|j| j.since(seq))
    }

    /// The last sequence number given (0: none yet); `None` when the host
    /// keeps no journal.
    fn last_seq(&self) -> Option<Seq> {
        self.journal().map(Journal::last)
    }

    /// The value store holding settings and values.
    fn store(&self) -> SharedStore;

    /// The owner of the application's histories (ADR 0014), when the
    /// kernel keeps them. `None` (the default): egui-pop's
    /// [`StoreHistory`](crate::history::StoreHistory) over [`Host::store`],
    /// which keeps its newest `HISTORY_CAP` (500) steps per history; a
    /// host keeps more or fewer with `Store::set_history_cap`. egui-pop
    /// owns the keys, the commands and the steps around them
    /// (`edit.undo`, `edit.redo`, `edit.jump`); the owner says what an
    /// undo is.
    fn history(&mut self) -> Option<&mut dyn crate::history::History> {
        None
    }

    /// How to wake the interface; the host calls it from any thread when
    /// a result or an event arrives.
    fn set_waker(&mut self, waker: Waker);

    /// Where the host says its jobs: the application hands it the
    /// publisher of `pop.job.event` when it is built. A host whose kernel
    /// runs jobs keeps it and publishes each job fact on it, typed
    /// ([`JobEventKind`](egui_pop_model::jobs::JobEventKind)), from any
    /// thread; the jobs centre follows those events only, never journal
    /// entries by their name. Ignored by default.
    fn set_job_publisher(&mut self, publisher: crate::bus::JobPublisher) {
        let _ = publisher;
    }

    /// The document the workbench's layout is kept in, under the
    /// application's persistence directory (`AppBuilder::persist`):
    /// [`LAYOUT_DOCUMENT`] by default, a workspace's own
    /// (`workspaces/photos/layout`), asked again at each load and save.
    /// `None`: egui-pop neither loads nor saves the layout; the host keeps
    /// it (`AppHandle::layout`, `AppHandle::set_layout`). Loading and
    /// saving are the `layout.load` and `layout.save` steps.
    fn layout_document(&self) -> Option<String> {
        Some(LAYOUT_DOCUMENT.into())
    }

    /// The owner of the context stack (places and modes, ADR 0012), when
    /// the application's kernel keeps it. `None` (the default): egui-pop's
    /// own [`LocalContexts`](crate::contexts::LocalContexts), kept by
    /// `ContextsPlugin`. The interface only reads it and asks it for
    /// transitions; it never writes the stack.
    fn contexts(&mut self) -> Option<&mut dyn crate::contexts::Contexts> {
        None
    }

    /// The owner of the clipboard (ADR 0015), when the application's
    /// kernel keeps it. `None` (the default): egui-pop's own
    /// [`LocalClipboard`](crate::clipboard::LocalClipboard), kept by
    /// `ClipboardPlugin`.
    fn clipboard(&mut self) -> Option<&mut dyn crate::clipboard::Clipboard> {
        None
    }

    /// Opens a history group labelled `label` ("Paste a colour"): what is
    /// written in it until [`Host::end_group`] is one undo step. egui-pop
    /// opens one around a paste and around a cut's delete, and
    /// `AppHandle::group` opens one for the application; the writes
    /// carry it (`Set::gesture`). The default opens one through
    /// [`Host::groups`], else a group of the store; `None`: the host
    /// groups nothing.
    fn begin_group(&mut self, origin: &Origin, label: &str) -> Option<GestureId> {
        if let Some(groups) = self.groups() {
            return groups.begin(origin, label);
        }
        Some(lock(&self.store()).begin_group(origin.clone(), label))
    }

    /// The history groups of a host keeping its own history, for the
    /// groups a command opens while the host dispatches it
    /// (`Call::group`). `None` (the default): such groups are the
    /// store's, as the default [`Host::begin_group`]'s are; a host
    /// overriding `begin_group` gives its groups here too, so a
    /// command's groups reach its history.
    fn groups(&self) -> Option<Rc<dyn Groups>> {
        None
    }

    /// Ends a history group: kept as one undo step, or (`keep` false)
    /// put back as it was.
    fn end_group(&mut self, group: GestureId, keep: bool) {
        if let Some(groups) = self.groups() {
            groups.end(group, keep);
            return;
        }
        let store = self.store();
        let mut s = lock(&store);
        if keep {
            s.end(group);
        } else {
            s.cancel(group);
        }
    }
}

/// Opens and ends a host's history groups without the host itself:
/// while the host dispatches a command it is out of reach, and a
/// command's `AppHandle::group` (`Call::group`) goes through this.
/// A host keeping its own history hands one out from [`Host::groups`];
/// the default [`Host::begin_group`] and [`Host::end_group`] use it too.
pub trait Groups {
    /// Opens a group (see [`Host::begin_group`]); `None`: nothing grouped.
    fn begin(&self, origin: &Origin, label: &str) -> Option<GestureId>;
    /// Ends a group: kept, or (`keep` false) put back as it was.
    fn end(&self, group: GestureId, keep: bool);
}

/// The layout's document when the host names none of its own.
pub const LAYOUT_DOCUMENT: &str = "layout";

/// The default host: commands run in-process with their handlers, the
/// journal is in memory.
#[derive(Debug)]
pub struct LocalHost {
    journal: Journal,
    store: SharedStore,
    waker: Waker,
    layout: Option<String>,
}

impl Default for LocalHost {
    fn default() -> Self {
        Self::new(Arc::new(Mutex::new(Store::new())))
    }
}

impl LocalHost {
    /// A local host over a store.
    pub fn new(store: SharedStore) -> Self {
        Self {
            journal: Journal::default(),
            store,
            waker: Waker::default(),
            layout: Some(LAYOUT_DOCUMENT.into()),
        }
    }

    /// Where the layout is kept (see [`Host::layout_document`]); `None`:
    /// the application keeps it itself.
    pub fn with_layout_document(mut self, document: Option<&str>) -> Self {
        self.layout = document.map(Into::into);
        self
    }

    /// The waker the application gave (to wake it from a thread).
    pub fn waker(&self) -> Waker {
        self.waker.clone()
    }
}

impl Host for LocalHost {
    fn dispatch(&mut self, d: &Dispatch<'_>) -> Reply {
        Reply::Done(
            d.run_local()
                .unwrap_or_else(|| Err(format!("no handler for `{}` in this host", d.command))),
        )
    }

    fn journal(&self) -> Option<&Journal> {
        Some(&self.journal)
    }

    fn journal_mut(&mut self) -> Option<&mut Journal> {
        Some(&mut self.journal)
    }

    fn store(&self) -> SharedStore {
        self.store.clone()
    }

    fn set_waker(&mut self, waker: Waker) {
        self.waker = waker;
    }

    fn layout_document(&self) -> Option<String> {
        self.layout.clone()
    }
}

/// The journal's name for an origin: `user`, `agent:<session>`,
/// `script:<name>`... (the origin's `Display`).
pub fn source_of(origin: &Origin) -> String {
    origin.to_string()
}

/// What stands for a private command's arguments, result or error when
/// its reader does not read private data ([`redact_private`]).
pub const REDACTED: &str = "<private>";

/// Hides what a private command (`CommandSpec::private`) carries from a
/// reader that does not read private data, wherever it sits in `v`: a
/// debug-bridge answer, a snapshot, a wait's event.
///
/// The journal keeps a private command's events whole, marked
/// `"private": true` in their data (`command.dispatched`, `command.done`,
/// `command.failed`), and the `commands` collector marks its runs the
/// same way in `history`; this is the redaction at read time, per
/// reader. So a reader allowed private data (the user, the application,
/// an agent whose grant shows it) still reads a queued command's result
/// from its `command.done`, as `egui-pop-agent-mcp` does, and one that is
/// not reads [`REDACTED`] instead:
///
/// - an event (`seq`, `name`, `data`) whose data says `private: true`:
///   its `args`, `result` and `error` become [`REDACTED`];
/// - a run (`id`, `origin`, `result`) that says `private: true`: its
///   `args` become [`REDACTED`], and so does its result's value or error
///   (`{"Ok": "<private>"}`, `{"Err": "<private>"}`).
///
/// The rest is left as it is: a command's declaration (`private`,
/// `args` as a schema) is not data and is not touched.
///
/// ```
/// use egui_pop_api::host::{REDACTED, redact_private};
/// use serde_json::json;
///
/// let mut events = json!([
///     { "seq": 1, "name": "command.done", "source": "user", "cause": null,
///       "data": { "command": "library.folder", "result": "/home/me", "private": true } },
///     { "seq": 2, "name": "command.done", "source": "user", "cause": null,
///       "data": { "command": "view.zoom", "result": 2 } },
/// ]);
/// redact_private(&mut events);
/// assert_eq!(events[0]["data"]["result"], REDACTED);
/// assert_eq!(events[1]["data"]["result"], 2);
/// ```
pub fn redact_private(v: &mut Json) {
    match v {
        Json::Array(items) => items.iter_mut().for_each(redact_private),
        Json::Object(o) => {
            let event = o.contains_key("seq") && o.get("name").is_some_and(Json::is_string);
            if event
                && let Some(Json::Object(data)) = o.get_mut("data")
                && data.get("private") == Some(&Json::Bool(true))
            {
                for key in ["args", "result", "error"] {
                    if let Some(x) = data.get_mut(key) {
                        *x = Json::from(REDACTED);
                    }
                }
                return;
            }
            // A step's trace (the `steps` collector's runs) asked with
            // private arguments (`steps::PRIVATE`).
            let trace = o.contains_key("step") && o.contains_key("asked");
            if trace && o.get("private") == Some(&Json::Bool(true)) {
                for key in ["asked", "args"] {
                    if let Some(x) = o.get_mut(key) {
                        *x = Json::from(REDACTED);
                    }
                }
                match o.get_mut("result") {
                    Some(Json::Object(r)) => r.values_mut().for_each(|x| *x = Json::from(REDACTED)),
                    Some(Json::Null) | None => {}
                    Some(x) => *x = Json::from(REDACTED),
                }
                return;
            }
            let run = o.contains_key("id") && o.contains_key("origin") && o.contains_key("result");
            if run && o.get("private") == Some(&Json::Bool(true)) {
                if let Some(x) = o.get_mut("args") {
                    *x = Json::from(REDACTED);
                }
                match o.get_mut("result") {
                    Some(Json::Object(r)) => r.values_mut().for_each(|x| *x = Json::from(REDACTED)),
                    Some(x) => *x = Json::from(REDACTED),
                    None => {}
                }
                return;
            }
            o.values_mut().for_each(redact_private);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_journal_is_read_since_a_sequence_number() {
        let mut j = Journal::with_capacity(3);
        assert_eq!(j.last(), 0);
        let a = j.publish("user", None, "a", Json::Null);
        let b = j.publish("host", Some(a), "b", Json::Null);
        assert_eq!((a, b), (1, 2));
        assert_eq!(j.since(a).len(), 1);
        assert_eq!(j.since(a)[0].cause, Some(1));
        for n in 0..3 {
            j.publish("x", None, &format!("{n}"), Json::Null);
        }
        // Past the capacity, the oldest go; numbers keep counting.
        assert_eq!(j.since(0).first().map(|e| e.seq), Some(3));
        assert_eq!(j.last(), 5);
    }

    #[test]
    fn a_result_can_come_from_another_thread() {
        let (p, r) = pending();
        assert_eq!(p.take(), None);
        std::thread::spawn(move || r.resolve(Ok(Json::Bool(true))))
            .join()
            .unwrap();
        assert_eq!(p.take(), Some(Ok(Json::Bool(true))));
        assert_eq!(p.take(), None);
        assert_eq!(source_of(&Origin::User), "user");
    }
}
