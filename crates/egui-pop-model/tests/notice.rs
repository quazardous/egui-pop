//! Notices: the JSON shape is stable (snapshots in `tests/notice/`,
//! rewritten with `UPDATE_SNAPSHOTS=1`), a notice reads back as written,
//! older and smaller shapes read with their defaults, and the store keeps
//! its bound and its marks.

use std::path::Path;

use serde_json::{Value as Json, json};

use egui_pop_model::notice::{
    Kind, Notice, NoticeId, NoticeIds, NoticeStore, Origin, Severity, VERSION,
};

/// The owner's case: a node that could not be added.
fn full() -> Notice {
    Notice::error("cloudy was not added")
        .id("n42")
        .at_ms(1_796_121_723_000)
        .condition()
        .origin(Origin::User)
        .reason("The network found no route to it.")
        .hint("Check that cloudy is on and on the same network.")
        .details("cannot enrol with cloudy: connect: No route to host (os error 113)")
        .action("nodes.add", "Try again")
        .action("help.report", "Report a problem")
        .subject("node:cloudy")
        .place("settings/storage/nodes")
        .node("cloudy")
}

/// `value` as pretty JSON, compared with (or written to) its snapshot.
fn snapshot(name: &str, value: &impl serde::Serialize) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/notice")
        .join(format!("{name}.json"));
    let json = serde_json::to_string_pretty(value).unwrap() + "\n";
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&path, &json).unwrap();
    }
    let kept = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(json, kept, "{name}.json: run with UPDATE_SNAPSHOTS=1");
}

#[test]
fn the_json_shape_of_a_notice_is_stable() {
    snapshot("full", &full());
    snapshot("minimal", &Notice::info("Saved"));
    snapshot(
        "ids",
        &NoticeIds::new([NoticeId::new("n1"), "cloudy/n7".into()]),
    );
}

#[test]
fn a_notice_reads_back_as_written() {
    for n in [
        full(),
        Notice::success("Exported").ask(),
        Notice::warning("x"),
    ] {
        let json = serde_json::to_string(&n).unwrap();
        let back: Notice = serde_json::from_str(&json).unwrap();
        assert_eq!(back, n, "{json}");
    }
    let ids = NoticeIds::one("n3");
    let back: NoticeIds = serde_json::from_str(&serde_json::to_string(&ids).unwrap()).unwrap();
    assert_eq!(back, ids);
}

#[test]
fn a_smaller_shape_reads_with_its_defaults() {
    let n: Notice =
        serde_json::from_str(r#"{"severity": "warning", "headline": "Disk almost full"}"#).unwrap();
    assert_eq!(n.v, VERSION);
    assert_eq!(n.severity, Severity::Warning);
    assert_eq!(n.kind, Kind::Event);
    assert_eq!(n.origin, Origin::User);
    assert!(n.id.is_empty());
    assert_eq!(n.at_ms, 0);
}

#[test]
fn blank_texts_are_left_out_and_a_node_makes_a_node_origin() {
    let n = Notice::error("x")
        .reason(" ")
        .hint("")
        .details("\n")
        .subject(" ");
    assert_eq!(
        (n.reason, n.hint, n.details, n.subject),
        (None, None, None, None)
    );
    assert_eq!(Notice::info("x").node("cloudy").origin, Origin::Node);
}

#[test]
fn details_from_an_error_hold_its_chain() {
    #[derive(Debug)]
    struct Outer(std::io::Error);
    impl std::fmt::Display for Outer {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("cannot enrol with cloudy")
        }
    }
    impl std::error::Error for Outer {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            Some(&self.0)
        }
    }
    let err = Outer(std::io::Error::other("No route to host"));
    let n = Notice::error("cloudy was not added").details_from(&err);
    assert_eq!(
        n.details.as_deref(),
        Some("cannot enrol with cloudy\nNo route to host")
    );
}

#[test]
fn the_store_keeps_its_bound_oldest_out_first() {
    let mut store = NoticeStore::new(3);
    for i in 0..5 {
        let id = store.next_id();
        store.add(Notice::info(format!("#{i}")).id(id));
    }
    assert_eq!(store.len(), 3);
    let heads: Vec<&str> = store.list().map(|k| k.notice.headline.as_str()).collect();
    assert_eq!(heads, ["#2", "#3", "#4"]);
    assert_eq!(store.list().next().unwrap().notice.id, NoticeId::new("n3"));
    // The same id replaces, in its place, without growing.
    store.add(Notice::error("#3 again").id("n4"));
    assert_eq!(store.len(), 3);
    assert_eq!(store.get(&"n4".into()).unwrap().notice.headline, "#3 again");
    assert_eq!(NoticeStore::new(0).bound(), 1);
}

#[test]
fn the_store_marks_seen_and_resolved_and_drops_dismissed() {
    let mut store = NoticeStore::default();
    store.add(Notice::warning("offline").condition().id("a"));
    store.add(Notice::error("failed").id("b"));
    assert_eq!(store.see(&["b".into(), "zz".into()]), 1);
    assert_eq!(store.resolve(&["a".into()]), 1);
    let a = store.get(&"a".into()).unwrap();
    assert!(a.resolved && !a.seen);
    assert!(store.get(&"b".into()).unwrap().seen);
    assert_eq!(store.dismiss(&["a".into()]), 1);
    assert_eq!(store.len(), 1);
    assert!(store.get(&"a".into()).is_none());
}

const DAY_MS: u64 = 24 * 60 * 60 * 1000;

