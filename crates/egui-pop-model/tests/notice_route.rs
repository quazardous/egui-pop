//! Routing notices: egui-pop's default policy, each kind × severity ×
//! origin to its surfaces, as a pure function; and `CommandError`, its
//! conversions and its `Display` kept as the old `String` errors.

use egui_pop_model::commands::CommandError;
use egui_pop_model::notice::route::{
    DefaultRouting, NoticeRouting, Route, RouteCx, Surface, default_route,
};
use egui_pop_model::notice::{Kind, Notice, Origin, Severity};

const PLACE: &str = "settings/storage/nodes";

fn notice(kind: Kind, severity: Severity, origin: Origin) -> Notice {
    Notice::new(severity, "headline")
        .kind(kind)
        .origin(origin)
        .place(PLACE)
}

fn surfaces(n: &Notice, site: bool) -> Vec<Surface> {
    let cx = if site {
        RouteCx::new([PLACE])
    } else {
        RouteCx::default()
    };
    default_route(n, &cx).surfaces
}

use Surface::{Decisions, History, StatusBadge, Toast};

fn inline() -> Surface {
    Surface::Inline(PLACE.into())
}

const SEVERITIES: [Severity; 4] = [
    Severity::Info,
    Severity::Success,
    Severity::Warning,
    Severity::Error,
];
const ORIGINS: [Origin; 4] = [
    Origin::User,
    Origin::Background,
    Origin::Node,
    Origin::System,
];

#[test]
fn the_default_table_for_events() {
    for origin in ORIGINS {
        for severity in SEVERITIES {
            let n = notice(Kind::Event, severity, origin);
            let serious = matches!(severity, Severity::Warning | Severity::Error);
            let (with_site, without): (Vec<Surface>, Vec<Surface>) = match (origin, serious) {
                // The user's own failure: where it happened, else a toast.
                (Origin::User, true) => (vec![inline(), History], vec![Toast, History]),
                // The user's own outcome: a transient toast.
                (Origin::User, false) => (vec![Toast, History], vec![Toast, History]),
                // Background, node, system: never a toast.
                (_, true) => (vec![StatusBadge, History], vec![StatusBadge, History]),
                (_, false) => (vec![History], vec![History]),
            };
            assert_eq!(
                surfaces(&n, true),
                with_site,
                "{origin:?} {severity:?}, a site"
            );
            assert_eq!(
                surfaces(&n, false),
                without,
                "{origin:?} {severity:?}, no site"
            );
        }
    }
}

#[test]
fn asks_go_to_decisions_and_conditions_never_toast() {
    for origin in ORIGINS {
        for severity in SEVERITIES {
            for site in [true, false] {
                let ask = notice(Kind::Ask, severity, origin);
                assert_eq!(surfaces(&ask, site), [Decisions, History]);
                let cond = notice(Kind::Condition, severity, origin);
                let mut want = Vec::new();
                if site {
                    want.push(inline());
                }
                want.push(History);
                if matches!(severity, Severity::Warning | Severity::Error) {
                    want.push(StatusBadge);
                }
                assert_eq!(
                    surfaces(&cond, site),
                    want,
                    "{origin:?} {severity:?} {site}"
                );
                assert!(!surfaces(&cond, site).contains(&Toast));
            }
        }
    }
}

#[test]
fn a_notice_without_a_place_never_shows_inline() {
    let n = Notice::error("Export failed");
    let cx = RouteCx::new([PLACE]);
    assert_eq!(default_route(&n, &cx).surfaces, [Toast, History]);
    // A site of another place is no site.
    let n = n.place("settings/other");
    assert_eq!(default_route(&n, &cx).surfaces, [Toast, History]);
}

