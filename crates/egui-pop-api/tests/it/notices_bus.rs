//! Notices on the bus: `report` says `pop.notice.raised` with an id and a
//! time, `resolve_notice`, `see_notice` and `dismiss_notice` say their
//! point naming the notice; egui-pop's store keeps what they said,
//! bounded, a notice published straight on the bus included; the points
//! are declared under `pop.` with their one listener.

use std::sync::{Arc, Mutex};

use egui_pop_api::bus::bus_contract::{Bus, ListenOpts, Point as _};
use egui_pop_api::bus::egui_pop_hooks::Kernel;
use egui_pop_api::bus::{
    self, NOTICE_POINTS, NOTICE_STORE, NoticeDismissed, NoticeRaised, NoticeResolved, NoticeSeen,
};
use egui_pop_api::{App, DefaultPlugins};
use egui_pop_model::notice::{Notice, NoticeId, NoticeStore, Origin, Severity};

/// What the test's listeners heard, in order: the point and the JSON it
/// carried.
type Heard = Arc<Mutex<Vec<(String, serde_json::Value)>>>;

/// An application on a bus of the test's, whose listeners hear the
/// notice points after egui-pop's store.
fn app() -> (App, Arc<dyn Bus>, Heard) {
    let shared: Arc<dyn Bus> = Arc::new(Kernel::new());
    let app = App::builder()
        .plugins(DefaultPlugins)
        .bus(shared.clone())
        .build(&egui::Context::default())
        .unwrap();
    let heard: Heard = Arc::default();
    let opts = || ListenOpts::new().owner("test").last();
    macro_rules! hear {
        ($p:ty) => {{
            let heard = heard.clone();
            shared
                .listen::<$p>("test.heard", opts(), move |input, _| {
                    heard.lock().unwrap().push((
                        <$p>::ID.as_str().to_string(),
                        serde_json::to_value(input).unwrap(),
                    ));
                    Ok(())
                })
                .unwrap();
        }};
    }
    hear!(NoticeRaised);
    hear!(NoticeResolved);
    hear!(NoticeSeen);
    hear!(NoticeDismissed);
    (app, shared, heard)
}

fn points(heard: &Heard) -> Vec<String> {
    heard
        .lock()
        .unwrap()
        .iter()
        .map(|(p, _)| p.clone())
        .collect()
}

#[test]
fn report_says_the_notice_raised_with_an_id_and_a_time() {
    let (app, _, heard) = app();
    let app = app.handle();
    let id = app.report(
        Notice::error("cloudy was not added")
            .details("connect: No route to host")
            .place("settings/storage/nodes"),
    );
    assert_eq!(id, NoticeId::new("n1"));
    assert_eq!(app.report(Notice::info("Saved")), NoticeId::new("n2"));
    // An id of its own is kept.
    assert_eq!(
        app.report(Notice::warning("late").id("cloudy/n9")),
        NoticeId::new("cloudy/n9")
    );
    let heard = heard.lock().unwrap().clone();
    assert_eq!(heard.len(), 3);
    let (point, json) = &heard[0];
    assert_eq!(point, "pop.notice.raised");
    assert_eq!(json["id"], "n1");
    assert_eq!(json["severity"], "error");
    assert_eq!(json["headline"], "cloudy was not added");
    assert_eq!(json["details"], "connect: No route to host");
    assert_eq!(json["place"], "settings/storage/nodes");
    assert_eq!(json["v"], 1);
    assert!(
        json["at_ms"].as_u64().unwrap() > 1_700_000_000_000,
        "{json}"
    );
    // Kept, in order.
    let kept: Vec<String> = app
        .notices()
        .iter()
        .map(|k| k.notice.id.to_string())
        .collect();
    assert_eq!(kept, ["n1", "n2", "cloudy/n9"]);
}

#[test]
fn resolve_seen_and_dismiss_say_their_points_naming_the_notice() {
    let (app, _, heard) = app();
    let app = app.handle();
    let offline = app.report(Notice::warning("cloudy is offline").condition());
    let failed = app.report(Notice::error("Export failed"));
    app.resolve_notice(offline.clone());
    app.see_notice(failed.clone());
    app.dismiss_notice(failed.clone());
    assert_eq!(
        points(&heard),
        [
            "pop.notice.raised",
            "pop.notice.raised",
            "pop.notice.resolved",
            "pop.notice.seen",
            "pop.notice.dismissed",
        ]
    );
    let heard = heard.lock().unwrap().clone();
    assert_eq!(heard[2].1, serde_json::json!({ "ids": ["n1"] }));
    assert_eq!(heard[3].1, serde_json::json!({ "ids": ["n2"] }));
    assert_eq!(heard[4].1, serde_json::json!({ "ids": ["n2"] }));
    // The store followed: resolved kept, dismissed gone.
    let kept = app.notices();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].notice.id, offline);
    assert!(kept[0].resolved);
    assert!(!kept[0].seen);
}

#[test]
fn a_notice_published_straight_on_the_bus_is_kept_with_an_id() {
    let (app, shared, heard) = app();
    // A background service or a node: no application handle, the bus.
    let notice = Notice::error("Backup failed")
        .origin(Origin::Background)
        .subject("job:backup-7");
    let out = shared.alter::<NoticeRaised>(notice, ());
    assert!(out.failures.is_empty(), "{:?}", out.failures);
    assert_eq!(points(&heard), ["pop.notice.raised"]);
    let kept = app.handle().notices();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].notice.id, NoticeId::new("n1"));
    assert_eq!(kept[0].notice.severity, Severity::Error);
    assert_eq!(kept[0].notice.subject.as_deref(), Some("job:backup-7"));
}

#[test]
fn the_store_keeps_the_last_notices_only() {
    let (app, _, _) = app();
    let app = app.handle();
    let over = NoticeStore::DEFAULT_BOUND + 5;
    for i in 0..over {
        app.report(Notice::info(format!("#{i}")));
    }
    let kept = app.notices();
    assert_eq!(kept.len(), NoticeStore::DEFAULT_BOUND);
    assert_eq!(kept[0].notice.headline, "#5");
    assert_eq!(
        kept.last().unwrap().notice.headline,
        format!("#{}", over - 1)
    );
}

#[test]
fn the_notice_points_are_declared_under_pop_with_their_store() {
    let (app, _, _) = app();
    for p in NOTICE_POINTS {
        assert!(p.starts_with("pop.notice."), "{p}");
        assert!(
            bus::CONTRACT.iter().any(|d| d.id == p),
            "{p} in the contract"
        );
        assert!(bus::POINTS.contains(&p), "{p} in the points");
    }
    let dump = app.handle().bus_order_of(&NOTICE_POINTS);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bus/notice-points.txt");
    if std::env::var_os("UPDATE_BUS_ORDER").is_some() {
        std::fs::write(&path, &dump).unwrap();
    }
    let reviewed = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        dump,
        reviewed,
        "review it, then UPDATE_BUS_ORDER=1 writes {}",
        path.display()
    );
    assert!(dump.contains(NOTICE_STORE), "{dump}");
}
