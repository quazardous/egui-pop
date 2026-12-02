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
//! dismissed ones dropped. It runs on any thread. Which views show a
//! notice (a toast, a note in its page, a list) is not decided here yet.

use std::sync::{Arc, Mutex};

use bus_contract::{Bus, ListenOpts, Point, PointId, PointKind};
use egui_pop_core::lock;
use egui_pop_model::notice::{Kept, Notice, NoticeId, NoticeIds, NoticeStore, points};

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

/// The store the application's listener fills.
pub(crate) type Store = Arc<Mutex<NoticeStore>>;

/// Registers [`NOTICE_STORE`] on the notice points.
pub(super) fn install(kernel: &dyn Bus, store: &Store) {
    let mine = || ListenOpts::new().owner(OWNER);
    let listened = [
        {
            let store = store.clone();
            kernel.listen::<NoticeRaised>(NOTICE_STORE, mine(), move |n, _| {
                let mut store = lock(&store);
                let mut n = n.clone();
                if n.id.is_empty() {
                    n.id = store.next_id();
                }
                store.add(n);
                Ok(())
            })
        },
        {
            let store = store.clone();
            kernel.listen::<NoticeResolved>(NOTICE_STORE, mine(), move |m, _| {
                lock(&store).resolve(&m.ids);
                Ok(())
            })
        },
        {
            let store = store.clone();
            kernel.listen::<NoticeSeen>(NOTICE_STORE, mine(), move |m, _| {
                lock(&store).see(&m.ids);
                Ok(())
            })
        },
        {
            let store = store.clone();
            kernel.listen::<NoticeDismissed>(NOTICE_STORE, mine(), move |m, _| {
                lock(&store).dismiss(&m.ids);
                Ok(())
            })
        },
    ];
    for l in listened {
        debug_assert!(l.is_ok(), "{l:?}");
    }
}

/// Now, in milliseconds since 1970.
fn now_ms() -> u64 {
    use web_time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

impl AppHandle {
    /// Raises a notice (`pop.notice.raised`): the one call for a message
    /// to the user. Given no id, it gets the next of the application's
    /// (`n<seq>`); given no time, now. Its id.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn report(&self, mut notice: Notice) -> NoticeId {
        if notice.id.is_empty() {
            notice.id = lock(&self.0.bus.notices).next_id();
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

    /// The last notices raised, oldest first, as [`NOTICE_STORE`] keeps
    /// them (at most [`NoticeStore::DEFAULT_BOUND`]).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn notices(&self) -> Vec<Kept> {
        lock(&self.0.bus.notices).list().cloned().collect()
    }
}
