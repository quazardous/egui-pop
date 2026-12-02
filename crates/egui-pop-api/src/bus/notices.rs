//! Notices on the bus (`docs/notices.md`).
//!
//! A notice ([`egui_pop_model::notice::Notice`]: an error, a warning, a
//! success, a piece of information, a question) is raised once, as
//! `pop.notice.raised` ([`NoticeRaised`]); a condition that ends is said
//! as `pop.notice.resolved` ([`NoticeResolved`]), notices read as
//! `pop.notice.seen` ([`NoticeSeen`]), notices the user put away as
//! `pop.notice.dismissed` ([`NoticeDismissed`]), each naming its notices
//! (a [`NoticeIds`]). [`AppHandle::report`], [`AppHandle::resolve_notice`],
//! [`AppHandle::see_notice`] and [`AppHandle::dismiss_notice`] say them;
//! whoever holds the bus (a background thread, a service without egui)
//! may publish them by the same names.
//!
//! egui-pop's one listener, [`NOTICE_STORE`], keeps the last notices
//! raised ([`AppHandle::notices`]), bounded, marked seen or resolved,
//! dismissed ones dropped. It runs on any thread.
//!
//! Its second, [`NOTICE_ROUTE`], hears each notice once the store kept
//! it and shows it where the application's policy says
//! ([`AppHandle::route_notices`], egui-pop's
//! [`default_route`](egui_pop_model::notice::route::default_route)
//! otherwise): inline at a notice site ([`crate::notices::notice_site`]),
//! a toast, the status bar's badge ([`AppHandle::notice_badge`]), the
//! history, the Decisions surface ([`NoticeRouting::ask`]).

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, RwLock};

use bus_contract::{Bus, ListenOpts, Point, PointId, PointKind};
use egui_pop_core::lock;
use egui_pop_model::commands::CommandError;
use egui_pop_model::ids::CommandId;
use egui_pop_model::notice::route::{DefaultRouting, NoticeRouting, Route, RouteCx, Surface};
use egui_pop_model::notice::{
    Kept, Notice, NoticeId, NoticeIds, NoticeStore, NoticesDoc, Severity, notices_schema, points,
};
use serde_json::Value as Json;

use super::{OWNER, emit_with};
use crate::app::AppHandle;

/// A notice is raised (`pop.notice.raised`).
#[derive(Debug)]
pub struct NoticeRaised;
impl Point for NoticeRaised {
    const KIND: PointKind = PointKind::Event;
    const ID: PointId = PointId::new(points::RAISED);
    type Input = Notice;
    type Value = ();
}

/// A condition ended (`pop.notice.resolved`).
#[derive(Debug)]
pub struct NoticeResolved;
impl Point for NoticeResolved {
    const KIND: PointKind = PointKind::Event;
    const ID: PointId = PointId::new(points::RESOLVED);
    type Input = NoticeIds;
    type Value = ();
}

/// Notices were read (`pop.notice.seen`).
#[derive(Debug)]
pub struct NoticeSeen;
impl Point for NoticeSeen {
    const KIND: PointKind = PointKind::Event;
    const ID: PointId = PointId::new(points::SEEN);
    type Input = NoticeIds;
    type Value = ();
}

/// Notices were put away by the user (`pop.notice.dismissed`).
#[derive(Debug)]
pub struct NoticeDismissed;
impl Point for NoticeDismissed {
    const KIND: PointKind = PointKind::Event;
    const ID: PointId = PointId::new(points::DISMISSED);
    type Input = NoticeIds;
    type Value = ();
}

/// The notice points, in the order [`super::order_dump`] prints them.
pub const NOTICE_POINTS: [&str; 4] = [
    NoticeRaised::ID.as_str(),
    NoticeResolved::ID.as_str(),
    NoticeSeen::ID.as_str(),
    NoticeDismissed::ID.as_str(),
];

/// egui-pop's listener of the notice points: keeps the last notices
/// raised ([`AppHandle::notices`]).
pub const NOTICE_STORE: &str = "pop.notices.store";

