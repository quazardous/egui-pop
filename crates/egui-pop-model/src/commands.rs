//! Commands: every action of the application, named. A menu, a key, the
//! palette, an agent and a test all run the same command by its id, and
//! each run says where it came from.
//!
//! A [`CommandSpec`] is declared once and the rest is derived from it
//! (its key bindings, menu entries, palette entry and agent surface).
//! The registry is generic over the handler type so an upper layer can
//! give handlers whatever context it has; [`FnHandler`] is the plain one.
//!
//! ```
//! use egui_pop_model::commands::{CommandSpec, Commands, Origin};
//! use egui_pop_model::ids::{CommandId, OwnerId};
//! use egui_pop_model::when::WhenContext;
//! use serde_json::json;
//!
//! let mut commands = Commands::new();
//! let id = CommandId::from_static("demo.echo");
//! commands
//!     .register_fn(&OwnerId::FRAMEWORK, CommandSpec::new(id.clone(), "Echo", "Demo"), |args, _| {
//!         Ok(args.clone())
//!     })
//!     .unwrap();
//! let out = commands.run(&id, json!(3), Origin::User, &WhenContext::new());
//! assert_eq!(out, Ok(json!(3)));
//! ```

mod error;
pub use error::CommandError;

use std::collections::VecDeque;
use std::fmt;

use serde::Serialize;
use serde_json::Value as Json;

use crate::ids::{CommandId, MenuId, OwnerId};
use crate::keymap::BindOptions;
use crate::registry::Registry;
use crate::when::{When, WhenContext};

/// Who asked for a command: shown in the history, and used to keep an
/// agent from fighting a human's gesture.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, serde::Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "lowercase")]
pub enum Origin {
    /// A person, with the mouse or the keyboard.
    User,
    /// An automated agent, by session.
    Agent(String),
    /// A script, by name.
    Script(String),
    /// A hardware controller, by name.
    Device(String),
    /// Another process or machine.
    Remote(String),
}

impl fmt::Display for Origin {
    /// The origin as the journal and the history name it: `user`,
    /// `agent:<session>`, `script:<name>`, `device:<name>`,
    /// `remote:<name>`.
    ///
    /// ```
    /// use egui_pop_model::commands::Origin;
    /// assert_eq!(Origin::User.to_string(), "user");
    /// assert_eq!(Origin::Agent("debug-bridge".into()).to_string(), "agent:debug-bridge");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Origin::User => f.write_str("user"),
            Origin::Agent(n) => write!(f, "agent:{n}"),
            Origin::Script(n) => write!(f, "script:{n}"),
            Origin::Device(n) => write!(f, "device:{n}"),
            Origin::Remote(n) => write!(f, "remote:{n}"),
        }
    }
}

impl Origin {
    /// Who writes a value for this origin (ADR 0016): a person writes
    /// through the framework, which may write any path; anyone else
    /// writes as itself (`agent:debug-bridge`, `script:<name>`...), so a
    /// value's declared writers apply. A name an id cannot hold is
    /// written with `_` for each character it refuses.
    pub fn writer(&self) -> OwnerId {
        let (kind, name) = match self {
            Origin::User => return OwnerId::FRAMEWORK,
            Origin::Agent(n) => ("agent", n),
            Origin::Script(n) => ("script", n),
            Origin::Device(n) => ("device", n),
            Origin::Remote(n) => ("remote", n),
        };
        let text = format!("{kind}:{name}");
        OwnerId::new(text.clone()).unwrap_or_else(|_| {
            let clean: String = text
                .chars()
                .take(128)
                .map(|c| {
                    if c.is_ascii_alphanumeric() || "._:/-".contains(c) {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            OwnerId::new(clean).unwrap_or(OwnerId::from_static("unnamed"))
        })
    }
}

/// Where a command's menu entry goes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MenuPlacement {
    pub menu: MenuId,
    pub group: String,
    pub order: i32,
}

/// One of a command's default key bindings: its keys and how it listens
/// (global or on a surface, while typing, through modals).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct KeySpec {
    pub keys: String,
    pub options: BindOptions,
}

/// A rule on a call's arguments: the argument `arg` equals `equals`
/// ([`CommandSpec::destructive_if`]).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ArgMatch {
    /// A top-level argument's name (`clash`), or a JSON Pointer into the
    /// arguments (`/options/clash`).
    pub arg: String,
    /// The value it must equal.
    pub equals: Json,
}

