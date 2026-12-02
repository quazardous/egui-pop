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

use std::collections::{BTreeMap, VecDeque};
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

/// A button of a notice: the command or action it runs, by id, its
/// label, and the arguments the command runs with (`null`, the default,
/// for none): "Undo *this* restore", "Show *these* photos".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NoticeAction {
    pub id: String,
    pub label: String,
    /// The command's arguments; left out of the JSON when `null`.
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub args: serde_json::Value,
}

impl NoticeAction {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            args: serde_json::Value::Null,
        }
    }

    /// The arguments its command runs with.
    pub fn with_args(mut self, args: serde_json::Value) -> Self {
        self.args = args;
        self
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

    /// A button whose command runs with `args`, after the others: "Undo
    /// this restore" (`{"restore": 7}`). The arguments are kept with the
    /// notice, saved with it, and given to the command when the button
    /// runs it, from a toast, a notice site or the Notices panel.
    pub fn action_with(
        mut self,
        id: impl Into<String>,
        label: impl Into<String>,
        args: serde_json::Value,
    ) -> Self {
        self.actions
            .push(NoticeAction::new(id, label).with_args(args));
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

/// The last notices raised, oldest first, at most [`NoticeStore::bound`]
/// and none older than [`NoticeStore::max_age_ms`], whichever keeps
/// fewer: the oldest goes when a new one comes past the bound, and
/// [`NoticeStore::prune`] drops the old ones. An error not seen yet stays
/// until it is seen, past both. Seen and resolved notices are marked;
/// dismissed ones leave.
#[derive(Clone, Debug)]
pub struct NoticeStore {
    kept: VecDeque<Kept>,
    bound: usize,
    max_age_ms: u64,
    next: u64,
    rev: u64,
}

impl Default for NoticeStore {
    fn default() -> Self {
        Self::new(NoticeStore::DEFAULT_BOUND)
    }
}

/// An error not seen yet: kept past the bound and the age.
fn kept_anyway(k: &Kept) -> bool {
    !k.seen && k.notice.severity == Severity::Error
}

impl NoticeStore {
    /// How many notices a store keeps by default.
    pub const DEFAULT_BOUND: usize = 500;

    /// How old a notice a store keeps by default: 30 days, in
    /// milliseconds.
    pub const DEFAULT_MAX_AGE_MS: u64 = 30 * 24 * 60 * 60 * 1000;

    /// A store keeping at most `bound` notices (at least one), for
    /// [`NoticeStore::DEFAULT_MAX_AGE_MS`].
    pub fn new(bound: usize) -> Self {
        Self {
            kept: VecDeque::new(),
            bound: bound.max(1),
            max_age_ms: Self::DEFAULT_MAX_AGE_MS,
            next: 1,
            rev: 0,
        }
    }

    /// Keeping notices for `max_age_ms` milliseconds.
    pub fn with_max_age(mut self, max_age_ms: u64) -> Self {
        self.max_age_ms = max_age_ms;
        self
    }

    pub fn bound(&self) -> usize {
        self.bound
    }

    /// Keeps at most `bound` notices (at least one), none older than
    /// `max_age_ms` (errors not seen yet aside), from now on.
    pub fn set_limits(&mut self, bound: usize, max_age_ms: u64) {
        self.bound = bound.max(1);
        self.max_age_ms = max_age_ms;
        self.trim();
    }

    /// How old a notice it keeps, in milliseconds.
    pub fn max_age_ms(&self) -> u64 {
        self.max_age_ms
    }

    /// A number that changes whenever what it keeps changes (to save it
    /// when it moved).
    pub fn rev(&self) -> u64 {
        self.rev
    }

    /// The id the next notice raised without one gets.
    pub fn next_id(&mut self) -> NoticeId {
        let id = NoticeId::nth(self.next);
        self.next += 1;
        id
    }

    /// Keeps `notice` (one with the same id is replaced, in its place);
    /// the oldest leaves past the bound, unless it is an error not seen
    /// yet.
    pub fn add(&mut self, notice: Notice) {
        self.rev += 1;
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
        self.trim();
    }

    /// Drops the oldest notices past the bound, errors not seen yet
    /// aside.
    fn trim(&mut self) {
        let mut over = self.kept.len().saturating_sub(self.bound);
        if over == 0 {
            return;
        }
        self.kept.retain(|k| {
            if over > 0 && !kept_anyway(k) {
                over -= 1;
                false
            } else {
                true
            }
        });
    }

    /// Drops the notices older than [`NoticeStore::max_age_ms`] at
    /// `now_ms` (milliseconds since 1970), errors not seen yet aside; how
    /// many it dropped.
    pub fn prune(&mut self, now_ms: u64) -> usize {
        let since = now_ms.saturating_sub(self.max_age_ms);
        let before = self.kept.len();
        self.kept
            .retain(|k| k.notice.at_ms >= since || kept_anyway(k));
        let dropped = before - self.kept.len();
        if dropped > 0 {
            self.rev += 1;
        }
        dropped
    }

    /// Marks `ids` resolved; how many it held.
    pub fn resolve(&mut self, ids: &[NoticeId]) -> usize {
        self.mark(ids, |k| k.resolved = true)
    }

    /// Marks `ids` seen; how many it held.
    pub fn see(&mut self, ids: &[NoticeId]) -> usize {
        let n = self.mark(ids, |k| k.seen = true);
        // An error seen may go now.
        self.trim();
        n
    }

    /// Drops `ids`; how many it held.
    pub fn dismiss(&mut self, ids: &[NoticeId]) -> usize {
        let before = self.kept.len();
        self.kept.retain(|k| !ids.contains(&k.notice.id));
        let n = before - self.kept.len();
        if n > 0 {
            self.rev += 1;
        }
        n
    }

    fn mark(&mut self, ids: &[NoticeId], f: impl Fn(&mut Kept)) -> usize {
        let mut n = 0;
        for k in self.kept.iter_mut().filter(|k| ids.contains(&k.notice.id)) {
            f(k);
            n += 1;
        }
        if n > 0 {
            self.rev += 1;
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

    /// What it keeps, as its document (`routes` left empty).
    pub fn to_doc(&self) -> NoticesDoc {
        NoticesDoc {
            notices: self.kept.iter().cloned().collect(),
            routes: BTreeMap::new(),
            next: self.next,
        }
    }

    /// Takes back the notices of a document saved before: they come
    /// first, oldest first, then the ones kept since (a saved one with
    /// the same id gives way to the one kept since); the next id goes
    /// past both; then the bound and the age at `now_ms` apply.
    pub fn restore(&mut self, doc: &NoticesDoc, now_ms: u64) {
        let since = std::mem::take(&mut self.kept);
        let mut kept: VecDeque<Kept> = doc
            .notices
            .iter()
            .filter(|k| !since.iter().any(|s| s.notice.id == k.notice.id))
            .cloned()
            .collect();
        kept.extend(since);
        self.kept = kept;
        let past = self
            .kept
            .iter()
            .filter_map(|k| k.notice.id.as_str().strip_prefix('n')?.parse::<u64>().ok())
            .max()
            .map_or(0, |n| n + 1);
        self.next = self.next.max(doc.next).max(past);
        self.rev += 1;
        self.trim();
        self.prune(now_ms);
    }
}

/// The notices kept, as saved between sessions (the `notices` document,
/// [`notices_schema`]): each notice with whether it was seen and
/// resolved, the route each was given, and the next id.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NoticesDoc {
    #[serde(default)]
    pub notices: Vec<Kept>,
    /// The route each notice was given, by id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub routes: BTreeMap<NoticeId, route::Route>,
    /// The id the next notice raised gets (`n<next>`).
    #[serde(default)]
    pub next: u64,
}

/// The `notices` document's schema: version 1; a document without a
/// version has its shape.
pub fn notices_schema() -> crate::doc::Schema {
    crate::doc::Schema::new("notices", 1).migration(0, crate::doc::same)
}