#[test]
fn the_store_keeps_500_notices_or_30_days_and_unseen_errors_until_seen() {
    let now = 100 * DAY_MS;
    let mut store = NoticeStore::default();
    assert_eq!(store.bound(), 500);
    assert_eq!(store.max_age_ms(), 30 * DAY_MS);
    // An error first, never seen: it outlives the bound.
    store.add(Notice::error("disk full").id("e1").at_ms(now));
    for i in 0..600 {
        store.add(Notice::info(format!("#{i}")).id(format!("i{i}")).at_ms(now));
    }
    assert_eq!(store.len(), 500);
    assert_eq!(store.list().next().unwrap().notice.id, NoticeId::new("e1"));
    assert_eq!(store.list().nth(1).unwrap().notice.headline, "#101");
    // Seen, it goes with the next notice past the bound.
    store.see(&["e1".into()]);
    store.add(Notice::info("one more").id("i600").at_ms(now));
    assert!(store.get(&"e1".into()).is_none());
    assert_eq!(store.len(), 500);

    // 30 days: older ones go, an unseen error stays.
    let mut store = NoticeStore::default();
    let old = now - 31 * DAY_MS;
    store.add(Notice::info("old info").id("a").at_ms(old));
    store.add(Notice::error("old error").id("b").at_ms(old));
    store.add(Notice::error("old error seen").id("c").at_ms(old));
    store.add(Notice::warning("recent").id("d").at_ms(now - DAY_MS));
    store.see(&["c".into()]);
    let rev = store.rev();
    assert_eq!(store.prune(now), 2);
    assert!(store.rev() > rev, "a prune moves the revision");
    let ids: Vec<&str> = store.list().map(|k| k.notice.id.as_str()).collect();
    assert_eq!(ids, ["b", "d"]);
}

#[test]
fn the_notices_document_round_trips_and_tolerates_old_files() {
    use egui_pop_model::notice::{NoticesDoc, notices_schema};
    let now = 100 * DAY_MS;
    let mut store = NoticeStore::default();
    for _ in 0..3 {
        let id = store.next_id();
        store.add(Notice::warning("w").id(id).at_ms(now - DAY_MS));
    }
    store.see(&["n1".into()]);
    store.resolve(&["n2".into()]);
    let text = notices_schema().save(&store.to_doc()).unwrap();
    assert!(text.contains("\"version\": 1"), "{text}");
    assert!(text.contains("\"kind\": \"notices\""), "{text}");
    let doc = notices_schema().load::<NoticesDoc>(&text).unwrap().value;
    // A new session: one raised before the load stays after the saved.
    let mut back = NoticeStore::default();
    let first = back.next_id();
    back.add(Notice::info("raised at start").id(first).at_ms(now));
    back.restore(&doc, now);
    let ids: Vec<&str> = back.list().map(|k| k.notice.id.as_str()).collect();
    // `n1` raised at start replaced the saved `n1`; the next id goes past.
    assert_eq!(ids, ["n2", "n3", "n1"]);
    assert!(back.get(&"n2".into()).unwrap().resolved);
    assert_eq!(back.next_id(), NoticeId::new("n4"));
    // A file without a version or the newer fields still reads.
    let old = r#"{"notices": [{"notice": {"severity": "error", "headline": "x", "id": "n9"}}]}"#;
    let doc = notices_schema().load::<NoticesDoc>(old).unwrap();
    assert_eq!(doc.from_version, 0);
    assert_eq!(doc.value.notices.len(), 1);
    assert!(!doc.value.notices[0].seen);
    // Another kind of file is refused (the application starts empty).
    assert!(
        notices_schema()
            .load::<NoticesDoc>(r#"{"kind": "keymap"}"#)
            .is_err()
    );
}

#[test]
fn an_action_keeps_its_arguments_and_a_version_1_file_without_them_reads() {
    use egui_pop_model::notice::{NoticesDoc, notices_schema};
    let n = Notice::info("Restored 3 photos")
        .action("restore.undo", "Undo")
        .action_with("restore.undo", "Undo this restore", json!({ "restore": 7 }));
    // An action without arguments writes no `args`: its shape is unchanged.
    let text = serde_json::to_string(&n).unwrap();
    assert_eq!(text.matches("\"args\"").count(), 1, "{text}");
    let back: Notice = serde_json::from_str(&text).unwrap();
    assert_eq!(back.actions[0].args, Json::Null);
    assert_eq!(back.actions[1].args, json!({ "restore": 7 }));
    // Saved in the notices document and read back with them.
    let mut store = NoticeStore::default();
    let id = store.next_id();
    store.add(n.id(id).at_ms(DAY_MS));
    let saved = notices_schema().save(&store.to_doc()).unwrap();
    let doc = notices_schema().load::<NoticesDoc>(&saved).unwrap().value;
    assert_eq!(
        doc.notices[0].notice.actions[1].args,
        json!({ "restore": 7 })
    );
    // A version 1 file written before actions had arguments.
    let old = r#"{
  "version": 1,
  "kind": "notices",
  "notices": [
    {
      "notice": {
        "v": 1,
        "id": "n1",
        "at_ms": 1796121723000,
        "severity": "error",
        "headline": "cloudy was not added",
        "actions": [{ "id": "nodes.add", "label": "Try again" }]
      },
      "seen": true
    }
  ],
  "next": 2
}"#;
    let doc = notices_schema().load::<NoticesDoc>(old).unwrap();
    assert_eq!(doc.from_version, 1);
    let a = &doc.value.notices[0].notice.actions[0];
    assert_eq!(
        (a.id.as_str(), a.label.as_str()),
        ("nodes.add", "Try again")
    );
    assert_eq!(a.args, Json::Null);
}