impl ArgMatch {
    /// Whether `args` hold `equals` at `arg`.
    pub fn matches(&self, args: &Json) -> bool {
        let found = if self.arg.starts_with('/') {
            args.pointer(&self.arg)
        } else {
            args.get(&self.arg)
        };
        found == Some(&self.equals)
    }
}

/// What a command declares.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct CommandSpec {
    /// Stable, never translated: `view.palette`.
    pub id: CommandId,
    pub title: String,
    pub category: String,
    /// What it does, for the palette and agents.
    pub description: String,
    /// Where the command applies; empty: everywhere.
    pub when: String,
    /// When its menu entries show ticked (a toggle that is on, the theme
    /// in use); empty: never.
    pub checked: String,
    /// Its default key bindings (`Ctrl+K`, `Ctrl+K Ctrl+S`).
    pub keys: Vec<KeySpec>,
    /// Its menu entries.
    pub menus: Vec<MenuPlacement>,
    /// Listed in the command palette.
    pub palette: bool,
    /// Offered to agents through the debug bridge.
    pub agent: bool,
    /// It only reads: running it changes nothing in the application
    /// (`about.read`, `value.get`). The debug bridge reports it
    /// (`commands.run` does not mutate then) and a read-only bridge runs
    /// only these.
    pub read_only: bool,
    /// It destroys or discards what cannot easily be had back (deletes
    /// files, empties a trash, drops unsaved work). Asked by anyone but
    /// the user (an agent), it waits for the user to confirm it first:
    /// the agent socket asks, through a dialog. The user's own runs are
    /// never asked.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub destructive: bool,
    /// The calls that are destructive by their arguments, when the
    /// command is not destructive whole: a run whose arguments match one
    /// of these ([`CommandSpec::destructive_if`]) is asked about as a
    /// destructive command's is; the others run at once. An export that
    /// only overwrites with `clash: "overwrite"` says so here.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub destructive_if: Vec<ArgMatch>,
    /// Its result carries the user's private data: places (GPS), people
    /// (faces, names), absolute file paths. An agent whose grant
    /// withholds private data is refused it (the agent socket's
    /// `Grant::private`); the user's own runs are never held.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub private: bool,
    /// Its arguments: a JSON Schema ([`CommandSpec::schema`]), or a free
    /// description (an example, a text); `null` when it takes none. A
    /// schema (an object of schema keywords naming a `type`, see
    /// `egui_pop_core::debug::is_schema`) is enforced: a run whose
    /// arguments do not match is refused before its handler, whoever
    /// asks it (`command.refused`, `by: "pop.command.args"`). A free
    /// description checks nothing.
    pub args: Json,
    /// Its icon's name (`save`, `phosphor:export`, `my-plugin:crop`):
    /// every surface running the command shows it. Checked against the
    /// icon vocabulary when the application resolves its declarations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The icon shown instead while `checked` holds (eye-off for a
    /// toggle whose icon is the eye).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_on: Option<String>,
    /// A note at the end of its menu entries, muted, in the keys' column
    /// (a version, "sessions kept"); its keys, if any, come first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub menu_note: Option<String>,
    /// It opens a page outside the application: its menu entries end
    /// with ↗.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub opens_link: bool,
}

impl CommandSpec {
    pub fn new(id: CommandId, title: &str, category: &str) -> Self {
        Self {
            id,
            title: title.into(),
            category: category.into(),
            description: String::new(),
            when: String::new(),
            checked: String::new(),
            keys: Vec::new(),
            menus: Vec::new(),
            palette: true,
            agent: true,
            read_only: false,
            destructive: false,
            destructive_if: Vec::new(),
            private: false,
            args: Json::Null,
            icon: None,
            icon_on: None,
            menu_note: None,
            opens_link: false,
        }
    }

    /// Its icon, by name: egui-pop's (`save`), a Phosphor glyph's
    /// (`phosphor:export`) or a registered one (`my-plugin:crop`).
    /// Declared once, shown by every surface running the command.
    pub fn icon(mut self, name: &str) -> Self {
        self.icon = Some(name.into());
        self
    }

    /// The icon shown while its `checked` clause holds, by name.
    pub fn icon_on(mut self, name: &str) -> Self {
        self.icon_on = Some(name.into());
        self
    }