/// egui-pop's listener of `pop.notice.raised` after the store: routes
/// each notice to its views ([`AppHandle::route_notices`]).
pub const NOTICE_ROUTE: &str = "pop.notices.route";

/// A command run from a place, whose failure is reported there
/// ([`AppHandle::run_reported`]).
#[derive(Debug)]
struct Reported {
    command: CommandId,
    args: Json,
    place: String,
}

/// The notices' state, shared by the listeners (any thread) and the
/// interface: the store, the policy, the routes given, the notice sites
/// drawn, the toasts to show notices in.
pub(crate) struct Hub {
    pub(crate) store: Mutex<NoticeStore>,
    policy: RwLock<Arc<dyn NoticeRouting>>,
    /// The route each kept notice was given.
    routes: Mutex<HashMap<NoticeId, Route>>,
    /// Notices kept, waiting for the route listener, with their route.
    routed: Mutex<VecDeque<(Notice, Route)>>,
    /// The notice sites, by place: the window and pass each was last
    /// drawn in.
    sites: Mutex<HashMap<String, (egui::ViewportId, u64)>>,
    /// The toasts, while the toasts plugin is connected.
    pub(crate) toasts: Mutex<Option<crate::toasts::Toasts>>,
    /// The interface, once it has one.
    ctx: Arc<Mutex<Option<egui::Context>>>,
    /// Runs whose failure is reported at a place, oldest first.
    reported: Mutex<Vec<Reported>>,
    /// Failures handlers told in full (`Call::fail`), by command.
    failures: Mutex<Vec<(CommandId, CommandError)>>,
    /// The last failure of each command, once its result is in, until
    /// taken ([`AppHandle::take_failure`]).
    settled: Mutex<HashMap<CommandId, CommandError>>,
}

impl std::fmt::Debug for Hub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hub")
            .field("store", &lock(&self.store).len())
            .finish_non_exhaustive()
    }
}

impl Hub {
    pub(crate) fn new(ctx: Arc<Mutex<Option<egui::Context>>>) -> Self {
        Self {
            store: Mutex::default(),
            policy: RwLock::new(Arc::new(DefaultRouting)),
            routes: Mutex::default(),
            routed: Mutex::default(),
            sites: Mutex::default(),
            toasts: Mutex::default(),
            ctx,
            reported: Mutex::default(),
            failures: Mutex::default(),
            settled: Mutex::default(),
        }
    }

