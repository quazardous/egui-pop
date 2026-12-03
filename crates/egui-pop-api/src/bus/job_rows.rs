//! An application's rows in the jobs list, on the bus (ADR 0029): its
//! **row sources** ([`egui_pop_model::job_rows`]).
//!
//! A source is declared, and its rows replaced, by asking
//! `pop.jobs.rows` ([`JobRowsSet`], a [`JobRowsAsk`]: the source's id,
//! title, owner and every row it has now); it goes, its rows with it, by
//! asking `pop.jobs.source.drop` ([`JobSourceDrop`]). The jobs plugin's
//! listener ([`SOURCES`]) keeps them for the list; both may be asked from
//! any thread on the bus the application holds. A plugin disconnected
//! takes the sources it owns with it.

use bus_contract::{Point, PointId, PointKind};
use egui_pop_model::job_rows::JobRow;
use serde::{Deserialize, Serialize};

/// A source's rows, asked: the source, its title (the filter's label),
/// who asks, and every row it has now (the set replaces the last one).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct JobRowsAsk {
    pub source: String,
    pub title: String,
    /// Who asks: a plugin's id, a module's.
    pub owner: String,
    pub rows: Vec<JobRow>,
}

impl JobRowsAsk {
    pub fn new(
        source: impl Into<String>,
        title: impl Into<String>,
        owner: impl Into<String>,
        rows: Vec<JobRow>,
    ) -> Self {
        Self {
            source: source.into(),
            title: title.into(),
            owner: owner.into(),
            rows,
        }
    }
}

/// A source taken away: which, and who asks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct JobSourceAsk {
    pub source: String,
    pub owner: String,
}

impl JobSourceAsk {
    pub fn new(source: impl Into<String>, owner: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            owner: owner.into(),
        }
    }
}

/// A source's rows are asked (`pop.jobs.rows`); its listeners say what
/// they did, one line each, in the value.
#[derive(Debug)]
pub struct JobRowsSet;
impl Point for JobRowsSet {
    const KIND: PointKind = PointKind::Request;
    const ID: PointId = PointId::new("pop.jobs.rows");
    type Input = JobRowsAsk;
    type Value = Vec<String>;
}

/// A source is taken away (`pop.jobs.source.drop`).
#[derive(Debug)]
pub struct JobSourceDrop;
impl Point for JobSourceDrop {
    const KIND: PointKind = PointKind::Request;
    const ID: PointId = PointId::new("pop.jobs.source.drop");
    type Input = JobSourceAsk;
    type Value = Vec<String>;
}

/// The row source points, in the order [`super::order_dump`] prints them.
pub const JOB_ROW_POINTS: [&str; 2] = [JobRowsSet::ID.as_str(), JobSourceDrop::ID.as_str()];

/// The jobs plugin's listener of the row source points: keeps each
/// source's rows for the list.
pub const SOURCES: &str = "pop.jobs.sources";