#[test]
fn a_closure_is_a_policy_and_the_default_is_one() {
    let quiet = |_: &Notice, _: &RouteCx| Route::none().history();
    let n = Notice::error("x");
    assert_eq!(quiet.route(&n, &RouteCx::default()).surfaces, [History]);
    assert_eq!(
        DefaultRouting.route(&n, &RouteCx::default()),
        default_route(&n, &RouteCx::default())
    );
    // A route names a surface once, and says its inline place.
    let r = Route::none().toast().toast().inline("a").history();
    assert_eq!(r.surfaces, [Toast, Surface::Inline("a".into()), History]);
    assert_eq!(r.inline_place(), Some("a"));
    assert!(r.has(&Toast));
    let r: Route = [History, History, StatusBadge].into_iter().collect();
    assert_eq!(r.surfaces, [History, StatusBadge]);
}

#[test]
fn a_route_reads_back_as_written() {
    let r = Route::none()
        .inline(PLACE)
        .toast()
        .badge()
        .history()
        .decisions();
    let json = serde_json::to_value(&r).unwrap();
    assert_eq!(
        json,
        serde_json::json!({ "surfaces": [
            { "surface": "inline", "place": PLACE },
            { "surface": "toast" },
            { "surface": "status_badge" },
            { "surface": "history" },
            { "surface": "decisions" },
        ] })
    );
    assert_eq!(serde_json::from_value::<Route>(json).unwrap(), r);
}

#[test]
fn command_errors_convert_from_texts_and_errors() {
    // Texts: technical, displayed unchanged.
    let e: CommandError = "no such file".into();
    assert!(!e.user);
    assert_eq!(e.to_string(), "no such file");
    let e = CommandError::from(format!("`{}` is missing", "path"));
    assert_eq!(e.to_string(), "`path` is missing");
    let s = String::from("x");
    assert_eq!(CommandError::from(&s).headline, "x");
    // `?` on a `String` error in a function returning `CommandError`.
    fn fails() -> Result<(), CommandError> {
        Err(String::from("disk full"))?;
        Ok(())
    }
    assert_eq!(fails().unwrap_err().to_string(), "disk full");
    // An error and its sources.
    let io = std::io::Error::new(std::io::ErrorKind::NotFound, "gone");
    let e = CommandError::from(io);
    assert_eq!(e.to_string(), "gone");
    assert!(!e.user);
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
    let boxed: Box<dyn std::error::Error + Send + Sync> =
        Box::new(Outer(std::io::Error::other("connect: No route to host")));
    let e = CommandError::from(boxed);
    assert_eq!(e.to_string(), "cannot enrol with cloudy");
    assert_eq!(
        e.details.as_deref(),
        Some("cannot enrol with cloudy\nconnect: No route to host")
    );
    let json_err = serde_json::from_str::<u8>("x").unwrap_err();
    assert!(!CommandError::from(json_err).to_string().is_empty());
    // Back to a `String`, for results that stay one.
    let s: String = CommandError::new("Saved nothing")
        .reason("The disk is full.")
        .into();
    assert_eq!(s, "Saved nothing: The disk is full.");
}

#[test]
fn a_command_error_gives_its_notice() {
    let told = CommandError::new("cloudy was not added")
        .reason("The network found no route to it.")
        .hint("Check that cloudy is on.")
        .details("connect: No route to host");
    let n = told.to_notice("Add node did not work");
    assert_eq!(n.severity, Severity::Error);
    assert_eq!(n.origin, Origin::User);
    assert_eq!(n.headline, "cloudy was not added");
    assert_eq!(
        n.reason.as_deref(),
        Some("The network found no route to it.")
    );
    assert_eq!(n.hint.as_deref(), Some("Check that cloudy is on."));
    assert_eq!(n.details.as_deref(), Some("connect: No route to host"));
    // A technical text: the generic headline, the text as details.
    let n = CommandError::from("connect: No route to host").to_notice("Add node did not work");
    assert_eq!(n.headline, "Add node did not work");
    assert_eq!(n.details.as_deref(), Some("connect: No route to host"));
    assert_eq!(n.reason, None);
    // Blank parts are left out.
    let e = CommandError::new("x").reason(" ").hint("").details("\n");
    assert_eq!((e.reason, e.hint, e.details), (None, None, None));
}