    fn policy(&self) -> Arc<dyn NoticeRouting> {
        self.policy
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// The places a notice site shows now: drawn in its window's last
    /// pass or this one.
    fn route_cx(&self) -> RouteCx {
        let ctx = lock(&self.ctx).clone();
        let sites = lock(&self.sites);
        RouteCx::new(
            sites
                .iter()
                .filter(|(_, (viewport, pass))| {
                    ctx.as_ref()
                        .is_none_or(|c| c.cumulative_pass_nr_for(*viewport) <= pass + 1)
                })
                .map(|(place, _)| place.clone()),
        )
    }

    /// Keeps a notice raised and gives it its route.
    fn keep(&self, mut n: Notice) {
        {
            let mut store = lock(&self.store);
            if n.id.is_empty() {
                n.id = store.next_id();
            }
            store.add(n.clone());
            store.prune(now_ms());
        }
        let route = self.policy().route(&n, &self.route_cx());
        {
            let mut routes = lock(&self.routes);
            routes.insert(n.id.clone(), route.clone());
            let store = lock(&self.store);
            if routes.len() > store.len() {
                routes.retain(|id, _| store.get(id).is_some());
            }
        }
        lock(&self.routed).push_back((n, route));
    }

    /// Shows the next notice kept on its route's views.
    fn show_next(&self) {
        let Some((n, route)) = lock(&self.routed).pop_front() else {
            return;
        };
        if route.has(&Surface::Toast) {
            let toasts = lock(&self.toasts).clone();
            if let Some(t) = toasts {
                t.notify_notice(&n);
            }
        }
        if route.has(&Surface::Decisions) {
            self.policy().ask(&n);
        }
        if let Some(ctx) = lock(&self.ctx).as_ref() {
            ctx.request_repaint();
        }
    }

    pub(crate) fn route_of(&self, id: &NoticeId) -> Option<Route> {
        lock(&self.routes).get(id).cloned()
    }

    /// What it keeps, as the `notices` document's text, with each
    /// notice's route.
    pub(crate) fn doc_text(&self) -> Option<String> {
        let mut doc = lock(&self.store).to_doc();
        let routes = lock(&self.routes);
        doc.routes = doc
            .notices
            .iter()
            .filter_map(|k| Some((k.notice.id.clone(), routes.get(&k.notice.id)?.clone())))
            .collect();
        notices_schema().save(&doc).ok()
    }

    /// The store's revision (it moves whenever what it keeps changes).
    pub(crate) fn rev(&self) -> u64 {
        lock(&self.store).rev()
    }

    /// Takes back the notices saved by an earlier session, with their
    /// routes (a notice saved without one is given one by the policy;
    /// none is shown again).
    pub(crate) fn restore(&self, doc: &NoticesDoc) {
        lock(&self.store).restore(doc, now_ms());
        let kept: Vec<Notice> = lock(&self.store).list().map(|k| k.notice.clone()).collect();
        let policy = self.policy();
        let cx = RouteCx::new(std::iter::empty::<String>());
        let mut routes = lock(&self.routes);
        for n in kept {
            if routes.contains_key(&n.id) {
                continue;
            }
            let route = doc
                .routes
                .get(&n.id)
                .cloned()
                .unwrap_or_else(|| policy.route(&n, &cx));
            routes.insert(n.id.clone(), route);
        }
    }

    /// Notes a notice site drawn.
    pub(crate) fn site_drawn(&self, place: &str, viewport: egui::ViewportId, pass: u64) {
        lock(&self.sites).insert(place.to_string(), (viewport, pass));
    }

    /// The notices kept whose route is inline at `place`, oldest first.
    pub(crate) fn at(&self, place: &str) -> Vec<Kept> {
        let routes = lock(&self.routes);
        lock(&self.store)
            .list()
            .filter(|k| {
                routes
                    .get(&k.notice.id)
                    .is_some_and(|r| r.inline_place() == Some(place))
            })
            .cloned()
            .collect()
    }
}

/// The notices' shared state.
pub(crate) type Store = Arc<Hub>;

/// Registers [`NOTICE_STORE`] on the notice points, and [`NOTICE_ROUTE`]
/// after it on `pop.notice.raised`.
pub(super) fn install(kernel: &dyn Bus, hub: &Store) {
    let mine = || ListenOpts::new().owner(OWNER);
    let listened = [
        {
            let hub = hub.clone();
            kernel.listen::<NoticeRaised>(NOTICE_STORE, mine(), move |n, _| {
                hub.keep(n.clone());
                Ok(())
            })
        },
        {
            let hub = hub.clone();
            kernel.listen::<NoticeRaised>(NOTICE_ROUTE, mine().after(NOTICE_STORE), move |_, _| {
                hub.show_next();
                Ok(())
            })
        },
        {
            let hub = hub.clone();
            kernel.listen::<NoticeResolved>(NOTICE_STORE, mine(), move |m, _| {
                lock(&hub.store).resolve(&m.ids);
                Ok(())
            })
        },
        {
            let hub = hub.clone();
            kernel.listen::<NoticeSeen>(NOTICE_STORE, mine(), move |m, _| {
                lock(&hub.store).see(&m.ids);
                Ok(())
            })
        },
        {
            let hub = hub.clone();
            kernel.listen::<NoticeDismissed>(NOTICE_STORE, mine(), move |m, _| {
                lock(&hub.store).dismiss(&m.ids);
                Ok(())
            })
        },
    ];
    for l in listened {
        debug_assert!(l.is_ok(), "{l:?}");
    }
}

/// Now, in milliseconds since 1970.
pub(crate) fn now_ms() -> u64 {
    use web_time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// What the status bar's badge counts: the notices routed to it
/// ([`Surface::StatusBadge`]) not seen yet, and for a condition not
/// resolved yet.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct NoticeBadge {
    /// How many of them are errors.
    pub errors: usize,
    /// How many of them are warnings.
    pub warnings: usize,
    /// Them, oldest first.
    pub unseen: Vec<Kept>,
}

impl NoticeBadge {
    /// How many notices it counts.
    pub fn count(&self) -> usize {
        self.unseen.len()
    }
}

impl AppHandle {
    /// Raises a notice (`pop.notice.raised`): the one call for a message
    /// to the user. Given no id, it gets the next of the application's
    /// (`n<seq>`); given no time, now. Its id. The routing policy
    /// ([`AppHandle::route_notices`]) picks the views that show it.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn report(&self, mut notice: Notice) -> NoticeId {
        if notice.id.is_empty() {
            notice.id = lock(&self.0.bus.notices.store).next_id();
        }
        if notice.at_ms == 0 {
            notice.at_ms = now_ms();
        }
        let id = notice.id.clone();
        emit_with::<NoticeRaised>(self, notice, ());
        id
    }

