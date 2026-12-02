//! Notes, headless: an error is an alert holding its text, which can be
//! selected and copied; Copy copies all of it; long text wraps inside
//! the width given; the details fold opens; a note is announced when it
//! appears or changes, once.

use egui::accesskit::Role;
use egui::{Event, Modifiers, PointerButton, Pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_pop_core::a11y::{self, Politeness};
use egui_pop_core::note::Note;
use egui_pop_core::theme::{self, ThemeSpec};

const HEADLINE: &str = "cloudy was not added: the computer could not reach it";
const REASON: &str = "The network found no route to cloudy when it tried to enrol it as a node.";
const HINT: &str = "Check that cloudy is on and on the same network, then try again.";
const DETAILS: &str = "cannot enrol with cloudy: connect: No route to host (os error 113)";
const TIME: &str = "2026-12-01 10:42:03 UTC";

/// The panel the note is drawn in, narrower than the window.
const PANEL: f32 = 260.0;

#[derive(Default)]
struct State {
    shown: bool,
    headline: String,
    retries: u32,
    copied: u32,
    note_rect: Option<egui::Rect>,
}

fn harness() -> Harness<'static, State> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(480.0, 480.0))
        .build_ui_state(
            |ui, s: &mut State| {
                if !s.shown {
                    return;
                }
                ui.allocate_ui(egui::vec2(PANEL, 460.0), |ui| {
                    ui.set_max_width(PANEL);
                    let r = Note::error(s.headline.clone())
                        .reason(REASON)
                        .hint(HINT)
                        .details(DETAILS)
                        .time(TIME)
                        .action("Try again")
                        .show(ui);
                    if r.action == Some(0) {
                        s.retries += 1;
                    }
                    if r.copied {
                        s.copied += 1;
                    }
                    s.note_rect = Some(r.response.rect);
                });
            },
            State {
                shown: true,
                headline: HEADLINE.into(),
                ..State::default()
            },
        );
    theme::install(&h.ctx, &ThemeSpec::new("pop-dark"));
    egui_pop_core::motion::freeze(&h.ctx, 1.0);
    h.run();
    h
}

/// The text the last pass put on the clipboard, if any.
fn copied(h: &Harness<'_, State>) -> Option<String> {
    h.output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
}

#[test]
fn an_error_is_an_alert_holding_its_text_and_its_named_copy_button() {
    let h = harness();
    let alert = h.get_by_role(Role::Alert);
    alert.get_by_label(HEADLINE);
    alert.get_by_label(REASON);
    alert.get_by_label(HINT);
    alert.get_by_label("Error");
    alert.get_by_role_and_label(Role::Button, "Copy");
    alert.get_by_role_and_label(Role::Button, "Try again");
}

