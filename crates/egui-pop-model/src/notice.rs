//! Notices: one message for people (an error, a warning, a success, a
//! piece of information, a question), raised once and shown by whichever
//! views an application's policy picks.
//!
//! A [`Notice`] is plain data, without egui: a headless process (a
//! background service, a node on another machine) raises the same fact
//! an interface does. It is said on the bus as `pop.notice.raised`
//! ([`points::RAISED`]); a condition that ends is said as
//! `pop.notice.resolved`, a notice read as `pop.notice.seen` and one put
//! away by the user as `pop.notice.dismissed`, each a [`NoticeIds`].
//! [`NoticeStore`] keeps the last notices raised, bounded.
//!
//! ```
//! use egui_pop_model::notice::{Notice, Origin, Severity};
//!
//! let n = Notice::error("cloudy was not added")
//!     .reason("The network found no route to it.")
//!     .hint("Check that cloudy is on and on the same network.")
//!     .details("cannot enrol with cloudy: connect: No route to host (os error 113)")
//!     .origin(Origin::User)
//!     .subject("node:cloudy")
//!     .place("settings/storage/nodes")
//!     .action("nodes.add", "Try again");
//! assert_eq!(n.severity, Severity::Error);
//! assert_eq!(n.actions[0].label, "Try again");
//! ```
//!
//! The JSON shape is stable: fields are added, never renamed, and
//! [`VERSION`] (`v`) rises when a field changes meaning. Empty fields are
//! left out.
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>

pub mod route;

use std::collections::VecDeque;
use std::fmt;

use serde::{Deserialize, Serialize};

/// The version of the notice's JSON shape (`v`).
pub const VERSION: u32 = 1;

/// The bus points of notices, by name (egui-pop declares them; a process
/// without egui-pop publishes on them by these names).
pub mod points {
    /// A notice is raised: a [`super::Notice`].
    pub const RAISED: &str = "pop.notice.raised";
    /// A condition ended: a [`super::NoticeIds`].
    pub const RESOLVED: &str = "pop.notice.resolved";
    /// Notices were read (shown to the user and acknowledged): a
    /// [`super::NoticeIds`].
    pub const SEEN: &str = "pop.notice.seen";
    /// Notices were put away by the user: a [`super::NoticeIds`].
    pub const DISMISSED: &str = "pop.notice.dismissed";
}

/// A notice's id: unique in the process that raised it (`n42`); a notice
/// from another node carries that node's name before it (`cloudy/n42`).
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NoticeId(String);

impl NoticeId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The `n`th id of a process (`n<seq>`).
    pub fn nth(seq: u64) -> Self {
        Self(format!("n{seq}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether no id was given yet (the store gives one when it is raised).
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Display for NoticeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for NoticeId {
    fn from(s: &str) -> Self {
        Self::new(s)
    }
}

impl From<String> for NoticeId {
    fn from(s: String) -> Self {
        Self(s)
    }
}

/// How serious a notice is.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Worth knowing; nothing to do.
    #[default]
    Info,
    /// An outcome the user waited for.
    Success,
    /// Done, but partly or with a risk; the user may act.
    Warning,
    /// Not done; the user must act or accept the loss.
    Error,
}

/// What kind of fact a notice is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Something happened, once.
    #[default]
    Event,
    /// A state that lasts until it is resolved (a node offline, a disk
    /// full): `pop.notice.resolved` ends it.
    Condition,
    /// A question waiting for the user's answer.
    Ask,
}

/// Where a notice comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    /// The user's own action: they are looking.
    #[default]
    User,
    /// Background work (jobs, schedulers, watchers).
    Background,
    /// Another node (its name in [`Notice::node`]).
    Node,
    /// The system: start-up, a crash, the graphics device, a disk.
    System,
}

/// A button of a notice: the command or action it runs, by id, and its
/// label.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NoticeAction {
    pub id: String,
    pub label: String,
}