    /// Says a condition ended (`pop.notice.resolved`).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn resolve_notice(&self, id: impl Into<NoticeId>) {
        emit_with::<NoticeResolved>(self, NoticeIds::one(id), ());
    }

    /// Says a notice was read (`pop.notice.seen`).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn see_notice(&self, id: impl Into<NoticeId>) {
        emit_with::<NoticeSeen>(self, NoticeIds::one(id), ());
    }

    /// Says the user put a notice away (`pop.notice.dismissed`).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn dismiss_notice(&self, id: impl Into<NoticeId>) {
        emit_with::<NoticeDismissed>(self, NoticeIds::one(id), ());
    }

    /// Says notices were read (`pop.notice.seen`), in one message.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn see_notices(&self, ids: impl IntoIterator<Item = NoticeId>) {
        let ids = NoticeIds::new(ids);
        if !ids.ids.is_empty() {
            emit_with::<NoticeSeen>(self, ids, ());
        }
    }

    /// Says the user put notices away (`pop.notice.dismissed`), in one
    /// message.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn dismiss_notices(&self, ids: impl IntoIterator<Item = NoticeId>) {
        let ids = NoticeIds::new(ids);
        if !ids.ids.is_empty() {
            emit_with::<NoticeDismissed>(self, ids, ());
        }
    }

    /// The last notices raised, oldest first, as [`NOTICE_STORE`] keeps
    /// them (at most [`NoticeStore::DEFAULT_BOUND`], none older than
    /// [`NoticeStore::DEFAULT_MAX_AGE_MS`] but errors not seen yet).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn notices(&self) -> Vec<Kept> {
        lock(&self.0.bus.notices.store).list().cloned().collect()
    }

    /// How many notices the store keeps (500 by default) and for how long,
    /// in milliseconds (30 days by default); an error not seen yet stays
    /// until it is seen.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn set_notice_limits(&self, bound: usize, max_age_ms: u64) {
        lock(&self.0.bus.notices.store).set_limits(bound, max_age_ms);
    }

    /// Installs the application's routing policy in place of egui-pop's
    /// ([`default_route`](egui_pop_model::notice::route::default_route)):
    /// it picks the views of each notice raised from now on. A closure
    /// `Fn(&Notice, &RouteCx) -> Route` is one.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn route_notices(&self, policy: impl NoticeRouting + 'static) {
        *self
            .0
            .bus
            .notices
            .policy
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Arc::new(policy);
    }

    /// The route a kept notice was given.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn notice_route(&self, id: &NoticeId) -> Option<Route> {
        self.0.bus.notices.route_of(id)
    }

    /// What the status bar's badge counts now.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn notice_badge(&self) -> NoticeBadge {
        let hub = &self.0.bus.notices;
        let routes = lock(&hub.routes);
        let unseen: Vec<Kept> = lock(&hub.store)
            .list()
            .filter(|k| !k.seen && !k.resolved)
            .filter(|k| {
                routes
                    .get(&k.notice.id)
                    .is_some_and(|r| r.has(&Surface::StatusBadge))
            })
            .cloned()
            .collect();
        let of = |s: Severity| unseen.iter().filter(|k| k.notice.severity == s).count();
        NoticeBadge {
            errors: of(Severity::Error),
            warnings: of(Severity::Warning),
            unseen,
        }
    }

    /// Runs a command for the user, as [`AppHandle::run`] does; if it
    /// fails, its failure is reported (a [`CommandError`] made a notice,
    /// origin user) at `place`, where the routing policy shows it (by
    /// default, a note in the notice site of `place` if one is drawn,
    /// else a toast). A failure is never silent.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn run_reported(&self, command: CommandId, args: Json, place: impl Into<String>) {
        lock(&self.0.bus.notices.reported).push(Reported {
            command: command.clone(),
            args: args.clone(),
            place: place.into(),
        });
        self.run(command, args);
    }

    /// Keeps the failure a handler told in full, for its command's
    /// result (`Call::fail`).
    pub(crate) fn keep_failure(&self, command: CommandId, err: CommandError) {
        let mut f = lock(&self.0.bus.notices.failures);
        f.retain(|(c, _)| *c != command);
        f.push((command, err));
    }

    /// The failure of `command`'s last run, structured, once its result
    /// is in: the [`CommandError`] its handler told with `Call::fail`
    /// (headline, reason, hint, details), or one made from the text of
    /// any other failure (`user` off). Taken: a second call returns
    /// `None`, and a run that succeeds clears it.
    ///
    /// [`App::run`](crate::App::run) and [`AppHandle::run`] give a
    /// failure's text only (`Result<Json, String>`); this gives the rest,
    /// for an application that reports the failure itself:
    ///
    /// ```
    /// # use egui_pop_api::{App, AppHandle};
    /// # use egui_pop_model::commands::Origin;
    /// # use egui_pop_model::ids::CommandId;
    /// # use egui_pop_model::notice::Notice;
    /// fn restore(app: &mut App, command: &CommandId) {
    ///     let reply = app.run(command, serde_json::json!({}), Origin::User);
    ///     if let Some(Err(_)) = reply.now()
    ///         && let Some(err) = app.handle().take_failure(command)
    ///     {
    ///         app.handle().report(err.to_notice("The restore did not work"));
    ///     }
    /// }
    /// ```
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn take_failure(&self, command: &CommandId) -> Option<CommandError> {
        lock(&self.0.bus.notices.settled).remove(command)
    }

    /// A command's result is in: its failure told in full is taken and
    /// kept as its last failure ([`AppHandle::take_failure`]), and for a
    /// run asked by [`AppHandle::run_reported`], a failure is reported at
    /// its place.
    pub(crate) fn settle_reported(
        &self,
        command: &CommandId,
        args: &Json,
        result: &Result<Json, String>,
    ) {
        let hub = &self.0.bus.notices;
        let told = {
            let mut f = lock(&hub.failures);
            let at = f.iter().position(|(c, _)| c == command);
            at.map(|i| f.remove(i).1)
        };
        let place = {
            let mut r = lock(&hub.reported);
            let at = r
                .iter()
                .position(|x| &x.command == command && &x.args == args);
            at.map(|i| r.remove(i).place)
        };
        let Err(text) = result else {
            lock(&hub.settled).remove(command);
            return;
        };
        let err = told
            .filter(|e| e.to_string() == *text)
            .unwrap_or_else(|| CommandError::from(text.as_str()));
        lock(&hub.settled).insert(command.clone(), err.clone());
        let Some(place) = place else {
            return;
        };
        let title = self
            .command(command)
            .map_or_else(|| command.to_string(), |c| self.command_title(&c));
        let generic = egui_pop_core::strings::tr_args(
            &self.egui(),
            &crate::strings::COMMAND_FAILED,
            &[("command", title.as_str())],
        );
        let mut notice = err.to_notice(generic).place(place);
        notice = notice.subject(format!("command:{command}"));
        self.report(notice);
    }
}
