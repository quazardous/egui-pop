//! How many events the bus's trace tap reports while the gallery runs: a
//! measurement, not a gate (ignored; run it with `cargo test -p
//! egui-pop-gallery --test it trace_volume -- --ignored --nocapture`).
//!
//! A scripted run, headless: every page in turn (`gallery.page.next`, a
//! command on the bus as a click would run it), a few frames on each with
//! the pointer moving over the page. It prints the events per frame (mean
//! and the busiest), what that makes at 60 frames a second, the events per
//! second of the run itself, and the points reporting most.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use egui_kittest::Harness;
use egui_pop::api::App;
use egui_pop::api::bus::BusTrace;
use egui_pop::api::bus::trace::Traced;
use egui_pop::model::commands::Origin;
use egui_pop_gallery::shell::CMD_NEXT;
use egui_pop_gallery::{Options, PAGES};
use serde_json::Value as Json;

/// Frames drawn on each page.
const FRAMES: usize = 6;

#[derive(Default)]
struct Count {
    events: u64,
    by_point: BTreeMap<&'static str, u64>,
    by_kind: BTreeMap<&'static str, u64>,
}

#[test]
#[ignore = "a measurement: run it on purpose, with --nocapture"]
fn trace_volume_over_every_page() {
    egui_pop::api::files::refuse_system_chooser();
    let app = egui_pop_gallery::builder(&Options::default())
        .build(&egui::Context::default())
        .expect("the gallery builds");
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    h.run_steps(4);

    let count: Arc<Mutex<Count>> = Arc::default();
    let c = count.clone();
    let bus = h.state().handle().bus();
    let guard = bus.trace().expect("Trace").observe(move |e| {
        let (point, kind) = match &e.what {
            Traced::Emit { point, .. } => (*point, "emit"),
            Traced::Emitted { point, .. } => (*point, "emitted"),
            Traced::Heard { point, .. } => (*point, "heard"),
            Traced::Asked { point, .. } => (*point, "asked"),
            Traced::Drained { point, .. } => (*point, "drained"),
            _ => ("?", "other"),
        };
        let mut c = c.lock().unwrap();
        c.events += 1;
        *c.by_point.entry(point).or_default() += 1;
        *c.by_kind.entry(kind).or_default() += 1;
    });

    let mut per_frame: Vec<u64> = Vec::new();
    let mut busiest = (0u64, String::new());
    let started = Instant::now();
    let mut last = 0u64;
    for (page, name) in PAGES.iter().enumerate() {
        if page > 0 {
            let _ = h
                .state_mut()
                .run(&CMD_NEXT, Json::Null, Origin::Agent("trace-volume".into()))
                .now();
        }
        for f in 0..FRAMES {
            // The pointer moves over the page: hover, tooltips, areas.
            let x = 320.0 + (f as f32) * 90.0;
            h.hover_at(egui::pos2(x, 300.0 + (f as f32) * 40.0));
            h.step();
            let now = count.lock().unwrap().events;
            let n = now - last;
            last = now;
            per_frame.push(n);
            if n > busiest.0 {
                busiest = (n, (*name).to_string());
            }
        }
    }
    let took = started.elapsed();
    drop(guard);

    let c = count.lock().unwrap();
    let frames = per_frame.len() as f64;
    let mean = c.events as f64 / frames;
    let mut sorted = per_frame.clone();
    sorted.sort_unstable();
    let p50 = sorted[sorted.len() / 2];
    let p95 = sorted[sorted.len() * 95 / 100];
    println!(
        "trace volume: {} events over {} frames ({} pages x {FRAMES}) in {:.2} s",
        c.events,
        per_frame.len(),
        PAGES.len(),
        took.as_secs_f64()
    );
    println!(
        "per frame: mean {mean:.1}, p50 {p50}, p95 {p95}, max {} (page {})",
        busiest.0, busiest.1
    );
    println!(
        "at 60 frames a second: mean {:.0} events/s, p95 {} events/s, max {} events/s",
        mean * 60.0,
        p95 * 60,
        busiest.0 * 60
    );
    println!(
        "this headless run: {:.0} events/s of wall time",
        c.events as f64 / took.as_secs_f64()
    );
    println!("by kind: {:?}", c.by_kind);
    let mut points: Vec<_> = c.by_point.iter().collect();
    points.sort_by(|a, b| b.1.cmp(a.1));
    for (point, n) in points.iter().take(15) {
        println!("  {point}: {n} ({:.1} per frame)", **n as f64 / frames);
    }
    assert!(c.events > 0, "the tap saw the gallery's bus");
}