    /// A note at the end of its menu entries ([`CommandSpec::menu_note`]).
    pub fn menu_note(mut self, note: &str) -> Self {
        self.menu_note = Some(note.into());
        self
    }

    /// Its menu entries end with ↗: it opens a page outside the
    /// application ([`CommandSpec::opens_link`]).
    pub fn opens_link(mut self, link: bool) -> Self {
        self.opens_link = link;
        self
    }

    /// The icon's name to show: `icon_on` while checked (when declared),
    /// else `icon`.
    pub fn icon_for(&self, checked: bool) -> Option<&str> {
        if checked && let Some(on) = &self.icon_on {
            return Some(on);
        }
        self.icon.as_deref()
    }

    pub fn when(mut self, when: &str) -> Self {
        self.when = when.into();
        self
    }

    /// Ticks its menu entries when the clause holds.
    pub fn checked(mut self, clause: &str) -> Self {
        self.checked = clause.into();
        self
    }

    pub fn description(mut self, text: &str) -> Self {
        self.description = text.into();
        self
    }

    /// Adds a default global key binding (a text input keeps plain
    /// keys, see `keymap::Typing`).
    pub fn key(self, keys: &str) -> Self {
        self.key_with(keys, BindOptions::global())
    }

    /// Adds a default key binding listening as `options` say: on a
    /// surface, while typing, through modals.
    pub fn key_with(mut self, keys: &str, options: BindOptions) -> Self {
        self.keys.push(KeySpec {
            keys: keys.into(),
            options,
        });
        self
    }

    /// Adds a menu entry.
    pub fn menu(mut self, menu: MenuId, group: &str, order: i32) -> Self {
        self.menus.push(MenuPlacement {
            menu,
            group: group.into(),
            order,
        });
        self
    }

    /// Kept out of the palette.
    pub fn hidden(mut self) -> Self {
        self.palette = false;
        self
    }

    /// Kept away from agents.
    pub fn no_agent(mut self) -> Self {
        self.agent = false;
        self
    }

    /// It only reads: running it changes nothing in the application (no
    /// value, file, window or state of any kind). Say it only when true:
    /// a read-only debug bridge runs these and refuses the others.
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// It destroys or discards what cannot easily be had back
    /// ([`CommandSpec::destructive`]): an agent's run waits for the
    /// user's confirmation.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// A call whose argument `arg` equals `value` is destructive
    /// ([`CommandSpec::destructive_if`]): an agent's run with it waits
    /// for the user's confirmation, other runs do not. `arg` is a
    /// top-level argument's name, or a JSON Pointer (`/options/clash`).
    /// Several rules: any one matching makes the call destructive.
    /// [`CommandSpec::destructive`] still makes every call destructive.
    pub fn destructive_if(mut self, arg: &str, value: Json) -> Self {
        self.destructive_if.push(ArgMatch {
            arg: arg.into(),
            equals: value,
        });
        self
    }

    /// Whether a call with `args` is destructive: the command is
    /// ([`CommandSpec::destructive`]), or its arguments match one of
    /// [`CommandSpec::destructive_if`].
    pub fn is_destructive(&self, args: &Json) -> bool {
        self.destructive || self.destructive_if.iter().any(|m| m.matches(args))
    }

    /// Its result carries private data ([`CommandSpec::private`]): an
    /// agent whose grant withholds private data is refused it. A command
    /// whose result only partly is private may instead leave the private
    /// parts out for such an agent (the agent socket's
    /// `grants::reads_private`).
    pub fn private(mut self) -> Self {
        self.private = true;
        self
    }

    /// Describes the arguments ([`CommandSpec::args`]): a JSON Schema is
    /// enforced, a free description (an example) only shown.
    pub fn args(mut self, args: Json) -> Self {
        self.args = args;
        self
    }

    /// Its arguments' JSON Schema, enforced before every run: arguments
    /// that do not match are refused before the handler runs
    /// (`command.refused`, `by: "pop.command.args"`). The checked subset
    /// is `egui_pop_core::schema`'s (types, `required`, `enum`, ranges,
    /// lengths, `items`, `additionalProperties`, combinators). `null`
    /// arguments are checked as `{}` when the schema is an object's. The
    /// same as [`CommandSpec::args`], said for what it is.
    pub fn schema(self, schema: Json) -> Self {
        self.args(schema)
    }
}

