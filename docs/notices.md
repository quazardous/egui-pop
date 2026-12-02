# Notices

How egui-pop shows a message in sentences: an error, a warning, a
success, a piece of information. This page starts with the widget that
draws one inside a page, then the model behind messages: one notice,
raised once on the bus, kept by egui-pop's store. Which views show a
notice (a toast, a note in its page, a list) is decided by a policy that
comes in a later release.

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

## The notice: one message, raised once

A `Notice` (`egui_pop_model::notice::Notice`) is the message as data,
without egui, so a background service or a node on another machine
raises the same fact as the interface:

- an **id** (`n42`; a notice from another node carries the node's name,
  `cloudy/n42`) and a **time** (`at_ms`, milliseconds since 1970, UTC);
- a **severity**: `Info`, `Success`, `Warning`, `Error`;
- a **kind**: an `Event` (it happened once), a `Condition` (a state that
  lasts until it is resolved: a node offline, a disk full) or an `Ask`
  (a question waiting for the user);
- an **origin**: `User` (their own action), `Background`, `Node` (with
  its `node`) or `System`;
- a **headline**, and optionally a **reason**, a **hint** and
  **details** (the technical chain, copyable; `details_from` writes an
  error and its sources);
- its **actions** (an id and a label each);
- a **subject** (what it is about: `node:cloudy`, `job:backup-7`) and a
  **place** (where it happened in the interface:
  `settings/storage/nodes`).

Its JSON shape is stable: fields are added, never renamed, empty ones are
left out, and `v` (`egui_pop_model::notice::VERSION`) rises if a field
changes meaning.

```json
{
  "v": 1,
  "id": "n42",
  "at_ms": 1796121723000,
  "severity": "error",
  "kind": "event",
  "origin": "user",
  "headline": "cloudy was not added",
  "reason": "The network found no route to it.",
  "details": "cannot enrol with cloudy: connect: No route to host (os error 113)",
  "actions": [{ "id": "nodes.add", "label": "Try again" }],
  "subject": "node:cloudy",
  "place": "settings/storage/nodes"
}
```

## On the bus

Notices are facts on the application's bus, under egui-pop's `pop.`
prefix:

| Point | Carries | Said when |
|---|---|---|
| `pop.notice.raised` | a `Notice` | a notice is raised, by any module, plugin or node |
| `pop.notice.resolved` | `{ "ids": [...] }` | conditions ended |
| `pop.notice.seen` | `{ "ids": [...] }` | notices were read |
| `pop.notice.dismissed` | `{ "ids": [...] }` | the user put notices away |

egui-pop's listener `pop.notices.store` keeps the last notices raised
(200, oldest out first), marks them seen or resolved and drops the
dismissed ones; it runs on any thread. A process holding the bus but no
application publishes on the same points by name
(`egui_pop_model::notice::points`); a notice raised without an id gets
one from the store.

## Reporting

`AppHandle::report` is the one call for a message to the user: it gives
the notice an id and a time when it has none, says `pop.notice.raised`
and returns the id. `resolve_notice`, `see_notice` and `dismiss_notice`
say the other points; `notices` reads the store.

```rust
use egui_pop::api::AppHandle;
use egui_pop::model::notice::Notice;

fn add_failed(app: &AppHandle, err: &std::io::Error) {
    let id = app.report(
        Notice::error("cloudy was not added")
            .reason("The network found no route to it.")
            .hint("Check that cloudy is on and on the same network.")
            .details_from(err)
            .subject("node:cloudy")
            .place("settings/storage/nodes")
            .action("nodes.add", "Try again"),
    );
    // Later, when cloudy answers: app.resolve_notice(id);
    let _ = id;
}
```

`Note::from_notice` draws a notice as a note inside a page: its
severity, headline, reason, hint, details, time and its actions' labels.
