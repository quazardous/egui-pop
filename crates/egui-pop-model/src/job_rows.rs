//! Rows an application adds to the jobs list: its own **row sources**.
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! egui-pop's jobs list shows the jobs the host publishes on
//! `pop.job.event` ([`crate::jobs`]). An application whose background work
//! is not a job of that kind (promises it waits on, links to other
//! machines, things it keeps an eye on) declares a **row source**: a
//! named set of rows it keeps up to date on the bus (`pop.jobs.rows`,
//! the whole set each time; `pop.jobs.source.drop` to take it away).
//! The list merges them with its own jobs, and a filter shows some
//! sources and some states only ([`RowFilter`]).
//!
//! A row says what the list draws: its title, its state ([`RowState`]),
//! its progress when it knows it, a detail line (also its tooltip), a
//! registry symbol ([`JobBadge`]), the group it sits under, its
//! actions ([`RowAction`]: cancel, retry, open), each a command the
//! list runs with the action's arguments, when it started and ended
//! (wall clock), and the key its repeated runs fold under
//! ([`JobRow::fold`]).
//!
//! ```
//! use egui_pop_model::job_rows::{JobRow, RowAction, RowActionKind, RowState};
//! use serde_json::json;
//!
//! let row: JobRow = serde_json::from_value(json!({
//!     "id": "sync-nas",
//!     "title": "Sync with the NAS",
//!     "state": "waiting",
//!     "detail": "The NAS is asleep",
//!     "badge": { "icon": "phosphor:hard-drives", "tip": "On the NAS" },
//!     "group": "Nodes",
//!     "actions": [{ "kind": "retry", "command": "nodes.wake", "args": { "node": "nas" } }],
//! }))
//! .unwrap();
//! assert_eq!(row.state, RowState::Waiting);
//! assert!(row.state.active());
//! assert_eq!(row.actions[0], RowAction::new(RowActionKind::Retry, "nodes.wake").args(json!({ "node": "nas" })));
//! ```

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::jobs::{Job, JobBadge, JobState};

/// The source id of egui-pop's own jobs, the ones published on
/// `pop.job.event`, as the filter names them.
pub const OWN_SOURCE: &str = "egui_pop.jobs";

/// Where a row is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RowState {
    /// Not started yet.
    Queued,
    /// Going on.
    #[default]
    Running,
    /// Started, but waiting on something else (a machine, a person).
    Waiting,
    /// Ended well.
    Done,
    /// Ended badly.
    Failed,
}

impl RowState {
    /// Whether it is still to end (queued, running, waiting).
    pub fn active(self) -> bool {
        matches!(
            self,
            RowState::Queued | RowState::Running | RowState::Waiting
        )
    }

    /// Its name, as the bus and the debug bridge write it.
    pub fn name(self) -> &'static str {
        match self {
            RowState::Queued => "queued",
            RowState::Running => "running",
            RowState::Waiting => "waiting",
            RowState::Done => "done",
            RowState::Failed => "failed",
        }
    }

    /// The state an egui-pop job shows as: paused and cancelling are
    /// waiting, cancelled is done.
    pub fn of_job(state: JobState) -> RowState {
        match state {
            JobState::Running => RowState::Running,
            JobState::Paused | JobState::Cancelling => RowState::Waiting,
            JobState::Done | JobState::Cancelled => RowState::Done,
            JobState::Failed => RowState::Failed,
        }
    }
}

/// What a row's action does, for its label and its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RowActionKind {
    Cancel,
    Retry,
    Open,
}

/// An action a row offers: a button that runs `command` with `args`.
/// Its label is the kind's ("Cancel", "Retry", "Open") unless `title`
/// says otherwise.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RowAction {
    pub kind: RowActionKind,
    /// The command it runs.
    pub command: String,
    /// The command's arguments.
    #[serde(default, skip_serializing_if = "Json::is_null")]
    pub args: Json,
    /// Its label, instead of the kind's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl RowAction {
    pub fn new(kind: RowActionKind, command: impl Into<String>) -> Self {
        Self {
            kind,
            command: command.into(),
            args: Json::Null,
            title: None,
        }
    }

    pub fn args(mut self, args: Json) -> Self {
        self.args = args;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// One row of a source.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct JobRow {
    /// Unique within its source.
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub state: RowState,
    /// How far it is, 0 to 1; none when it cannot tell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<f64>,
    /// A line under its bar, also its tooltip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// A registry symbol before its title, its tip its accessible name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<JobBadge>,
    /// The group it sits under, within its source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<RowAction>,
    /// When it started, in seconds since the Unix epoch (the wall
    /// clock): the table's "When" column, its duration's start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started: Option<f64>,
    /// When it ended, in seconds since the Unix epoch: "When" for a
    /// finished row, its duration's end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<f64>,
    /// What it repeats: the same kind of work on the same target (`export
    /// album 12`). The table folds the finished, not failed, runs of one
    /// key into one row with their count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fold: Option<String>,
}