/// The plain handler: arguments and origin in, a JSON result out.
pub type FnHandler = Box<dyn Fn(&Json, &Origin) -> Result<Json, String> + Send + Sync>;

/// Why a command could not be registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegisterError {
    /// Its `when` clause does not parse.
    BadWhen { id: CommandId, error: String },
    /// The id is taken.
    Duplicate { id: CommandId, by: OwnerId },
}

impl fmt::Display for RegisterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegisterError::BadWhen { id, error } => write!(f, "command `{id}`: {error}"),
            RegisterError::Duplicate { id, by } => {
                write!(f, "command `{id}` is already declared by `{by}`")
            }
        }
    }
}

impl std::error::Error for RegisterError {}

/// Why a command did not run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "refused", rename_all = "snake_case")]
pub enum RunRefused {
    Unknown { id: String },
    NotHere { id: String, when: String },
}

impl fmt::Display for RunRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunRefused::Unknown { id } => write!(f, "no command `{id}`"),
            RunRefused::NotHere { id, when } => write!(f, "`{id}` does not apply here ({when})"),
        }
    }
}

/// A registered command.
pub struct Entry<H> {
    pub spec: CommandSpec,
    when: When,
    pub handler: H,
}

impl<H> fmt::Debug for Entry<H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry").field("spec", &self.spec).finish()
    }
}

/// One run, as the history keeps it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Run {
    pub id: CommandId,
    pub args: Json,
    pub origin: Origin,
    pub result: Result<Json, String>,
}

/// How many runs the history keeps.
pub const HISTORY: usize = 256;

/// The commands, by id, each owned.
pub struct Commands<H = FnHandler> {
    entries: Registry<CommandId, Entry<H>>,
    history: VecDeque<Run>,
}

impl<H> Default for Commands<H> {
    fn default() -> Self {
        Self {
            entries: Registry::new(),
            history: VecDeque::new(),
        }
    }
}

impl<H> fmt::Debug for Commands<H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Commands")
            .field("ids", &self.specs().map(|s| &s.id).collect::<Vec<_>>())
            .field("history", &self.history.len())
            .finish()
    }
}

