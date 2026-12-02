//! Routing: which views show a notice.
//!
//! egui-pop gives the mechanism, the application the policy. A policy
//! ([`NoticeRouting`]) is given each notice raised and answers a
//! [`Route`]: the [`Surface`]s that show it (inline at its place, a
//! toast, the status bar's badge, the history, the Decisions surface).
//! [`default_route`] is egui-pop's own policy, the table below; an
//! application installs its own in its place.
//!
//! | Notice | Surfaces |
//! |---|---|
//! | an ask (any origin) | Decisions, history |
//! | a condition (any origin) | inline at its place when a site shows it, history; badge when a warning or an error |
//! | a user's error or warning | inline at its place when a site shows it, else a toast; history |
//! | a user's information or success | toast, history |
//! | a background, node or system error or warning | badge, history (never a toast) |
//! | a background, node or system information or success | history |
//!
//! ```
//! use egui_pop_model::notice::Notice;
//! use egui_pop_model::notice::route::{RouteCx, Surface, default_route};
//!
//! let cx = RouteCx::new(["settings/storage/nodes"]);
//! let failed = Notice::error("cloudy was not added").place("settings/storage/nodes");
//! assert_eq!(
//!     default_route(&failed, &cx).surfaces,
//!     [Surface::Inline("settings/storage/nodes".into()), Surface::History]
//! );
//! ```
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{Kind, Notice, Origin, Severity};

/// A view that shows a notice.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "surface", content = "place")]
#[non_exhaustive]
pub enum Surface {
    /// A note inside the page or panel that registered this place (a
    /// notice site).
    Inline(String),
    /// A toast: transient for information, success and warnings, until
    /// closed for errors.
    Toast,
    /// The status bar's badge: counted until seen (or resolved).
    StatusBadge,
    /// The history of notices.
    History,
    /// The Decisions surface: a question for the user, which the
    /// application's panel shows.
    Decisions,
}

/// The surfaces a policy picked for one notice, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
#[must_use]
pub struct Route {
    pub surfaces: Vec<Surface>,
}

impl Route {
    /// No surface: the notice is kept, shown nowhere.
    pub fn none() -> Self {
        Self::default()
    }

    /// Adds a surface (once).
    pub fn with(mut self, surface: Surface) -> Self {
        if !self.surfaces.contains(&surface) {
            self.surfaces.push(surface);
        }
        self
    }

    /// Inline at `place`.
    pub fn inline(self, place: impl Into<String>) -> Self {
        self.with(Surface::Inline(place.into()))
    }

    pub fn toast(self) -> Self {
        self.with(Surface::Toast)
    }

    pub fn badge(self) -> Self {
        self.with(Surface::StatusBadge)
    }

    pub fn history(self) -> Self {
        self.with(Surface::History)
    }

    pub fn decisions(self) -> Self {
        self.with(Surface::Decisions)
    }

    pub fn has(&self, surface: &Surface) -> bool {
        self.surfaces.contains(surface)
    }

    /// The place it shows inline at, if it does.
    pub fn inline_place(&self) -> Option<&str> {
        self.surfaces.iter().find_map(|s| match s {
            Surface::Inline(p) => Some(p.as_str()),
            _ => None,
        })
    }
}

impl FromIterator<Surface> for Route {
    fn from_iter<T: IntoIterator<Item = Surface>>(iter: T) -> Self {
        iter.into_iter().fold(Route::none(), Route::with)
    }
}

/// What a policy knows besides the notice: the places a notice site
/// shows now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RouteCx {
    pub sites: BTreeSet<String>,
}

impl RouteCx {
    pub fn new<S: Into<String>>(sites: impl IntoIterator<Item = S>) -> Self {
        Self {
            sites: sites.into_iter().map(Into::into).collect(),
        }
    }

    /// Whether a notice site shows `place` now.
    pub fn has_site(&self, place: &str) -> bool {
        self.sites.contains(place)
    }

    /// The notice's place, when a site shows it now.
    pub fn site_of<'n>(&self, notice: &'n Notice) -> Option<&'n str> {
        notice.place.as_deref().filter(|p| self.has_site(p))
    }
}

/// An application's routing policy. A closure
/// `Fn(&Notice, &RouteCx) -> Route` is one.
///
/// It is asked on the thread that raised the notice: it must be quick and
/// must not raise notices itself.
pub trait NoticeRouting: Send + Sync {
    /// The surfaces that show `notice`.
    fn route(&self, notice: &Notice, cx: &RouteCx) -> Route;

    /// Hands a notice routed to [`Surface::Decisions`] to the
    /// application's Decisions surface. egui-pop has none: by default it
    /// is only kept (and in the history when routed there).
    fn ask(&self, notice: &Notice) {
        let _ = notice;
    }
}

impl<F> NoticeRouting for F
where
    F: Fn(&Notice, &RouteCx) -> Route + Send + Sync,
{
    fn route(&self, notice: &Notice, cx: &RouteCx) -> Route {
        self(notice, cx)
    }
}

/// egui-pop's own policy: [`default_route`].
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultRouting;

impl NoticeRouting for DefaultRouting {
    fn route(&self, notice: &Notice, cx: &RouteCx) -> Route {
        default_route(notice, cx)
    }
}

/// egui-pop's default routing table (the [module](self)'s): background
/// work never pops up, a user's own failure shows where it happened.
pub fn default_route(notice: &Notice, cx: &RouteCx) -> Route {
    let serious = matches!(notice.severity, Severity::Warning | Severity::Error);
    let site = cx.site_of(notice);
    match notice.kind {
        Kind::Ask => Route::none().decisions().history(),
        Kind::Condition => {
            let mut r = Route::none();
            if let Some(p) = site {
                r = r.inline(p);
            }
            r = r.history();
            if serious { r.badge() } else { r }
        }
        Kind::Event => match (notice.origin, serious) {
            (Origin::User, true) => match site {
                Some(p) => Route::none().inline(p).history(),
                None => Route::none().toast().history(),
            },
            (Origin::User, false) => Route::none().toast().history(),
            (_, true) => Route::none().badge().history(),
            (_, false) => Route::none().history(),
        },
    }
}
