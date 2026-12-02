//! Notices: the JSON shape is stable (snapshots in `tests/notice/`,
//! rewritten with `UPDATE_SNAPSHOTS=1`), a notice reads back as written,
//! older and smaller shapes read with their defaults, and the store keeps
//! its bound and its marks.

use std::path::Path;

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