impl<H> Commands<H> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Declares a command; a second declaration of an id is refused.
    pub fn register(
        &mut self,
        owner: &OwnerId,
        spec: CommandSpec,
        handler: H,
    ) -> Result<(), RegisterError> {
        let when = When::parse(&spec.when).map_err(|error| RegisterError::BadWhen {
            id: spec.id.clone(),
            error,
        })?;
        When::parse(&spec.checked).map_err(|error| RegisterError::BadWhen {
            id: spec.id.clone(),
            error: format!("checked: {error}"),
        })?;
        let id = spec.id.clone();
        self.entries
            .insert(
                owner,
                id,
                Entry {
                    spec,
                    when,
                    handler,
                },
            )
            .map_err(|t| RegisterError::Duplicate { id: t.id, by: t.by })
    }

    pub fn spec(&self, id: &CommandId) -> Option<&CommandSpec> {
        self.entries.get(id).map(|e| &e.spec)
    }

    pub fn owner(&self, id: &CommandId) -> Option<&OwnerId> {
        self.entries.owner(id)
    }

    /// Every declared command, by id.
    pub fn specs(&self) -> impl Iterator<Item = &CommandSpec> {
        self.entries.iter().map(|(_, s)| &s.item.spec)
    }

    /// Whether a command applies in a context.
    pub fn applies(&self, id: &CommandId, cx: &WhenContext) -> bool {
        self.entries.get(id).is_some_and(|e| e.when.eval(cx))
    }

    /// The commands that apply in a context.
    pub fn available(&self, cx: &WhenContext) -> Vec<&CommandSpec> {
        self.entries
            .iter()
            .filter(|(_, s)| s.item.when.eval(cx))
            .map(|(_, s)| &s.item.spec)
            .collect()
    }

    /// Palette commands whose category, title or id contains every word of
    /// `query`, in that context, best first: a title starting with the
    /// query, then one with a word starting with each query word, then
    /// the rest, each by title.
    pub fn search(&self, query: &str, cx: &WhenContext) -> Vec<&CommandSpec> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        let q = query.trim().to_lowercase();
        let mut hits: Vec<(u8, &CommandSpec)> = self
            .available(cx)
            .into_iter()
            .filter(|s| s.palette)
            .filter_map(|s| {
                let hay = format!("{} {} {}", s.category, s.title, s.id).to_lowercase();
                if !words.iter().all(|w| hay.contains(w)) {
                    return None;
                }
                let title = s.title.to_lowercase();
                let rank = if !q.is_empty() && title.starts_with(&q) {
                    0
                } else if words.iter().all(|w| {
                    hay.split(|c: char| !c.is_alphanumeric())
                        .any(|t| t.starts_with(w.as_str()))
                }) {
                    1
                } else {
                    2
                };
                Some((rank, s))
            })
            .collect();
        hits.sort_by(|a, b| (a.0, &a.1.title).cmp(&(b.0, &b.1.title)));
        hits.into_iter().map(|(_, s)| s).collect()
    }

    /// The handler of a command that may run here.
    pub fn prepare(&self, id: &CommandId, cx: &WhenContext) -> Result<&H, RunRefused> {
        let entry = self
            .entries
            .get(id)
            .ok_or_else(|| RunRefused::Unknown { id: id.to_string() })?;
        if entry.when.eval(cx) {
            Ok(&entry.handler)
        } else {
            Err(RunRefused::NotHere {
                id: id.to_string(),
                when: entry.spec.when.clone(),
            })
        }
    }

    /// Keeps a run in the history (the oldest goes past [`HISTORY`]).
    pub fn record(&mut self, run: Run) {
        if self.history.len() == HISTORY {
            self.history.pop_front();
        }
        self.history.push_back(run);
    }

    /// The runs kept, oldest first.
    pub fn history(&self) -> impl Iterator<Item = &Run> {
        self.history.iter()
    }

    /// Removes one command; returns its owner.
    pub fn remove(&mut self, id: &CommandId) -> Option<OwnerId> {
        self.entries.remove(id).map(|slot| slot.owner)
    }

    /// Removes an owner's commands; returns their ids.
    pub fn remove_owner(&mut self, owner: &OwnerId) -> Vec<CommandId> {
        self.entries
            .remove_owner(owner)
            .into_iter()
            .map(|(id, _)| id)
            .collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Commands<FnHandler> {
    /// Declares a command with a plain handler.
    pub fn register_fn(
        &mut self,
        owner: &OwnerId,
        spec: CommandSpec,
        handler: impl Fn(&Json, &Origin) -> Result<Json, String> + Send + Sync + 'static,
    ) -> Result<(), RegisterError> {
        self.register(owner, spec, Box::new(handler))
    }

    /// Runs a command; refused when unknown or when it does not apply
    /// here. A refusal for an unknown id is not a run and is not kept.
    pub fn run(
        &mut self,
        id: &CommandId,
        args: Json,
        origin: Origin,
        cx: &WhenContext,
    ) -> Result<Json, String> {
        let result = match self.prepare(id, cx) {
            Ok(h) => h(&args, &origin),
            Err(e @ RunRefused::Unknown { .. }) => return Err(e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        self.record(Run {
            id: id.clone(),
            args,
            origin,
            result: result.clone(),
        });
        result
    }
}

#[cfg(test)]
mod destructive_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_call_is_destructive_whole_or_by_its_arguments() {
        let id = CommandId::from_static("library.export");
        let plain = CommandSpec::new(id.clone(), "Export", "Library");
        assert!(!plain.is_destructive(&json!({ "clash": "overwrite" })));

        let whole = plain.clone().destructive();
        assert!(whole.is_destructive(&Json::Null));
        assert!(whole.destructive_if.is_empty());

        let by_args = plain
            .destructive_if("clash", json!("overwrite"))
            .destructive_if("/options/purge", json!(true));
        assert!(!by_args.destructive);
        assert!(!by_args.is_destructive(&Json::Null));
        assert!(!by_args.is_destructive(&json!({ "clash": "rename" })));
        assert!(by_args.is_destructive(&json!({ "clash": "overwrite" })));
        assert!(!by_args.is_destructive(&json!({ "options": { "purge": false } })));
        assert!(by_args.is_destructive(&json!({ "options": { "purge": true } })));
        let shown = serde_json::to_value(&by_args).unwrap();
        assert_eq!(
            shown["destructive_if"][0],
            json!({ "arg": "clash", "equals": "overwrite" })
        );
        assert!(shown.get("destructive").is_none());
    }
}
