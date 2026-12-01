# Notices

How egui-pop shows a message in sentences: an error, a warning, a
success, a piece of information. This page starts with the widget that
draws one inside a page; the model behind messages (one notice, raised
once, shown by the views a policy picks) comes in later releases.

## Note: a message inside a page

A `Note` (`egui_pop::core::note`) is a message drawn where it belongs:
under a form's field, at the top of a settings page, in a list. Use it
for sentences; a short state (`NEW`, `Offline`) stays a badge
([micro-indicators](indicators.md)).

- Its **severity** (`Info`, `Success`, `Warning`, `Error`) gives its
  symbol from the icon registry, named and tooltipped with the
  severity's word, and its colour.
- Its **headline** says what happened in plain words. An optional
  **reason** says why, and a **hint** what to do.
- Its **details** hold the technical chain (an error's sources), folded
  under "Details" until opened.
- Every text **wraps** to the width given and can be **selected**.
- **Copy** copies the headline, the reason, the hint, the details and
  the time the note was first shown (or the time given with `.time`).
- Its **actions** are buttons; `show_with` adds widgets of your own
  after them.
- For **screen readers** it is a group with the `Alert` role (an error,
  a warning) or the `Status` role, holding its text. It is announced
  when it appears or its text changes, at once for an error.

```rust
use egui_pop::core::note::Note;

fn page(ui: &mut egui_pop::egui::Ui) {
    let r = Note::error("cloudy was not added")
        .reason("The network found no route to it.")
        .hint("Check that cloudy is on and on the same network.")
        .details("cannot enrol with cloudy: connect: No route to host (os error 113)")
        .action("Try again")
        .show(ui);
    if r.action == Some(0) {
        // Try again.
    }
}
```

`Note::compact` draws one line after the symbol: wrapped and
selectable, with no frame, no Copy button and no announcement (a toned
title in a list, a reason beside a button).

## In admin forms

Admin forms ([admin forms](design/admin-forms.md)) draw their messages
as notes: a callout, a status whose read-out is a sentence or whose
read failed, a store's errors, a list's error, a wizard's problems. A
toned list title or table cell stays a badge while short, and becomes a
compact note when it is a sentence.