impl JobRow {
    pub fn new(id: impl Into<String>, title: impl Into<String>, state: RowState) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            state,
            ..Self::default()
        }
    }

    pub fn progress(mut self, fraction: f64) -> Self {
        self.progress = Some(fraction.clamp(0.0, 1.0));
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn badge(mut self, badge: JobBadge) -> Self {
        self.badge = Some(badge);
        self
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn action(mut self, action: RowAction) -> Self {
        self.actions.push(action);
        self
    }

    /// When it started, in seconds since the Unix epoch.
    pub fn started(mut self, at: f64) -> Self {
        self.started = Some(at);
        self
    }

    /// When it ended, in seconds since the Unix epoch.
    pub fn ended(mut self, at: f64) -> Self {
        self.ended = Some(at);
        self
    }

    /// The key its finished runs fold under: its kind and target.
    pub fn fold(mut self, key: impl Into<String>) -> Self {
        self.fold = Some(key.into());
        self
    }
}

/// A source as the list keeps it: its id, its title (the filter's
/// label), who declared it, and its rows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RowSource {
    pub id: String,
    pub title: String,
    /// Who declared it: a plugin's id, a module's. A plugin disconnected
    /// takes its sources with it.
    pub owner: String,
    pub rows: Vec<JobRow>,
}

impl RowSource {
    pub fn new(id: impl Into<String>, title: impl Into<String>, owner: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            owner: owner.into(),
            rows: Vec::new(),
        }
    }
}

/// Which states the list shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StateFilter {
    #[default]
    All,
    /// Queued, running or waiting.
    Active,
    Done,
    Failed,
}

impl StateFilter {
    pub const ALL: [StateFilter; 4] = [
        StateFilter::All,
        StateFilter::Active,
        StateFilter::Done,
        StateFilter::Failed,
    ];

    pub fn admits(self, state: RowState) -> bool {
        match self {
            StateFilter::All => true,
            StateFilter::Active => state.active(),
            StateFilter::Done => state == RowState::Done,
            StateFilter::Failed => state == RowState::Failed,
        }
    }
}

/// What the list shows: every source but the hidden ones, in the states
/// the state filter admits.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RowFilter {
    /// The sources hidden, by id ([`OWN_SOURCE`] for egui-pop's jobs).
    #[serde(default)]
    pub hidden: BTreeSet<String>,
    #[serde(default)]
    pub state: StateFilter,
}

impl RowFilter {
    /// Whether the source is shown.
    pub fn shows(&self, source: &str) -> bool {
        !self.hidden.contains(source)
    }

    /// Shows or hides a source.
    pub fn set_shown(&mut self, source: &str, shown: bool) {
        if shown {
            self.hidden.remove(source);
        } else {
            self.hidden.insert(source.into());
        }
    }

    /// Whether a row of `source` in `state` is shown.
    pub fn admits(&self, source: &str, state: RowState) -> bool {
        self.shows(source) && self.state.admits(state)
    }

    /// Whether an egui-pop job is shown.
    pub fn admits_job(&self, job: &Job) -> bool {
        self.admits(OWN_SOURCE, RowState::of_job(job.state))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_row_round_trips_and_takes_its_defaults() {
        let row: JobRow = serde_json::from_value(json!({ "id": "a", "title": "A" })).unwrap();
        assert_eq!(row.state, RowState::Running);
        assert_eq!(
            serde_json::to_value(&row).unwrap(),
            json!({ "id": "a", "title": "A", "state": "running" })
        );
        let timed = JobRow::new("b", "B", RowState::Done)
            .started(10.0)
            .ended(70.0)
            .fold("export:album-12");
        assert_eq!(
            serde_json::to_value(&timed).unwrap(),
            json!({ "id": "b", "title": "B", "state": "done", "started": 10.0, "ended": 70.0, "fold": "export:album-12" })
        );
    }

    #[test]
    fn the_filter_hides_sources_and_states() {
        let mut f = RowFilter::default();
        assert!(f.admits("nodes", RowState::Queued));
        f.set_shown("nodes", false);
        assert!(!f.admits("nodes", RowState::Queued));
        assert!(f.admits(OWN_SOURCE, RowState::Done));
        f.state = StateFilter::Active;
        assert!(!f.admits(OWN_SOURCE, RowState::Done));
        assert!(f.admits(OWN_SOURCE, RowState::Waiting));
        f.state = StateFilter::Failed;
        assert!(f.admits(OWN_SOURCE, RowState::Failed));
        assert_eq!(RowState::of_job(JobState::Cancelled), RowState::Done);
    }
}