impl NoticeAction {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// One message for people: see the [module](self).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
#[must_use]
pub struct Notice {
    /// The version of its JSON shape ([`VERSION`]).
    #[serde(default = "version")]
    pub v: u32,
    /// Its id; empty until it is raised (the store gives one).
    #[serde(default, skip_serializing_if = "NoticeId::is_empty")]
    pub id: NoticeId,
    /// When it happened, in milliseconds since 1970 (UTC); 0 until it is
    /// raised (raising it sets now).
    #[serde(default)]
    pub at_ms: u64,
    pub severity: Severity,
    #[serde(default)]
    pub kind: Kind,
    #[serde(default)]
    pub origin: Origin,
    /// What happened, in the user's words: "cloudy was not added".
    pub headline: String,
    /// Why, in the user's words, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// What the user can do about it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// The technical chain (an error's sources), copyable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// Its buttons, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<NoticeAction>,
    /// What it is about (a photo, a job, a node: `node:cloudy`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Where it happened in the interface (a window, a panel, a page:
    /// `settings/storage/nodes`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The node it happened on, for a notice from another node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
}

fn version() -> u32 {
    VERSION
}

/// A blank text is no text.
fn some(text: impl Into<String>) -> Option<String> {
    Some(text.into()).filter(|t| !t.trim().is_empty())
}

impl Notice {
    pub fn new(severity: Severity, headline: impl Into<String>) -> Self {
        Self {
            v: VERSION,
            id: NoticeId::default(),
            at_ms: 0,
            severity,
            kind: Kind::Event,
            origin: Origin::User,
            headline: headline.into(),
            reason: None,
            hint: None,
            details: None,
            actions: Vec::new(),
            subject: None,
            place: None,
            node: None,
        }
    }

    pub fn info(headline: impl Into<String>) -> Self {
        Self::new(Severity::Info, headline)
    }

    pub fn success(headline: impl Into<String>) -> Self {
        Self::new(Severity::Success, headline)
    }

    pub fn warning(headline: impl Into<String>) -> Self {
        Self::new(Severity::Warning, headline)
    }

    pub fn error(headline: impl Into<String>) -> Self {
        Self::new(Severity::Error, headline)
    }

    /// Its id (by default the store gives one when it is raised).
    pub fn id(mut self, id: impl Into<NoticeId>) -> Self {
        self.id = id.into();
        self
    }

    /// When it happened, in milliseconds since 1970 (by default, when it
    /// is raised).
    pub fn at_ms(mut self, at_ms: u64) -> Self {
        self.at_ms = at_ms;
        self
    }

    pub fn kind(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }

    /// A condition: it lasts until it is resolved.
    pub fn condition(self) -> Self {
        self.kind(Kind::Condition)
    }

    /// A question waiting for the user's answer.
    pub fn ask(self) -> Self {
        self.kind(Kind::Ask)
    }

    pub fn origin(mut self, origin: Origin) -> Self {
        self.origin = origin;
        self
    }

    /// Why (left out when blank).
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = some(reason);
        self
    }

    /// What to do (left out when blank).
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = some(hint);
        self
    }

    /// The technical chain (left out when blank).
    pub fn details(mut self, details: impl Into<String>) -> Self {
        self.details = some(details);
        self
    }

    /// The chain of an error and its sources, one per line.
    pub fn details_from(self, err: &(dyn std::error::Error + 'static)) -> Self {
        let mut chain = err.to_string();
        let mut source = err.source();
        while let Some(s) = source {
            chain.push('\n');
            chain.push_str(&s.to_string());
            source = s.source();
        }
        self.details(chain)
    }

    /// A button, after the others.
    pub fn action(mut self, id: impl Into<String>, label: impl Into<String>) -> Self {
        self.actions.push(NoticeAction::new(id, label));
        self
    }

    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = some(subject);
        self
    }

    pub fn place(mut self, place: impl Into<String>) -> Self {
        self.place = some(place);
        self
    }

    /// The node it happened on; its origin becomes [`Origin::Node`].
    pub fn node(mut self, node: impl Into<String>) -> Self {
        self.node = some(node);
        if self.node.is_some() {
            self.origin = Origin::Node;
        }
        self
    }
}