#[test]
fn the_headline_can_be_selected_and_copied_with_the_keyboard() {
    let mut h = harness();
    let rect = h.get_by_label(HEADLINE).rect();
    let (from, to) = (
        Pos2::new(rect.left() + 1.0, rect.top() + 4.0),
        Pos2::new(rect.right() - 1.0, rect.bottom() - 4.0),
    );
    h.event(Event::PointerMoved(from));
    h.event(Event::PointerButton {
        pos: from,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.step();
    h.event(Event::PointerMoved(to));
    h.step();
    h.event(Event::PointerButton {
        pos: to,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    h.step();
    h.event(Event::Copy);
    h.step();
    let text = copied(&h).expect("the selection was copied");
    assert!(text.starts_with("cloudy was not added"), "{text:?}");
}

#[test]
fn copy_puts_the_headline_reason_hint_details_and_time_on_the_clipboard() {
    let mut h = harness();
    h.get_by_role_and_label(Role::Button, "Copy").click();
    h.step();
    assert_eq!(
        copied(&h).as_deref(),
        Some(
            "cloudy was not added: the computer could not reach it\n\n\
             The network found no route to cloudy when it tried to enrol it as a node.\n\n\
             Check that cloudy is on and on the same network, then try again.\n\n---\n\
             cannot enrol with cloudy: connect: No route to host (os error 113)\n\
             time: 2026-12-01 10:42:03 UTC"
        )
    );
    h.run();
    assert_eq!(h.state().copied, 1);
    assert!(h.query_by_label("Copied.").is_some());
    h.get_by_role_and_label(Role::Button, "Try again").click();
    h.run();
    assert_eq!(h.state().retries, 1);
}

#[test]
fn long_text_wraps_inside_the_panel() {
    let h = harness();
    let note = h.state().note_rect.unwrap();
    assert!(note.width() <= PANEL + 0.5, "{note:?}");
    let headline = h.get_by_label(HEADLINE).rect();
    assert!(headline.right() <= note.right(), "{headline:?} in {note:?}");
    // On more than one line.
    let size = h.ctx.global_style().text_styles[&egui::TextStyle::Body].size;
    assert!(
        headline.height() > size * 2.0,
        "{headline:?}, a font of {size}"
    );
}

#[test]
fn the_details_fold_opens_on_their_technical_chain() {
    let mut h = harness();
    let areas = |h: &Harness<'_, State>| {
        h.query_all_by_role(Role::MultilineTextInput)
            .filter_map(|n| n.value())
            .collect::<Vec<_>>()
    };
    assert!(areas(&h).is_empty(), "folded at first");
    h.get_by_label("Details").click();
    h.run();
    assert_eq!(areas(&h), vec![DETAILS.to_string()]);
    // Named by the fold's title.
    let area = h.get_by_role(Role::MultilineTextInput);
    assert_eq!(area.accesskit_node().label().as_deref(), Some("Details"));
}

#[test]
fn a_note_is_announced_when_it_appears_or_changes_once() {
    let mut h = harness();
    let said = |h: &Harness<'_, State>| {
        a11y::announcements(&h.ctx)
            .into_iter()
            .map(|a| (a.text, a.politeness))
            .collect::<Vec<_>>()
    };
    let first = format!("Error: {HEADLINE}. {REASON}. {HINT}");
    assert_eq!(said(&h), vec![(first.clone(), Politeness::Assertive)]);
    h.run();
    assert_eq!(said(&h).len(), 1, "not again while it stays");
    h.state_mut().headline = "cloudy was not added".into();
    h.run();
    assert_eq!(said(&h).len(), 2, "again when it changes");
    // Gone, then back: said again.
    h.state_mut().shown = false;
    h.run();
    h.state_mut().shown = true;
    h.run();
    assert_eq!(said(&h).len(), 3);
}

#[test]
fn a_notice_is_drawn_as_its_note_with_its_headline_and_details() {
    use egui_pop_model::notice::Notice;
    let notice = Notice::error(HEADLINE)
        .reason(REASON)
        .details(DETAILS)
        .at_ms(1_796_121_723_000)
        .action("nodes.add", "Try again")
        .id("n1");
    let mut h = Harness::builder()
        .with_size(egui::vec2(480.0, 480.0))
        .build_ui(move |ui| {
            ui.set_max_width(PANEL);
            let _ = Note::from_notice(&notice).show(ui);
        });
    theme::install(&h.ctx, &ThemeSpec::new("pop-dark"));
    egui_pop_core::motion::freeze(&h.ctx, 1.0);
    h.run();
    let alert = h.get_by_role(Role::Alert);
    alert.get_by_label(HEADLINE);
    alert.get_by_label(REASON);
    alert.get_by_role_and_label(Role::Button, "Try again");
    h.get_by_label("Details").click();
    h.run();
    let area = h.get_by_role(Role::MultilineTextInput);
    assert_eq!(area.value().as_deref(), Some(DETAILS));
    h.get_by_role_and_label(Role::Button, "Copy").click();
    h.step();
    let text = h
        .output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .expect("copied");
    assert!(
        text.ends_with(&format!("{DETAILS}\ntime: {TIME}")),
        "{text:?}"
    );
}