/// The notices a `pop.notice.resolved`, `pop.notice.seen` or
/// `pop.notice.dismissed` names.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NoticeIds {
    pub ids: Vec<NoticeId>,
}

impl NoticeIds {
    pub fn new(ids: impl IntoIterator<Item = NoticeId>) -> Self {
        Self {
            ids: ids.into_iter().collect(),
        }
    }

    /// One notice.
    pub fn one(id: impl Into<NoticeId>) -> Self {
        Self {
            ids: vec![id.into()],
        }
    }
}

/// A notice as the store keeps it: whether it was seen, and for a
/// condition whether it was resolved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kept {
    pub notice: Notice,
    #[serde(default)]
    pub seen: bool,
    #[serde(default)]
    pub resolved: bool,
}

/// The last notices raised, oldest first, at most [`NoticeStore::bound`]:
/// the oldest goes when a new one comes past it. Seen and resolved
/// notices are marked; dismissed ones leave.
#[derive(Clone, Debug)]
pub struct NoticeStore {
    kept: VecDeque<Kept>,
    bound: usize,
    next: u64,
}

impl Default for NoticeStore {
    fn default() -> Self {
        Self::new(NoticeStore::DEFAULT_BOUND)
    }
}

impl NoticeStore {
    /// How many notices a store keeps by default.
    pub const DEFAULT_BOUND: usize = 200;

    /// A store keeping at most `bound` notices (at least one).
    pub fn new(bound: usize) -> Self {
        Self {
            kept: VecDeque::new(),
            bound: bound.max(1),
            next: 1,
        }
    }

    pub fn bound(&self) -> usize {
        self.bound
    }

    /// The id the next notice raised without one gets.
    pub fn next_id(&mut self) -> NoticeId {
        let id = NoticeId::nth(self.next);
        self.next += 1;
        id
    }

    /// Keeps `notice` (one with the same id is replaced, in its place);
    /// the oldest leaves past the bound.
    pub fn add(&mut self, notice: Notice) {
        if let Some(k) = self.kept.iter_mut().find(|k| k.notice.id == notice.id) {
            *k = Kept {
                notice,
                seen: false,
                resolved: false,
            };
            return;
        }
        self.kept.push_back(Kept {
            notice,
            seen: false,
            resolved: false,
        });
        while self.kept.len() > self.bound {
            self.kept.pop_front();
        }
    }

    /// Marks `ids` resolved; how many it held.
    pub fn resolve(&mut self, ids: &[NoticeId]) -> usize {
        self.mark(ids, |k| k.resolved = true)
    }

    /// Marks `ids` seen; how many it held.
    pub fn see(&mut self, ids: &[NoticeId]) -> usize {
        self.mark(ids, |k| k.seen = true)
    }

    /// Drops `ids`; how many it held.
    pub fn dismiss(&mut self, ids: &[NoticeId]) -> usize {
        let before = self.kept.len();
        self.kept.retain(|k| !ids.contains(&k.notice.id));
        before - self.kept.len()
    }

    fn mark(&mut self, ids: &[NoticeId], f: impl Fn(&mut Kept)) -> usize {
        let mut n = 0;
        for k in self.kept.iter_mut().filter(|k| ids.contains(&k.notice.id)) {
            f(k);
            n += 1;
        }
        n
    }

    /// A notice kept, by id.
    pub fn get(&self, id: &NoticeId) -> Option<&Kept> {
        self.kept.iter().find(|k| &k.notice.id == id)
    }

    /// The notices kept, oldest first.
    pub fn list(&self) -> impl Iterator<Item = &Kept> {
        self.kept.iter()
    }

    pub fn len(&self) -> usize {
        self.kept.len()
    }

    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }
}
