# Changelog

All notable changes to the egui-pop crates. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/), with one egui-pop minor per
egui minor. Each crate has its own version
([API stability](docs/stability.md#versions-of-the-crates)): an entry
names the crate it changes, and a release lists the versions it
publishes.

## 0.26.0 (2026-12-04)

Published: egui-pop-tokens 0.2.11, egui-pop-model 0.17.0, egui-pop-core 0.22.0, egui-pop-api 0.24.0, egui-pop-test 0.25.0, egui-pop-viewport 0.22.0, egui-pop-i18n 0.24.0, egui-pop-agent 0.19.0, egui-pop-editors 0.24.0, egui-pop-platform 0.24.0, egui-pop-views 0.25.0, egui-pop-imaging 0.24.0, egui-pop 0.26.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: An application window's workbench has the main window's chrome, and the
  application may choose the area a panel opens in.

  - A window's side area folds to a strip (a grip that unfolds it, an icon
    per panel) and its bottom out of sight: `AppHandle::fold_window_area`,
    the `workbench.fold` step with `window` (`Change::FoldWindow`); the
    folds are saved with the window's areas (`WindowAreas::folded`, read
    as none from older layouts; `Layout::fold_in_window`,
    `Layout::window_folded`).
  - A strip icon opens its panel as a flyout over the window's content
    (`workbench.flyout`), closed by Escape or a press away.
  - Zen mode on one of a window's panels draws it alone in that window,
    the main window left as it is.
  - F6 and Shift+F6 pressed in a window go through its areas and its
    content (`region.window.<area>`, `region.window.content`).
  - `pop.panel.home_area` (`bus::PanelHomeArea`), a new point asked after
    `pop.panel.home` with the window a panel opens in: the application
    answers an area, used instead of the panel's declared one. An
    application answering only `pop.panel.home` is unchanged.
    `bus::POINTS` and `PANEL_OPEN_POINTS` list it.

  The other crates take a major because they depend on these two.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: Every application window can host a workbench of its own: a centre,
  start and end side areas and a bottom area around its content, each
  with tabs and splits, drawn as docks of the window's own space
  (`workbench::window_areas`). A window with no panel in its areas draws
  its content alone, as before.

  - `Layout` gains `windows` (each window's `WindowAreas`, by window id),
    with `window_areas`, `window_place`, `place_in_window`,
    `in_window_place` and `set_window_areas`; `DormantPlace` gains
    `InWindow`, the place of a panel closed in a window's area. The
    `layout` document goes to version 3; older layouts load by migration,
    every panel where it was.
  - `pop.panel.open` gains `origin`, the window it is asked from
    (`PanelOpenAsk::origin`); menus, commands and keys fill it in with the
    window they run in. A closed panel opens by rule A: its last place
    while that window is shown, else the window it was asked from, in its
    own area; never in a window closed, nor in the main window while
    another window's content holds it. An area named opens in the window
    asked from.
  - `pop.panel.home` (`bus::PanelHome`), a new point: the application
    answers the window a panel opening goes to (its home window), over
    rule A; a window not shown is passed over. `bus::POINTS` and
    `PANEL_OPEN_POINTS` list it.

  The other crates take a major because they depend on these two.

### Features

- egui-pop-api, egui-pop-model: Admin forms get an eleventh field kind, `note`: a read-only line of text,
  with its icon before it when the field has one (`Field::icon`). Its words
  are its draft value, so a host can fill them once the form is open (a
  count), and an empty value shows its title (`Field::note`,
  `Field::note_text`). A note is never required and is left out of the
  wizard's summary. A dialog's form gets the same line: a field whose descriptor is
  `Descriptor::note(text)` shows its words under the fields before it,
  nothing to edit, and answers no value ("Also updates 2 templates").
- egui-pop-api: A tab drags from one application window's areas into another's: each
  window's areas are docks of the workbench's one `egui_stack` space, which
  spans the windows, instead of a space of their own. The tab lands where
  it is let go (among a group's tabs, or splitting it), with the same drop
  zones and refusals as between the main window's areas (an area a panel
  stays out of refuses it in every window), and its new place is saved with
  the layout. Where the system hides window positions, the window the
  pointer reaches after the release takes the tab.
- egui-pop-api, egui-pop-core, egui-pop-tokens, egui-pop-views: A drag carries a ghost under the pointer, declared by its source and
  painted by the drag session from the kit: the first item's thumbnail with
  the edges of a stack and a count badge for several (photos, files), or an
  object's icon and name (a keyword, a folder): `bus::drag::start_with`,
  `set_ghost` and `Ghost::thumbs`, `Ghost::object`. A target the drag
  hovers says what a drop would do (`bus::drag::verdict`, an `Action`: add,
  move, copy, tag, link): its symbol on the ghost's corner at once, its
  title in a tooltip after a short pause; a refusal shows a no-entry symbol
  and its reason at once. The hovered target is outlined, in the accent or
  the danger colour. Four kit components style it: `drag-ghost`,
  `drag-ghost-count`, `drag-verdict` and `drop-target`; a library grid's
  own carry count gives way to the ghost (`pointer::ghost_shown`). A
  gallery page, "Drag ghosts", shows them. The look follows macOS's
  Finder (a stacked, counted ghost), Windows Explorer's drop descriptions
  (a symbol and a verb), VS Code's named list drags and darktable's
  dragged thumbnail.
- egui-pop-core, egui-pop-platform: On Windows, `focus_mode::read_system` (what `run_native` calls when no
  `system_focus` is given) no longer runs `reg query`, which flashed a
  console window at every start: it takes click. The registry is read
  in-process by `egui_pop_platform::focus::read` and its `FocusModePlugin`
  (feature `platform-focus`); give `focus::read()` to
  `AppBuilder::system_focus` to follow Windows' active window tracking.
  The registry byte's mapping is `focus_mode::windows_mask`, shared by both.
- egui-pop-api, egui-pop-i18n, egui-pop-model: The jobs centre takes rows from the application: a **row source**
  (`egui_pop_model::job_rows`) is declared, its rows replaced, on the bus
  by `pop.jobs.rows` (`JobRowsSet`, `AppHandle::request_job_rows`) and
  taken away by `pop.jobs.source.drop` (`JobSourceDrop`), from any thread;
  a plugin disconnected takes its sources with it. Each row has a title, a
  state (queued, running, waiting, done, failed), an optional progress, a
  detail (also its tooltip), a registry symbol, a group and actions
  (cancel, retry, open, each a command with its arguments). The Jobs panel
  and popover show each source's rows under its title beside the jobs and,
  once a source is declared, a filter bar by source and state
  (`JobsService::filter`). Rows are list items named "title, state", their
  actions buttons named with their row. `bus::POINTS` grows to 34 points.
  French strings included.
- egui-pop-api, egui-pop-core, egui-pop-tokens: A places panel's trees can draw VS Code's indent guides, a thin line down
  each nesting level: `PlacesPanel::indent_guides` takes `IndentGuides`
  (`Never` by default, `OnHover` while the pointer is over the panel, or
  `Always`), and `indent_guide_highlight` lights the guide of the hovered
  row's parent. The guides are the kit's `list-guide`, its new `hover`
  state (`list-guide.hover.border-color`) for the lit one; hand-built trees
  paint the same through `fold::IndentGuides::paint`. An item's name can be
  a compacted chain, `a / b / c` (`PlaceItem::segments`, `PlaceSegment`):
  each segment underlined under the pointer, its own click target and its
  own accessible node, named by the chain up to it; a click comes back in
  `PlacesOutput::segment` (`PlaceSegmentClick`: the segment's index and id),
  the row keeping its selection, hover and keyboard.
- egui-pop-api, egui-pop-i18n, egui-pop-model: A settings-manifest record list or table can declare a row **detail
  sheet**: `Records::detail(Detail::new().line(key, label)…)`, its title
  from `Detail::title(key)` or the row's title. Each row then shows a
  Details button (an info symbol named and tipped "Details: <row>") that
  opens a window-modal sheet over its window, listing the row's declared
  keys as label and value lines; values wrap, keep their line breaks, can
  be selected, and are named "label: value" for screen readers. Its Close
  button and Escape close it. `Admin::open_detail` opens one from code;
  `Records::row_title` and `Records::detail_title` give the titles.
  French strings included.
- egui-pop-api: A tab dropped in another application window's area, or moved between one
  window's own areas, between a window's areas and the main window's, or
  from a detached panel's window, runs the `workbench.move` step, as a drop between the main window's areas
  does: a plugin's before-hook may veto it, which puts the tab back where it
  was, and the move is a step. The step names the window in its `window`
  argument (none, or `main`, for the main window), and
  `Change::MoveInWindow` moves a panel to an application window's area.
- egui-pop-api: A settings-manifest wizard can run as a sheet: `Admin::open_sheet_wizard`
  (or `admin.wizard.open` with `"sheet": true`) shows it as a window-modal
  dialog over the window it was opened from, blocking that window alone
  while the other windows keep working, without opening the Settings app.
  It shows where the flow stands (announced to screen readers as the step
  changes), the step's form and the wizard's footer; Enter goes next or
  finishes, Escape is the wizard's Cancel (asking first once something was
  entered). Finishing runs the wizard's command and closes the sheet; the
  window closing ends the wizard. The wizard's state says `sheet` (the
  dialog's id). `Custom::own_footer` makes a custom dialog whose body draws
  its own buttons and answers through `CustomPass::accept` and `cancel`.

## 0.25.1 (2026-12-02)

Published: egui-pop-model 0.16.1, egui-pop-core 0.21.1, egui-pop-api 0.23.1, egui-pop-test 0.24.1, egui-pop-viewport 0.21.1, egui-pop-i18n 0.23.1, egui-pop-views 0.24.1, egui-pop 0.25.1.

### Features

- egui-pop-views: The library's search filter reads quoted values: `tag:"New York"` (or
  `#"New York"`) is one tag, its spaces kept as typed, with `\"` for a
  quote and `\\` for a backslash before a quote. `Filter::to_text` writes
  a filter back as text that `Filter::parse` reads as it was (a recent
  search kept as text), and `filter::split_terms`, `read_value` and
  `value_text` give the grammar to applications writing their own terms.
  Unquoted input reads as before; a quoted phrase among the words is
  searched whole.
- egui-pop-api, egui-pop-core, egui-pop-viewport, egui-pop-views: A focus ring shows only when the keyboard is in use, by the web's `:focus-visible` rule: one flag per window turns on at Tab, Shift+Tab, an arrow, Home, End, Page Up or Page Down (or a focus moved without the pointer) and off at any press of the pointer. A click on the thumbnail grid, a list or a table no longer rings the whole view around the selected cell; an arrow brings the ring back. Every ring egui-pop draws follows it (the kit's `focus` state, views, grids, the file browser, the workbench's tabs and bars, the graph, the viewport and its tools); text inputs keep showing their focus. Where the keyboard goes and the focus AccessKit reports do not change. New `focus::shows_ring` tells a widget of your own whether to draw its ring.
- egui-pop-api, egui-pop-core: New `Note` (`core::note`): a message in sentences inside a page. Its severity's symbol is named by its severity; its headline, reason and hint wrap and can be selected; its technical details fold; Copy copies all of it with the time; it is an alert or a status for screen readers, announced when it appears. Admin forms draw their callouts, long or failed status read-outs, store errors, list errors and wizard problems as notes, where a badge cut them off and could not be selected; a long toned list title or cell is a compact note.
- egui-pop-api, egui-pop-model: A notice's action may carry the arguments its command runs with
  (`Notice::action_with`, `NoticeAction::with_args`): "Undo this restore",
  "Show these photos". They are kept with the notice and saved in
  `notices.json` (left out when there are none, so older files read as
  before), and a toast, a notice site or the Notices panel runs the command
  with them. `AppHandle::take_failure` gives the code that ran a command
  the failure of its last run as a `CommandError`: the headline, reason,
  hint and details its handler told with `Call::fail`, where the run's
  result gives only the text.
- egui-pop-api, egui-pop-core, egui-pop-model: Notices: one message for people, raised once. New `egui_pop_model::notice` (without egui, so a headless service or node raises the same fact): a `Notice` with an id, a time, a severity (info, success, warning, error), a kind (event, condition, ask), an origin (user, background, node, system), a headline, reason, hint and copyable details, its actions, a subject, a place and, for a remote notice, its node; a stable, versioned JSON shape; and a bounded `NoticeStore`. On the bus, `pop.notice.raised`, `pop.notice.resolved`, `pop.notice.seen` and `pop.notice.dismissed`, kept by egui-pop's `pop.notices.store` listener. New `AppHandle::report` raises a notice and returns its id; `resolve_notice`, `see_notice` and `dismiss_notice` say the others, `notices` reads the store. New `Note::from_notice` draws a notice as an inline note. Which views show a notice is not decided yet.
- egui-pop-api, egui-pop-model: Notices are routed: egui-pop gives the mechanism, the application the policy. A policy (`NoticeRouting`, or a closure, installed with `AppHandle::route_notices`) picks the surfaces of each notice raised: inline at its place, a toast, the status bar's badge, the history, the Decisions surface (handed to the policy's `ask`). egui-pop's default (`default_route`): background, node and system errors and warnings raise the badge and never a toast; a user's error or warning shows inline where a notice site shows its place, else as a toast; asks go to Decisions; conditions never toast; a user's information and success toast. New `notice_site(ui, app, place)` draws a place's notices as notes with Copy and a close button; admin forms draw one on each page. Toasts showing a notice have a Copy button, and closing one marks its notice seen. `AppHandle::notice_badge` gives the badge's counts and unseen notices, `AppHandle::notice_route` a notice's route. New `CommandError` (headline, reason, hint, details, `user`), converted from `String`, `&str`, io, JSON and boxed errors with its `Display` unchanged for a text; `Call::fail` tells a command's failure in full. `AppHandle::run_reported` reports a failing command at a place: admin forms' actions, rows' fields and wizards' Finish no longer fail silently.
- egui-pop-api, egui-pop-model: The history of notices in view, and kept between sessions. New `NoticesPlugin` (`egui_pop::api::notices`) adds a bell to the status bar, counting the errors and warnings not seen yet (red for an error, its tooltip in words, announced politely as it rises), and the Notices panel, closed by default: every notice kept, unresolved first and newest first, filtered by severity, origin and node or searched, a row opening its note with details, Copy and actions; Mark all seen, Copy all (the list as text for a bug report), Clear seen and dismiss. The store keeps 500 notices and 30 days, errors not seen yet until seen (`set_notice_limits`), and is saved in the `notices` document with the app's state.
- egui-pop-api: A place can show its kind and its state at once: `PlaceItem::badge_icon`
  puts a small state icon (a struck cloud for an offline node) on the
  corner of the kind icon, and `PlaceItem::icon_tip` names the kind icon.
  Each shows its own tooltip under the pointer, and both are said in the
  item's description, what the place is before how it is.
- egui-pop-core, egui-pop-views: A data table's column header can be an icon: `DataTable::header_icon`
  shows a registry icon with a tooltip in the title's place, for a narrow
  column of states. The title stays the header's name for screen readers,
  and sorting is unchanged. `SortHeader::show_icon` draws such a header.
- egui-pop-core: `Thumbnail::passive`: a thumbnail drawn as a picture only, taking no
  click, drag or focus, so a table row or a list item under it keeps
  them; its hover tooltip still shows, and it is said as an image.

### Fixes

- egui-pop-core: The note's wall clock comes from `web-time` on the web only; native builds use `std::time`, so a view or an editor built without its default features keeps its dependency count.
- egui-pop-api, egui-pop-test: A dialog's buttons can take one order in a whole context, over the platform's (`ButtonOrder::pin`, `ButtonOrder::of`): a test pins it, and its pictures and keyboard walks are the same on Windows and under KDE as elsewhere. The in-app picker writes a path without a drive (a `MemoryFs`'s, as `/demo/Photos`) with `/` on every system, in the folder's readout and as the root's crumb, where Windows showed `\`. On Windows and macOS the test kit's shared wgpu device no longer tries Vulkan alone first: its caught failure, "No adapter found", no longer shows in every failing test's output.

## 0.25.0 (2026-12-01)

Published: egui-pop-model 0.16.0, egui-pop-core 0.21.0, egui-pop-api 0.23.0, egui-pop-test 0.24.0, egui-pop-viewport 0.21.0, egui-pop-i18n 0.23.0, egui-pop-agent 0.18.0, egui-pop-editors 0.23.0, egui-pop-platform 0.23.0, egui-pop-views 0.24.0, egui-pop-imaging 0.23.0, egui-pop 0.25.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: Admin sections keep their places across manifests: inserting a section in one scope of a manifest no longer moves the sections of its other scopes among another manifest's. A section may be anchored to another of its scope from any manifest, `after: "storage/volumes"` or `before: …` (`SectionBuilder::after`, `SectionBuilder::before`), resolved once every manifest is merged. Without an anchor, a section is ranked by its explicit `order` (`SectionBuilder::order`), or else by its position among its manifest's sections of the same scope (before: among all of them), then by the manifest's registration order. A tie of explicit orders between two manifests (`admin-order-tie`) and an anchor naming no section of the scope (`admin-unknown-anchor`, the section goes to the end of its scope) are diagnostics, given by `Tree::order_diagnostics` and logged once by the admin service. Breaking: `Section` gains the `after` and `before` fields and `Tree` private fields, so a struct literal of either needs `..Default::default()`; `Manifest::section` no longer writes its index into `order`, and a manifest whose sections span several scopes may see them ranked differently among another manifest's.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: The in-app file picker's primary button is the suggested action, in the accent, and names its task: "Open", "Open 3 files", "Choose “Photos”", "Save". Opening, it still goes into a highlighted folder, as GTK does; saving, it never turns into Open: it saves the name in the folder shown, and is off (with a tooltip) without a name. A short readout of what it takes ("File: harbour.png", "Goes into 2025", "Selected: 3", the folder's path, "harbour.png in Photos") replaces the explanatory sentences under the list (`FilePicker::primary`, `Primary`). The list says why it is empty, in the list, with a way out: "Empty folder", "No results" with Clear filter, "No results" for a type filter with Show all files, "Cannot be read" with the reason, Retry and Go up (`FilePicker::empty_state`, `EmptyState`, `FileBrowser::filtered_out_count`). A form's path field gives its chooser a title of its own, a purpose and a readable filter name (`Descriptor::dialog_title`, `Descriptor::dialog_purpose`, `Descriptor::filter_name`, `PathHint::new` and its builders); its purpose defaults to the form's command and the field's key, so each field reopens where it was, and a value naming a folder still starts there. Admin path fields get a folder kind (`Field::open_folder`) and the same title, purpose and filter name (`Field::dialog_title`, `Field::dialog_purpose`, `Field::filter_name`). Breaking: `PathHint` is `#[non_exhaustive]` with `title`, `purpose` and `filter_name` (build it with `PathHint::new`); `FileInput` gains `folder`, `title`, `purpose` and `filter_name` (a struct literal needs `..Default::default()`); the strings `FILES_SELECTED_NONE`, `FILES_FOLDER_SELECTED` and `FILES_FOLDER_SHOWN` are gone.

### Features

- egui-pop, egui-pop-api, egui-pop-model: A job can carry a badge before its title in the jobs centre: a registry icon, an optional tone and a tooltip, which is also its accessible name (`JobBadge`, `Job::badge`). It comes with `job.started` or `job.progress` as `badge: { "icon", "tone", "tip" }` (`null` in a progress takes it away), and is serialised with the job on the bus. An icon the registry does not know draws the placeholder and is logged once.

### Fixes

- egui-pop, egui-pop-api: A dimmed places-panel item says why it is unavailable: its accessible description is "Unavailable", its line, then its tooltip (its detail, else its path), so a screen reader hears the plain reason ("On uuid:card, unplugged") the pointer reads. egui put a tooltip into the description only when it was empty, which "Unavailable" never was.

## 0.24.0 (2026-11-30)

Published: egui-pop-model 0.15.0, egui-pop-core 0.20.0, egui-pop-api 0.22.0, egui-pop-test 0.23.0, egui-pop-viewport 0.20.0, egui-pop-i18n 0.22.0, egui-pop-agent 0.17.0, egui-pop-editors 0.22.0, egui-pop-platform 0.22.0, egui-pop-views 0.23.0, egui-pop-imaging 0.22.0, egui-pop 0.24.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: Admin tables have an icon cell: a column `kind: "icon"` (`Records::icon`) shows the record's `IconCell`, a registry icon's name with an optional tone and its reason (`tip`), plain text or a translated `CellText` key with arguments. The reason is the cell's tooltip and its accessible name, so a state is said by a symbol and screen readers and agents still read why. An unknown icon name draws the placeholder and is logged once. The admin `Tone` gains `Muted` (`tone_named("muted")`), which a row's tone key also accepts. Breaking: `CellKind` and the admin `Tone` gain a variant, so an exhaustive `match` on either needs an arm for `Icon` and `Muted`.

### Fixes

- egui-pop, egui-pop-api, egui-pop-model: The jobs centre no longer loses or resurrects jobs around a dismiss: dismissing a job forgets only its ended descendants, a child still going on becomes a top-level job and ends on its own; a job forgotten leaves a tombstone (256 at most, 60 seconds, `Jobs::with_tombstones`), so a late event for it is dropped instead of making it up again as a lone top-level job. A `job.started` for it is a new run. `Jobs::advance` and `Jobs::forgotten` are new.

## 0.23.1 (2026-11-30)

Published: egui-pop-api 0.21.1, egui-pop 0.23.1.

### Fixes

- egui-pop, egui-pop-api: Building with `host-loop` but without `create-native` no longer warns that `main_window_id` is never used: the function is compiled only with the runner that calls it.

## 0.23.0 (2026-11-30)

Published: egui-pop-hooks 0.5.0, egui-pop-core 0.19.0, egui-pop-api 0.21.0, egui-pop-test 0.22.0, egui-pop-viewport 0.19.0, egui-pop-i18n 0.21.0, egui-pop-agent 0.16.0, egui-pop-editors 0.21.0, egui-pop-platform 0.21.0, egui-pop-views 0.22.0, egui-pop-imaging 0.21.0, egui-pop 0.23.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-hooks, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: egui-pop moves to bus-contract 1 (from 0.5) with its capability crates
  at 0.3, bus-kernel 0.4 and egui_stack 0.32.1. bus-contract 1.0 is the API
  of 0.5 declared stable, so no code changes; but the crates re-export or
  take the contract's types, so an application moves its own
  `bus-contract` to `"1"` and `bus-contract-defer`, `-timings`, `-journal`
  and `-crossing` to `"0.3"` together with egui-pop, or Cargo pulls two
  contract versions whose traits do not match.

  egui_stack 0.32.1 judges a drop onto an existing floating window by the
  target window, so dropping a tab onto a detached window works again.

### Fixes

- egui-pop-api, egui-pop-platform: On the web, the console stays free of two warnings: the window frame no
  longer sends eframe a `Decorations` command a web page cannot follow, and
  crash reports no longer try to write their session marker where there is
  no file system.

## 0.22.0 (2026-11-29)

Published: egui-pop-model 0.14.1, egui-pop-core 0.18.2, egui-pop-api 0.20.0, egui-pop-test 0.21.0, egui-pop-i18n 0.20.0, egui-pop-agent 0.15.0, egui-pop-editors 0.20.0, egui-pop-platform 0.20.0, egui-pop-views 0.21.0, egui-pop-imaging 0.20.0, egui-pop 0.22.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-views: Every panel may float unless its spec opts out (`PanelSpec::floatable(false)`):
  `PanelSpec::new` now makes a floatable panel. The panel menu always lists
  Float for a docked panel, greyed with its reason when the panel may not
  float. "Float group" (the tab menu and the group menu) floats a docked tab
  group whole, as one floating group of tabs (`Change::FloatGroup`,
  `workbench.panel.float` with `group`, `Layout::float_tabs`); Dock back puts
  the whole group back where it was. The new setting "Floating panels"
  (`workbench.float_panels`: `any` or `palettes`) narrows which panels may
  float.

  To move: `Change::FloatGroup` is a new variant of `workbench::Change`;
  an exhaustive `match` on it takes an arm for it.
- egui-pop, egui-pop-i18n, egui-pop-views: A library badge can be an icon: `Badge::icon("phosphor:plugs", "offline")`
  draws an icon of the registry on a pill of its tone, in the cell's bottom
  right row with the text badges, its name as its tooltip. `Badge::named`
  gives a text badge a name in words ("R+J" named "RAW+JPG"). A grid cell's
  accessible name now says its badges after the image's name
  (`IMG_0001.CR3 · offline · 3 versions`), as the file browser says its
  entries' marks; a cell without badges keeps its bare name. An icon badge's
  id for agents is `library.badge:<image>:<name>`. A badge as the file
  browser's chip keeps its icon and name.

  Breaking: `Badge` gains the public fields `icon` and `name`; a badge built
  as a struct literal adds them (`..`-less literals no longer compile).
- egui-pop-agent: An unpaired agent on the debug socket reads no private data by default:
  `AgentGrants::unpaired` is now `Grant::read_only().private(false)`
  (was `Grant::read_only()`). An agent is an actor, not an implicit admin,
  so places, people and file paths need pairing (the paired default, the
  editor preset, still reads them) or an explicit grant. A command
  declared `CommandSpec::private` is refused to an unpaired agent, with a
  reason that says pairing or a grant with `private` unlocks it, and a
  mixed result leaves its private parts out (`grants::reads_private`).
  This is a breaking default change. To move: pair the agent (a
  pre-issued token for scenario runners), or keep the old default with
  `AgentGrants::new().unpaired(Grant::read_only())`, or let the user show
  private data to unpaired clients on the Agents page.
- egui-pop, egui-pop-api: `workbench::Change` is `#[non_exhaustive]`: a new kind of workbench
  change is no longer a breaking change. To move: a `match` on `Change`
  outside egui-pop keeps a `_` arm.

### Features

- egui-pop-agent: An application's own switch for private data now covers the agent
  socket's protections too: `AgentGrantsExt::agent_private_allowed(|app|
  ..)` on the builder, or `grants::set_private_allowed(app, ..)` later,
  gives a hook asked at each request. While it answers `true`, every agent
  is treated as if its grant included private data: a command declared
  `CommandSpec::private` is not refused, `inspect` is not refused for it,
  and the journal, `wait` events and the `commands` collector's run history
  are read unredacted. `grants::private_allowed(app)` reads the answer and
  `grants::clear_private_allowed(app)` removes the hook. Without a hook
  nothing changes: grants alone decide.
- egui-pop, egui-pop-api: An application words its arrangements its own way:
  `AppBuilder::arrangement_strings(ArrangementStrings::new(save_as,
  save_title, save_verb, suggested))` replaces the layout menu's "Save the
  current arrangement as…", the save dialog's title and button and the
  name it suggests by whole strings under its own keys, translated by its
  catalogues (a "Studio layout" instead of an "arrangement"). Without it,
  egui-pop's texts stay.
- egui-pop, egui-pop-api: An application gives a command a live title and tooltip on the bus
  (`pop.command.label`, `bus::CommandLabel`, its value a `bus::CommandText`):
  menu items, toolbar buttons, the menu bar's end and the layout controls
  show the title, and the tooltips the tooltip (with the key binding where
  they give it), asked each time they are drawn. `AppHandle::command_text`
  reads the answer and `AppHandle::command_tooltip` the tooltip shown.
  Without an answer, the declared title and description are shown, as before.
- egui-pop, egui-pop-api, egui-pop-i18n: The command palette shows quick picks: `Palette::pick_in` opens it on a
  `QuickPick`, a list of choices filtered by the same fuzzy match, each
  running a command with its arguments. "Open panel…"
  (`workbench.panel.pick`, `Ctrl+Shift+O`) is the first: every declared
  panel, the one chosen opened where it was (`workbench.panel.open`,
  `place: last`), in English and French.
- egui-pop, egui-pop-api: A place can show a picture in its icon's place: `PlaceItem::image(source)`
  takes an egui image source (a texture the application loaded, or a
  `file://`, `bytes://` or `https://` URI read by egui's image loaders), as a
  detected camera shows its photo in an import window's sources. The picture
  fills the icon's square, cropped to its middle and rounded as the theme
  rounds widgets, faded on a dimmed item; the item's registry icon is drawn
  while it loads or if it fails, and the item is still said by its name. The
  item's new `image` field holds a `PlaceImage`.
- egui-pop, egui-pop-api: A private command run through the bridge (`commands.run`) no longer
  leaves its arguments in clear for an agent whose grant withholds private
  data: the call's `debug.call` step events (`debug.call`,
  `debug.call.vetoed`) and a `debug.call.refused` are now marked
  `"private": true`, as the command's own `command.dispatched` and
  `command.done` are, and the `steps` collector's trace of the call is
  marked too (the new `StepTrace::private`), so `host::redact_private`
  redacts its arguments, result and error. Any step asked with
  `"private": true` in its arguments (`steps::PRIVATE`, `steps::is_private`)
  is marked the same way.
- egui-pop, egui-pop-api: `AppHandle::raise_viewport(viewport, owner)` asks the window a viewport
  draws (the main window, a detached panel's, an application window's) to
  the front through the bus: `pop.window.activate` with the reason
  `command`, so the registry's active window follows. It says whether a
  window of the registry draws that viewport.
- egui-pop, egui-pop-views: An application chip of `SearchField` says the part of the search text it
  stands for (`AppChip::term`): with `whole_text(true)`, the filter's text is
  the chips' terms, then the text typed, so the `library.filter` step, its
  hooks and the filter the registry publishes see the whole search, not only
  what is typed. A filter set whole (the `library.filter` command, a hook's
  redirect or veto) is typed whole and reported as `SearchEvent::FilterSet`:
  the application drops its chips.
- egui-pop, egui-pop-views: `SearchField` takes two application hooks, meant with `whole_text(true)`:
  `suggestions` shows the application's suggestions (label, kind, the text
  once taken) in a list under the field (Up and Down move, Enter takes,
  Escape closes the list, then clears the text, then leaves the field), and
  `chips` draws the application's own chips in the field, each removable
  (its button, Backspace twice or Ctrl+Backspace in the empty field). What
  they did is read with `SearchState::take_events`. The field's own parsing
  and chips stay the default.
- egui-pop, egui-pop-views: `SearchField::whole_text(true)` leaves the text typed to the application:
  it is not split into the field's criteria, Enter makes no chip of it, and
  the filter's `text` is the text as typed, for an application reading it
  with its own grammar. The field's own parsing stays the default.
- egui-pop-api, egui-pop-core: Two widgets an application no longer has to fake. `widgets::Segmented` is a
  segmented control: a row of exclusive options (`SegmentOption`, a label and an
  optional registry icon), one selected, drawn by the kit's `toggle-chip`
  component. It is a radio group for assistive technology, one Tab stop whose
  Left and Right select the option before or after and Home and End the ends,
  disabled options passed over. A row too narrow folds its last options into a
  "More choices" menu, the selected one staying in the row, or wraps or scrolls
  (`SegmentOverflow`). `PlaceSection::untitled(id, name)` is a places section
  without a heading or a fold band, its rows shown directly, still one group
  named `name` for screen readers.
- egui-pop, egui-pop-api, egui-pop-i18n: Zen mode shows the panel that matters alone, full size, wherever it is:
  `workbench.zen` takes a `panel`, which the panel menu's new "Zen this
  panel" passes; without one it picks the focused view panel, then the
  application's choice (`pop.zen.panel` on the bus), then the centre's
  active tab. A detached window's panel is zenned in its window. Zen mode
  only changes what is drawn, so leaving it shows the layout as it was.
  `AppHandle::set_zen_panel`, `zen_panel` and `zen_target` drive it; in
  English and French.

### Fixes

- egui-pop, egui-pop-api: A checkable menu row (a toggle) is read by assistive technology with the
  title it shows: the application's live title (`pop.command.label`) when it
  gives one, instead of the declared title.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-test, egui-pop-views: Screen readers read more of egui-pop (found by Orca walking the gallery):
  each window is named after its title, so the focus landing on the window
  no longer says a bare "frame"; a tree view says it is a tree, a list a list
  box and a data table a table (with its rows and columns), not an unknown
  node; a table's column resize handles are splitters; and the arrows in a
  tree, a list, a table and the command palette now read the row they move to.

  `egui_pop_test::walk::focused` names the widget egui's focus is on, as
  before, now that a tree, a list or a table names its cursor row as its
  active descendant (which AccessKit reports as focused).
- egui-pop, egui-pop-views: `SearchField` with suggestions keeps the keyboard through its Escape
  sequence in an application's window: the focus plugin made the field let
  go on the first Escape, so the list closed but the next Escapes (clear the
  text, leave the field) never reached it. While Escape has a step to do,
  the field now lets it through the focus plugin and claims it from the key
  dispatcher.

## 0.21.1 (2026-11-24)

Published: egui-pop-core 0.18.1, egui-pop-api 0.19.1, egui-pop-viewport 0.18.1, egui-pop-i18n 0.19.1, egui-pop-agent 0.14.1, egui-pop 0.21.1.

### Features

- egui-pop-agent: The agent socket gains `inspect`: egui's inspection protocol
  (`egui_inspection`, by Lucas Meurer and Emil Ernerfeldt) carried over
  the socket to an in-process `InspectionPlugin`, with no TCP port. An
  agent gets the full accessibility tree, a screenshot of the main window,
  any egui event (drags, scroll deltas, clicks at a position), a resize
  and a wait for the frame to settle. It needs the bridge on and the
  agent's `ui` and private grants, and is refused while the user answers
  a confirmation or a pairing. Tunnelling the protocol is the idea of
  Rerun's `egui_mcp` and `egui_inspection_tools` (rerun-io/egui_crates).
  `egui_pop_agent::inspect::request_to_json` and `response_from_json`
  convert its requests and responses.
- egui-pop-agent: The MCP server (`mcp` feature) gains the `widget_*` tools, which drive
  the main window by pointer and pixels: `widget_tree`, `widget_get_widget`,
  `widget_screenshot` (a PNG image item), `widget_wait_for`, `widget_click`,
  `widget_hover`, `widget_scroll`, `widget_drag`, `widget_type_text`,
  `widget_press_key`, `widget_resize` and `widget_batch` (several in one
  call). They are Rerun's agent tools, `egui_inspection_tools` (by Lucas
  Meurer and Emil Ernerfeldt, rerun-io/egui_crates, MIT OR Apache-2.0),
  served over the socket's `inspect` through their `Transport`, so each
  request is held like `inspect`: the bridge on, the agent's `ui` and
  private grants, and the input lock. They are for testing by pointer and
  pixels; `mcp::widget_tools` lists them. Until Rerun publishes
  `egui_inspection_tools`, egui-pop-agent depends on its temporary,
  unchanged fork, `egui-pop-inspection-tools`.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-viewport: Escape goes to the innermost gesture first. Pressed during a drag (a
  slider, a knob, a scrub, a viewport or graph drag), Escape cancels the
  drag and nothing else: the focus plugin takes the press out of the pass's
  input, so a dialog, the Settings window or a popover around the gesture
  no longer closes on it; the next Escape does. A widget cancelling on
  Escape reads it with the new `focus::escape_cancelled` or
  `focus::cancel_pressed` (the key itself is gone from the input in that
  pass). `binding::edit` rolls the value store gesture back when Escape
  ends the drag, egui's own widgets included, and cancels a gesture whose
  widget stops being drawn while it is open (its host closed mid-drag),
  so no gesture is left open.
- egui-pop, egui-pop-api: Panel instances get their kind's keys and undo scope. The context key
  `focusedPanelKind` (`CONTEXT_FOCUSED_PANEL_KIND`) is the focused panel's
  kind, set beside `focusedPanel`: a binding with `when:
  "focusedPanelKind == 'app.gallery'"` fires in the panel declared and in
  each instance `app.gallery#<n>`. A history scope whose focus target names
  a panel kind (`ScopeInfo::focus`) is active while one of its instances is
  drawn, and Ctrl+Z routes to it while one has the focus; a target naming
  one panel or one instance exactly still names that one only.
- egui-pop, egui-pop-api: The application names a panel instance's tab title: `pop.panel.retitle`
  (`bus::PanelRetitle`, `bus::PanelRetitleAsk { panel, title }`), or
  `AppHandle::set_instance_title(&id, Some(title))` from code; `None`
  (`title: null`) gives the generated title ("Gallery 2") back. The title
  is kept in the instance's layout entry, next to its payload, so it is
  saved and restored with the layout (layouts without it load unchanged).
  The tab, the panel menu's list of instances, the View menu,
  accessibility and `Instance::title` read it, and the journal says
  `panel.instance.retitled` (`{ panel, kind, title }`). Only an open
  instance `<kind>#<n>` of a panel declared with several takes a title;
  anything else is refused with the reason.
- egui-pop, egui-pop-api, egui-pop-i18n: Under `Routing::Focus`, Ctrl+Z never falls back to the newest step of
  another scope. With no view focused, it goes to the scope of the view
  focused last in that window, shown or not, while the owner still has
  it; with none focused yet (at start-up), it does nothing, a toast says
  "Nothing to undo here: click a view first" (new strings
  `egui-pop-history-nothing-focused` and `-redo`, with their French), and
  `history.refused` is published with the kind `nothing_focused`. The
  `pop.history.target` step names this case with the rule `none`
  (`history::NOTHING_FOCUSED`), so a before-hook may pick a scope.
  `Routing::Newest` is unchanged.

## 0.21.0 (2026-11-21)

Published: egui-pop-model 0.14.0, egui-pop-core 0.18.0, egui-pop-api 0.19.0, egui-pop-test 0.20.0, egui-pop-viewport 0.18.0, egui-pop-i18n 0.19.0, egui-pop-agent 0.14.0, egui-pop-editors 0.19.0, egui-pop-platform 0.19.0, egui-pop-views 0.20.0, egui-pop-imaging 0.19.0, egui-pop 0.21.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: An admin manifest item whose `node` this version does not know (a newer
  manifest's brick) no longer fails the whole manifest: it reads as the new
  `Item::Unknown` (kept as written, written back unchanged), and
  `Manifest::check` reports it as `admin-unknown-node` and leaves it out, so
  the rest of the page still shows. A known node that does not read is still
  an error. To move: a `match` over `admin::Item` needs an `Item::Unknown(_)`
  arm.

### Features

- egui-pop, egui-pop-api, egui-pop-i18n: `PlacesPanel` draws a library's sources, each part opt-in so that a panel
  using none looks as before:

  - **Nested items.** `PlaceItem::children` makes a section a tree: rows
    indented by depth under a disclosure toggle named after the item ("Show
    or hide Animals"), open at first with `PlaceItem::open_at_first` or kept
    by the application with `PlaceItem::open`. Right opens and Left folds a
    branch from its row, Up and Down go through the rows shown, each row is
    said at its level and a branch as expanded or not;
    `PlacesOutput::expanded` reports what the user opened or folded.
  - **A hook on each row.** `PlacesPanel::on_row` is called with each row's
    `Response`, nested ones included: the application attaches a drop
    target or a drag source through the drag session, or a menu of its own.
  - **Dimmed items.** `PlaceItem::dimmed` draws an item muted (a folder of
    an offline volume) and says it is unavailable; it stays choosable, its
    detail still in its tip.
  - **A selection in several sections.** `PlacesPanel::selected_set` draws
    every id it is given selected, beside `selected`: a folder, an album and
    a keyword chosen together.

## 0.20.0 (2026-11-20)

Published: egui-pop-model 0.13.0, egui-pop-core 0.17.0, egui-pop-api 0.18.0, egui-pop-test 0.19.0, egui-pop-viewport 0.17.0, egui-pop-i18n 0.18.0, egui-pop-agent 0.13.0, egui-pop-editors 0.18.0, egui-pop-platform 0.18.0, egui-pop-views 0.19.0, egui-pop-imaging 0.18.0, egui-pop 0.20.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: A panel can open several times at once. A panel declared with several
  (`PanelSpec::instances(Instances::Multiple)`, or `Ctx::instance_panel`)
  opens as many instances as asked: the panel declared is instance 1, each
  new one `<kind>#<n>` (`app.gallery#2`), still a `PanelId`
  (`PanelId::kind`, `PanelId::instance_number`), drawn by the kind's one
  draw function, told which `Instance` it draws. Each instance holds a
  payload the application owns (`AppHandle::set_instance_payload`,
  `AppHandle::instance_payload`), kept in the layout (`Layout::instances`),
  saved with it and handed back on restore; layouts saved before load as
  ones with none. `pop.panel.open` takes `instance`: `"new"` opens a new
  instance at the place asked, an instance's id opens that one; the
  `workbench.panel.open` command passes it on and returns the new id. A tab
  group's Open panel ▸ and "+" list "New `<panel>`", and so does the View
  menu (`panel_menu::LIST_NEW_INSTANCES`, for an application's Window
  menu). Closing an instance drops it with its payload; the journal says
  `panel.instance.opened` and `panel.instance.closed`. Breaking:
  `PanelSpec` and `Layout` have a new public field each (`instances`), and
  `workbench::Change` a new variant, `NewInstance`.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: A closed panel opens again where it was. `Layout::hide` keeps the place it
  had (`Layout::closed`, read by `Layout::last_place`; `Layout::place_of`
  gives any panel's): among the same tabs at its index, floating at its
  corner, or in its window. Opening it puts it back there; that place gone,
  it joins the focused panel's tab group when its areas allow it, else its
  declared area. The `<panel>.toggle` command now does what it said ("opens
  where it was").

  Opening a panel is a point on the bus, `pop.panel.open`
  (`bus::PanelOpen`, a `PanelOpenAsk` with the panel, `place`: `last`, `here`
  or an area, and `group` for `here`; `AppHandle::open_panel`), answered by
  the workbench through the `workbench.show` step, which takes the same
  `place` and `group`. The `workbench.panel.open` command asks it for agents
  and menus. A tab group's menu (a right click on its bar's empty part) has
  Open panel ▸, every panel its place allows; `DockControls::add_buttons`
  shows a "+" on each tab bar, off by default, listing the closed panels
  that may open there. Breaking: `Layout` has a new public field, `closed`,
  and `workbench::Change` a new variant, `Open`.

### Features

- egui-pop, egui-pop-api, egui-pop-model: Ctrl+Z can follow the focus instead of the newest step.
  `history::set_routing(app, Routing::Focus)` sends Ctrl+Z and
  Ctrl+Shift+Z to the history of the innermost focused surface that one of
  the owner's scopes names among its focus targets (`ScopeInfo::focus`),
  even when another history has a newer step; a surface can also declare
  the history it works on (`Ctx::history_target`), without making that
  history active or not. With no such surface focused
  (the menu bar, nothing clicked yet), they go to the history focused last
  while it is still shown, then to the newest. Redo goes to the same
  history as undo. `Routing::Newest` stays the default. The history picked
  goes through the new `pop.history.target` step, so a before-hook can
  name another history or none. `history::focused_scope` and
  `history::last_focused` say where the focus routes, and the `history`
  collector shows the routing.

## 0.19.0 (2026-11-20)

Published: egui-pop-core 0.16.0, egui-pop-api 0.17.0, egui-pop-test 0.18.0, egui-pop-viewport 0.16.0, egui-pop-i18n 0.17.0, egui-pop-agent 0.12.0, egui-pop-editors 0.17.0, egui-pop-platform 0.17.0, egui-pop-views 0.18.0, egui-pop-imaging 0.17.0, egui-pop 0.19.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: A confirmation takes a second action, for the classic three-button
  question ("Save", "Don't save", "Cancel"):
  `Confirm::secondary(Secondary::new(verb, command))`, `.danger()` for a
  destructive one, drawn in the danger tone and never the default: Enter
  takes the primary button, Escape cancels. Its command runs through the
  same `dialog.answer` step, answered as the choice of index 1. The
  buttons follow the platform's order (`ButtonOrder`: the primary button
  last on macOS and GNOME, first on Windows and KDE Plasma), or the one
  given with `Confirm::order`; `Confirm::cancel` renames Cancel.
  Breaking: `Confirm` has three new public fields (`secondary`, `cancel`,
  `order`).
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: egui_stack 0.31. A right click on the empty part of a docked tab bar opens
  the group's menu ("Move group"), as egui_stack does by default.
  `AppBuilder::dock_controls` sets the docks' controls beyond their tabs
  (`workbench::DockControls`): an "Eject group" button on the docked tab
  bars, which moves a whole tab group into a window of its own (the
  `workbench.detach` step with `group`), off by default; the group menus,
  on by default; and where else than its move handle a drag moves a
  floating window (`MoveFrom`, its bar by default).
  `workbench::set_dock_controls` changes them while running. Breaking:
  egui_stack's re-exported types (`FloatMove`, `GroupHandles`, the
  `sections` types, and now `MoveFrom`) are 0.31's.

### Features

- egui-pop, egui-pop-api, egui-pop-core: `widgets::bar_text_button` draws a frameless text button sized for a
  bar: small text, no box, egui's hover look and the focus ring, named by
  its text for assistive technology. For a breadcrumb's step, a name in a
  title bar or a job's line in a status bar. egui-pop's own breadcrumbs,
  status bar items and job rows now draw with it.
- egui-pop, egui-pop-api, egui-pop-i18n: `FramePlugin::logo` puts the application's logo in its own title bar,
  between the system menu button and its name, a toolbar icon's size and
  named for screen readers ("Helios logo"): the frame's menu block draws
  it, so an application no longer replaces that block to show its logo.
  The gallery's title bar shows one.
- egui-pop, egui-pop-api: `menus::command_row` draws a command row in a menu drawn by hand (a popup
  or context menu built in a closure), as the declared menus draw theirs:
  the kit's `menu-item`, its label, its shortcut text muted at the end, and
  greyed with the reason in its tooltip while it does not apply. Assistive
  technology reads a menu item with its keyboard shortcut. The gallery's
  menus page shows it in the hand-drawn context menu.
- egui-pop, egui-pop-core: `ui.popover(..)` (`UiPop`) draws content on the kit's popover surface
  (its `popover` component, with egui's popup shadow) in an area the
  application places itself, such as a first-run notice: the look of
  egui-pop's own popovers, outside the overlay stack, the area keeping its
  own kind and order. The gallery's debug page shows a notice placed this
  way.
- egui-pop, egui-pop-api, egui-pop-i18n: Report a problem can attach what the application just did.
  `AboutPlugin::journal` records the last minutes of the journal (5 by
  default) in a time window of its own, so a rare entry is not pushed out
  by frequent ones; kinds that come at every pass are skipped
  (`RecorderConfig::skip`). Each entry is redacted as it is kept: a
  private command's data reads `<private>`, the home folder is written
  `~`, every other absolute path keeps only its root and its extension,
  and the environment's secrets are blanked (`about::journal::Redactor`).
  `AboutPlugin::context` adds the application's own context (its
  library's shape, its layout, its settings; `about::changed_settings`
  gives the settings that differ from their defaults); `AboutPlugin::alias`
  replaces ids that are fingerprints by aliases (`photo-1`, `photo-2`…). `help.report` then shows
  the report in a dialog before anything leaves the machine: its button
  copies it and opens the issue, to paste it there. Agents read it with
  `help.report.bundle`.

### Fixes

- egui-pop, egui-pop-api: The inspect dialog's Report… button closes the inspect dialog (the pick
  stays in the report), so the report's own dialog shows at once instead of
  waiting behind it.
- egui-pop, egui-pop-api, egui-pop-core: `kit::State::with(flag, false)` now clears the flag, as its callers read
  it; it used to leave a flag already set, so a selected places item under
  the pointer kept `hover` and a theme's hover fill covered its selected
  fill. `State::without(flag)` clears a flag. The places panel's selected
  item keeps its selected fill under the pointer, the focus outline over
  it; a window button hovered by egui and a dock grip pressed keep their
  look.

## 0.18.3 (2026-11-20)

Published: egui-pop-core 0.15.1, egui-pop-viewport 0.15.1, egui-pop 0.18.3.

### Features

- egui-pop, egui-pop-viewport: The node graph draws a node's status in its title bar:
  `GraphEditor::status` gives each node an optional `NodeStatus`, a short
  text drawn small at the title bar's right end (left of the `header`
  slot), in a kit tone, an application's colour or a theme token's colour
  (`StatusColor`), its detail shown as a tooltip. The text and the detail
  are part of the node's accessible description. The gallery's node graph
  page shows one.
- egui-pop, egui-pop-core: A flat tree's row at its depth: `TreeRow::depth(n)` indents a row by `n`
  times the theme's `spacing.indent` before its toggle (or a leaf's room
  for one), and says it is at level `n + 1` to assistive technology, on its
  toggle and on its row. For a tree kept as a flat list, whose rows are not
  nested in their parents' bodies; what the caller draws in the row is
  unchanged. The gallery's folds page shows one.

## 0.18.2 (2026-11-20)

Published: egui-pop-model 0.12.1, egui-pop-api 0.16.2, egui-pop-test 0.17.1, egui-pop-agent 0.11.2, egui-pop 0.18.2.

### Features

- egui-pop-agent, egui-pop-api, egui-pop-model, egui-pop-test: The agent socket pairs scenario runners in advance, and asks the user only for the calls that destroy.

  - **Pre-issued pairing.** An application issues a token at start (`egui_pop_agent::PreIssue`: from `EGUI_POP_AGENT_TOKEN`, or a new token written to the file `EGUI_POP_AGENT_TOKEN_FILE` names, mode 0600) with `AppBuilder::pre_issued_pairing`, or `pairing::pre_issue` and `pairing::pre_issue_file`. A client saying `hello` with it is paired at once as that id, for this run (never saved, `Pairing::pre_issued`), held to `PreIssue::grant`; unpaired clients keep theirs (read-only by default).
  - **The live runner says `hello`.** `egui_pop_test::scenario::live::LiveRunner::token`, `token_file` and `token_from_env`, and the `egui-pop-scenario` command line's `--token` and `--token-file`, pair the runner with that token; without one it stays an unpaired client, as before.
  - **Destructive by its arguments.** `CommandSpec::destructive_if(arg, value)` makes only the calls whose argument `arg` (a name, or a JSON Pointer) equals `value` destructive: an agent's run of those waits for the user's confirmation, the others run at once (an export asks only with `clash: "overwrite"`). `CommandSpec::is_destructive(args)` answers for a call; `describe` and the `commands` collector list the rules as `destructive_if`, and the MCP tools keep `destructiveHint` for such commands. `CommandSpec::destructive()` is unchanged.
- egui-pop, egui-pop-api: A `PlacesPanel` can hold an import window's sources column, each part
  opt-in and the panel unchanged without them: a section folds
  (`PlaceSection::foldable`, or `PlaceSection::open` when the application
  keeps the state, reported in `PlacesOutput::folded`), says what it lacks
  when empty (`PlaceSection::empty`) or stays shown for the application's
  content (`PlaceSection::keep`); an item shows a line under its name
  (`PlaceItem::line`, said as its description), a badge in a tone
  (`PlaceItem::badge_tone`) and a toggle of the application's at its end
  (`PlaceToggle`, a pin, reported in `PlacesOutput::toggled`); and
  `PlacesPanel::under_item` and `PlacesPanel::under_section` give the
  application the room under an item or a section's items (an account's
  albums, a history's past imports), in the panel's keyboard order.
  `PlaceProviders::sections` and `Places::sections` keep a section with an
  empty line or kept.

## 0.18.1 (2026-11-19)

Published: egui-pop-api 0.16.1, egui-pop-agent 0.11.1, egui-pop 0.18.1.

### Features

- egui-pop, egui-pop-agent, egui-pop-api: Security: a private command's data no longer reaches an agent whose grant withholds private data (`Grant::private` off). Its arguments, result and error stayed in clear in the journal (`command.dispatched`, `command.done`, `command.failed`) and in the `commands` collector's run `history`, readable through `snapshot`, `journal.since` and `wait` whatever the grant. The journal now marks those events `"private": true` in their data and the run history marks those runs the same way, and the agent socket redacts them at read time, per reader: every `snapshot`, `call` and `wait` answer goes through `egui_pop_agent::grants::redacted_for`, which puts `"<private>"` in their place for such an agent (`egui_pop_api::host::redact_private`, `host::REDACTED`). An agent shown private data still reads them whole, so `egui-pop-agent-mcp` still answers a granted agent a queued private command's result. In process, the application's own reads are unchanged.

## 0.18.0 (2026-11-19)

Published: egui-pop-hooks 0.4.0, egui-pop-model 0.12.0, egui-pop-core 0.15.0, egui-pop-api 0.16.0, egui-pop-test 0.17.0, egui-pop-viewport 0.15.0, egui-pop-i18n 0.16.0, egui-pop-agent 0.11.0, egui-pop-editors 0.16.0, egui-pop-platform 0.16.0, egui-pop-views 0.17.0, egui-pop-imaging 0.16.0, egui-pop 0.18.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-hooks, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: egui-pop moves to bus-contract 0.5 and bus-kernel 0.3 (bus-contract's `MIGRATION-0.5.md` covers the details), and to egui_stack 0.30 (`egui-pop-core` re-exports its sections types, so it breaks too). `egui-pop-hooks` re-exports bus-kernel 0.3. Point ids are checked: `Point::ID` is a `bus_contract::PointId` (`const ID: PointId = PointId::new("notes.note.delete")`), and the bus refuses a listener id without a prefix (`Refused::BadId`). egui-pop's points keep their names, except the job events point `pop.job.*`, which was not a valid id and is now `pop.job.event` (`JobEvents`); the job events it delivers are unchanged. The `*_POINTS` tables stay `[&str; N]`; pass `&P::ID` or `P::ID.as_str()` where a `&str` is needed. The capabilities left the core: `egui_pop_api::bus` re-exports `bus_contract_defer`, `bus_contract_timings`, `bus_contract_journal` and `bus_contract_crossing`, whose extension traits (`BusDefer`, `BusTimings`, `BusJournal`, `BusCrossing`) give `bus.defer()`, `bus.timings()`, `bus.journal()` and `bus.relay()`; a journaled point is declared with `.facets(&[JOURNALED])`. A custom `Bus` handed to `AppBuilder::bus` implements bus-contract 0.5 (`Bus::capability` instead of the getters). The debug collector `bus` keeps its fields (`journaled`, `relayable`, `capabilities.relay`).
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-views: Thumbnail grids take a resize policy, `GridResize` (`egui_pop_core::thumbnail`, re-exported by `egui_pop_api::files::browser` and `egui_pop_views::library::grid`): `PerRow`, the default and the behaviour since 0.16, keeps the count per row on a resize, so a wider grid shows larger thumbnails; `FixedSize` keeps the thumbnails' size, so a wider grid shows more columns, as catalogue applications do. The file browser takes it with `FileBrowser::with_resize`, the in-app picker with `FilesPlugin::grid_resize`, the library grid with `ThumbGrid::resize`. Under `FixedSize` the zoom is a size: the browser's and picker's slider sets a size in points, `+` and `-` and `Ctrl` and the wheel step by a column, the zoom is kept as `ThumbZoom::Points` / `Zoom::Points` (`ThumbZoom::under` converts a zoom into a policy's form), the picker keeps it in `settings/files.thumbnail_points`, and the library grid signals `Signal::ZoomSize { points }` for the application to keep (a new variant of `Signal`: a match on it needs an arm). The gallery's library page switches between both.
- egui-pop, egui-pop-api, egui-pop-model, egui-pop-test: The jobs centre follows declared points, not journal names. A job event is now published on `pop.job.event` (`JobEvents`), typed by a `JobEventKind` (started, progress, item failed, paused, resumed, cancelling, failed, finished, cancelled, orphaned, adopted, log, and a job command's dispatch, answer or failure). Before, the jobs model folded every journal entry whose name began with `job.`. Now no listener reads an entry's name: a journal entry named `job.started` that was not published on the point changes nothing. Each event is still recorded in the journal under its label (`job.started`…), so the journal view and its readers keep working.

  The host publishes job events with a `JobPublisher`, which is `Send + Sync` and works from any thread. The application hands one to its host through the new `Host::set_job_publisher` (a no-op by default). `AppHandle::job_publisher` and `AppHandle::publish_job` give the same publisher.

  `egui_pop_model::jobs::Incoming` carries a `kind: JobEventKind` instead of a `name`, and `Jobs::apply` folds by kind. The `JobEvents` input is a `JobEvent` (`seq`, `source`, `cause`, `kind`, `data`) instead of a journal `Event`. `egui_pop_test::jobs::FakeHost::emit` and `JobScript::event` take a `JobEventKind`, and `emit` no longer returns a sequence number.

  egui-pop now requires bus-kernel 0.3.1, which fixes the conformance check `crossing.declared_requests_fail_closed_alter_never`. That check failed on any bus an application had declared points on. egui-pop's journal conformance test now runs the full suite again.

  Migration for hosts: before, a host had to name its job facts `job.*` in the journal it gives egui-pop, and so carry egui-pop's names. Now it keeps the publisher from `Host::set_job_publisher` (or `AppHandle::job_publisher`) and publishes each of its own job facts as `publisher.publish(source, JobEventKind::Started, data)`, with the same data as before (see `egui_pop_model::jobs`). A host that renamed its facts to `job.*` for egui-pop can drop that renaming. An in-process runner (`JobsPlugin::run_locally`) answers with `app.publish_job(..)` instead of `app.publish(.., "job.cancelled", ..)`.

## 0.17.0 (2026-11-19)

Published: egui-pop-hooks 0.3.0, egui-pop-model 0.11.2, egui-pop-core 0.14.0, egui-pop-api 0.15.0, egui-pop-test 0.16.0, egui-pop-viewport 0.14.0, egui-pop-i18n 0.15.0, egui-pop-agent 0.10.0, egui-pop-editors 0.15.0, egui-pop-platform 0.15.0, egui-pop-views 0.16.0, egui-pop-imaging 0.15.0, egui-pop 0.17.0.

### Breaking changes

- egui-pop, egui-pop-api, egui-pop-core, egui-pop-viewport: egui_stack 0.29. The workbench behaves as before: its side areas fold only when the user folds them (no zone folds by itself short of room), so a click on a strip still unfolds the area, or folds back one lying over the centre. Dock tabs follow the accessible tab pattern: a workbench tab is a tab (it was a button), its list is named by its dock's title, and the active tab's body is a tab panel named by its tab, so a test finding a tab by its label alone may now find two nodes: look it up with `Role::Tab`. A float over the main window with no title bar of its own has a Close window button beside its move handle. A detached window moved by the system is no longer asked back to its place (egui_stack moves a float whose place changed from code; egui-pop now leaves an open float's place to egui_stack). Breaking: egui_stack's re-exported types (`FloatMove`, `GroupHandles`, the `sections` types) are 0.29's, and the tabs' accessible role is `Tab`.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-editors, egui-pop-hooks, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: The hook kernel moved to its own crate, `bus-kernel` (0.1, with a conformance suite any bus-contract implementation can run). `egui-pop-hooks` re-exports it: `egui_pop_hooks::Kernel` and every other path name the same items, and `egui_pop_hooks::bus_kernel` is new.

  Migration: `egui_pop_hooks` now re-exports `bus-kernel`, and its types are unchanged; code using `egui_pop_hooks::Kernel` and the other paths builds as before.

### Features

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-i18n, egui-pop-model: Agents may be kept from private data. `CommandSpec::private()` marks a command whose result is private data (places, people, absolute file paths); `describe` lists `private` and its MCP tool's description says so. `Grant::private` (on in every preset, `.private(false)` withholds it): the socket and the `pop.agent.grants` listener refuse a private command to an agent whose grant withholds private data (`command.refused`, `by: "pop.agent.grants"`), and `grants::reads_private(app, origin)` lets a handler whose result is only partly private leave those fields out. The Agents page gets a Private data switch per agent and for the defaults (`pop.agent.grant` takes `private`); a preset keeps the switch. English and French strings.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-i18n: The agent socket's plugin declares an Agents page in the Settings app (Developer › Agents), as a manifest: the paired agents (name, id, paired since, last seen, connected now) with their access, and the defaults for unpaired clients and paired agents. The access is a preset (read only, editor, full) applied live through `grants::set_grants`; Revoke asks first, then removes the pairing's stored token hash, drops its grant, closes its open connections and journals `agent.revoked`. New user-only commands `pop.agent.grant` and `pop.agent.revoke` (kept from agents, refused to any origin but the user's), the read-only `pop.agent.list`, and `egui_pop_agent::revoke`, `pairing::connected` and `Pairing::last_seen`. The Settings app translates a manifest's declared texts a component registers with `Admin::texts` (group, column, row field, choice, empty state, status, callout and confirmation texts). English and French strings; the gallery gets the socket behind its setting and the page.
- egui-pop, egui-pop-api: One journal per process. When the bus given to `AppBuilder::bus` offers the contract's `Journal` capability and the host keeps no journal of its own (the default host), egui-pop's journal is the bus's: `AppHandle::publish`, `events_since` and `last_event`, and so agents' `wait`, the jobs' `job.*`, links' `link.*` and agents' `agent.*` events, go to it as entries of the new journaled point `pop.journal` (`bus::HOST_JOURNAL`, `bus::HostEvents`, `bus::HostEvent`), numbered in one sequence with the application's own journaled facts. `events_since` reads those facts too, named by their point. A `wait` on such a bus counts the facts in its numbers and matches a fact by its point's id; the window is the bus journal's (docs/hook-kernel.md, "One journal per process"). Without a journal on the bus, or with a host keeping its own, nothing changes.
- egui-pop, egui-pop-api, egui-pop-views: `egui_pop_views::library::LibraryGridMode` is the library grid as a file browser's view mode (`library`, "Library grid"), registered on a `ViewModes`. It lays the entries out as the thumbnails mode does (zoom as a count per row, rubber band, the same keys), and draws the library's overlays over each file's cell: flag, colour labels, rating stars, a rejected image dimmed. A screen reader hears them as the cell's description. The marks are the application's (`Fn(&SourceEntry) -> Marks`). The culling keys (0 to 5, P, X, U, 6 to 9, with auto-advance) give `Signal<PathBuf>` into a `LibrarySignals` queue the application drains. The file browser no longer types ahead a key its mode took. New strings: `egui-pop-files-mode-library`, `egui-pop-views-library-rated` (en, fr).
- egui-pop, egui-pop-api: The in-app picker lists through a `FileBrowser`: its folder is read off the interface thread on the system's file system, its entries coming in over the next frames (`FilePicker::loading` says while they do), and the browser filters, orders, groups and ranks them by the field's text. Its own listing, sorting and grouping code is gone; `FilePicker::entries` and `visible` read the browser. `FileBrowser::set_show_hidden` lists hidden entries too. Under a filter that refuses a group's main file, the browser shows the group's members as entries of their own, as the picker did.
- egui-pop, egui-pop-api: The in-app picker keeps its highlight and selection in its `FileBrowser`, under a `SelectionPolicy` by the kind of choice: several files, one file, or one folder (saving: the folder Enter goes into). A click, the arrows, Ctrl+Space, select all and the rubber band go through the browser; `FilePicker::highlight` and `selected` stay public and read the browser after each step, and a value the application sets is taken at the next one, kept to the policy. The browser gains `SelectionPolicy::keeps_filtered` (the selection keeps the entries the filter or the query sets aside, as the picker's field always did) and `FileBrowser::set_focus`; a move without Shift takes the anchor along, a Shift range with no anchor starts from the entry the focus leaves, and a rubber band selects nothing when one entry is chosen at a time.

### Fixes

- egui-pop-api: A listener registered for a window (`AppHandle::listen_local_in`) whose window is closed or drawn in the main one no longer asks for a second main pass when the main window's pass runs it from the queue another thread filled: that pass draws what it changed. Run between passes, it still wakes the main window.

## 2026-11-19

Published: egui-pop-core 0.13.3, egui-pop-api 0.14.1.

### Fixes

- egui-pop-api, egui-pop-core: Focusing a panel (`workbench.focus`, `<panel>.focus`, `AppHandle::focus_panel`) focuses the panel, no longer its first focusable widget: the panel's own stop holds the keyboard and Tab enters its widgets, as in classic applications. A slider first in a panel was focused that way, so the wheel over it stepped its value instead of scrolling the panel. A panel that wants a widget to take the keyboard names it with `focus::prefer` (a canvas under a toolbar, a search field a "go to the search" key lands in), as before. F6's regions still land on a region's first focusable widget.
- egui-pop-core: A slider, a range slider, a knob or a scrub field keeps its drag when a widget appears before it mid-drag (a "modified" mark, a reset button shown once the value moves): it senses under an id keyed by its label in its `Ui`, no longer egui's automatic id, which changed with every widget added before it and made egui drop the drag after its first frame (the value moved once, then no end of the gesture, no undo step, and Escape restored nothing). Two such widgets with the same label in the same `Ui` take numbered ids.

## 2026-11-19

Published: egui-pop-api 0.13.1.

### Fixes

- egui-pop-api: Focusing a panel (`workbench.focus`, `<panel>.focus`, `AppHandle::focus_panel`) focuses the panel, no longer its first focusable widget: the panel's own stop holds the keyboard and Tab enters its widgets, as in classic applications. A slider first in a panel was focused that way, so the wheel over it stepped its value instead of scrolling the panel. A panel that wants a widget to take the keyboard names it with `focus::prefer` (a canvas under a toolbar, a search field a "go to the search" key lands in), as before. F6's regions still land on a region's first focusable widget.

## 2026-11-19

Published: egui-pop-core 0.13.2.

### Fixes

- egui-pop-core: A focused slider, range slider or knob keeps its arrow keys: they step its value and no longer move the keyboard to a neighbouring widget after the first press (egui's arrow navigation, which a tab bar's grip beside a panel made reachable). It also says it reads its arrows, Page Up, Page Down, Home and End (`focus::reads_keys`), so they reach it before a global binding of theirs. And a thumbnail grid's rubber band senses only the grid's own width, no longer taking the clicks of widgets beside the grid in the same `Ui` (the scroll area clips its rows only up and down).

## 0.16.0 (2026-11-19)

Published: egui-pop-model 0.11.1, egui-pop-core 0.13.1, egui-pop-api 0.14.0, egui-pop-test 0.15.0, egui-pop-viewport 0.13.1, egui-pop-i18n 0.14.0, egui-pop-agent 0.9.0, egui-pop-editors 0.14.0, egui-pop-platform 0.14.0, egui-pop-views 0.15.0, egui-pop-imaging 0.14.0, egui-pop 0.16.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: The file browser's and the in-app picker's thumbnail zoom is a count of thumbnails per row (`files::browser::ThumbZoom`, the library grid's `Zoom` on the API's side, converted with `From`), not a size: the cells share the grid's width, so the zoom survives a resize, and the largest step shows one thumbnail across. `FileBrowser::zoom`, `set_zoom` and `set_thumbnails_per_row` set it, `FilePicker::zoom` and `set_zoom` the picker's; `ThumbnailGrid::room` gives the width and gap a grid lays its cells out in. The picker keeps the count in `settings/files.thumbnails_per_row` and still reads a size in points kept in `settings/files.thumbnail_size` by an older version, converted at the grid's width. Breaking: `files::thumbnail_size` and `files::want_thumbnail_size` are replaced by `files::thumbnail_zoom` and `files::want_thumbnails_per_row`, `settings/files.thumbnail_size` is no longer declared, `FileBrowser::set_thumbnail_size` asks for a size converted to a count at the next draw, and `ThumbnailsMode` draws up to one thumbnail across rather than 256 points.

### Features

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-model: A command's arguments may be a JSON Schema, and then it is enforced: `CommandSpec::schema(json)` (or `CommandSpec::args` given a schema) makes every run whose arguments do not match refused before its handler, whoever asks it, the user included. The journal says `command.refused` with `by: "pop.command.args"` (`bus::ARGS_VALIDATOR`) and a reason naming where and why (`/factor: expected a number, got a string`); over the agent socket `commands.run` answers the refusal at once, and a destructive command's run refused so is not asked about. A command whose arguments are only described (an example, a text) checks nothing, as before. The checker is egui-pop's own subset, `egui_pop_core::schema::check` (types, `required`, `properties`, `additionalProperties`, `enum`, `const`, ranges, lengths, `items`, combinators); other keywords are notes. `AppHandle::command_args_refusal` asks before a run. `describe` lists the schema and MCP gives it as the tool's `inputSchema`.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-model: Destructive calls wait for the user. A command declared `CommandSpec::destructive()`, or a collector action that says it is (`Collector::destructive(action, args)`, `FnCollector::destructive` and `destructive_when`), asked by an agent through the agent socket opens a confirmation dialog naming the agent, what it asks and its arguments; the call is held until the user answers (`deadline_ms`, 60 s by default, 120 s at most). Accepted, it runs with the agent's origin; declined or unanswered, it is refused (`-32001`, `-32002`) and the journal says `command.refused` (or `debug.call.refused`) with `by: "pop.agent.confirm"`. Only the user answers, through `pop.agent.confirm`, shared with pairing. The user's own runs are never asked. `describe` lists `destructive` for every capability, and the MCP binary sets `destructiveHint` on destructive tools. `AppHandle::debug_destructive` and `AppHandle::debug_refusal` ask the bridge before a call.
- egui-pop, egui-pop-agent, egui-pop-api: Agents on the socket are held to grants the application sets. A `Grant` says which commands an agent may run (patterns), whether it only reads, which value paths `value.set` and `value.reset` may write, and whether `ui` may act for it; presets `Grant::read_only()`, `Grant::editor()` and `Grant::full()`. `AgentGrants` gives one to unpaired clients (read-only by default), one to paired agents (editor by default) and one per paired agent; set them with `AppBuilder::agent_grants` (`AgentGrantsExt`) or live with `grants::set_grants`. The socket refuses what a grant does not allow before it runs or asks the user (`-32001`), and a listener named `pop.agent.grants` on `pop.command.run`, placed before the application's own listeners, refuses it on any path; the journal says `command.refused` (or `debug.call.refused`) with `by: "pop.agent.grants"`. **Behaviour change:** a client that does not say `hello` no longer writes, even with the bridge on; an application that relies on it (scenario runs, the MCP binary, `egui_pop_test::scenario::live`) says `AgentGrants::new().allow_unpaired_writes()`. `AppHandle::debug_mutates` says whether a bridge call changes the application.
- egui-pop-agent: Agents on the socket can name themselves. The new `hello` method (`name`, `token`) asks the user, through a confirmation dialog, to pair the agent the first time, holding the request until the user answers, and hands the agent a token for the next times; from then on the connection's calls run as `Origin::Agent("<id>")` instead of `Origin::Agent("agent-socket")`. Only the user answers: the answer command `pop.agent.confirm` (`CMD_CONFIRM`) is kept from agents. Pairings are kept in `agent-pairings.json` in the persistence directory, tokens as their SHA-256 (`pairings` lists them), and the journal says `agent.paired`, `agent.declined`, `agent.connected` and `agent.disconnected`. A client that does not say `hello` works as before.
- egui-pop, egui-pop-agent, egui-pop-api: While an agent's confirmation is open on the agent socket (a destructive call's or a pairing request's), agents' `ui` actions are refused (`-32001`, "input is locked while the user answers an agent's request") and journaled as `debug.call.refused` with collector `ui` and `by: "pop.agent.confirm"`, so an agent cannot click its own confirmation; reading the tree still works and the user's input is untouched. A confirmation or pairing request that ends unanswered (its deadline passed, the socket stopped) now cancels its dialog, and an answer given late runs nothing. New `Dialogs::cancel(id, origin)` cancels a dialog by its id, shown or waiting, through the answer step.
- egui-pop-agent: The agent socket lets in only the user's own processes and holds clients to limits. On Linux and macOS, a client whose process runs as another user is refused before any request (its peer credentials); on Windows, the pipe's access list grants only its owner and the system, remote clients are rejected and the first instance is created as such. At most `MAX_CONNECTIONS` (8) clients at once and requests of at most `MAX_REQUEST_BYTES` (1 MiB): one more client, or a longer request, is answered with the new error `RpcError::LIMIT` (`-32004`) and closed.
- egui-pop, egui-pop-api: `FileBrowser` filters, ranks and selects by kind, as the in-app picker does: `set_filter` shows only the entries an `EntryFilter` passes (extensions in any case, folders kept for going through them, or one kind of entry; a group follows its main file), `set_query` shows those a fuzzy query matches, best first, a group answering to its members' names too, and `set_selection_policy` with a `SelectionPolicy` lets the person select files, folders or any, one or several (a click, the keys, a rubber band, select all and `set_selection` keep to it; a refused entry is still focused and opened). What a filter or a query hides leaves the selection and the focus. The picker ranks and filters through the same code. The gallery's file browser page has a field, a filter and a "Select files only" switch.
- egui-pop, egui-pop-api, egui-pop-platform: With a backend that reads the system clipboard (`SystemClipboardPlugin`), `run_native` turns eframe's `clipboard_shortcuts` off and the keymap runs the copy, cut and paste chords everywhere: in a focused text field, `edit.copy`, `edit.cut` and `edit.paste` give it egui's own copy, cut and paste events, the pasted text read through the backend. A remapped chord now edits text fields too, and the paste key is seen on its press whatever the clipboard holds. New: `clipboard::set_keymap_shortcuts`, `clipboard::keymap_shortcuts`, `clipboard::SYSTEM_PLUGIN` and the `clipboardKeymap` context key. Nothing changes on the web, with the default backend or on eframe's own runner.
- egui-pop, egui-pop-views: The library's views take the file browser's thumbnails and draw their badges as the browser draws its marks. `library::thumbs::ProviderThumbs` is a `ThumbSource` over a `files::browser::ThumbnailProvider` for one frame (made before the views, it begins the provider's frame; dropped after, it ends it), so one provider serves the browser, the picker, the grid, the filmstrip and the comparison. `Thumb::from(&ThumbState)` and `MarkChip::from(Badge)` convert between the two. A grid's badges are indicators, bottom right, under the id `library.badge:<image>:<text>`, as many as fit in the cell.
- egui-pop, egui-pop-api: The in-app picker draws its entries with the file browser's own rows and cells: its list and grid code is gone. The browser's `PlainDrawer` now draws a selectable row whose columns fit its width (name, when it last changed, size, type; facts said to screen readers as the row's description) and a thumbnail cell with the kit's icons and placeholder, every mark (badges and chips) an indicator agents read as `files.badge:<path>:<text>`. The browser's details rows gain the picker's look, and its cells are as wide as their thumbnail. A group's entry carries one chip per kind of member (`+XMP`, `+JPEG`), and `EntryMarks::label` says a shared chip name once. In the picker, a rubber band in the grid selects the files it crosses when choosing several; the grid takes the browser's thumbnails (the next row asked ahead, a group's member standing in). A folder row is named without its trailing `/` for screen readers, as the browser names it.
- egui-pop, egui-pop-api: Places have sections of the application's: a `PlaceProvider` registered on `Files::place_providers` (or `FilesPlugin::places`) gives `PlaceSection`s of `PlaceItem`s (a name, an icon, a detail, a badge and, for a folder, its path), such as a photo import's cards and services. The in-app picker lists their folders under its bookmarks, each title a heading. `PlacesPanel` draws sections anywhere, one Tab stop with Up and Down across them, Enter or a click choosing; `Files::places` and `Places::sections` give every place as sections. `Places` has a new field, `app_sections`.
- egui-pop, egui-pop-core: `UiPop::strong` is now `UiPop::strong_text`: egui's `Ui` has an inherent `strong`, which always wins over a trait method, so `ui.strong(..)` drew egui's bold-coloured label, never egui-pop's emphasis role. `UiPop::strong` stays, deprecated, forwarding to `strong_text`. A test keeps every `UiPop` method name off the list of egui's inherent `Ui` methods. The app and extension templates have a `clippy.toml` warning on `egui::Ui::strong` (`disallowed-methods`), and [Your first application](docs/first-app.md#lints) recommends it.

### Fixes

- egui-pop-viewport: A drag on the curve editor, a colour wheel, the histogram or the navigator goes on to its release whatever its own change does around it. Each tool now senses under an id keyed by its label in its `Ui`, not egui's automatic id: a widget showing up above it once its value moved (a "modified" mark, a button) gave it another id, and egui ended the drag after its first frame. And the histogram stays live through a drag begun on a current picture when its panel turns stale under it (`areas::inert`), its own change the cause: the drag was given up after its first frame. Two tools with the same label in one `Ui` would share an id: name them apart.

## 0.15.0 (2026-11-18)

Published: egui-pop-tokens 0.2.10, egui-pop-fit 0.1.2, egui-pop-hooks 0.2.1, egui-pop-model 0.11.0, egui-pop-core 0.13.0, egui-pop-api 0.13.0, egui-pop-test 0.14.0, egui-pop-viewport 0.13.0, egui-pop-i18n 0.13.0, egui-pop-agent 0.8.0, egui-pop-editors 0.13.0, egui-pop-platform 0.13.0, egui-pop-views 0.14.0, egui-pop-imaging 0.13.0, egui-pop 0.15.0.

### Breaking changes

- egui-pop, egui-pop-api, egui-pop-views: Every bus point egui-pop declares and every listener it registers takes the `pop.` prefix (bus-contract's "Naming points": `<crate>.<subject>.<moment>`), so several libraries can share one bus: `window.close` is now `pop.window.close`, `command.run` is `pop.command.run`, `layout.changed` is `pop.layout.changed`, the listener `window.registry` is `pop.window.registry`, and so on for all 24 points (`pop.ui.areas` included) and 33 listeners. Code using the point types (`bus::WindowClose`…) and the listener constants (`bus::REGISTRY`…) keeps working; a listener ordered against an egui-pop listener by its id (`after("window.registry")`) or matching a point by its id string must take the new name. Command ids (`job.cancel`, `window.close`), step ids (`window.close`, `layout.save`), journal event names and settings keys do not change. A test fails on an egui-pop point or listener without the prefix.
- egui-pop, egui-pop-api: The detached panels' windows are egui_stack 0.28.4's native floats: their tabs are docks of the workbench's space, painted by the kit, with egui_stack's move handle and the Dock back button at the end of the tab bar, and egui-pop's viewport ids. A tab or a group dragged between windows is one drag of the space (`stack.dock.drop` vetoes it in any window; on Wayland every window outlines its docks), and a drop into or out of a detached window still runs `workbench.join_window` or `workbench.move`.
- egui-pop, egui-pop-api, egui-pop-core: egui_stack 0.28.2: each tab bar ends with a grip that moves its whole group, and the user chooses the group gestures in the settings: the key held to drag a tab's group (`workbench.group_drag_modifier`: shift, ctrl or alt), each group handle (`workbench.group_handle.*`), and what moving a floating window does (`workbench.float_move`: move or dock). `AppBuilder::group_handles` sets the handles an application allows (all but the tab menu's by default). Breaking: egui_stack's re-exported types are 0.28's.
- egui-pop, egui-pop-api: The file browser (`FileBrowser`) sorts its entries: by name, by when they last changed, by when they were taken, by size or by type, up or down, with folders first or among the files. People choose the order in a sort menu in its toolbar (not shown in the agenda, which orders by time itself), and an application sets it with `with_sort`/`set_sort` and `with_folders_first`/`set_folders_first`. The selection and the focus stay on their entries. Breaking: `files::sort::SortColumn` has a new variant `Taken` (a photo's capture time, else when it last changed) and is now `#[non_exhaustive]`.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: Keys stay in the window they are pressed in. Every key binding has a scope, and each window dispatches its own keys bubbling from the focus outwards: a focused surface (`surface:<name>`), then the window's focused panel (`KeyScope::Panel`, `panel:<id>` in keymap files, `BindOptions::panel`), then the window (`KeyScope::Window`, `window:<id>`, `BindOptions::window`; `main` is the main window and its detached panels), then every window (`global`). `focusedPanel` is now each window's own: the workbench's in the main window and its detached panels, an application window's last focused panel in it (empty while none was), so a panel's keys no longer fire from another application window, where they used to act on the main window's panel. A binding without a scope (or `global`) whose `when` requires `focusedPanel == '<id>'` is that panel's (`KeyScope::infer`), so keymaps written before scopes load unchanged. Among the bindings that may fire, the narrower scope wins after the depth of the focus (traces say "narrower scope"); a modal blocks window and panel bindings as it blocks global ones. Breaking: `KeyScope` has the new variants `Window` and `Panel`, `Verdict` the new variants `OtherWindow` and `PanelNotFocused`.
- egui-pop, egui-pop-views: A list (`ListView`) and a data table (`DataTable`) activate a row on Enter (the cursor's row) or a double click, signalling `Signal::Activate { key }`, as the thumbnail grid does. Built with the new `drag_out(true)`, a drag starting on a row signals `Signal::DragOut { keys }` (the selection when the row is in it, else that row alone) and shows the carry cursor and the count while it lasts. `TableState::set_sort` and `TableState::set_widths` set the order shown in the header and the columns' widths without a value store, for an order the application decides elsewhere. `table::Signal` names the list's signals. Breaking: `list::Signal` has the new variants `Activate` and `DragOut`, and is now `#[non_exhaustive]`.
- egui-pop, egui-pop-api, egui-pop-i18n: The shortcuts editor says where each key listens when that is not every window: "Ctrl+B in the main window", a panel's keys "in the Log panel", another window's "in the Import window", a surface's by its name. The area toggles (Ctrl+B, Ctrl+J, Ctrl+Alt+B) now listen in the main window only (`window:main`), whose workbench they fold: pressed in another application window they no longer fold the main window's areas.
- egui-pop, egui-pop-views: The thumbnail grid's zoom is a count of thumbnails per row, `Zoom::PerRow(n)`: the cells share the panel's width, so the zoom survives a resize, and one per row fills the panel. + and -, Ctrl and the wheel step through 1, 2, 3, 4, 5, 6, 8, 10… per row; a panel too narrow for `n` cells of `MIN_SIZE` (48 points) shows as many as fit and keeps `n`. Breaking: `LibraryState::set_size` becomes `set_zoom` (`zoom` reads it, `size` is the cell width of the last pass), `Signal::Zoom` carries `per_row`, and `MAX_SIZE`, `DEFAULT_SIZE` and `ZOOM_STEP` are gone. A size stored in points converts once: `Zoom::from_points`, or `set_zoom(Zoom::Points(p))`, which the next pass turns into its count and signals.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: A focused widget gets the keys it reads before a global binding of them. A widget says which keys it reads while focused (`focus::reads_keys`): the list, the tree and the thumbnail grid say so of their arrows, Home, End, Page Up, Page Down, Space and Enter. Pressed without Ctrl or Alt while it has the focus, such a key reaches the widget instead of a global binding, which the trace shows as `Verdict::LeftToWidget`; the context key `focusedWidgetKeys` names them. Bindings scoped to the widget's surface, panel or window, chorded ones and those firing `always` still go first. Breaking: `Verdict` has the new variant `LeftToWidget`.

### Features

- egui-pop, egui-pop-api, egui-pop-core, egui-pop-viewport: The area registry (`egui_pop_core::areas`): an interactive area registers each pass with what it writes (display, navigate or edit) and, for an edit area, the control it writes, its value and path. The framework draws what tells them apart: an edit area's grips at rest, the cursor of its drag and a hover card naming the control and its value (also its accessible description); display areas get none. An edit area is inert while its panel's state is not current (`pop.panel.state` stale, updating or failed): no grip, no card, no edit. The histogram registers as an edit area when draggable, its exposure grip on its right edge (`Histogram::edits` names what the drag writes), and as a display area otherwise. `pop.ui.areas` (`bus::UiAreas`, `AppHandle::ui_areas`) lists each window's areas on the bus. The gallery's images page shows a histogram with its grip beside a scope without one.
- egui-pop, egui-pop-api: A pass of a point's listeners over its budget is said as the `bus.overBudget` fact (point, `took_us`, `budget_us`, each listener's time, `slowest`, `unsaid`) and one warning in the log, at most once a minute per point. The debug collector `bus` shows each point's deadline, budget and passes, each listener's deadline, threaded, local and runs, and `slowest`: every listener timed, the slowest first.
- egui-pop, egui-pop-hooks: The hook kernel offers bus-contract 0.3.1's `Timings` capability: every listener run is timed into a log histogram of relaxed atomics, per listener and per pass (count, total, max, p50, p95; `Kernel::timings`, `point_timings`, `reset_timings`, `set_timing`), and a pass over its point's budget (`PointDecl::budget`, `PointSpec::budget`) goes to the `on_over_budget` sinks with each listener's time, its results kept.
- egui-pop, egui-pop-api: The file browser (`FileBrowser`) groups files that go together, by the application's groupings (`with_grouping`, over `files::groups`, as the in-app picker does): a RAW with its sidecars and its JPEG is one entry, badged with its members (`+XMP +JPEG`), said to screen readers with them ("Grouped with …"), and showing a member's thumbnail when it has none of its own. Its members leave `entries`, and `group_of` gives an entry's group. The groups are found as the listing's pages come, a large place's off the interface thread (`groups_pending`). People turn grouping off and on in the sort menu, and an application with `set_grouped`.
- egui-pop, egui-pop-api, egui-pop-core: The file browser's thumbnails select with a rubber band. Drag from the room around the cells and the selection follows the band as it is drawn: the band's cells alone, or added to the selection with Ctrl or Shift held. The focus goes to the band's last cell when it is let go. The grid under it, `ThumbnailGrid`, offers the band to any application: turn it on with `rubber_band(true)`, then `show_with_band` returns a `GridOutput` whose `Band` lists the cells it touches, scrolled away or not (`cells_in`).
- egui-pop, egui-pop-fit: Slot regions: `fit::layout_regions` places cards in named regions around and over a surface, such as read-outs and tool chips on an image: corners, edges, the centre and an overlay (`Anchor`), over the surface or around it within bounds (`Side`), each with a gap, a priority, a flow and a depth. Regions take their room in priority order; each packs its cards with the slot engine from its anchor, folds its lowest-priority cards when room runs out, and mirrors start and end right to left. The gallery's regions page shows them.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-tokens: `menus::submenu(ui, label, |ui| ..)` adds a submenu item to a menu drawn by hand (a context menu built in a closure), in the declared menus' look: it opens once the pointer rests on it for `motion.submenu.delay` (a new token, 200 ms), on a click, or on Right, Enter or Space; Left or Escape closes that level alone. Assistive technology reads a menu item with a menu, expanded while open. `MotionTokens::submenu_delay` reads the token.
- egui-pop, egui-pop-api, egui-pop-hooks: The hook kernel delegates bus-contract 0.3.2's optional `Journal` and `Relay` capabilities to its host: `Kernel::with_journal` and `Kernel::with_relay` make `bus.journal()` and `bus.relay()` answer, so points may be declared journaled or relayable (refused without them, by `declare_all` and `Kernel::declare_point`). The kernel refuses a publish on a point it does not hold journaled before the host sees it, and `Kernel::declaration` gives the host a point's key and spec (its codec). The debug collector `bus` shows each point's `journaled` and `relayable`, the bus's `capabilities` and its `journal_seq`.
- egui-pop, egui-pop-api, egui-pop-i18n: The tab menu's "Move group" is on by default (`DEFAULT_GROUP_HANDLES` is every handle), with its setting, `workbench.group_handle.menu`, to turn it off: its list names the areas by their translated titles and the panels they hold ("Start side bar (Tree)") rather than by their internal names, through egui_stack 0.28.6's `TabViewer::dock_title`. The French catalogue translates the new texts.
- egui-pop-core: Colour ramps on sliders and knobs: `Slider::ramp(min, max)` and `Knob::ramp(min, max)` give a colour for the minimum and one for the maximum (`ramp_stops` for more stops, `ramp_with` for a `Ramp` built beforehand), the value drawn in the colour between them, blended in Oklab over the soft range and clamped outside it. Each colour is a theme token by path (`"danger"`, `"accent.default"`, read in the theme drawn now) or an explicit colour (`RampColor`). By default the slider's fill, or the knob's arc and pointer, take the colour at the value, kept 3:1 against the track in dark and light themes; `ramp_track()` shows the whole ramp on the track, the thumb or the pointer marking the value. The number and the thumb's place still say the value; a high-contrast theme keeps the theme's own fill. `slider::oklab_mix` blends two colours in Oklab. The gallery has a Colour ramps page.
- egui-pop, egui-pop-core: `Slider::travel(points)`: points of drag over the soft range, whatever the bar's length, as `Knob::travel` has. A scrub field (`Slider::scrub`) moves at a set speed, a value's sensitivity, rather than across its width; the fine and coarse modifiers still scale it.
- egui-pop, egui-pop-core, egui-pop-tokens: A switch: `widgets::switch(ui, &mut on, text)` or `widgets::Switch`, an on/off toggle with a track (the kit's new `switch` component) and a thumb, a switch to assistive technology, toggled by a click, Space or Enter. Inline emphasis: `ui.strong(text)` and `ui::strong_text`, the body's size in a heavier weight (the `text-role.strong` tokens). Fixed sizes: `ui.sized(size, widget)`, `ui.sized_ui(size, layout, add)` and `ui.rect_ui(rect, layout, add)` replace egui's `add_sized`, `allocate_ui_with_layout` and `put`.
- egui-pop, egui-pop-api: A local listener can be registered for a window: `AppHandle::listen_local_in::<P>(window, …)` wakes that window each time it runs, so a fact heard for a detached window draws it within one frame, with no hand-written `request_repaint_of`. The main window is still woken to run what other threads queued and what was asked for after the drawing. A window drawn in the main one (embedded, a detached panel's) or not open wakes the main window. `AppHandle::wake_window` asks a window's pass the same way.
- egui-pop, egui-pop-api: The workbench gives its dock space the application's bus (egui_stack's `bus` feature): the panels' rules refuse a dragged tab through egui_stack's `stack.dock.drop` (the listener `workbench.dock_drop`), so any listener of that point may refuse a drop with its reason, asked when the destination changes and at release; the shell follows the zones resized, folded and unfolded and the flyouts from `stack.layout.changed` (`workbench.stack_layout`).

### Fixes

- egui-pop, egui-pop-api: A detached window's closed place has one owner, egui-pop's (the screen it was on and its rect): the copy egui_stack keeps when it closes a float (`ZoneLayout::closed`) is dropped at each pass, so a panel detached again opens where egui-pop kept it, never moved by a stale copy.
- egui-pop, egui-pop-api: egui_stack 0.28.7: every tab bar button paints through one helper, the line under the bar running under each of them. A detached window keeps its look and its moves: egui-pop's windows are native floats (embedded in the main window where the backend has no windows, as in kittest and on the web, with egui's own title bar), which the new in-window float title bar default does not touch.
- egui-pop, egui-pop-api: egui_stack 0.28.8: a float over the main window whose tab groups are all collapsed shrinks to its tab bars. egui-pop's detached windows are native floats, which keep their window's size.
- egui-pop-hooks: `Kernel` is `UnwindSafe` and `RefUnwindSafe` again with a host journal and relay: they are held as unwind safe, as the rest of its shared state is.
- egui-pop-model: The keymap finds the bindings in force in one pass: the removals (`-command` and keys bound to nothing) are indexed once instead of being searched again for every binding. Rebuilding an application's key tables (each command's keys and sources, the dormant bindings) no longer grows with the square of the bindings for every command, which made large keymaps slow to load and to switch profiles.
- egui-pop, egui-pop-api: The main window's place has one owner: `window::restore` (which `AppBuilder::run_native` and `run_native_with` call when the application persists) turns eframe's own copy off (`NativeOptions::persist_window`), so an application that also enables eframe's `persistence` feature no longer has eframe's saved place put over egui-pop's, repaired against the screens.
- egui-pop, egui-pop-api, egui-pop-model: The settings search no longer matches a word as letters scattered over a long description: labels and keywords are still matched fuzzily, but descriptions only by whole words or word prefixes, and each field on its own. Within a section, a setting found by its label comes before one found by a keyword, then by its description. `fuzzy::Fields` (fields of a tier: label, keyword, description, found best first) and `fuzzy::word_prefix` do this for any search field.

## 0.14.0 (2026-11-18)

Published: egui-pop-fit 0.1.1, egui-pop-core 0.12.2, egui-pop-api 0.12.1, egui-pop-i18n 0.12.1, egui-pop-views 0.13.0, egui-pop 0.14.0.

### Breaking changes

- egui-pop, egui-pop-i18n, egui-pop-views: The library's comparison (`views::library::compare`) is one surface for one to many images: one image is a loupe filling the surface, with the same zoom, pan and wheel as the image viewport; two to four sit side by side as before (four in a square), and more tile in the grid that shows them the largest (six in three columns), up to `CompareView::max_panes` (four by default, at most `PANE_LIMIT`, 16). The application keeps owning the list: the surface says what the user asked, as `Intent`s in `CompareOutput::intents`: a pane made active (a click, the arrows, Home and End, the keyboard focus), images dropped on it to add at a place, a pane taken out (its close button and Delete or Backspace on the active pane, with `CompareView::removable`), a pane moved. With `CompareView::carry`, images come in and go out through the application's drag session, across its windows too: a drag of the application's payload let go on the surface adds its images (a bar shows where, a full comparison refuses with its reason), a pane's name drags its image out, and a pane let go over nothing goes out. `CompareView::active` outlines the active image; `CompareOutput::panes` says where each pane was drawn, and `compare::layout` gives the same places. Each pane is a list item named after its image and selected when active, inside a list named Compare that takes the keyboard. Breaking: `CompareOutput` is `#[non_exhaustive]` and has new fields; `CompareState` keeps one view per pane for any count, with `removed`, `inserted` and `moved` to follow the application's list. New strings: `egui-pop-views-compare-empty`, `-compare-remove`, `-compare-full`, `-compare-not-images` (English and French).

### Features

- egui-pop-api: A tab dragged out of a detached panel's window and let go over another window of the application docks there: over the main window, in the area under the pointer (the centre, a side or the bottom area, a closed one along the areas' edge), which shows the same drop zone as a drag inside the main window, with the same refusals and their reasons (`only_in`); over another detached window, among its tabs. Let go outside every window, the tab stays. Where the system tells where windows are (X11, Windows) the zone shows during the drag; where it hides them (Wayland) the drop goes to the window the pointer is over once let go, with no zone shown before. A detached window now always shows its tab bar, even with one panel, with a Dock back button at its end (the shown panel docks back where it came from, else in its own area); the `workbench.panel.dock_back` command is bound to `Ctrl+Shift+D`.
- egui-pop, egui-pop-fit: `egui-pop-fit`, a new crate in the workspace: the slot layout engine formerly published on its own as `egui_fit` (0.1), with its history, its tests and an unchanged API (paths `egui_fit::` become `egui_pop_fit::`). It packs plain boxes into a grid in standard slot sizes (¼, ⅓, ½, ⅔, ¾ of a unit and whole multiples, counted in twelfths), with forms, orientations, pins, groups and their bands, growth and hysteresis, and has no egui dependency; its `serde` feature is kept. The facade re-exports it as `egui_pop::fit`, and its `fit-serde` feature turns on `serde` there. Experimental.
- egui-pop, egui-pop-api, egui-pop-core: egui_stack 0.26: a dock's separators are named after the tabs on each side for screen readers ("Resize between Files and Outline", was "Resize"), a tab starts dragging 6 points from the press, and a drop over a dock leaves its tab bar out, a band under the bar stacking the tab there. Code that builds egui_stack's `OverlayFeel` itself now finishes the literal with `..Default::default()`.

## 0.13.1 (2026-11-17)

Published: egui-pop-core 0.12.1, egui-pop-viewport 0.12.1, egui-pop-views 0.12.1, egui-pop 0.13.1.

### Fixes

- egui-pop, egui-pop-core, egui-pop-viewport, egui-pop-views: The library's comparison zooms and pans with the wheel as the image viewport does, through the same wheel path (`egui_pop_core::pointer::view`, where the viewport's `ViewGestures` and `ViewAction` now live, re-exported where they were): the pointer profile's `canvas.image` gestures, so the wheel alone zooms with darktable's profile and Ctrl and the wheel with the default one, where the comparison used to zoom with Ctrl and the wheel whatever the profile. Synced panes no longer drift apart while dragging: every pane moves by the same motion in points (a `PaneView`'s pan is now in pane sizes, not in each photo's fitted size), and a drag follows the pointer from the press, nothing lost to the drag threshold, so the image point under the pointer stays under it in every pane whatever the photos' shapes.

## 0.13.0 (2026-11-17)

Published: egui-pop-tokens 0.2.9, egui-pop-hooks 0.2.0, egui-pop-winit 0.1.2, egui-pop-model 0.10.0, egui-pop-core 0.12.0, egui-pop-api 0.12.0, egui-pop-test 0.13.0, egui-pop-viewport 0.12.0, egui-pop-i18n 0.12.0, egui-pop-agent 0.7.0, egui-pop-editors 0.12.0, egui-pop-platform 0.12.0, egui-pop-views 0.12.0, egui-pop-imaging 0.12.0, egui-pop 0.13.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-editors, egui-pop-hooks, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: egui-pop moves to bus-contract 0.3. The hook kernel (`egui_pop_hooks::Kernel`) honours refusals on request points: a listener returning `HookError::refuse(reason)` stops the request, no later listener runs, and the result names it (`Altered::refused`, `Collected::refused`, `PendingRun::refused`); on a point declared `fail_closed` (`PointSpec::fail_closed`, `PointDecl::fail_closed`) a listener's error, panic or missed deadline refuses the request the same way, and `PointInfo::fail_closed` shows it. The kernel offers the `Defer` capability (`Bus::defer()`): `Kernel::ask::<P>` queues a request for the calling thread, `Kernel::drain` runs the thread's asks in ask order and reports each (`PendingRun::ask`), `Kernel::waiting` counts them. Breaking: bus-contract 0.3 makes its result and introspection types `#[non_exhaustive]` (built with `PendingRun::new`, `ListenerInfo::new`, `PointInfo::new`, `Failure::new`, `Altered::new`, `Collected::new`) and `HookError` an enum (`HookError::failed`, `HookError::refuse`, `message()`); a `match` on `FailureKind` or `Refused` needs a `_` arm. A custom `Bus` handed to `AppBuilder::bus` needs no new method.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: Requests heard after the drawing, and every command run on the bus. `AppHandle::ask::<P>(input, value)` asks a request now and has it heard after the drawing (bus-contract's `Defer` capability; `None` on a bus without it), for code that cannot be re-entered while it draws, such as a panel with its state borrowed. The application drains the asks (`AppHandle::drain_asks`, what each did) once per pass after the main window's panels, its detached panels' windows and its zones are drawn, so an ask made while drawing is heard in the same pass, and before it quits (`App::exit`, before the `on_exit` functions and after them for what they asked); an ask made during a drain waits for the next one, a drain that ran something asks for a pass, and `AppHandle::asks_waiting` counts what waits. An application window's asks (a deferred viewport on the same thread) wait in the same queue for the main window's next pass, which is asked for; the bus's wakers now ask the main window's pass. Every command run, whatever asked it (a key, the palette, a menu, a toolbar, an agent), is asked first on the new request point `command.run` (`bus::CommandRun`, its input a `bus::CommandAsk`: command, arguments, origin, window), declared fail-closed and listed in `bus::COMMAND_POINTS`, `bus::POINTS` and `bus::CONTRACT`: a listener may refuse the run with a reason (`HookError::refuse`), and one that fails, panics or misses its deadline refuses it too. A refused run never reaches the host or its handler; the caller gets "refused by `listener`: reason" (or "refused, `listener` failed: reason") and the journal says `command.refused` with `by`, `reason` and `failed`. egui-pop registers no listener on it, so with nobody listening commands run as before. Breaking: with `layout.changed`, `panel.describe` and `command.run`, `bus::POINTS` grows from 20 entries in 0.12 to 23 (its type changes): code naming the array's length writes `bus::POINTS.len()` or the new length.
- egui-pop-api, egui-pop-core, egui-pop-model, egui-pop-viewport: Behaviour change: a plain drag of a floating palette (its band, a member's band, a floating tab) now only moves it; it docks in an area or joins another palette's group only while the dock keys are held (`Ctrl`, Cmd on macOS), read every pass of the drag, so pressing or releasing them mid-drag counts. Snapping and anchoring stay on a plain drag; docked tabs, tab groups and detached windows are unchanged. The mode is a setting, `input.dock_drag` (`pointer::SETTING_DOCK_DRAG`: `profile`, `modifier-docks`, `modifier-floats` where a plain drag docks and the keys keep the palette floating, `dwell` where docking arms after resting on a target for `palettes::DWELL`), its default picked by the application with `AppBuilder::dock_drag` or by the pointer profile (`DockDrag` in `pointer::Options::dock_drag`, a new field: `modifier-floats` for Photoshop, `modifier-docks` for the others); a change is said once as `settings.changed`. The keys are the `gesture.workbench.dock` gesture (`Ctrl+PrimaryDrag` in every shipped profile, in the new `pointer::SCOPE_PALETTE` scope: `pointer::SCOPES` now has 5 entries), rebindable in the shortcuts editor. While a palette is dragged over a target, a hint says how to dock or not (`palettes::drag_hint`, in the status bar or under the pointer). `palettes::GroupHint` and `workbench::DropHint` gain `armed` (a new field of `GroupHint`), also in the `workbench` collector; a drop hint not armed is not drawn nor listed in `overlay_rects`. A floating panel's menu gains Dock in the start side bar, the end side bar and the bottom panel. Tests that docked with a plain drag now hold the dock keys.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: The layout's changes are said on the bus: every real change of the workbench's layout (a panel docked, detached, floated, moved, opened or closed, a split, a palette or a flyout resized, a detached window moved, a layout put in) is said once as `layout.changed` (`bus::LayoutChanged`, a `bus::LayoutChange` naming its causes), once the gesture that made it ended: a drag or a resize in progress says nothing until it is let go, a window or a palette following the system's moves once it stayed still for `bus::LAYOUT_SETTLE`, and a step that changed nothing is not said. The layout is saved by its listener `layout.save` (`bus::LAYOUT_SAVE`, through the `layout.save` step, to the document the host names) at once, instead of a comparison of the layout every pass and a debounce; an application keeping a copy of the layout elsewhere listens after it. A layout loaded is not said. The point is in `bus::CONTRACT` and `bus::POINTS` (a breaking change for code naming the array's length, see the `command.run` entry; `bus::LAYOUT_POINTS` lists it).
- egui-pop-api: A floating palette resized by its left or top edge (0.12.1) is resized and moved by one step: its drop runs `palette.resize` with the new place too (`pos`), as the new `workbench::Change::ResizePaletteAt` (a new variant: a break for code matching `Change` exhaustively), instead of `palette.resize` then `palette.move`. `palettes::resize_rect` computes the frame a resize gives.
- egui-pop, egui-pop-api, egui-pop-model: A panel declares what it does to what the application edits: `PanelSpec::kind` takes a `panels::PanelKind` (`View`, the default; `Control`, its purpose is editing; `Mixed`, a view with parts that edit), a new field of `PanelSpec`. Behaviour change: the chrome now shows an "edits" mark ("Edits your work", "Parts of it edit your work") on the tab of a control or mixed panel and after its floating palette's title, never for a view panel; it takes the tab's one mark slot (`bus::TabMark::Edits`, the lowest rank), so a busy or failed state shows instead while it lasts, and a floating palette's band now shows those state marks too. `panel.describe` on the bus (`bus::PanelDescribe`, `bus::PanelDescription`, listener `bus::PANEL_DESCRIBE`, listed in `bus::PANEL_DESCRIBE_POINTS`, `bus::POINTS` and `bus::CONTRACT`; `AppHandle::describe_panel`) describes a declared panel: its title, whether it is a palette, and its kind.

### Features

- egui-pop, egui-pop-api, egui-pop-core, egui-pop-viewport, egui-pop-winit: A detached panel's window can get its own image surface. The runner now pairs immediate viewports' windows too (a detached panel's window, painted inside its parent's pass), so `runner::window` answers for them; a host that runs the winit event loop itself pairs every window by calling `runner::host`'s hooks from its handler (`created`, `resumed`, `window_event`, `redraw`, `detach`; feature `host-loop`, implied by `create-native`). `AppBuilder::transparent_panel_windows` builds detached panels' windows transparent on Wayland, where the image surface can show through, and opaque elsewhere; each window says how it was built and why (`egui_pop_core::window_surface::Transparency`), and `windows.list` shows it with whether the window's handles are known (`WindowRecord::transparency`, `handles`). The image surface reads that: an opaque window gets none, with its builder's reason. `runner::windowing` (`window::Windowing`) tells the windowing system; `egui_pop_winit::Display::from_raw` makes a display from its raw handle.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-viewport: The image surface is per window: every window drawing the image gets a surface of its own, under its own window surface and negotiated for what that window wants (`image_surface::install_window`, or `set_window_source` for windows opened later), freed when the window closes (`close_window`). A detached viewer on a wide-gamut screen can draw wide while the main window stays sRGB. Each window's image surface (route, format, colour space, or why it has none) shows in `windows.list` (`WindowRecord::surface`, from `egui_pop_core::window_surface`) and in the viewport collector's `windows`.
- egui-pop, egui-pop-core, egui-pop-test: Input bricks name themselves: a `NumberInput`, a `Slider`, a text `Input` and a descriptor's drop-down (`param`) give assistive technologies their label as their own name, so a caller forgetting `.labelled_by` no longer leaves a field a screen reader cannot name (`NumberInput`'s field and the drop-down had none of their own). `a11y::input` names a custom input brick the same way and records it; `a11y::inputs` lists the bricks drawn in the last pass. A brick built with a blank label stops a debug build. The test kit's `unnamed_inputs` and `assert_inputs_named` list the bricks drawn without a name.
- egui-pop, egui-pop-core: Inputs keep to the width they are given. A horizontal slider with no size no longer reaches past what shows of its row (a panel's edge cutting a row wider than it): its bar ends at the edge, with its value inside. The slider measures its value as it draws it (in the numbers' font) before choosing to show its label or to drop the unit, and its value is never drawn past the bar's ends. `NumberInput::width` sets the field's width; with no range (an end at `f64::MAX`, as `from_descriptor` gives a descriptor without one) the field is now sized to the value shown instead of the widest field (160 points), and a bounded field is sized to the wider of its range's two ends. Behaviour change: sliders in a narrow room and number inputs without a range lay out narrower than before.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-tokens: Every window egui-pop decorates (its own frame: the main window, a detached panel's window, an application window) has a 1 px line around it, so a window over another can be told apart: the kit's `window.rest.border-width` is now 1 px in `border.default`, dimmer while another window has the focus (`window.inactive.border-color`), kept when maximized, none in full screen. Its corners round (`window.radius`, `radius.window` by default, 0 for square) while the window floats free, and stay square when maximized, in full screen or on a side against a screen's edge (`egui_pop_core::frame::{Placement, Stuck, corner_radius}`); rounded corners need a transparent window, so `AppBuilder::rounded_windows` builds the decorated windows transparent, by default on Wayland only (X11 when asked; Windows and macOS round their own). What egui paints at a rounded corner is rounded at the end of the pass (`frame::paint_window_edge`, `frame::window_edge`, `frame::set_rounding`); `Kit::window_edge` carries the inactive line and the radius. Wayland does not tell egui a tiled window: one there keeps its rounded corners. The gallery's window frame page toggles them (`--rounded-windows`).

### Fixes

- egui-pop-api, egui-pop-i18n: Fixed: the centre every panel was moved out of says it is a drop target, "Drop a panel here" (translated, read by screen readers), and a floating palette dropped on it with the dock keys docks there, as a dragged tab already did; a layout saved with an empty centre restores to one that takes both.

## 0.12.1 (2026-11-17)

Published: egui-pop-api 0.11.1, egui-pop-test 0.12.1, egui-pop 0.12.1.

### Features

- egui-pop, egui-pop-api, egui-pop-test: A detached panel's window no longer asks back the size the system just set. Its builder followed the window's live place, so the backend asked each size again one pass late: while an edge was dragged the window was pulled back, and where the compositor granted another size than the one asked (GNOME on Wayland) the width oscillated during the drag and kept oscillating after it. The window now opens with its place and keeps that builder while it lives; a place the system tells is followed into the layout (saved for the next run), and only a place the application changes on purpose (a layout applied) is asked, once, by explicit commands, each logged under the `egui_pop::window_size` target with its reason. `MultiWindow` patches each window's builder as eframe does: `MultiWindow::take_sent` gives every command the system received for a window (from its passes and from a builder that changed), and `MultiWindow::grant_sizes` makes the system obey a size asked, granting another one.

### Fixes

- egui-pop, egui-pop-api: A floating palette is resized by each of its four edges and four corners, each with the cursor of its direction: before, only its right edge, its bottom edge and the corner between them did, so it could not be widened leftwards. A left or top edge keeps the opposite edge where it is and the least width holds; its drop runs `palette.resize`, then `palette.move` for the new place.

## 0.12.0 (2026-11-17)

Published: egui-pop-tokens 0.2.8, ortho-router 0.1.1, egui-pop-hooks 0.1.1, egui-pop-winit 0.1.1, egui-pop-model 0.9.0, egui-pop-core 0.11.0, egui-pop-api 0.11.0, egui-pop-test 0.12.0, egui-pop-viewport 0.11.0, egui-pop-i18n 0.11.0, egui-pop-agent 0.6.0, egui-pop-editors 0.11.0, egui-pop-platform 0.11.0, egui-pop-views 0.11.0, egui-pop-imaging 0.11.0, egui-pop 0.12.0.

### Highlights

- **The bus.** Windows, popups, dialogs, file choices, drags, dropped files, screens, settings changes, jobs and panel state now go through one bus of hook points (ADR 0029). Every request runs its listeners in a declared order, in one call, and the outcome is announced afterwards. An application can supply its own bus through the new `bus-contract` crate (ADR 0030), and local listeners let UI code that is not `Send` take part.
- **Multi-window that holds.** Detached panels, application windows and the Settings window open, close, reparent and take focus by the same requests. A window that closes takes its popups and dialogs with it. Shortcuts belong to one window. A drag of any payload, including a whole tab group, can cross windows, also on Wayland. The main window keeps being painted when the compositor withholds its frames. Windows keep their place across screens and runs, and a window registry with invariants catches what is out of sync.
- **Panel state.** A panel can be marked stale, updating or failed from any thread. The workbench chrome dims it and shows a mark on the panel and its tab, so the panel draws nothing extra.
- **Floating panels** have the same panel menu as docked tabs.
- **New bricks.** Folds and tree rows (`fold`), late values, compact controls for dense rows, rows and grids in `UiPop`, and masked and multi-line inputs.
- **Lighter use.** `egui-pop-views` and `egui-pop-editors` work without the application layer (`default-features = false`).
- **Native runner.** egui-pop runs eframe on its own event loop (`create-native`, on by default), pacing each window to the screen's refresh.

### Breaking changes

- egui-pop-api, egui-pop-model: A whole tab group can be dragged by the empty part of its tab bar, as an editor group is dragged by its tab bar in established IDEs: all its tabs move together, in order, the shown one kept, into another group or beside it (each tab's `workbench.move`), onto a detached window (its tabs joined whole, with the same frames and outlines as a tab, positions hidden or not), or outside every window, where it opens a window of its own. The tab's menu offers "Move group to window", naming each detached window and a new one, for keyboard users and Wayland. Across windows they are `workbench.join_window` and `workbench.detach` with `group: true`, the new `Change::JoinWindowGroup` and `Change::DetachGroup` (a new variant of the public `Change` enum, hence the major bump); a group goes whole or not at all. `egui-pop-model`: `Layout::group_of`, `Layout::join_window_group` and `Layout::detach_group`. egui_stack is taken at its tab-group drag (`DockArea::dragged_node`).

  **Breaking:** to move, a `match` on `workbench::Change` adds arms for `JoinWindowGroup` and `DetachGroup`, or a wildcard arm.
- egui-pop-api, egui-pop-core, egui-pop-i18n, egui-pop-model: A floating panel has the panel menu a docked tab has. Its title (and each tab of a floating group) opens it on a right click, Shift+F10 or the `Menu` key, as a context menu on the bus (`menus::context_menu`, a `popup.open`): Detach into a window, Move to window ▸, Move group to window ▸, Move to group ▸ (the docked tab groups, by their panels' titles), Dock back (where it floated from: its area, among the same tabs) and Close. One declared menu serves docked, floating and detached panels (`workbench::panel_menu::MENU_PANEL`), its entries made by list providers as it opens, each a workbench command: `workbench.panel.move`, `workbench.panel.float`, `workbench.panel.detach` (`group` for the tab group), `workbench.panel.move_to_group`, `workbench.panel.dock_back`, `workbench.panel.close`; `workbench.move_to_window` takes `group`. New steps `workbench.join_group` and `workbench.dock_back` (`Change::JoinGroup`, `Change::DockBack`). `egui-pop-model`: `Layout::docked_place`, `Layout::dock_at`, `Layout::join_tabs`. `egui-pop-core`: `band::Band::response`. The strings `egui-pop-workbench-move-to-window` and `egui-pop-workbench-move-group-to-window` became the submenus' labels; "Dock back" is in English and French.

  **Breaking:** the public `workbench::Change` enum has new variants (`JoinGroup`, `DockBack`): a `match` on it adds their arms, or a wildcard arm.
- egui-pop-api, egui-pop-model: The job lifecycle is on the bus (ADR 0029). Asking about a job is a request: `job.cancel`, `job.pause`, `job.resume`, `job.retry` are points of the application's hook kernel (`bus::JobCancel`, `JobPause`, `JobResume`, `JobRetry`, each a `bus::JobAsk`), asked by `AppHandle::request_job` (and `jobs::ask`); their listeners run in the call in a declared order, `jobs.model` (the job shows as waiting for the answer) then `jobs.host` (its command runs for the host), and with nobody listening the request is refused as `job.refused`. The jobs model is the `jobs.model` listener of the `job.*` events (`bus::JobEvents`), which the bus delivers once each, in journal order, each pass and before a wait reads the jobs (`AppHandle::deliver_events`). A plugin's disconnection and connection are asked on the bus (`bus::PluginDisconnect`, `PluginConnect`, a `bus::PluginChange`), the disconnection before `plugin.disconnected` is said: `jobs.cancel-on-disconnect` cancels or orphans its jobs and counts them in the event, and `jobs.adopt-on-connect` says `job.adopted`, which the model now folds (`jobs::ADOPTED`, `Jobs::orphaned_by`). A disconnected plugin's listeners on the bus go with it. `job.orphaned` is now said before `plugin.disconnected`. `bus::JOB_POINTS`, `PLUGIN_POINTS`, `POINTS` and `AppHandle::bus_order_of` print the order. **Breaking** (experimental API): `JobsService::mark` and `JobsService::refine` are no longer public. Was `jobs.mark(id, request)`, now `jobs::ask` or `AppHandle::request_job` with the request; a refined estimate goes through the `jobs.estimate` step.
- egui-pop-core, egui-pop-model: Knobs drag on both axes by default: right and up both add (`KnobDrag::Both`), since some people drag a knob upward and others sideways, and neither should be ignored. `KnobDrag::default()` and every bundled pointer profile now use `both`; a knob or a profile can still ask for `vertical`, `horizontal` or `circular`.

  **Breaking:** `KnobDrag` has a new variant, `Both`, and is the new default: a `match` on it adds an arm; a knob or profile that relied on the default and wants the old behaviour asks for `KnobDrag::Vertical`.
- egui-pop-api, egui-pop-i18n, egui-pop-model: A plugin's jobs and the keys bound to its commands have an outcome when it goes (ADR 0028, whose nine gaps are now closed). `job.started` carries an `owner` (the plugin the job runs for) and a `command` (the one that started it), kept as `Job::owner` and `Job::command`. When the plugin is disconnected, the framework asks the host to cancel its jobs that can be (`job.cancel` with `{ "id", "reason" }`, from `script:egui_pop`; the job keeps the reason, `Job::reason`), and publishes `job.orphaned` for the others, which go on marked (`Job::orphaned`): the jobs centre says "its plugin x is off" and lets them be dismissed, and `job.adopted` takes the mark back when the plugin reconnects (`Jobs::left_by`, `Jobs::adopt`); `plugin.disconnected` counts them (`jobs_cancelled`, `jobs_orphaned`). A key that the user, the workspace or another plugin bound to one of its commands is dormant: it stays in its layer and is saved, but no longer takes its keys, which go to the next binding of them instead of running a command that is refused (`Keymap::set_dormant`, `Keymap::dormant`, `keymap::DORMANT` in the key trace). The shortcuts editor lists such keys under "Dormant keys" with the plugin's name (`AppHandle::dormant_keys`, `DormantKey`), and they work again when the plugin reconnects.

  **Breaking:** `Job` has new public fields (`owner`, `command`, `orphaned`, `reason`): a struct literal gives them (`None` keeps the old meaning); a pattern naming every field adds them or ends with `..`.
- egui-pop-api: Settings changed are on the bus (ADR 0029): every change of a setting's value is said once by the value store, its one writer (ADR 0016), as the new event point `settings.changed` (`bus::SettingsChanged`, a `bus::SettingChange`: `path`, `scope`, `by`, `seq`), whether it was made here or by another client of the host's store (`by` is `store` then, and the scope the one it changed in). The application says them at the start of its logic, after its requests, after the Settings app's sync applied what another client changed, and at the end of the main window's pass (`AppHandle::deliver_settings`), so a change heard from another client is followed in the pass it is heard. The theme, the pointer profile and the main window's frame are its local listeners (`bus::THEME_INSTALL`, `bus::POINTER_PROFILE`, `bus::FRAME_DECORATIONS`) instead of comparing their settings every pass; an application's part that follows a setting listens there too. `App::keymap` now returns a `Ref<Keymap>` (the keymap is shared with the `pointer.profile` listener).

  **Breaking:** `App::keymap` returned `&Keymap`, now `Ref<Keymap>`: code calling it keeps the guard while it reads (`let keymap = app.keymap();`) and drops it before the keymap can change; a method call on it (`app.keymap().to_file()`) compiles unchanged.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: The Settings app's window is on the bus (ADR 0029). The app is the owner of its window and asks for it in the call that changed what it wants: `window.open` when it opens in its window mode, pops out or a focus-screen wizard ends (an open window is brought to the front), `window.close` when it closes, pops in or a focus-screen wizard starts. Its listener `admin.window` runs first on `window.open` and after `window.children`, before `window.focus`, on `window.close`, so every way of closing it (its title bar or the system, the page's Close, Escape, `window.close`, `admin.close`, `app.settings`) closes the app in the same call, in the same order; nothing follows the app from the main window's pass any more. A disconnected plugin's application windows are closed before `plugin.disconnected` is said (`bus::OWNER_GONE`, `window.owner-gone`, reason `owner-gone`, counted as `windows_closed`). `window.opened` of a window asked by its owner carries `owner`, `reason` and what the listeners did, and is said after them. **Breaking** (experimental API): `Admin::close()` is now `Admin::close(&app)`, the application handle; pass the `AppHandle` the Settings app was opened with.
- egui-pop, egui-pop-api, egui-pop-editors, egui-pop-model, egui-pop-views: `egui-pop-views` and `egui-pop-editors` can be used without the application layer: their dependency on `egui-pop-api` is now the `api` feature, on by default, so nothing changes for an application that keeps the defaults. Built with `default-features = false`, a view, an editor or a terminal is a plain egui widget on `egui-pop-core` and `egui-pop-model` only (the `.app(..)` and `.shared(..)` options, the steps' plugins and the library's `change` come with `api`); each crate's documentation shows one drawn that way, and `docs/standalone.md` names the lightest set. **Breaking** for a dependency declared with `default-features = false` that uses those items: it adds `features = ["api"]` (the facade's `editors` feature does). The viewer features (`markdown`, `html`, `video`, `webview`) turn `api` on. `SelectionItem` moves to `egui_pop_model::selection` and stays re-exported from `egui_pop_api::selection`. CI checks that neither crate, without its default features, depends on `egui-pop-api` or eframe, nor grows past the crate count recorded in `tools/light-deps.txt`.
- egui-pop-api, egui-pop-core, egui-pop-model, egui-pop-test, egui-pop-viewport: Windows keep their place where the system hides positions (Wayland) and come back where they were elsewhere (X11, Windows). The main window keeps its size on Wayland (it kept none: egui gives no window rectangle there); a run on Wayland keeps the position an earlier X11 or Windows run saved instead of replacing it. Application windows keep their normal size while maximized, keep full screen (`windows::Geometry` gains `fullscreen` and `Geometry::follow`), keep a position kept earlier on Wayland, and a kept place off every screen opens on one. Detached panel windows keep their size on Wayland, keep maximized and full screen (`layout::Auxiliary` gains `maximized` and `fullscreen`), come back where they were when detached again after their window closed, and a place off every screen is brought back. On Wayland the View menu says under Full screen that the system places the windows (`window::POSITIONS_HIDDEN`, `window::LIST_PLACEMENT`). New: `window::screens`. The test kit's `MultiWindow` gains `builder`, `set_maximized`, `set_fullscreen` and `set_screens`.

  **Breaking:** `windows::Geometry` has a new public field, `fullscreen`, and `layout::Auxiliary` two, `maximized` and `fullscreen`: a struct literal gives them (`false` keeps the old behaviour); a `Geometry` literal may end with `..Default::default()` instead.

### Features

- egui-pop-api, egui-pop-core, egui-pop-platform: The active window is on the bus (ADR 0029). Which window the person works in is asked with the new `window.activate` request (`bus::WindowActivate`, `AppHandle::request_window_activate`), reasons `user` (a press, a key or text in the window), `system` (the window gained the system's focus, asked once) and `command` (the application asks it to the front); the registry holds it, and `window.activated` is said when it changed (`window.refused` for a window not open). `AppHandle::active_window` reads the registry, `AppHandle::active_window_id` gives its id, and `windows.list` marks it (`WindowRecord::active`). A command's `window.activate` is raised by the bus's listener `bus::RAISE` (`window.raise`: shown, restored, focused; attention asked on Wayland for the main window), the one place egui-pop sends `ViewportCommand::Focus`: `AppHandle::raise_window`, an application window opened again, a panel asking the focus and a click on a blocked window's backdrop all ask it. On `window.close`, `window.focus` hands the activation to the window worked in before, for every kind of window (detached panels' included), by its own `window.activate`. `egui-pop-platform`: the second launch, the tray and notifications raise the application through `window::raise_app` (its `window.activate`); `window::raise` stays for a program without an application. `egui-pop-core`: `overlay::block_window_raising` lets a modal raise its window through the application.
- egui-pop-api, egui-pop-hooks: The bus is a contract the application supplies (ADR 0030). The contract lives in its own crate, `bus-contract`: hook points with a declared kind (`PointKind`: request, event, alter, collect), the object-safe `Bus` trait (declare, listen with owner and `after` / `before` / `last`, unlisten, forget, alter, collect, failure sinks, introspection), the typed calls on `dyn Bus`, a const contract table (`PointDecl`, `declare_all`), `order_dump` and `missing_targets`. `egui-pop-hooks`'s `Kernel` implements it and re-exports its types; `PointInfo` has the point's `kind`. `AppBuilder::bus` hands egui-pop the application's bus (without it, a kernel of its own, as before); egui-pop declares its points from `bus::CONTRACT` and registers its listeners on it. `AppHandle::bus` returns an `Arc<dyn bus_contract::Bus>`; `bus::order_dump` and `bus::missing_targets` take `&dyn Bus` (re-exported from the contract); a second application on one bus is refused with `BuildError::Bus`.
- egui-pop-core, egui-pop-i18n: Compact controls for dense rows, where a control has a slot of a given size and no label beside it (a HUD's card, a property sheet): `Slider::scrub` draws the slider as a scrub field (the label and the value in a plain field, no fill and no thumb; every gesture, key, menu and name stays the slider's); `Input::cell` fits the decorated input exactly into a size, with the small padding; `compact::ChoiceCell` is a choice sized to a slot (a word longer than the slot is cut to it), named for assistive technologies, Up and Down choosing while its list is closed; `compact::MenuRow` is a row the width of its room in the look of a menu's items, with a muted note at its end, a button pressed by a click, Space or Enter. `Indicator::mark` draws a value's marks (`ValueMark::Changed`, `Held`, `Moved`): a dot, a square and a diamond, each with its meaning in English and French ("Changed from its default", "Held by …", "Moved by …"), recorded for agents as kind `mark`. `Meter::size` and `Meter::vertical` make the meter a value bar filling a slot, across or upright (vertical for assistive technologies too); the kit's `tick` shape draws along a part's longer side. The gallery's "Compact controls" page shows them.
- egui-pop-api, egui-pop-core, egui-pop-i18n: A failure stays in its frame, and the main window never stays empty without a word (`paint_guard`). A wizard stored as a focus screen whose page is not drawn (the Settings app closed under it, its block replaced) no longer leaves the title bar alone: the shell is drawn again, a warning says so once and `window.focus_hole` is published (`AppHandle::focus_screen_hole`). A main window that paints nothing (no text, no image, no overlay; title bar included in zen mode or under a window's content moved in) for longer than `AppHandle::set_empty_window_delay` (2 s by default, `None` turns it off) logs once what holds the screen (`AppHandle::screen_state`: the place stack, the Settings app and its wizard, the overlays, zen mode, the layout's areas), publishes `window.painted_nothing` and shows a fallback page, "Nothing to show here", with "Reset the layout" and "Back to the start"; the page leaves when the window paints again. The first pass of the main window is logged at info with the same state. A panel that panics while drawing is logged with its id and owner and published as `panel.fault` (`fault::boundary_reporting`); its region shows the fault with Retry, as before.
- egui-pop-api, egui-pop-core, egui-pop-viewport: Five places now do what their documentation says. A fault boundary's `Fault::count` counts the failures in a row: a retry that fails again adds one, a pass that draws starts again from zero (it was always 1). A plugin's icons go with it: `icon_set::unregister` and `icon_set::unregister_owner` remove registered icons (the name stops resolving at once, its textures go at the next theme install, and it keeps its id if registered again), and the application calls `unregister_owner` when a plugin is disconnected or fails to connect. The announcer reads the same text twice in a row twice: every other message of a live region ends with an invisible no-break space, so the region changes. The image viewport's accessible node is an image (`Role::Image`), with its name and its zoom as before. The `wait` module's docs name `egui_pop_test::wait::wait_until`.
- egui-pop, egui-pop-api, egui-pop-winit: Native applications now run eframe on an event loop egui-pop owns (`eframe::create_native`), behind the new `create-native` feature, on by default; eframe still creates, paints and runs every window, and the web is unchanged. `AppBuilder::run_native` and `run_native_with` read the screens before the main window is created, so the place restored from the last run is repaired against them (a window left on a screen that is gone comes back), and each window's raw handles are read from its winit id once painted and recorded per viewport (`files::set_parent_window`, `frame::set_native_window`), forgotten when the window closes. `runner::screens`, `runner::window_handle` and `runner::ids_verified` say what the runner saw; `frame::forget_native_window` is new. A new crate, `egui-pop-winit`, turns a winit window id into the window's raw handles (Win32, X11, Wayland), its `unsafe` kept there; it builds on its own on Linux, turning on winit's X11 and Wayland backends itself. The runner paces each window's paints to the fastest screen's refresh, so an animating window draws about one frame per refresh even where the present does not wait for the screen (an X server without DRI3, software rendering).
- egui-pop-api, egui-pop-test: The detached panels' windows are on the bus (ADR 0029), owned by the workbench (`bus::WORKBENCH_OWNER`). Detaching a panel is its window's `window.open` (`panel:<id>`); docking it back, by `attach_panel` or by moving it to an area as a dragged tab does, is its window's `window.reparent` into the main window; closing its window (its title bar, the system's close, `workbench.close_window`, or anyone asking `window.close` of it) is its `window.close`, and its panels dock back. The workbench's listener on the three points (`bus::WORKBENCH_WINDOW`) changes the layout whoever asked, before the registry holds or lets go of the window. A vetoed close, by the `workbench.close_window` step or the `window.close` step, leaves the registry and the layout as they were and cancels the system's close. Any other workbench change that adds or removes a detached window (a panel joining another window's tabs, a layout put in, panels declared again) asks the same requests in the call that changed the layout: the registry no longer catches up with the detached panels once per pass. While a window's content holds the main window, the detached panels' windows leave the registry, and come back with the shell. In the test kit, `MultiWindow` is the context's immediate renderer: a detached panel's window is a real viewport, its pass run with its own input inside the main window's pass that shows it (`MultiWindow::shown_immediate`), checked against the registry like any other.
- egui-pop-api, egui-pop-model, egui-pop-test: A panel detached into a window of its own stays there when the place shown changes only by its payload (another image in the same view): the context stack keeps a place's layout under `State::layout_key`, which leaves a payload out unless its frame chooses its arrangement from it (`FrameSpec::arrangement_for`). Before, each payload was a place of its own, starting from the place's arrangement, and the panel docked back as a tab.

  A tab dragged from the main window and let go over a detached panel's window joins that window's tabs where the system hides window positions (Wayland): let go outside the main window, it waits a few passes for the window that then sees the pointer. The test kit's `MultiWindow::hide_positions` gives the windows no position, as Wayland does.
- egui-pop-api: Dialogs and file choices are on the bus (ADR 0029). A dialog coming up is its `popup.open` (`dialog:<id>`, owned by the plugin that opened it or by `egui_pop.dialogs`, its parent the window of its group), and its answer, its cancel or its plugin going is its `popup.close`. A file choice started is its `popup.open` (`file:<id>`, owned by `egui_pop.files`, its parent the window it was asked from), or, for the system's chooser, the `window.open` of a native window; its end closes it. `popup.opened`, `popup.closed` and `popup.refused` are said for each. A window closing closes its popups and native windows first (`window.children`), each by its own request with the reason `parent-closed` (`quit` when the application quits), and their owners' listeners cancel the dialog or the choice in that call (`dialogs::POPUP_LISTENER`, `files::CHOICE_LISTENER`); the dialogs still waiting in its queue are cancelled by `dialogs::CANCEL_ON_CLOSE`, a listener of `window.close`. A closed window's dialogs and choices are no longer cancelled at a later pass. A window whose content moves into the main window takes its popups with it: they become the main window's. New: `AppHandle::request_popup_open`, `AppHandle::request_popup_close` and `AppHandle::request_native_open` (refused, and said so, without an owner or an open parent).
- egui-pop-api: A drag of any payload goes from one window to another (`bus::drag`). Before, egui's own drag payload lived in the passes of the window the drag began in: the system keeps the pointer there while the button is held, so a payload let go over another window (a detached panel's window, an application window) was lost; only the workbench's tabs had a way across. Now a source starts a drag session (`drag::start`, with its kind), drop targets say where they are each pass by window and by id (`drag::target`, which tells a target what it sees: over it, maybe over it where the system hides where windows are, dropped, or refused with its reason), and the payload let go is delivered once to the target under the pointer: in its own window, in the window the screen's coordinates place it in, or, where the system hides window positions (Wayland), in the first window that sees the pointer over a target once the drag lets it go. On the bus: `drag.start` (`bus::DragStart`, its kind and window) then `drag.started`; `drag.drop` (`bus::DragDrop`, the window and the target, egui-pop's listener `drag.target` first) then `drag.dropped`; a target refusing it, a drag let go over nothing or cancelled with Escape is `drag.refused` with the reason. Where a drag hovers each pass stays off the bus. The workbench's tabs and tab groups go through the same session (kinds `tab` and `tab-group`), its detached windows being their targets. New: `bus::DRAG_POINTS`, `drag::payload`, `drag::active`, `drag::ended`, `drag::take_ended`, `drag::claim`. `bus::POINTS` lists `drag.start` and `drag.drop`.
- egui-pop-api, egui-pop-test: A panel tab dragged out of the main window shows where it can go in the detached panels' windows on every system. Where the system tells where windows are, the window under the pointer paints its drop zone over its body, as before. Where it hides window positions (Wayland), no window can tell the pointer is over it until the drag lets it go: each detached window that may take the tab now outlines its body (the kit's `dock-preview` border, disabled where the panel may not go) while the pointer is out of the main window, and the outline goes when the pointer comes back; letting go over one still joins it. `AppHandle::window_outlines` and the debug snapshot's `workbench.window_outlines` list the windows outlined. The drag as the other windows see it lives in one place (`workbench::drag_session`), the panel tabs' case of a drag across windows. In the test kit, `MultiWindow::shapes` gives what a window's last pass painted, `MultiWindow::render` (feature `wgpu`) a picture of it, and `MultiWindow::set_outer_position` places the window's inner rectangle too, as a window without the system's decorations.
- egui-pop-api, egui-pop-test: Files dropped from another program are on the bus, on every window. Each window's pass (the main window, an application window, a detached panel's window) reads the files the system drops on it once, as that window's `files.drop` request (`bus::FilesDrop`, a `bus::FileDrop` naming the window, the paths and the pointer); whoever takes them is a listener and says so in the value; then `files.dropped` is said with what they did, or `files.refused` when nobody took them or the window is not open. Before, only a file browser drawn in the window saw a drop, and files dropped on a window without one went unsaid. The file browser no longer reads egui's dropped files itself: a system drop it takes on one of its targets is said by its listener `files.browser` (`bus::FILES_BROWSER`), first, so an application's listener declared after it leaves that drop alone. While files hover a window and no widget shows where they would go, the window outlines itself and says "Drop the files here" or "Nothing here takes files". New: `AppHandle::request_files_drop`, `bus::FILES_POINTS`, and `bus::asking`, the application whose request runs now, for an application's listener that keeps no handle. `bus::POINTS` lists `files.drop`. The test kit's `MultiWindow::hover_files` and `MultiWindow::drop_files` give a window's next pass files hovering it or dropped on it.
- egui-pop-core, egui-pop-i18n: Folds inside a panel (`fold`, experimental). `Fold` is a group whose header band (the kit's section band: disclosure mark, title, optional count, optional actions at the right end) folds and opens its body; `TreeRow` is a row of a hand-built tree with its disclosure toggle, a leaf keeping the toggle's room so rows line up, its rows below shown indented when open (`TreeRowResponse::body`). A click, Space or Enter toggles them, Left folds and Right opens while they have the keyboard; assistive technology reads whether they are expanded and can expand or collapse them. What is open is kept by id in egui's persisted memory, under the ids egui's `CollapsingHeader` and `CollapsingState` use, so either replaces egui's without losing what the user opened; `fold::is_open` and `fold::set_open` read and change it. `egui-pop-i18n`: the toggle's name, `egui-pop-fold-toggle` ("Show or hide { $item }"), in English and French. The gallery has a Folds page.
- egui-pop-hooks: A new crate, `egui-pop-hooks`: a hook kernel without egui or dependencies, for extension points where several modules contribute in order to one result. Hook points are types (an id, the input listeners read, the value they edit); listeners have ids, `after`/`before` constraints and a priority (a cycle is refused at `listen`, a missing target reported and ignored). `Kernel::alter` passes a value through the listeners in order, `Kernel::collect` gathers each listener's own value. A listener's edit counts only when it returns `Ok` without panicking (panics are caught) within its deadline (1 s by default, overridable per point and per listener; threaded listeners are abandoned at it); every failure is returned and sent to the `on_failure` sinks, so a host can publish a `hook.failed` fact. `Kernel::points` and `Kernel::listeners` list every point and its listeners in run order with their counters.
- egui-pop-api, egui-pop-test: A host that runs the event loop itself (eframe on its own winit loop, without the `create-native` feature) tells egui-pop the screens: `window::set_screens` takes them as `window::Screen` (the monitor's name as winit gives it, its rectangle in points, its scale factor; `Screen::from_physical` builds one from winit's monitor), and `window::repair_builder` repairs the main window's kept place against them from eframe's `window_builder` hook. A window kept on a screen now gone (an unplugged monitor, on X11 or Windows) then reopens on one, whoever runs the loop; where positions are hidden (Wayland) nothing moves. `window::screen_list` gives the screens told with their names and scales. egui-pop's native runner tells them the same way, and again when a window's scale factor changes or a window moves. `egui-pop-test`: `MultiWindow::set_screens` tells them through the same path.
- egui-pop-agent, egui-pop-api, egui-pop-model: A wait for the application to settle no longer hangs on a job left orphaned by its disconnected plugin: nothing owns it and it may never end, so `Jobs::idle` (and `AppHandle::settled`, `WaitFor::Settled`) leave it out. It is said apart instead: `Jobs::orphans` and `JobsService::orphans` list it, `AppHandle::orphaned_jobs` counts it, and the `jobs` collector and the `bridge.wait` answer (in-process and through `egui-pop-agent`, MCP `wait` included) carry `orphaned`, so an agent sees it without waiting on it. With only orphaned jobs going on, the status bar's ring no longer spins, so the application settles. A wait reads the jobs up to the last `job.*` event, not the last pass's. The count is read from the jobs fold of the journal's `job.*` events (`job.orphaned`, `job.adopted`).
- egui-pop-core: The decorated input gains two text fields (experimental, as the input). `Input::masked` is a masked field for a password, a token or a key: every character a bullet, nothing to copy or cut, and its value never given to assistive technologies (they get its name and the password-input role; the value and text runs are bullets) nor to agents (its kind is `masked`). `Input::multiline` is a multi-line field: `rows` lines tall while its text is short (2 by default), growing with its text up to `max_rows` (8 by default), then scrolling; Enter starts a new line and Ctrl+Enter (Cmd+Enter on macOS) submits, keeping the focus, or with `submit_on_enter(true)` Enter submits and Shift+Enter starts a new line; agents read its kind as `multiline`. The gallery's Inputs page shows both.
- egui-pop-api, egui-pop-core: A shortcut in progress belongs to one window. Each detached panel's window keys with its own dispatcher, as the main window and each application window do, so the first key of a chord pressed in one window and its second in another runs nothing. Another window becoming the active one (`window.activate`) drops every window's shortcut in progress: the bus's local listener `bus::KEYS` (`window.keys`, after the registry) says so. The keymap and the `appWindow` / `window` when-context are unchanged. `egui-pop-core`: `KeyDispatcher::cancel_pending` drops a shortcut in progress.
- egui-pop-core, egui-pop-i18n: A late-value cell, `late::LateValue`, for a value worked out asynchronously (a volume's free space, a folder's size) in four states, `late::Late`: pending (a skeleton line, or a spinner delayed by `motion.spinner.delay` with `Waiting::Spinner` and `since`), fresh (the value as text in a text role, or drawn by a closure with `show_with`), refreshing (the last value and a small spinner beside it), failed (an error icon, the reason and Retry; `LateResponse::retry` says it was clicked). The cell is sized like the expected value (`sample`, `size`) and keeps the spinner's room in every state, so nothing moves when the value lands. Its accessible node keeps the value's name, says the state as its value, and is busy while the work runs; the placeholder, the spinner and Retry are named after the value (new strings `egui-pop-late-loading`, `egui-pop-late-updating`, `egui-pop-late-retry`, translated into French). `Spinner::name` names a spinner for assistive technologies without drawing text. `EmptyState::new` takes an `IconRef` (an `Icon` or a name, such as `"phosphor:image"`). A skeleton of text lines alone keeps the width it is given, however narrow. The gallery's placeholders page shows late values in each state.
- egui-pop-core: Rows and grids in the `UiPop` helpers: `ui.row(Row, ..)` places one line of cells and `ui.grid(Grid, ..)` lines of cells on shared tracks (`egui_pop_core::ui::layout`). A `Track` is sized by its content, a fraction of what is left, a percentage of the container or em (lines of body text), each with a `Length` minimum and maximum, never points. Cells sit on one text baseline by default (or at the start, centre or end), measured from the text they paint, and gaps are `Space` intents only. A row can share its width out equally among its content cells (a button bar) and sit at the end of its line; a header/value grid (`Cells::header`) folds to headers over values below a width (`Grid::fold_below`). Sizes come from the previous pass, with one more pass when they change, as egui's `Grid` does.
- egui-pop-api, egui-pop-hooks: Local listeners on the bus (bus-contract 0.2.0): `Kernel::listen_local` registers a listener that is not `Send` (an interface's `Rc<RefCell<…>>`), bound to the thread that registered it and ordered with the other listeners. An emit on that thread runs it inline; an emit from another thread runs the others and queues it (`Altered::deferred`, `Collected::deferred`), calls the `on_pending` wakers, and the thread runs the queue in order with `run_pending()`. `unlisten` and `forget` remove local listeners from any thread, queued runs included; `ListenerInfo::local` and the order dump mark them. egui-pop's application runs the queue once per pass, before the `On::Pass` handlers (`AppHandle::run_pending`), and asks for a pass when an emit queues work. An application supplying a bus of its own implements bus-contract 0.2.0's `Bus`, which includes these three methods (`listen_local_any`, `run_pending`, `add_pending_waker`).
- egui-pop-api, egui-pop-test: A window closed, or a detached panel used, no longer waits for an outside event when the system withholds the main window's redraw. On Wayland a compositor sends no frame callback to a window it does not show (GNOME, the main window covered by Settings or by detached panels), so eframe ran no pass of the main window, and that pass is what lets a closed window go and what draws the detached panels' windows: a closed Settings window stayed on screen frozen, a detached panel froze, until a click or Alt+Tab brought the main window forward. The new `main_wake` module keeps the main window's frames owed (`MainWake`: a repaint asked of it, or a redraw of a window that began no pass of its own; `PassCounter` counts the context's passes) and the loop paints the main window itself once one is owed past `main_wake::GRACE` (100 ms), where its present does not wait for the compositor (`main_wake::paint_safe`). egui-pop's native runner does it; a host running its own event loop uses `MainWake` the same way. `egui-pop-test`: `MultiWindow` hears the application's repaint requests as eframe does (`repaints_due`, `run_requested`: only the passes asked for, as an idle loop runs them), models a window whose redraws the system withholds (`withhold_frames`) and the loop's wake (`host_wake`).
- egui-pop-i18n, egui-pop-views: The library's mark buttons and search field explain themselves: each `ColorLabels` and `FlagToggle` button shows its name as a tooltip ("Red label", "Pick"), with the key a `CullKeymap` binds to it when given through `keys` ("Red label (6)", in English and French), or the application's own text through `tooltip`; the search field's `+` ("Add a filter"), clear ("Clear the search") and each chip's remove button show their name as a tooltip too. Colour labels are now drawn as same-shape swatches, as in Lightroom and darktable, on the marks bar and the grid's badges; `LabelStyle::Shape` keeps a shape each for colour-blind users, chosen by the application (`LabelStyle::set`) or the theme (`library.label-style`).
- egui-pop-api, egui-pop-core, egui-pop-viewport, egui-pop-views: Popups, menus and the palette are on the bus (ADR 0029). Every overlay of a window's stack (the palette, the system menu, flyouts, popovers, the Settings app's overlay, modals of the application's own) and every egui popup the stack follows (context menus, the menu bar's menus, the jobs popover, hover cards) is a popup of the registry: opening it asks its `popup.open`, closing it its `popup.close`, in the call that opened or closed it, with its owner, its window as parent, and how it closed (`WindowRequest::how`, said in `popup.closed`: `escape`, `outside`, `chosen`, `owner`, `below`, `gone`). A popup closed by a request (its window closing under it, `parent-closed`) closes in the stack (`bus::OVERLAY_STACK`) and its owner's state in that call: the popup menu (`menus::POPUP_LISTENER`, popup `menu@<window>`) and the palette (`palette::POPUP_LISTENER`, popup `palette@<window>`) now close with their window instead of moving to the main window. New in the core: `overlay::watch`, `overlay::follow_popup`, `overlay::close_anywhere`, `overlay::close_in_window`, `overlay::closing_seen`, `overlay::Change`, `overlay::Closing`; in the API: `AppHandle::name_overlay`, `bus::OVERLAY_OWNER`. So are the remaining egui popups: a toolbar's overflow (More tools), a palette group's menu, the breadcrumb's and the status bar's overflow, the viewport's zoom menu, the library filter's add menu, a table column's menu and the file chooser's folder menu each ask their `popup.open` and `popup.close`, and appear in `windows.list` while open (`overlay::follow_menu` follows the menu egui opens from a widget). Tooltips and the lists of a field (a combo box's choices, completions) stay off the bus, declared exceptions.
- egui-pop-api: A panel says when its content is not current, through the bus: `panel.state` (`bus::PanelStateSet`, a `bus::PanelStateAsk` naming the panel, its `bus::PanelState`, who asks) marks it stale (what it shows no longer matches, its work not started), updating, failed (with the reason) or ready again, from any thread (`AppHandle::request_panel_state`, or on the application's bus). The workbench's chrome shows it, never the panel: the content dimmed and a busy mark on the panel's corner and on its tab once the state has lasted `motion.spinner.delay` (a fast update shows nothing), kept at least `motion.spinner.min`; a failure dimmed with a failed mark at once, its reason in the mark's name ("Update failed: …"). A tab shows one mark (`bus::TabMark`, the highest rank wins, the busy mark first). `AppHandle::panel_state` reads it, `bus::mark_id` names its marks for tests and agents. The point is in `bus::CONTRACT` and `bus::POINTS` (`bus::PANEL_STATE_POINTS` lists it), its listener `workbench.panel_state` (`bus::PANEL_CHROME`).
- egui-pop, egui-pop-api: `runner::window(viewport)` reaches the native window of each viewport egui-pop's runner knows, by its viewport id: a `runner::Window` implementing `HasWindowHandle` and `HasDisplayHandle`, what a file chooser's parent or a surface takes. The main window's is eframe's own, known on every system from its creation; another window's once its winit id was verified as its handle. `runner::windows` lists the viewports whose window is known, and `runner::window_handle(ViewportId::ROOT)` now answers eframe's handle before the ids are verified. Experimental, with the rest of the runner.
- egui-pop-api, egui-pop-i18n, egui-pop-model: What a plugin leaves on screen when it goes is closed, greyed or kept for its return (ADR 0028). A dialog open on one of its commands, or a custom dialog it opened, is cancelled at once: `dialog.cancelled` from `egui_pop` with a `reason` ("its plugin `x` is disconnected"), and the next queued dialog shows. A toast's action naming one of its commands is greyed, its tooltip naming the plugin (`AppHandle::command_gone_with`), and alive again when it reconnects. Its panels' places are kept in the layout, dormant and saved (`SavedLayout::dormant`, `AppHandle::saved_layout`, `Layout::repair_dormant`: docked beside the same tabs, detached, floating or closed), and a panel declared again goes back there instead of to its default area. Its components, host offers and their mounts, and the mounts made while its code ran, are removed; `plugin.disconnected` counts them (`components`, `hosts`, `mounts`).
- egui-pop-api, egui-pop-model: A plugin's going is said (ADR 0028). Its disconnection leaves a `plugin.disconnected` event on the journal, with why (`removed`, `disabled`, `requirement gone`, `failed connect`) and what went by kind (commands, panels, undo steps and those mixing its values with others'), and an info line in the log. A run of one of its commands asked after it went (queued, a menu, a toast's or a job's action, an accepted dialog, a key) is a `command.refused` event naming its plugin, and so is a run of a command never declared; a key still bound to a gone command logs a warning, not an info line. The value store's new `Store::remove_owner_report` says which undo steps went with an owner, per history, and logs them.
- egui-pop-api, egui-pop-test: The screens are on the bus: a screen unplugged or plugged in, as told by whatever runs the event loop (`window::set_screens`), is said as `screen.removed` or `screen.added` (`bus::ScreenRemoved`, `bus::ScreenAdded`, a `bus::ScreenChange`: the name winit gives it, its rectangle in points, its scale), from the main window's next pass; both are in `bus::CONTRACT` and `bus::POINTS` (`bus::SCREEN_POINTS` lists them). On `screen.removed` a detached panel's window kept on the screen gone docks back (`workbench.screens`, the layout's rule, now fed with the screens' real names: a detached window keeps the name of the screen it is on), and every other window that meets no screen left (the main window, application windows, a detached window on a screen it could not name) moves onto one (`window.place`) and keeps that place. Where positions are hidden (Wayland) nothing moves. A window kept on a screen gone since the last run is repaired the same way once the screens are first told. Invariant 6, `window_invariants::ON_SCREEN` ("a positioned window meets a screen"), joins `window_invariants::RULES`. `window::screen_name_at` names the screen a rectangle is on; `window::UNNAMED_SCREEN` is the name a layout gives a screen it cannot name. `egui-pop-test`: `MultiWindow::set_screen_list` tells named screens, `MultiWindow::outer_rect` reads a window's place, and an `OuterPosition` command moves the window as a system telling positions does.
- egui-pop-api: The shell's windows are on the bus (ADR 0029). `AppHandle::open_window` is a `window.open` request owned by the application (`app`); `AppHandle::request_window_open` (Experimental) opens one under an owner of its own. The main window's close, whatever asks it (the system, its title bar's Close, `close_window` of the main window, a content moved into it closing), is one `window.close` of the main window: a before-hook on the `window.close` step may veto it (the system's close is then cancelled and nothing changes), and with another window open the window worked in last moves into the main window instead, as a `window.reparent`. Raising the main window while a window's content holds it moves that content back to its own window, a `window.reparent` with no parent (`AppHandle::request_window_reparent`, Experimental; `bus::STEP_WINDOW_REPARENT`). `window.reparent` runs `window.registry`, `window.place`, `window.focus` and the invariants, in that declared order; `window.moved` and the `window.closed` / `window.opened` it said before are said after them. `AppHandle::quit` is the main window's `window.close` with the reason `quit`: each other window is closed first by its own `window.close` (`quit`), its owner's state with it, and a veto leaves the application as it was. Closing the main window for good closes each other window the same way (`parent-closed`). The main window's registry entry leaves when it closes.
- egui-pop-core: Four bricks for layout code, experimental: `UiPop::code_text` (monospace text in the body's colour, for a log or console line), `UiPop::text_tone` (the body role in a tone's colour from the tokens, with `ui::tone_color` for the mapping), `UiPop::divider` (a rule in `border.default` between two sections, upright in a row) and `compact::RowButton` (a button small enough for a list's row, named by its words, focused by Tab, pressed with Space or Enter). The ui-index's text-role line now names the roles that exist.
- egui-pop-api, egui-pop-model: Undo, redo, jumps and cancelled groups no longer write over a value changed outside their history since the step: a settings file read back, a write that is not a step, a step in another history (the settings window's), a mixed step dropped with its plugin. Such a value keeps the outside change and is skipped. `Store::take_skipped` and `Store::take_skipped_in` list it, and the walk's answer and the `history.changed` event name it (`skipped`). Undoing one step out of order skips the same way and is refused when every value it changed was changed outside since. A group's or a gesture's step now goes before the steps made after its first write, so undoing everything comes back to where it began. A cancelled group puts back only the values still as it left them, and the first later step on a value changed meanwhile starts from the value before the group. Before, undoing all could stop on a value no state ever had.
- egui-pop-api, egui-pop-views: The viewer's web view is on the bus (ADR 0029): a native window (`web-view:<n>`, owned by `egui_pop.viewer`, a child of the window its page is drawn in), opened by its `window.open` before the backend is asked and closed by its `window.close` wherever it is dropped (page left or hidden, too small, failed, its window closed). The listener `viewer::WEB_VIEW_LISTENER` drops it in that call, so a window closing closes its web view first. New: `AppHandle::registry_window_of`.
- egui-pop-api, egui-pop-test: Application windows close one way, whatever asks (their close button, their content, `AppHandle::close_window`, `window.close`, the Settings app closing): the window is marked closed, its geometry kept, and the main window is asked for its next pass at once, which stops declaring its viewport so egui's backend destroys the system window. The paint guard now watches every application window, not only the main one: a window whose passes paint nothing under its title bar for longer than the delay logs one error naming it and its state, publishes `window.painted_nothing` (with `window`) and shows the fallback page with a Close button; a pass of a window that is already closed asks for its close and the main window's pass, and an error names it if it keeps running; a closed window the backend still lists past the delay is said (`window.outlived`) and shown hidden for one pass. `MultiWindow::hold_listed` keeps a window listed after it is no longer declared, as a backend that failed to destroy it would.
- egui-pop-api, egui-pop-hooks, egui-pop-test: An application window's close is one request on the bus (ADR 0029). `egui-pop-api` holds a bus (`AppHandle::bus`; the application may supply its own, see the bus contract) with the window and popup points (`bus::WindowOpen`, `WindowClose`, `WindowReparent`, `PopupOpen`, `PopupClose`, each taking a `bus::WindowRequest`: window, kind, owner, reason, cause). Closing an application window, whoever asks (its title bar, its content, `window.close`, `AppHandle::close_window`, `AppHandle::request_window_close`), runs the `window.close` step and then its listeners in one call, in their declared order: `window.children` (its dialogs), the owner's (`admin.window`: the Settings app closes with its window), `window.focus`, `window.registry`, `window.place`, `window.invariants` (last); `window.closed` (with owner and reason) is said after the last one, and `window.refused` when vetoed or unknown. The Settings app in its own window no longer closes in two steps (its window at once, its state at the main window's next pass, up to two seconds later), and a pass of a closed window run before the backend drops it draws the window's last page instead of nothing (a black window without its title bar on GNOME under Wayland). `AppHandle::windows_list` is the registry (`windows.list`); `AppHandle::bus_order` and `bus::order_dump` print the listeners in run order, also shown by the debug bridge's new `bus` collector, which lists every point on the bus, egui-pop's and the application's: its kind, who declared it (`by`: `egui_pop` from `bus::CONTRACT`, or `application`), whether it is declared, its description and its listeners in run order, with `missing_targets`. The hook kernel gains `ListenOpts::last` (`egui_pop_hooks::LAST`): one listener per point after every other, a second refused as a cycle. The test kit's `MultiWindow::painted` tells whether a window's last pass painted content.
- egui-pop-api, egui-pop-test: The window registry is checked against what is on screen (ADR 0029, `window_invariants`). Five rules run at the end of every main window pass and, for the ones the registry alone answers, as the last listener of every window and popup request: the registry's windows are the backend's viewports past one pass of grace (`registry-is-backend`, skipped while viewports are embedded), a shown window paints within the paint guard's passes and delay (`shown-paints`), every window and popup has an owner (`has-owner`), a popup's parent is open (`popup-has-parent`), a closed parent leaves no live child (`no-child-of-closed-parent`). A broken rule is never fixed silently: one error line naming the rule, the window, its owner and its state, one `window.invariant` event (`rule`, `window`, `owner`, `state`), and an entry in `AppHandle::broken_invariants` (`AppHandle::invariants_broken_now` for those still broken; both in the debug bridge's `bus` collector); a line says when it holds again. Detached panels' windows are now in the registry (`panel:<id>`, kind `panel`). In the test kit, `MultiWindow` lists the windows it declared as the backend does and fails the test on a broken invariant unless the test allows its rule (`MultiWindow::allow_broken`); `assert_window_invariants` does the same for a kittest harness, and scenarios gain the built-in invariant `WindowInvariants`.

### Fixes

- egui-pop-api: An agent's dry run of an undo, a redo or a jump over the value store's history (`history.undo`, `history.redo`, `history.jump` with `dry_run`) now answers as the request itself would: refused when a step it would walk changed a value the agent may not write, instead of saying it would go through.
- egui-pop-viewport: The viewport's `before_compare` hook is asked once when the "before" key goes down and once when it comes up (only after a press it let through), instead of on every frame while a vetoed key stays held, and its vetoes and redirects are kept in the state's trace as the other hooks' are.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-hooks, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-tokens, egui-pop-viewport, egui-pop-views, ortho-router: The experimental tier is marked in the API documentation, not only in `docs/stability.md`: an experimental crate, module or item shows a warning block ("Experimental: may change in any release"). The whole of `egui-pop-viewport`, `egui-pop-imaging`, `egui-pop-views`, `egui-pop-editors`, `egui-pop-platform`, `egui-pop-hooks` and `ortho-router` is marked, so are the experimental modules of the other crates (the workbench, the host, kits, tooltips, histories and the rest of stability.md's list), and the methods of stable types that reach them (`AppHandle::arrange`, `App::run`'s `host::Reply`, the value store's snapshots). Nothing is gated and nothing changes behaviour: the same items stay public, with their tier now said where users read them.

## 0.11.0 (2026-11-15)

Published: egui-pop-model 0.8.0, egui-pop-core 0.10.0, egui-pop-api 0.10.0, egui-pop-test 0.11.0, egui-pop-viewport 0.10.0, egui-pop-i18n 0.10.0, egui-pop-agent 0.5.0, egui-pop-editors 0.10.0, egui-pop-platform 0.10.0, egui-pop-views 0.10.0, egui-pop-imaging 0.10.0, egui-pop 0.11.0.

### Breaking changes

- egui-pop, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: Dialogs have a Copy button, and may carry technical details for a bug report.

  - **Copy.** A notice (`Info`) and a confirmation (`Confirm`) have a small copy icon in their bottom left corner, named and tooltipped "Copy", reached by Tab after their buttons. It puts the title and the text on the clipboard as plain text and says "Copied." a moment; Enter on it copies without answering the dialog. `.copyable(false)` leaves it out.
  - **Errors.** `Info::error(title, text)` is a notice that is an error: its details are shown by default.
  - **Details.** `.details(lines, mode)` gives a dialog key-value lines (`Details`), copied after its text under a `---` separator, `key: value` each. `DetailsMode::Hidden` keeps them off screen, `DetailsMode::Shown` shows them in a collapsed "Details" section, a read-only, monospace, selectable area holding exactly the copied lines; `DetailsMode::Auto` shows them on an error and hides them otherwise. `Info::copy_text` and `Confirm::copy_text` say what the button copies.
  - **Breaking:** `Info` and `Confirm` have new public fields (`copy`, `details`, and `error` on `Info`): a struct literal of either gives them, or starts from `Info::new` and `Confirm::new`.
- egui-pop, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: The file browser's marks can be icons: `EntryMarks::chips` puts `MarkChip`s in a corner of an entry's thumbnail, each an icon of the registry (`MarkChip::icon("phosphor:check-circle", "in your Library")`, top right by default) or a short text (`MarkChip::text("R+J", "RAW+JPG")`, bottom right), on a pill of its tone (`.tone`), in the corner chosen (`.corner`, `MarkCorner`). A chip's name is its tooltip and is said after the entry's name, as badges are. `paint_marks` gives where each chip was drawn.

  - **Breaking:** `EntryMarks` has a new public field, `chips`: a struct literal gives it, or ends with `..Default::default()`.
- egui-pop, egui-pop-i18n, egui-pop-views: The thumbnail grid and the filmstrip can carry images out (`ThumbGrid::drag_out`): a drag that starts on a cell signals `Signal::DragOut` with the selection when the cell is in it, else that image alone, for the application to set its drag payload; the rubber band then starts between cells. While it lasts the cursor shows a carry and the pointer how many images go. `Signal` gains the `DragOut` variant.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: Settings are app-wide by default: the Settings app draws no "Set for" choice unless a setting opts into a value scope, in its declaration (`Descriptor::scopes`) or a manifest's field (`Field::scopes`, where empty now means the app only). egui-pop no longer knows libraries or workspaces: the host declares its scopes with `Admin::declare_scope(ExtraScope::new(name, label, about))`, lowest first, a later one winning; `ValueScope` is now a name (`ValueScope::new`), `ValueScope::Library` and `Workspace` are deprecated and `ValueScope::ALL` is gone. The choice is labelled "Set for", with a tooltip naming each scope and which wins; `set_in` refuses a scope the setting did not opt into.
- egui-pop, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: Application windows may show the main window's bars, as VS Code's windows do.

  - **Shell bars.** `WindowSpec::shell_bars(true)` gives a window the start of the main window's title bar (the `CAPTION_START` zone: the menu button, the name or logo) and the main menu (`app.main`, when the application has a menu bar), evaluated and run in that window's context. The bars follow the window into the main window when it moves there.
  - **Greyed with a reason.** A menu command whose `when` holds only in another open window (`appWindow == 'main'`) is greyed, its tooltip saying "Only in the { window } window" (new string `egui-pop-menu-in-window`, English and French).
  - **Popups per window.** A menu opened with `menus::popup_at` from an application window is drawn in that window; it was drawn nowhere.
  - **Tests.** `MultiWindow::node` gives where a window's last pass drew a named node, and whether it is disabled.
  - **Breaking:** `WindowSpec` has a new public field, `shell_bars`: a struct literal gives it, or starts from `WindowSpec::new`.

### Features

- egui-pop-agent: The agent socket's `ui` method (and the MCP `ui` tool) gains two pointer actions: `hover` leaves the pointer over a node, so its tooltip shows after egui's delay, and `secondary_click` right-clicks it, opening its context menu. A test can now check where a tooltip or a context menu is drawn.
- egui-pop, egui-pop-core: A sensitive text setting (`Descriptor::sensitive`) is typed masked in its parameter widget, so in the Settings app too: its value never shows on screen, and the accessibility tree holds only the mask.
- egui-pop, egui-pop-core, egui-pop-i18n: `number::NumberInput`, a spin box: the value typed with its unit beside it, small up and down arrows, the arrow keys and the wheel stepping it within its range; a typed value out of range, a fraction for a whole number or a text that is not a number is refused with its reason. `param` (and so the settings form) draws an int or float whose range is wider than 1000 as one instead of a slider.
- egui-pop, egui-pop-api, egui-pop-model: Quick settings (`admin.quick`, `Ctrl+Shift+Q`, File > Quick settings): a small panel over the window it is asked in that edits settings without opening Settings. It lists the settings manifests mark quick (`Manifest::quick`), then those changed lately; typing searches every setting. Each row is the Settings app's own row, with "Set for" only on a setting that has a host level, and a link to its page.
- egui-pop-api: A read kernel (`reads::ReadKernel`): a host gives a `ReadTransport` and per-command policies (how long a value stays fresh, which events make it out of date), and the Settings app reads the commands that transport serves through it (`Admin::attach_reads`): away from the UI thread, so a page draws its labels at once and fills its values in as they come; reads are kept by command and arguments, shared while in flight, and a value is never blanked while it is read again.
- egui-pop, egui-pop-api: The Settings can edit one of the host's foci (`Admin::set_foci`, `SettingsFoci`): opened from a window, they edit that window's focus, whose store the host attaches. Once there are several foci, a header names the one edited ("Settings for") and its switch picks another (`admin.focus` for agents). A setting with no host level is the app's, the same in every focus.
- egui-pop, egui-pop-api: The Settings app keeps its values in a store the host provides (`Admin::attach_store`, the `SettingsStore` trait): loaded when attached or a scope is offered, saved off the UI thread, changes made elsewhere followed. `CompositeStore` routes each setting to the first handler claiming it, the rest to a default; `FileStore` and `MemoryStore` come ready. Store errors show in the window, and so does a notice when nothing keeps the values. `load_layer` and `export_layer` are deprecated.
- egui-pop, egui-pop-api: The system's file chooser (feature `native-dialogs`) is attached to the window it was asked from: the main window's chooser to the main window (the portal's parent window, the owner window on Windows, a sheet on macOS), where it was attached to none. A choice asked from another application window is attached to that window when its handles are recorded with `files::set_parent_window`, else to none, never to the main window. `AppBuilder::run_native` and `frame::record_native_window` record the main window's; `files::chooser_parent` tells which window a choice's chooser goes to.
- egui-pop, egui-pop-api: A wizard can run as a focus screen: `Admin::open_focus_wizard` (or `admin.wizard.open` with `"focus": true`) draws it over the main window's whole page whatever the Settings app's window setting (`admin.window`), the shell's menus, status bar and centre hidden until it ends; the title bar stays, to move or quit. For a setup run before anything else, such as a first launch. `Admin::focus_screen` and `admin::focus_screen` say whether one runs; the wizard's state answers `focus`.

### Fixes

- egui-pop-api, egui-pop-i18n: A settings page read again after a change (a command run, a refresh event) keeps showing its last rows and statuses until the new answer comes, with a small "Refreshing…" mark beside the list, instead of blanking while it reads; `Admin::refreshing` says whether a read shows its last answer.
- egui-pop-agent, egui-pop-test: A `ui` action that closes the application window it was sent to (`Escape`, a close button) is answered once the window is gone, with `"window_closed": true`, instead of the application being reported gone; a live scenario's next steps then go to the main window.
- egui-pop-agent: A `ui` request on another window than the main one is answered while the main window is idle: the agent wakes the main window by name (a wake during another window's frame no longer goes to that window), and keeps asking for the main window's frames while a request waits on another window's tree or its queued input, which also gives an immediate viewport its frames.
- egui-pop, egui-pop-api: A dialog opened from an application window (a confirmation, a form) is cancelled when that window closes, as a file choice asked from it is, instead of coming up again over the main window. A window that moves into the main window (the main window closed while it was open) still takes its dialogs there.
- egui-pop, egui-pop-api: The in-app file and folder picker opens over the window it was asked from: a choice made in an application window shows its modal there and blocks that window alone, instead of coming up over the main window; closing that window cancels the choice. `Files::owner` tells which window a choice belongs to.
- egui-pop, egui-pop-api: The Settings app opened in a window of its own draws the main window's bars, as a window opened with `WindowSpec::shell_bars` does: the title bar's start and the main menu, evaluated and run in that window, the main window's commands greyed.

## 2026-11-12

Published: egui-pop-tokens 0.2.7, egui-pop-core 0.9.3, egui-pop-api 0.9.4.

### Features

- egui-pop-api: The Settings app's window mode (`admin.window`, "Pop out") is an
  application window (`admin::APP_WINDOW`, id `settings`) rather than an
  immediate viewport: it repaints on its own, draws the application's
  title bar when the application draws its frame, keeps its size and
  place, closes alone (its close button, Escape, Close, `admin.close`),
  and moves into the main window when the main window is closed while it
  is open. Where the backend has no windows of its own (the web,
  kittest), the overlay as before.
- egui-pop-api, egui-pop-core, egui-pop-tokens: The guide shown while a side area's line is dragged far enough to fold
  it takes `side-area.fold.border-width` and `border-color` (width 0: no
  guide; a term left out keeps egui_stack's guide stroke). The edge of a
  side area lying over the centre draws the hover and drag line from
  `side-area.hover.border-*` and `side-area.active.border-*`, none without
  them. New `Kit::fold_guide_stroke`, `paint_snap_guide`,
  `paint_over_edge`, `AreaLineKit::fold`. Needs egui_stack 0.25.11.

## 0.10.2 (2026-11-12)

Published: egui-pop-tokens 0.2.6, egui-pop-core 0.9.2, egui-pop-api 0.9.3, egui-pop-test 0.10.1, egui-pop 0.10.2.

### Features

- egui-pop-api, egui-pop-test: Closing the main window while another is open moves that window's
  content into it at the window's own size and place (the position where
  the platform tells it), and the main window takes its own back when
  raised. With the application's frame (`FramePlugin::own`), application
  windows and content moved into the main window get the main window's
  title bar: title, minimize, maximize, close. `MultiWindow` gains
  `names`, `click`, `queue` and `set_outer_position`.
- egui-pop-core, egui-pop-tokens: The line between a side area and the centre takes its hover and drag
  looks from the kit: `side-area.hover.border-width` and `border-color`,
  and their `active` twins, a width of 0 drawing no line. A theme giving
  none keeps egui's widget strokes, as before. `Kit::area_line_stroke`
  tells the stroke for a sash state, `Kit::area_line` holds the compiled
  tokens. The side area's grip (`area-grip`) documents its `hover` and
  `active` fills, so a kit can keep the grip as the only cue.

### Fixes

- egui-pop, egui-pop-api: While a docked side area is resized, its content follows the sash in the same frame instead of one frame behind (egui_stack 0.25.10 is required).

## 0.10.1 (2026-11-12)

Published: egui-pop-api 0.9.2, egui-pop-i18n 0.9.1, egui-pop 0.10.1.

### Features

- egui-pop, egui-pop-api, egui-pop-i18n: The Settings app has two panes. On the left, a tree lists the scopes
  (General, Interface, Input, and those plugins add) with their sections
  nested under each; it replaces the tabs on top, which ran off a narrow
  window and pushed the page past its right edge. On the right, the
  section's page wraps to the width it gets. The divider between them is
  dragged, or moved with its arrow keys (Enter or a double click gives
  the default back), and its width is kept across reopens and runs
  (`admin::NAV_WIDTH`, `admin::nav_width`, `admin::want_nav_width`). The
  search sits above the tree; the arrow keys moving through the tree show
  the page they land on.
- egui-pop, egui-pop-api: A window moved into the main window can go back. When the main window
  is closed while another window is open, that window's content moves into
  it, as before; now raising the main window (`AppHandle::raise_window`
  with `WindowId::main()`, or `window.switch { "window": "main" }`, which
  accepts `main` meanwhile) sends that content back to a window of its own
  (its id, title, saved geometry and keys) and draws the application's
  shell in the main window again, with its title. The journal says
  `window.moved` (`to` the window's own id) and `window.opened` (`main`).
  `AppHandle::main_window` names the main window's own id whatever it
  shows.

  `AppHandle::quit` quits the application: the main window closes and the
  other windows with it, none moving into the main window. `app.quit`
  (File > Quit, Ctrl+Q) uses it, so quitting from another window ends the
  application instead of moving that window into the main one.
  `AppHandle::quitting` tells whether a quit is under way.

### Fixes

- egui-pop-api: The file browser's carousel follows the thumbnail size control: the
  entry in the middle takes that size, made smaller only when its cell
  would not fit the room. Its neighbours are spaced by the width each
  cell really takes at its own size (`EntryDrawer::cell_size`), so a
  drawer whose cells are wider than their thumbnails (a frame, a least
  width for a long name) no longer draws the middle cell over them.
- egui-pop, egui-pop-api: A click anywhere on a folded side bar's strip unfolds it, not only on its grip, and the resize cursor shows only on the band at its edge (egui_stack 0.25.9 is required).

## 0.10.0 (2026-11-12)

Published: egui-pop-core 0.9.1, egui-pop-api 0.9.1, egui-pop-test 0.10.0, egui-pop-agent 0.4.0, egui-pop 0.10.0.

### Breaking changes

- egui-pop, egui-pop-agent, egui-pop-test: A scenario names the application window its steps look at:
  `Window("import")` makes the `Ui` steps and `Expect(Tree)` that follow
  read and act in that window (`main` for the main window), until the
  next `Window`. Live, they go to that window's own tree and input; in a
  kittest harness, where the windows are embedded in the main one, to
  its embedded window. `Step` gains the `Window` variant, a break for
  code matching every step. The agent socket's `ui` method (and the MCP
  `ui` tool) takes `window` as `call` and `snapshot` do: a window of its
  own has its own tree and input, its root node named by the window's
  title, and where egui embeds the windows, a window is its embedded
  window and what is in it, and `main` the rest.

### Features

- egui-pop, egui-pop-api, egui-pop-core: Foreground layers have ranks (ADR 0026, `egui_pop::layers`): in each
  window, the areas lying over the centre and the flyouts (`Rank::Over`)
  stay under the overlays (`Rank::Overlay`), which stay under the menus,
  popups and dialogs, whatever was clicked last. A panel lying over the
  centre no longer covers an application's card once clicked. egui-pop's
  toasts, tips card and halo, hover cards, popovers, zen way out and the
  file browser's quick look take `Rank::Overlay`; an application shows
  its own overlay with `layers::area` (or ranks a layer with
  `layers::rank`) instead of calling `ctx.move_to_top`. egui_stack 0.25.8
  is required.

## 0.9.0 (2026-11-11)

Published: egui-pop-tokens 0.2.5, egui-pop-model 0.7.0, egui-pop-core 0.9.0, egui-pop-api 0.9.0, egui-pop-test 0.9.0, egui-pop-viewport 0.9.0, egui-pop-i18n 0.9.0, egui-pop-agent 0.3.0, egui-pop-editors 0.9.0, egui-pop-platform 0.9.0, egui-pop-views 0.9.0, egui-pop-imaging 0.9.0, egui-pop 0.9.0.

### Breaking changes

- egui-pop-core: An endless knob: `Knob::endless(Endless::Wrap)` for a value that wraps
  around its soft range (an angle, a hue), `Endless::Unbounded` for one
  with no bounds. Its face has no arc and no ends, twelve ticks turning
  with the value, one turn over the soft range; it takes the same drag
  modes, travel, wheel and keys (Home and End do nothing on it). Every
  slider and knob change now says how far the value moved in
  `Change::delta`: `to - from`, except on a wrapping knob, where it is the
  motion unwrapped, for a host that maps changes to nudges. To move: a
  struct literal of `slider::Change` gives `delta` too.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: A knob turns in one drag mode, chosen by the application, never by where
  the press lands: `KnobDrag` (`Vertical`, the default: up is more;
  `Horizontal`: right is more; `Both`: right and up both add; `Circular`:
  around the centre, relative to the press, so the value never jumps, and
  still near the centre). `Knob::drag` sets it for one knob; the pointer
  profile's new `options.knob_drag` (`vertical` in every shipped profile)
  for the others, carried in the sliders' `Gestures::knob_drag`. The
  centre and rim zones are gone: a press on the rim drags vertically like
  one in the middle. `Knob::travel` is the points of drag over the soft
  range in every linear mode, whatever the knob's size (200 by default).
  To move: a struct literal of `pointer::Options` or `slider::Gestures`
  gives `knob_drag` too (or uses `..Default::default()`); a knob that
  relied on its rim to turn around takes `.drag(KnobDrag::Circular)`.
- egui-pop-core: A knob's drag can hide the pointer and put it back where the press was
  when it ends, so a long drag is not stopped by the edge of the screen:
  `Knob::hide_pointer(true)` for one knob, the sliders' new
  `Gestures::knob_hide_pointer` for all (off by default). Only the linear
  drag modes hide it. Windows, macOS and X11 hide and move it back;
  Wayland hides it but refuses to move it, so it reappears where the drag
  ended; on the web it stays visible. To move: a struct literal of
  `slider::Gestures` gives `knob_hide_pointer` too (or uses
  `..Default::default()`).
- egui-pop-core, egui-pop-i18n, egui-pop-model: A slider's and a knob's right click (or the context menu key) opens a
  menu: "Type a value" opens the typed entry from the pointer, and
  "Reset" puts back the default when there is one. `Slider::menu(false)`
  and `Knob::menu(false)` turn it off for a host that gives the widget a
  menu of its own; that menu's item calls
  `slider::request_typed_entry(ctx, response.id)`. A click with the
  modifiers bound to the new `gesture.value.reset` gesture
  (`Ctrl+PrimaryClick`, as in Reason or Kontakt) resets a slider or a
  knob too; no shipped profile binds it, so a double click stays the
  reset everywhere. To move: a struct literal of `slider::Gestures` gives
  `reset_click` too (or uses `..Default::default()`).

### Features

- egui-pop, egui-pop-api, egui-pop-core, egui-pop-model, egui-pop-test: Application windows: several OS windows in one process, each almost an
  application of its own. `AppHandle::open_window(WindowSpec, content)`
  opens a window drawn by its own pass (an egui deferred viewport: an idle
  window sleeps while another animates); its content may hold `Rc` state,
  reached through a thread-local registry. The content names its window
  (`WindowUi::set_title`, sent to the system at once) and may keep it open
  on a close request. Closing the main window while others are open moves
  the one worked in last into it; closing the last quits. Each window's
  size (and position, where the platform tells it) is kept per window id
  in `windows.json`. Keys are dispatched in the window's own pass, with
  `appWindow` naming it in `when` clauses; a modal open in an application
  window blocks only that window (`overlay::block_window_among`).
  `close_window`, `raise_window`, `windows`, `window_at`,
  `active_app_window` and `window_geometry` complete the API, the
  `windows` collector lists them (`app_windows`), an opt-in
  `WindowsPlugin` adds a Window menu listing the open windows by title
  (`window.switch`, `window.close`, offered to agents), and
  `AppBuilder::multi_window` sets wgpu's present mode for several windows
  (`AutoNoVsync` on Wayland, where a FIFO present can stall them all).
  `egui_pop_test::windows::MultiWindow` drives such an application
  headless, each window's pass on its own. `Keymap` is `Clone`.
- egui-pop-core: `Knob::wheel(KnobWheel::Hover)` makes the wheel turn a knob whenever the
  pointer is over it, focused or not, for knobs in places that do not
  scroll (a strip of controls, a HUD over an image); `KnobWheel::Profile`,
  the default, follows the pointer profile as before. A touchpad's scroll
  over a slider, a range or a knob is now summed into steps, one a line's
  length, instead of one step a frame whatever its length; a mouse wheel
  still steps once a notch.
- egui-pop-core: A knob's drag takes the pointer profile's fine and coarse modifiers, as
  its wheel and arrows and a slider's drag do: Shift no longer makes a knob
  drag finer under every profile. Under the default and darktable profiles,
  Ctrl makes a drag ten times finer and Shift ten times coarser; under
  Lightroom Classic's, Shift makes it finer.
- egui-pop, egui-pop-agent, egui-pop-api, egui-pop-core: Each application window's shell is its own (ADR 0025). Toasts, dialogs
  and the command palette belong to the window they were opened from (the
  window being drawn, the one whose command opened them, the one an agent
  names, else the active one): each window stacks its own toasts
  (`Toasts::notify_in`), queues its own dialogs (one shown at a time in
  each, blocking only that window) and opens its own palette, offering and
  running that window's commands with the global ones. `modalOpen` is per
  window group (`overlay::modal_open`, `overlay::set_separate_windows`,
  `AppHandle::window_group`): a modal in an application window no longer
  makes `!modalOpen` commands refuse in the main window. The agent socket's
  `call` and `snapshot` take `window` (the active window without one), and
  `describe` lists the open windows. `window.pick` (Window > Switch to
  window…) is a quick pick of the open windows by title. A window moved
  into the main window keeps the geometry saved under its own id; the main
  window's stays under `main`.
- egui-pop, egui-pop-api, egui-pop-core: A letter a font specimen lacks is drawn as a box, never a panic.
  `fonts::sample_label` draws text in a font with the letters no face of its
  family covers drawn as boxes, whatever egui's `MissingGlyphPolicy` (under
  kittest's default, `Panic`, laying them out panicked), and
  `fonts::uncovered` lists those letters. The settings window's font picker
  draws a family's name in its own face only when the face covers it, in the
  interface's font otherwise.
- egui-pop, egui-pop-core, egui-pop-tokens: Tooltips at the pointer (`tooltip.placement: pointer`) take a horizontal
  offset, `tooltip.offset-x` (0 when not given, so today's themes keep
  their look): their corner sits `offset-x` right of and `offset` below the
  pointer (13 and 13 for GPUI's). Where the window lacks room on the right
  or below, the tooltip goes to the pointer's other side, the same distance
  away, instead of being pushed back under the pointer.
- egui-pop, egui-pop-core, egui-pop-tokens, egui-pop-viewport: Labels over images, and the axes' colours. A new kit component,
  `viewport-label`, draws a label over an image: a pill whose fill is
  translucent so the image shows through, with its text colour, radius
  and padding from the theme. An overlay's label (`Overlay::label`), until
  now bare text in the line's colour, is drawn through it, and
  `egui_pop::viewport::overlay::paint_label` draws one anywhere, for a
  HUD's readout on an image. Its text is checked to read on its fill over
  black and over white alike (`contrast::OVER_IMAGES`, part of
  `contrast::check`). New system tokens `palette.axis.x`, `.y` and `.z`
  (red, green and blue, `Tokens::of(ctx).palette.axis`) colour a view's
  axes; every built-in theme gives them, seen at 3:1 on the viewport's
  background. The Rerun-like kit gives both Rerun's values.

### Fixes

- egui-pop-viewport: A canvas's navigation hint, its hand mode indicator and the node graph's overview are drawn just above their canvas (a sublayer of its layer) instead of in the foreground order: a window, a dialog or a popup over the canvas now lies over them, where they were drawn on top of it.
- egui-pop, egui-pop-api: A menu entry's ↗ link mark (`CommandSpec::opens_link`) follows
  `menu-item.key-font-size` when a theme sets it: three quarters of the
  keys' font size across, in the keys' colour, as a glyph among them,
  instead of keeping an inline icon's size.
- egui-pop-api: The in-app file picker on Windows: a folder given with a verbatim prefix
  (`\\?\C:\…`, as `std::fs::canonicalize` returns) shows its root on the
  breadcrumbs as the drive or the share (`C:\`, `\\server\share`) rather
  than the prefix, and a path typed with `/` in such a folder is read with
  Windows' own separator, which a verbatim path requires.
- egui-pop-core: In sections sized by their content (`Sections::fill(false)`), a title or boundary drag moves the bands again when the open sections above are at their content's height: down, the section above grows past its rows, into the room under the last band; up, it shrinks to its least height. Content sizing only places the sections until a drag.

## 0.8.0 (2026-11-11)

Published: egui-pop-tokens 0.2.4, egui-pop-model 0.6.0, egui-pop-core 0.8.0, egui-pop-api 0.8.0, egui-pop-test 0.8.0, egui-pop-viewport 0.8.0, egui-pop-i18n 0.8.0, egui-pop-agent 0.2.0, egui-pop-editors 0.8.0, egui-pop-platform 0.8.0, egui-pop-views 0.8.0, egui-pop-imaging 0.8.0, egui-pop 0.8.0.

### Breaking changes

- egui-pop-agent, egui-pop-api: A new opt-in crate, `egui-pop-agent`, serves the debug bridge out of the
  process, for agents that drive a running application:

  - JSON-RPC 2.0, one message per line, with the methods `describe`,
    `snapshot`, `call` and `wait`, every call made as
    `Origin::Agent("agent-socket")`;
  - over a Unix socket in the user's runtime directory, mode 0600, in a
    directory no one else may write to (refused otherwise), or a named pipe
    on Windows;
  - off unless the application turns it on, with
    `AppBuilder::agent_socket(AgentSocket::new())` or, when the user sets
    `EGUI_POP_AGENT_SOCKET=1` (or a path), `agent_socket_from_env()`; the
    bridge is then read-only unless the application chose a mode;
  - requests are answered on the UI thread at each pass of the logic, and
    a `wait` is held by the transport until its condition holds or its
    deadline passes: the UI thread never blocks.

  `AppBuilder::chosen_debug_bridge` says which bridge mode the application
  chose, if any. See `docs/agent-socket.md`.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: A detached panel's window takes other panels as tabs, dropped on it or moved there from the tab menu.

  - **Drops on a detached window.** While a tab is dragged, a detached window under the pointer shows the drop zone the areas show (the kit's `dock-preview`, picked with egui_stack's `DropZone::at`), disabled with its reason for a panel that may not leave the main window; let go there, the tab joins the window's tabs. The window sees the pointer through the main one: always when it is embedded in it, when both windows know their place on the screen otherwise (not on Wayland).
  - **Move to window.** The tab menu lists the detached windows ("Move to window", in English and French), which works everywhere; an agent runs the new `workbench.move_to_window` command (`panel`, the focused one by default; `window`, a panel of that window), and code `AppHandle::move_to_window`. Each way is one new `workbench.join_window` step. `AppHandle::window_drop` (and the debug snapshot's `window_drop`) says which window a drag is over.
  - **Tabs in a window.** The window shows one tab bar (no splits) and is titled after the tab shown; closing it docks every panel it holds, Attach one of them docks that one, Detach gives it a window of its own.
  - **The layout document** keeps a window's first panel under `panel` and the others under `tabs`, the shown one as `shown` (`layout::Auxiliary::tabs`, `shown`, `Auxiliary::window`, `Layout::window_of`, `Layout::join_window`). Layouts saved before read as they did; an application that predates this opens the first panel in the window and docks the others.

  Migration: build an `egui_pop::model::layout::Auxiliary` with `Auxiliary::window(panel, screen, rect)` rather than a struct literal. `workbench::Change` has a new variant, `Change::JoinWindow`.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-tokens, egui-pop-viewport, egui-pop-views: egui-pop moves to egui_stack 0.25, and the kit draws the lines between panels: a kit can leave at most one line where two panels meet.

  - **`dock-body`.** The border of a panel's body in a dock is a kit component, painted through egui_stack's new `DockPainter::tab_body`: its `border-width`, `border-color` and `radius`, and a glow (`ring-color`, `ring-width`, `ring-offset`), at `rest`, under the pointer (`hover`) and for the dock's focused panel (`focus`). The default kit outlines every body in `border.default`, one point wide, with the widgets' radius, as before; a frameless area still draws none.
  - **`dock-separator`.** The line between two panels of a dock is a kit component of its own, no longer the `splitter` of `widgets::Splitter`: its `width`, and its `fill` at `rest`, `hover` and `active` (pressed or dragged), its ring at `focus`. The default kit draws it as the splitter, so the look is unchanged.
  - **The Rerun-like kit** (`examples/kits/rerun-like`) outlines no body, hides the dock's separator at rest (it shows under the pointer and while dragged) and shows the scroll bars only while the pointer is over their area. Where two areas meet, the side area's separator is the one line left; between two panels of one area, none at rest.

  Migration: egui_stack types re-exported by egui-pop, and the `DockPainter` the kit implements, are those of 0.25: see its changelog (no body border nor separator line at rest in `Style::from_egui`; `DockPainter::tab_body`). A kit that restyled the dock's separators through `splitter` sets the same terms on `dock-separator`.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: Every draggable shows a cursor for its kind of drag, hovered and for the whole drag, even once the pointer has left it, and the pointer profile can change them.

  - **Drag kinds.** `model::pointer::DragKind` names what a drag means, whatever the widget: `pan` and `scrub` (an open hand, closed while dragging), `move`, `carry` (a closed hand once it moves), `value` (a horizontal resize once it moves), `point` and `select` (a crosshair once they move), `text` (an I-beam), and the four resizes. `DragKind::cursors` gives each one's hover and drag cursors, as CSS cursor names.
  - **The helper.** `core::pointer::drag_cursor(&response, kind)`, also `UiPop::drag_cursor`, shows the hover cursor while the response is hovered and nothing else is dragged, and the drag cursor every pass it is dragged, wherever the pointer is; `hold_drag_cursor` and `hover_drag_cursor` serve a widget that follows its drag itself, and `drag_cursor_icons` reads a kind's cursors.
  - **The widgets.** The timeline's lanes had none: a fixed playhead's content (a DJ deck) now shows an open hand, closed while scrubbed or nudged; a scrub, a range and a middle-drag pan keep their cursor to the end; clips show move. Graph nodes and groups show move, a port's wire a closed hand, the canvas's pan, rubber band and wire ends keep theirs. Sliders, range sliders and the video's scrub bar, the curve editor, the colour wheels, the navigator, the graph's minimap, the thumbnail grid's rubber band, the compare view's panes, a tree's drag and drop, a palette's tabs and the code editor (an I-beam over its text) gained theirs; splitters, dock and palette edges, dialog grips, bands, item handles (now move), timeline markers and trim handles and the histogram go through the helper.
  - **Profiles.** A `pointer-profile` document may give `drag_cursors`, by kind (`{"move": {"hover": "default"}}`); `PointerMap::drag_cursor` resolves them. Blender / node editors keeps the arrow over what can be panned or moved, as Blender does.

  Migration: `Profile` and `PointerMap` gain a `drag_cursors` field; a struct literal of either needs it (`Default::default()`, an empty map).
- egui-pop, egui-pop-api: The in-app folder chooser offers Finder's column view: its mode switcher
  has `details` and `columns` (and `thumbnails` with previews). The path's
  folders stand side by side, the highlighted folder's subfolders after
  them; Right goes into a folder, Left back to the parent, a click in
  another column goes there, and the folder selected (else the folder
  shown) is the answer. `PickerView` gets `Columns` and is now
  `#[non_exhaustive]`; `FilePicker::views` lists the views a picker offers.
- egui-pop, egui-pop-i18n, egui-pop-imaging, egui-pop-test, egui-pop-viewport: The node graph editor's wires are targets of their own. Hovered (within
  6 points, 12 on a touch screen), a wire is drawn thicker with its ports
  ringed and a tooltip naming its ends; a click selects it, Ctrl or Shift
  adds it; Delete removes the wires selected as one `Edit::Disconnect`;
  its menu disconnects it or selects the node at either end; a drag on it
  moves its nearer end, one `Edit::Connect` whose `replaces` holds the old
  wire (dropped nowhere: a disconnect). From the keyboard, Tab past a
  connected input reaches each of its wires (Delete, Enter and Shift+Enter
  pick its input or output end up, Escape), each an AccessKit button
  described as "wire". `GraphState::selected_edges` holds the wires
  selected; `graph.select` takes `edges`, `graph.read` gives
  `selected_edges`, and `graph.edit`'s `connect` honours `replaces`.

  To move: `Request` gains `SelectWires` and `GraphEvent` gains
  `WireSelection` (`graph.wire_selection_changed` on the journal), and
  `Request`, `GraphEvent` and `Edit` are now `#[non_exhaustive]`, so later
  edits and requests will no longer be breaking: a `match` on any of them
  outside the crate needs a wildcard arm (`_ => {}`; an edit the
  application does not know is best ignored). `graph.select` with `nodes`
  alone now also clears the wires selected.
- egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-viewport, egui-pop-views: Text placed in a translated string stays as it is written: a folder
  named "2026" no longer shows as "2,026", nor "007", "1e3" or "3.14" as
  numbers. `strings::tr_args` and `lookup_args` now place their text
  arguments verbatim; a count or a size to write as the language writes
  numbers goes through the new `strings::tr_with` (`lookup_with`,
  `fill_with`), whose arguments are typed `strings::Arg` values,
  `Arg::Str` or `Arg::Num`, built with `into()` from text or a number.
  `Strings::get_args` takes `Arg`s: a provider formats `Arg::Num` only.
  Every count egui-pop shows (jobs, errors, selections, tree and log
  filters, graph and curve values, wizard steps and the rest) is passed as
  a number and still formatted per locale.
- egui-pop, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: The workbench's areas share one egui_stack dock space (egui_stack 0.25.1): a tab dragged from one area to another gets the drop zones it gets inside one.

  - **Any zone between areas.** Over another area, the middle of a group joins its tabs, an edge splits the group on that side, a tab bar takes the tab between two tabs, with the same preview as inside an area. Before, a tab dropped on another area could only join the end of its first tabs.
  - **Refusals with their reason.** An area a panel stays out of shows the zone disabled, with the reason ("Log stays out of the start side bar"); a drop there changes nothing.
  - **Closed and bare areas.** A closed side or bottom area is still offered along the areas' edge, and an area drawn bare (a zone alone) over its whole rect: a tab dropped there joins its tabs.
  - **Still a step.** A tab dropped in another area is moved through `workbench.move`, run after the drop: a plugin's veto puts it back where it was, a redirect sends it where the step says. `workbench.move` for a panel already in the area now keeps it where it is.
  - **The drop hint** (`AppHandle::drop_hint`, the debug bridge's `workbench` collector) says what the dock resolved: `DropHint::zone` (an egui_stack `DropZone`: `Center` joins tabs, an edge splits) and `index` among the tabs it would join, its rect where the zone is drawn; `preview`, the ghost tab, is now a palette's only. `DropHint` is `#[non_exhaustive]`.
  - **Saved layouts** keep their shape: each area's tree becomes its dock, so a layout saved before reads as it did.

### Features

- egui-pop-model: `egui_pop_model::admin`: the administration app's declarative form tree
  (`docs/design/admin-forms.md`). A `Manifest` (versioned, `FORMAT` 1)
  holds scopes, sections, groups and their items: fields of the ten kinds
  (bound to `settings/<id>` or a task's draft), actions (a command and an
  argument template, `${field}`), statuses, callouts and registered widget
  kinds. Rust builders write it, it round-trips through JSON, a newer
  format is refused, and `Manifest::check` leaves out what does not resolve
  with a diagnostic. `Tree` merges manifests and resolves deep links
  (`scope/section/key`, or a setting id alone). `admin::hooks` registers
  the hooks a manifest names (validate, choices, preview, transform,
  confirm, status), which compute and never draw; `admin::layers` keeps
  the value scopes (app, library, workspace, and the run's overrides, read
  only) with the origin of each value; `admin::generate` builds the pages
  of the declared settings.
- egui-pop-api, egui-pop-model: Administration app: a setting a manifest places is no longer also
  generated on its prefix's page (`Manifest::bound_settings`), so it shows
  once, where the manifest puts it.

  The default scopes leave room between their orders (General 0, Interface
  10, Input 20, Developer 110) and `Manifest::scope_at` places an
  application's scope among them, so Developer stays last.
- egui-pop-api, egui-pop-model: Administration app, slice 2. Record lists and tables (`Item::List`,
  `Item::Table`, `Records`): rows read from a `read_only` command or a
  `records` hook, with columns, a tone per row, row actions (`${row.<key>}`)
  and an empty state. Statuses read `read_only` commands, once, and again
  after a command that changes something or an event they name. `when`
  hides a node and `enabled` greys it with its reason (`Clauses`), read
  against the context keys and the section's values (`form.<id>`). Rows
  keep their controls inside the page and wrap their help, in search too.
- egui-pop-api, egui-pop-model: Administration app, slice 5. Row fields (`RowField`): a record's value
  as a toggle, a text or a choice in a list or table, written through a
  command naming the row and the value (`${value}`). Actions may declare a
  confirmation (`Confirmation`), asked with the dialogs' Confirm before
  their command runs; a `confirm` hook is asked too. Meter columns
  (`CellKind::Meter`). Row clauses read the record (`row.<key>`), an object
  answer is one record, and a deep link marks and scrolls to a record.
- egui-pop-api, egui-pop-i18n, egui-pop-model: `Ctrl+,`, File > Settings and `app.settings` open the Settings app,
  now in `DefaultPlugins`. The settings window's own pages are its pages,
  as registered widget kinds: Input › Keyboard shortcuts (`shortcuts`),
  Input › Pointer gestures (`gestures`), Interface › Fonts (`fonts`) and a
  page per custom settings page (`settings-page`; `app.settings.page`
  opens it there). A widget names the settings it edits in its options'
  `settings`, so they are not generated again. The window opens from
  General › Advanced (`app.settings.window`). A plugin added on its own
  takes the place of a group's with the same id. A refresh also forgets the reads still in flight, so a page sees a change made right after it asked.
- egui-pop-api, egui-pop-i18n: The Settings app (`egui_pop_api::admin`, `AdminPlugin`): every declared
  setting as full pages generated from the declarations, with no
  hand-written page. The scopes (General, Interface, Input, Developer, and
  those manifests add) are tabs on top, their sections a left panel, and a
  search at the end of the tab row finds settings in every scope, editable
  in place under their breadcrumb. It opens as an overlay of the whole main
  window or, with "Pop out", in a window of its own; the mode used last is
  the `admin.window` setting. Each row has a modified bar, an origin tag
  (`library`, `workspace`, `command line`), its reset of the layer shown and
  a "Set for" menu when the application opens a library or a workspace
  layer (`Admin::offer`, `Admin::load_layer`, `Admin::export_layer`); values
  apply live and are undone with the settings' history, and the user's
  settings file keeps the user's own value under a layer's. A command line
  override (`Admin::set_run`) is shown, never edited. Manifests
  (`Admin::manifest`) add scopes and sections rendered from data (fields,
  actions running their command with the argument template, statuses from
  hooks, callouts), hooks are registered by name (`Admin::hook`) and widget
  kinds have a stub registry (`Admin::widget_kind`). Commands: `admin.open`
  (`{"path": "scope/section/key"}`, `{"key": "<setting id>"}`, `{"mode":
  "overlay" | "window"}`), `admin.close`, `admin.popOut`, `admin.set` and
  `admin.reset` (a value in a scope); the `admin` collector shows the
  resolved tree. Every row is a named node for assistive technology. The
  settings window stays, with `Ctrl+,`, until the migration replaces it.
  Its strings are in English and French.
- egui-pop-api, egui-pop-i18n, egui-pop-model: The Settings app's search reaches inside its pages: it finds the
  commands of the shortcuts and gestures editors by name and by key, the
  settings a custom page edits, and the sections by their title and
  keywords. The left panel lists each section found with the items found in
  it; choosing one (or "Show" on the page of results) lands on its page,
  the item marked and scrolled to, and said selected to assistive
  technology. A widget kind registers its search with
  `Admin::widget_search`, and reads the item landed on with
  `Admin::marked` and `Admin::take_key`. A custom page claims the settings
  it edits, so they no longer show a second time on a generated page; drawn
  with `settings_window::setting_row` in the Settings app, they take the
  app's rows (value scopes, origin, modified bar). A deep link to such a
  setting (`admin.open {"key": …}`) lands on its page.
- egui-pop-api, egui-pop-i18n, egui-pop-model: The Settings app gains the wizard kit: a multi-step flow declared in a
  manifest (`Manifest::wizard`, `Wizard::step`), each step built as a page
  is, its draft fields (`Field::draft`) with their own default, choices,
  range and `required`. Next is greyed with the step's first blocking
  problem (the field's own checks, its `validate` hook, the step's), shown
  under its field and beside Next; a step may be conditional (`when`) or
  optional (Skip); a summary lists every value with "Change"; Finish runs
  the wizard's command with the draft. Cancel and Escape ask first once
  something was entered. The stepper says "Step 2 of 4, …" to assistive
  technology; Enter (nothing focused) and Alt+N go next, Alt+B back. Agents
  drive it with `admin.wizard.open`, `set`, `next`, `back`, `skip`, `go`,
  `finish` and `cancel`, and `admin.open {"wizard"}`; the `admin`
  collector shows the flow. The gallery's settings page has a greeting
  wizard.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-test: Agents can discover every capability with its schemas and wait on the
  application:

  - a collector action may carry JSON Schemas of its arguments and its
    result (`FnCollector::schema`, `FnCollector::result_schema`,
    `Collector::schemas`); `debug_describe` lists them;
  - `AppHandle::debug_capabilities()`, and the new `bridge.describe`
    action, list every collector action and every command as one list,
    under protocol 1 (`DebugBridge::capabilities`, `PROTOCOL`);
  - `bridge.wait` checks a journal event (`event`, `cause`), whether the
    application is settled, or the first of several; in Rust,
    `AppHandle::wait_met` and `AppHandle::settled` (`egui_pop_api::wait`);
  - `egui_pop_test::wait::wait_until` and `settle` step a harness's
    frames until the condition holds, or until a deadline.
- egui-pop-test: Scenarios run live, against a running application over its agent
  socket: `egui_pop_test::scenario::live::LiveRunner` and the
  `egui-pop-scenario` command line (Unix). Calls, waits, value and journal
  expectations and shots work as in-process; `$name` variables fill the
  arguments; a shot keeps every collector's snapshot as JSON and, given
  the application's screenshot capability, a picture. The invariants
  `NoErrorToast`, `NoFailedCommand`, `NoUnknownCommand`, `NoMissingText`
  and `NoPanic` (the application is gone) are checked after every step.
  `Ui` steps stay in-process for now.
- egui-pop-agent, egui-pop-api: `egui-pop-agent` serves the agent socket as an MCP server, behind the
  new `mcp` feature (on `rmcp`):

  - the binary `egui-pop-agent-mcp <socket>` speaks MCP over stdio and the
    socket's JSON-RPC to the running application;
  - its tools are generated at run time from the application's `describe`:
    one per capability offered to agents (name sanitised for MCP, its
    description, its args schema or an object schema made from the
    example, its result schema as the output schema), plus `snapshot` and
    `wait`; a command's tool runs it and answers its result;
  - `egui_pop_agent::mcp::McpBridge` implements rmcp's `ServerHandler`
    over a `Backend`, and `mcp::tools` makes the tools from a `describe`
    reply.

  The socket's `snapshot` is now refused when the debug bridge is `Off`,
  as its calls are. `AppHandle::debug_bridge_mode` says the bridge's mode
  now. See `docs/agent-socket.md`.
- egui-pop-test: Scenarios: tests written as RON data and replayed headless
  (`egui_pop_test::scenario`, `docs/scenarios.md`). A scenario calls the
  capabilities `bridge.describe` lists, waits on the journal or for the
  application to settle, clicks, types, presses keys and scrolls through
  egui_kittest, checks the tree, a collector's value or the journal, and
  keeps shots; `test.*` fixtures set up its world. After every step the
  runner checks invariants (`NoErrorToast`, `NoFailedCommand`,
  `NoUnknownCommand`, `NoPanic`, `StableWindows`, `FrameBudget`,
  `NoMissingText`, and the application's own), which a scenario lifts by
  name. A failure names the step, what broke, the journal's last events
  and the accessibility tree. `scenario::run_dir(build, "tests/scenarios")`
  runs a folder.
- egui-pop-agent, egui-pop-i18n: The agent socket can follow a setting: `developer.agentSocket` (off by
  default, "Lets local programs drive this app (read-only unless the app
  allows more)", in English and French) starts the socket when turned on
  and stops it, its file removed, when turned off, live.
  `AgentSocketExt::agent_socket_on_setting` declares it;
  `AgentSocketExt::agent_socket_from_env_or_setting` turns the socket on
  with `EGUI_POP_AGENT_SOCKET` whatever the setting says, and follows the
  setting otherwise. A client still connected when the setting turns off
  is refused.
- egui-pop-agent, egui-pop-test: Agents read and drive the interface of a running application through
  its agent socket:

  - the socket's `ui` method: `tree` lists the accessibility tree of the
    frame just drawn, `click`, `type`, `key` and `scroll` act on a node
    found by label and role, as raw egui events queued into the next
    frames (headless or on a desktop); acting needs the bridge on;
  - the MCP server offers it as the `ui` tool;
  - live scenarios run `Ui` steps and `Expect(Tree)` over it.
  - a scenario's node may be picked among several with `nth`, in
    reading order (`Ui(Click(label: "Import", nth: 0))`).
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-model, egui-pop-platform, egui-pop-test: Shorter ways to write an application, found while building a real one:

  - `Ctx::value(path, descriptor)` declares a value of the application's
    state, owned by the plugin, in one line, as `Ctx::setting` does for a
    setting.
  - `SettingId::path()` gives a setting's store path (`settings/<id>`);
    `AppHandle::setting::<T>(&id)` and `AppHandle::value::<T>(path)` read
    a setting or a value.
  - `AppHandle::group(origin, label, |g| ...)` and, in a command,
    `Call::group(label, |g| ...)` make the writes of one action one undo
    step: the group is ended when the closure returns `Ok`, cancelled
    (every write put back) on `Err` or a panic. It goes through the host
    (`Host::begin_group`), so a host keeping its own history sees it;
    inside a command, while the host dispatches, it goes through the new
    `Host::groups` (`host::Groups`), which a host keeping its own history
    gives (the default `begin_group` and `end_group` use it too). A
    refusal turns into a `String` with `?` (`From<Refused> for String`).
  - `param::bound(ui, store, path)` draws the editor of a store's path
    with the descriptor it was declared with.
  - `Origin` implements `Display` (`user`, `agent:<session>`...), the
    names `host::source_of` gives.
  - `AppHandle::palette_search(query)` ranks the palette's entries as the
    palette does.
  - `egui_pop::api::dirs::config_dir(app)` (also in
    `egui_pop_platform::dirs`) is the user's configuration folder, and
    `AppBuilder::persist_in_config(app)` keeps the settings, the layout
    and the window's place there.
  - `egui_pop_test::app_snapshot` builds a snapshot harness, or skips with
    its reason where pictures are not compared (no adapter, or a GPU
    rather than lavapipe; `EGUI_POP_SNAPSHOT_ANY_GPU=1` compares on any
    GPU); `try_shared_setup` and `snapshot_skip_reason` say why.
- egui-pop, egui-pop-platform: Several apps in one process (tests, a simulated desktop) keep their logs and crash reports apart.

  - **`LogsPlugin::install(false)`** keeps the logs the app's own: they are not made the `log` facade's logger, so they hold only what is written to them (`Logs::write`) and no line logged by another app of the process. On by default, as before.
  - **Crash reports** quote the app's own logs (its `LOGS` service: their path, and their tail in a panic), no longer the logs the process installed last. A `CrashPlugin` with `hook(false)` no longer receives the panics the process's hook catches for another app.
- egui-pop, egui-pop-api: `AppBuilder::bare_strips(&[Area])` keeps a side area's folded strip to
  its grip glyph: no icon (or title's first letter) per panel, the strip
  `area-strip.width` wide, a click unfolding the area as before.
  `AppHandle::bare_strip(area)` says which areas are bare, and
  `workbench::strip` lists no icon for them.
- egui-pop, egui-pop-core, egui-pop-tokens: A theme sets where text sits in its row: `font.baseline-offset.ui` and
  `font.baseline-offset.mono` (numbers, 0 in every built-in theme) draw a
  family's glyphs that share of the size lower (negative: higher),
  through egui's `FontTweak::y_offset_factor` on each face of the family;
  the row keeps its height. A theme matching another toolkit's text sets
  one value. `Tokens::font.baseline_offsets` holds them;
  `fonts::BaselineOffsets` and `fonts::install_with_offsets` install the
  families with them, and `fonts::install` keeps the offsets installed
  last.
- egui-pop-api, egui-pop-core, egui-pop-i18n, egui-pop-model, egui-pop-viewport, egui-pop-views: The image viewport and plots move like the node graph: the image
  viewport takes the canvas navigation commands (`view.fit`,
  `view.zoom_in`, `view.zoom_100`, `view.pan_*`, `view.hand`...) and
  their keys, is the canvas in use (`canvasActive`) under the pointer or
  with the keyboard, and pans in hand mode from anywhere, a handle
  included; plots take the same commands as the canvas in use. Two
  fingers on a touch screen pan every canvas, and a pinch zooms it.

  A zoom control for any canvas, `navigation::CanvasZoom`: zoom out, the
  zoom in percent with a menu (fit, frame the selection, 100 %, steps),
  zoom in and hand mode, sending the canvas commands (a step is
  `view.zoom_to:<percent>`); `GraphOutput::canvas` and
  `ViewportOutput::canvas` name the canvas it drives, and each canvas
  publishes its zoom (`egui_pop_core::canvas::zoom`). Hand mode now lives
  in `egui_pop_core::canvas`.

  The navigation keys are the pointer profile's: a profile document's
  `view_keys` (Photoshop's Ctrl+1 and Ctrl+0, darktable's Alt+1 and
  Alt+3, Document's Shift+1 and Shift+2, Blender's `.`), loaded into the
  keymap with its gestures, so the shortcuts editor shows them and the
  user rebinds them. `PointerMap::view_keys` gives those in force;
  `NavKeys` is now a list of bindings read from it, and a canvas leaves
  the keys to an application's keymap (`PointerMap::keys_dispatched`).
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-i18n, egui-pop-viewport: One navigation model for canvases larger than their view
  (`egui_pop::viewport::navigation`), on the node graph first:

  - **Hand mode**: H toggles it (Space held does the same for a moment);
    a primary drag then pans from anywhere on the graph, for a pen, a
    touch screen or a mouse without a middle button. The grab cursor and
    an indicator in the corner show it.
  - **Navigation commands** in the palette, with keys, agent-callable:
    `view.fit` (Shift+1; Home on the canvas), `view.frame_selection` (F
    everywhere; Blender `.`, Document Shift+2), `view.zoom_in`,
    `view.zoom_out`, `view.zoom_100` (Ctrl and `+`, `-`, `0`),
    `view.pan_left`, `_right`, `_up`, `_down` (Ctrl and the arrows) and
    `view.hand` (H). They go to the canvas under the pointer or with the
    keyboard (`egui_pop::core::canvas`; the `canvasActive` context key);
    on a widget alone, the canvas reads the same keys itself.
  - **The overview**: the graph's minimap shows in the bottom-right corner
    when the graph is much larger than the view (`GraphEditor::overview`).
  - **The view kept** across sessions: `GraphEditor::keep_view(id)`.
  - **A one-time hint** on a canvas's first use ("Middle-drag, Space+drag
    or H to pan · Ctrl+wheel to zoom · F to frame"), dismissed by the
    first pan or a click, remembered (`GraphEditor::hint(false)` turns it
    off).
- egui-pop, egui-pop-api, egui-pop-core: A dialog's footer stays whole in the window. The in-app file chooser
  laid its toolbar, list and footer one after the other in a room of a
  set size, so a short window (or an empty folder's "nothing matches"
  line) pushed its buttons below the dialog's edge; its footer now keeps
  its whole height at the bottom and what is above it scrolls when the
  room runs short. A custom dialog's body is held to what the window
  leaves under its header and above its buttons, and the settings form to
  the modal's room. `overlay::dialog_chrome` is what a dialog's frame
  takes around its content (its padding and its widest border of any
  state, which a resizable modal did not count), and
  `overlay::DialogLayout` lays a dialog's content out footer first, for
  an application's own dialogs.
- egui-pop, egui-pop-core: The slider's other forms. `Slider::vertical` turns a slider into a
  fader (up is more, the value at the top, the label at the bottom, the
  same gestures and history). `knob::Knob` is a rotary knob with the
  slider's terms and history: drag up or around, Shift finer, the wheel,
  keys, typed entry, double click to reset. A slider now shrinks to its
  room (at least `slider::MIN_WIDTH`, 24 points): the label goes to the
  tooltip, then the unit (`Slider::compact`); `Slider::size` sets it.
- egui-pop-api, egui-pop-i18n: The file browser gets two modes. `carousel` shows the focused entry large
  in the middle and its neighbours smaller on each side; Left and Right, or a
  click on a neighbour, bring an entry to the middle. `agenda` files the
  entries by day, the newest first, one heading per day (when the entry was
  taken, else when it last changed) and the entries without a time last; the
  arrows move across the days. `ViewModes::built_in()` now has details,
  thumbnails, filmstrip, columns, carousel and agenda, so its switcher is a
  menu; the strings are in English and French.
- egui-pop-api, egui-pop-i18n: The file browser gets Finder's column view, `columns`: one column per
  folder of the path, from the browser's root (`FileBrowser::with_root`)
  down to the place, then the focused folder's entries or the focused
  file's thumbnail. Up and Down move in a column, Right enters the focused
  folder, Left goes back to the parent, a click in another column goes to
  that folder. `ViewModes::folders()` gives the folder chooser's modes,
  details and columns; `ViewModes::built_in()` every built-in mode.

  A mode that needs the path sets `ModeNeeds::hierarchy`: the browser lists
  the place's ancestors and the focused folder, hands them over in
  `ModeContext::ancestors` and `ModeContext::peek` (with `ModeContext::place`),
  and follows the mode's `ModeOutput::reach` and `ViewMode::travel`.
  `BrowserOutput::place_changed` says the place changed. The mode's name is
  translated (`egui-pop-files-mode-columns`, in English and French).
- egui-pop, egui-pop-api: A file browser with pluggable view modes (`files::browser`), the first step
  of one browser for every file dialog and an import window:

  - `FileSource`, paged and streamed entries with errors (`FsSource` over a
    `FileSystem`);
  - `ViewMode` and its registry `ViewModes`, with the built-in `details` and
    `thumbnails` modes;
  - `ThumbnailProvider`, requests with a size and a priority, cancelled when
    not renewed (`PreviewThumbnails` over the preview providers);
  - `FileBrowser`: selection, focus, keyboard per mode, type-ahead, and a
    mode switcher remembered under the browser's id.
- egui-pop-api, egui-pop-i18n: The file browser takes drops (`FileBrowser::with_drops`): files dragged
  inside the app (`DraggedPaths`) or from the system go to a folder entry,
  the folder shown or an app's own target, lit while hovering, refused or
  accepted by the app, out as `BrowserOutput::dropped`. The columns mode
  lists each column off the interface thread (`ColumnListings`, also the
  picker's), streams entries with a busy row, and cancels listings the
  focus left. The agenda groups by day, month or year (toolbar,
  Ctrl+Up/Down), collapses groups (click, Ctrl+Left/Right), and computes
  its dates once per listing.
- egui-pop-api, egui-pop-i18n: The file browser gets a filmstrip, `filmstrip`: one virtualised row of
  thumbnails under a large view of the focused entry, Left and Right along
  the strip, the large view's thumbnail asked first. Quick look opens a
  large view of the focused entry over the entries with Ctrl+Y, or Space
  when an entry has the focus; the arrows move behind it, and Escape, Space
  or Ctrl+Y close it. `ViewModes::built_in()` now has details, thumbnails,
  filmstrip and columns; the strings are in English and French.
- egui-pop-api: The file browser marks entries as the application sees them
  (`FileBrowser::with_marks`): `EntryMarks` gives badges, drawn on a
  cell's thumbnail and after a row's name and said with the name to
  assistive technology, and dims an entry (a photo already imported).
  `FileBrowser::set_selection` sets the selection from the application
  (an import's "select this day"). `ModeContext` and `PlainDrawer` take
  the marks (`marks`).
- egui-pop, egui-pop-api, egui-pop-i18n, egui-pop-model: The file choosers use the file browser's modes: the in-app picker's list and
  grid are its `details` and `thumbnails` modes, picked with the browser's
  switcher (a segmented control up to four modes, a menu beyond, translated
  labels, icons from the registry) or `Ctrl+1` to `Ctrl+9` (`file.view.mode<n>`
  commands). Each dialog reopens in the mode it last used, kept in the host's
  store (`files::view_for`); `settings/files.view` reads `list` and `grid` as
  `details` and `thumbnails`. A gallery page shows a `FileBrowser`.
- egui-pop, egui-pop-tokens, egui-pop-viewport: The node graph's hovered and selected wires are easy to see, even short
  ones between close nodes. A selected wire is drawn thicker in the accent
  colour over a soft glow, with larger handles near its ends and its two
  ports ringed; a hovered wire is drawn thicker and lighter and the pointer
  becomes a hand. New tokens, given by every built-in theme and
  contrast-checked against the canvas: `graph.wire-hover.color` and
  `.width`, `graph.wire-selected.color`, `.width`, `.glow`, `.glow-width`
  and `.glow-opacity`.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-model, egui-pop-tokens, egui-pop-viewport, egui-pop-views: A draggable shows its drag cursor hovered only when dragging is its only action; where a click does something, the arrow stays until the drag starts. The widget, the pointer profile and the kit can each change the cursors and that rule.

  - **The rule.** `model::pointer::HoverPolicy` says when a kind's hover cursor shows: `only-action` (every kind's default but `text`'s: only when nothing happens on a click or a double click), `always` (text's I-beam) or `never`. Whether an element clicks is read from its response's sense; `DragCursorFor::clicks` says it otherwise. Splitters, side area, flyout and palette edges, dialog grips, item handles, the histogram and a view frame keep their hover cursor; timeline lanes and DJ decks (a click seeks), clips, markers, trim handles, graph nodes and bands (a click selects), and the compare view's panes (a double click fits) show the arrow until dragged.
  - **Split kinds.** `DragKind::SplitColumns` and `SplitRows` (a column and a row resize) are the splitters' and the side areas' and flyouts' edges. The navigator's and the graph minimap's view frame show move, the arrow elsewhere on them (a click jumps there).
  - **Three levels**, the most specific winning: `core::pointer::drag_cursor` returns a `DragCursorFor`, applied when dropped, with `.hover(cursor)`, `.dragging(cursor)` and `.hover_policy(policy)`; a pointer profile's `drag_cursors` take a `policy` beside `hover` and `drag` (`PointerMap::drag_cursor_over`); a kit gives `drag-cursor.<kind>.hover`, `.drag` and `.policy` (`kit::DragCursorKit`, the default kit giving every kind's own). `core::pointer::resolve_drag_cursor` gives the result; `hover_drag_cursor` takes whether the element clicks.
- egui-pop, egui-pop-api, egui-pop-core: A kit part's content no longer moves when its state changes: a state
  restyles a part by paint alone (fill, border colour and width, radius,
  ring, shadow), and the layout keeps room for the widest border any state
  gives, the border at rest then present but invisible. A selectable row
  or a toggle chip whose border appears under the pointer (the default
  kit's `selectable-row`) kept its text in place only at rest; it now
  keeps the same size and text position in every state (#236).
  `Component::show` lays its content out the same way in every state, and
  `Component::border_room` gives the room a widget keeps for the border.
  `Kit::components` walks every component of a kit.
  `SelectableRow::steady` is deprecated: every row is steady now; drop
  the call.
- egui-pop, egui-pop-core, egui-pop-tokens: A sixth log level, past error: `palette.log.critical`, the critical level
  some loggers add (Python's `logging`, Rerun's text log), last in
  `egui_pop_tokens::LOG_LEVELS` and `LogPalette` (`critical`, and in
  `levels()`). `pop-dark` aliases it to `{red.12}`, danger's red at its
  scale's high-contrast text step, so every built-in theme gives it; it is
  checked as text on `surface.canvas` and `surface.panel`. The Rerun-like
  kit gives it Rerun's critical red.
- egui-pop, egui-pop-api: A theme draws a menu's keys and notes smaller than its labels with
  `menu-item.key-font-size` (a dimension); without it they keep the
  labels' size. The docs say which text style menu labels follow: egui's
  `Body`, as egui's own menus.
- egui-pop, egui-pop-api, egui-pop-model, egui-pop-tokens: A theme sets a menu's metrics: `menu-item.height` (a row's least
  height), `menu-item.padding-x` and `padding-y` (the room around a
  label), `menu-item.width` (the menu's least width, instead of the
  popup's 200 points) and `menu-item.separator-inset` (0: separators
  across the whole menu). A `menu-item-gutter.width` of 0 now keeps no
  gutter (it fell back to the default width). `CommandSpec::menu_note`
  ends a command's menu entries with a muted note in the keys' column,
  and `CommandSpec::opens_link` with a ↗. Nothing set, menus look as
  before.
- egui-pop, egui-pop-api: The in-app picker draws its list and grid through the file browser's
  `details` and `thumbnails` modes: one rendering path. A mode lays the
  entries out (virtualised, the focus kept in view, the keys' moves, the
  thumbnails asked in reading order) and an `EntryDrawer` draws each entry:
  the browser's `PlainDrawer`, or the picker's own, with its sortable column
  headers, its groups' badges and the highlight its field drives.
  `ModeContext` gains `drawer`, `max_height`, `name` and `many`;
  `ModeOutput` gains `focused` and `columns`.
- egui-pop, egui-pop-views: Plots draw series of millions of points: decimation per pixel column.

  - **Decimated by default.** A line, a stepped line or an error band with more than `DECIMATION_THRESHOLD` points in view (1000) is drawn from at most four points a pixel column (its first, lowest, highest and last, in order), which cover the same pixels as the full series at the current zoom; a band keeps each column's lowest minimum and highest maximum, over the same columns. `Plot::decimation(None)` draws every point, `Plot::decimation(Some(n))` sets the threshold. The approach follows Rerun's time series view.
  - **The points in view only.** A series sorted by x (a time series) is read in the x range in view, found by binary search, so a pass costs the points in view rather than the series' length; a series not sorted by x is drawn whole, as before.
  - **The true sample under the pointer.** `PlotOutput::hovered` and the values at the pointer are read in the full series, never in the points drawn, by binary search on a sorted series; `values_at` no longer copies a series.
  - **The collector** says each series' `drawn`, the points handed to the drawing this pass.
- egui-pop, egui-pop-i18n, egui-pop-tokens, egui-pop-views: Plots over a timeline's time, and two new parts for the plot's look.

  - **Time on the x axis.** `Plot::time_scale(TimeScale)` puts the x axis in a timeline's scale (seconds, timecode, bars and beats): x values are seconds, the ticks and labels the timeline ruler's for the span in view and the plot's width.
  - **A time cursor dragged both ways.** `Plot::timeline(&mut TimelineState)` takes the timeline's scale, shows its playhead as the time cursor, moves the playhead when the cursor is dragged, and shades its range (in the `timeline.range.*` colours, the edges by whether it loops). Without a timeline, `Plot::drag_cursor(true)` makes the cursor draggable and `PlotOutput::cursor_dragged` says where it went; `PlotOutput::cursor_hovered` says the pointer is on it; `Plot::highlight_range` shades a range. A draggable cursor is a slider named "Time cursor".
  - **Stepped lines and error bands.** `Kind::Steps` (`Series::steps`) holds each value until the next point; `Band::new(series, [[x, min, max], ...])` with `Plot::bands` fills between a minimum and a maximum in its series' colour.
  - **Entity colours.** `Series::entity(path)` takes the categorical palette's slot a stable hash of the path gives (`entity_slot`, FNV-1a), the same in every plot, run and platform.
  - **Values at the pointer.** `PlotOutput::values` (`ValuesAt`, `values_at`) is every line's value at the pointer's x, else at the cursor; `Plot::values_tooltip` lists them beside the pointer (on by default with a time scale or a timeline). `Plot::emphasize` draws one series thicker. The `plots` collector adds the time scale, the x axis' labels, the range and the values.
  - **The plot's grid** is a part of the `plot` component: `plot.grid-color` and `plot.grid-fade` (`GridLook`), by default the muted text at egui_plot's fade (0.5), as before; a decoration, not contrast-checked.
  - **The time cursor's head and hover colour**: `plot-cursor.head` (`none` or `triangle`), `plot-cursor.head-size` and `plot-cursor.hover.fill` (`CursorLook`); by default no head and the same accent, as before. The hover colour is checked as a user-interface part over the plot. The Rerun-like kit gives the grid Rerun's colour and fade and the cursor its triangle, strong under the pointer.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-i18n, egui-pop-tokens, egui-pop-views: One rating widget everywhere, `egui_pop::core::rating::RatingStars`,
  behaving as photo applications do (`docs/rating.md`):

  - An unrated item shows faint outline stars, always or while it is
    hovered (`EmptyStars`; `ThumbGrid::empty_stars` for the grid, under
    the pointer by default), so it says it can be rated. The outlines no
    longer vanish when the pointer moves onto a thumbnail's stars.
  - Under the pointer, the stars up to it preview the value a click gives;
    over a lower star the current value stays as a ghost. A click on the
    current star clears the rating; each star's tooltip and accessible
    name say what a click does ("Set 3 of 5", "Clear rating").
  - `read_only(true)` shows a rating without editing it, read as
    "3 of 5": the file dialog's preview uses it.
  - The library grid's stars, the library's `marks::RatingStars` (now a
    wrapper of the shared widget, with `read_only` and `empty`) and the
    file dialog's preview draw the same stars.
  - The stars are kit components: `rating-star` (`rest` an empty outline,
    `selected` given, `hover` the preview, `selected` in the `muted` tone
    the ghost) and `rating-star-display`, based on it, drawn by the new
    `star` handler. A kit restyles them with data; the given star and the
    empty outline are contrast pairs. `library.star` no longer colours
    the stars.
- egui-pop, egui-pop-views: A row label too long for its row is elided with "…" and shown whole on hover, instead of being cut.

  - **Rows.** A list item, a tree row and a list's default row draw their label on one line, elided with "…" before the row's trailing text, buttons and widgets, which stay whole. Hovering the row then shows the full label as its tooltip; the row's accessible name stays the full label.
  - **Table cells.** A data table's cell `Ui` truncates text, so an egui label too long for its column is elided with "…" and shows the full text on hover, instead of being cut at the column's edge.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-views: Every scroll area of egui-pop's own goes through `UiPop::scroll_area`, a sideways strip takes the plain wheel, and reduced motion stills egui's kinetic scrolling.

  - **Keys and colours everywhere.** The panels, dialogs and lists (settings, file picker, palette, jobs, history, theme editor, tips, about, developer tools, completion), the views (list, tree, library grid and filmstrip, thumbnail grid, editor, viewer) and the gallery's pages answer Page Up, Page Down, Home, End and the arrows, and draw their bars in the kit's `scroll-bar` colours. With nothing focused, the pointer over a list or a grid pages it.
  - **Forms for views.** `UiPop::scroll_area_viewport` (egui's `show_viewport`) and `UiPop::scroll_area_rows` (`show_rows`). A view whose focusable widget lies around its own area calls `focus::takes_keys` inside it, and the area then makes no second Tab stop.
  - **A strip that scrolls only sideways takes the plain wheel**: the themes turn on egui's `always_scroll_the_only_direction`, so a strip of tabs or the filmstrip no longer needs Shift. At its end the wheel goes on to the area around it.
  - **Reduced motion stills kinetic scrolling.** Under `ThemeSpec::reduced_motion`, a touch drag no longer coasts after the release and a trackpad no longer stretches an area past its end (egui 0.37's `KineticScrollStyle`); egui's own comes back with motion. A mouse wheel had neither.
- egui-pop, egui-pop-core, egui-pop-tokens: `scroll-bar.margin-track` keeps a scroll bar's thumb that many points
  from both ends of its track (0 by default, as before), in every area
  shown through `UiPop::scroll_area` and its variants: egui's
  `ScrollStyle` has no such field, so the area is given the bar's
  rectangle (`ScrollBarKit::margin_track`, `ScrollBarKit::track_rect`).
- egui-pop, egui-pop-core: `sections::band` draws a section band standing alone (the disclosure
  mark, the title, the count), for a fold outside a stack of sections: a
  button named by its title and count, expanded or not.
- egui-pop, egui-pop-core, egui-pop-tokens: `section-count.placement` puts a section's count at the band's end
  (`end`, the default, as before) or right after its title
  (`after-title`, `space.inline` from it, the title still clipped to the
  band's room). `Kit::sections` (`SectionsKit`, `CountPlacement`) holds it.
- egui-pop, egui-pop-core: `Sections::fill(false)` sizes a stack of sections by its content: an
  open section sized by the list is never taller than what its body lays
  out, the long ones share what is left, the folded bands follow right
  under the last open section and the room left stays empty under the
  last band. A section's scroll bar is now drawn as `UiPop::scroll_area`
  draws one: the theme's thumb colours and track (it kept the default
  kit's colours), and `scroll-bar.margin-track`. Needs egui_stack 0.25.2.
- egui-pop, egui-pop-api, egui-pop-model: Settings can be exported to a file and imported back, from Settings › General › Advanced or by command.

  - **Export** (`settings.export`, a wizard): the settings you changed, or a library's or workspace's values, all of them or one family or section, with your shortcuts and the settings of custom pages if you like. The file is a versioned JSON document (`settings-export`, `egui_pop_model::admin::transfer`). A setting marked `Descriptor::sensitive` is never written: it is listed as left out.
  - **Import** (`settings.import`, a wizard): picks the file, shows each change (its value now and in the file) as a tick box, and what is left out and why: unknown settings, settings an application retired (`Admin::obsolete`), values of the wrong type or out of range (`Descriptor::accept`, never clamped), secrets. The changes chosen apply into a value scope as one undo step; `settings.undoImport` takes them back. `dryRun` (and the read-only `settings.importPreview`) says what it would do.
  - **The wizard kit** gains a path field with Browse (`Field::open_file`, `Field::save_file`) and a multi field (a tick box per choice, `null` for all); a record source's command arguments are a template over the form's values.
- egui-pop, egui-pop-api, egui-pop-core: The shell's side and bottom areas are laid out by egui_stack's layout
  layer (egui_stack 0.25.4) instead of egui panels: each area is a zone
  with its `AppBuilder` sizes, the centre grows and keeps its least width,
  a folded side area is a strip whose grip unfolds it. The lines between
  areas take the pointer, keys and assistive technology; a zone holding no
  dock refuses a dragged tab. Sizes, old sessions' included, are kept. The
  kit paints the layout: `impl LayoutPainter for Kit`,
  `Kit::paint_area_strip`, `Kit::paint_area_line`.
- egui-pop, egui-pop-api: An application sets how narrow and how wide the shell's panels get:
  `AppBuilder::shell_panel_min_size(panel, size)` replaces egui-pop's
  least width (120 points for the side bar, 160 for the inspector),
  `shell_panel_max_size(panel, size)` sets a largest one, in points or as
  a share of the window (`workbench::ShellSize`), and
  `AppBuilder::centre_min_size(size)` keeps the centre at least that wide,
  the side areas giving way to it down to their own least. Nothing set,
  the panels size as before.
- egui-pop, egui-pop-api: A shell panel's least and largest sizes change while the application
  runs: `AppHandle::set_shell_panel_min_size(panel, Some(size))` and
  `set_shell_panel_max_size` (`None` puts back the default), read back with
  `shell_panel_min_size` and `shell_panel_max_size`. A least width
  measured from the panel's content (a header's buttons, which depend on
  the fonts and the text size) is set there, and the area widens to it on
  the next pass.
- egui-pop-api: A side area folds to its strip when its sash is dragged past half its least size, and a folded side area drags out of its strip's edge at the size it is dragged to, as in VS Code and JetBrains' IDEs. Unfolded, an area folded by drag has the size it had before. Sashes still do not snap to sizes, as in those applications.
- egui-pop, egui-pop-core, egui-pop-tokens, egui-pop-views: A data table's rows have a kit component of their own, and the table grows what a log needs.

  - **`table-row`**: the rows of `DataTable` are drawn by a new kit component (`Kit::table_row`): `selected`, `hover` (never while selected), `focus` for the cursor of a focused table. It is based on `list-row`, so every theme and kit looks as before until it gives `table-row` tokens of its own; a column's tint follows it too. The first cell keeps the room of the row's widest border, so a state's border never moves the content. The Rerun-like kits give Rerun's quiet selection (a faint fill, the strong text, a 2-point marker on the left in the accent) and an outline under the pointer.
  - **Rows of several heights**: `TableRows::row_top(row, row_h)` says where each row starts (by default `row * row_h`).
  - **The tail**: `DataTable::stick_to_bottom(true)` keeps the last row in view as rows come in, until the user scrolls up, and again once back at the end.
  - `TableOutput::visible_rows` gives the rows in view.
- egui-pop, egui-pop-i18n, egui-pop-views: A text log view on the data table, after the Rerun viewer's text log view (its design, none of its code): `egui_pop::views::text_log`.

  - **Columns**: the time in a timeline's scale (`TextLog::time_scale`, or a bound timeline's), else a plain number; the entity path, tinted where it is highlighted elsewhere (`TextLog::highlight_entity`); the level as a chip in its `palette.log.*` colour (`Level`, six levels from trace to critical); the body, its first line, a multi-line body unfolding to all its lines.
  - **Filters**: a toggle chip per level with its count, and a text filter over the bodies and entity paths, case aside; `TextLog::keep` adds the application's own.
  - **Follow**: the last line stays in view as lines come in, until the user scrolls up; back at the end it follows again (`TextLogOutput::following`).
  - **The time cursor**: the rows at the latest time not after the cursor (`TextLog::time_cursor`, or a timeline's playhead with `TextLog::timeline`) are the table's selection, drawn by the kit's `table-row`, and come into view when the cursor moves; a click or the arrow keys move the cursor to a row's time (`TextLogOutput::cursor_moved`, `picked`).
  - **Large logs**: only the rows in view are built, and the filter scans only the entries added since the last pass (`TextLogState::refilter` starts it over).
  - Its texts are translated (English and French).
- egui-pop-i18n, egui-pop-views: The timeline splits clips and ripple deletes: `TimelineState::split_clip`
  cuts a clip in two at a time (the new part reads its source on), and
  `ripple_remove_clips` removes clips and closes the gaps they leave on
  their tracks. With the timeline focused, Ctrl+K splits the selected clips
  at the playhead (none selected: every clip there) and Shift+Delete ripple
  deletes the selection, each one step of the history; agents have
  `timeline.split_clip` and `timeline.ripple_delete`. The output reports a
  split as `Edit::ClipSplit`. English and French strings for both.
- egui-pop-i18n, egui-pop-views: The timeline keeps its playhead in place and gets a transport row.
  `Timeline::follow_mode(Follow::Fixed(at))` (`Follow::CENTRE` for the
  middle) keeps the playhead at a fixed place, playing or not, and scrolls
  the content under it: a drag moves the content with the playhead, a click
  moves the playhead, the wheel steps it by a unit (a beat, a frame) while
  paused. `scrub_on_drag` locks the clips to the pointer (a drag on a clip
  scrubs), and `nudge_on_drag` makes a drag nudge a playing timeline by a
  quarter of the drag's speed, as a jog wheel's edge does. The new
  `Transport` widget is a row of buttons over a `TimelineState` (go to
  start, step back, play backward, stop, play or pause, step forward, go to
  end, loop) and the playhead's text, each button running its key's
  command; the transport keys have their commands: `timeline.toggle_play`,
  `shuttle_forward`, `shuttle_backward`, `step_forward`, `step_backward`,
  `go_to_start`, `go_to_end` and `toggle_loop`. English and French strings
  for the buttons and the commands.
- egui-pop, egui-pop-core, egui-pop-tokens: Tooltips have a kit component, `tooltip`: its fill, border, radius,
  padding, shadow, text colour and `font-size`, its `placement` (`widget`,
  under the widget from its start edge as egui's, or `pointer`, under the
  pointer from its position) and its `offset`. `egui_pop_core::tooltip`'s
  `TooltipExt::tip`, `disabled_tip` and `tip_ui` draw them, with egui's
  timing and accessibility, where `on_hover_text` keeps egui's popup look.
  The defaults are the popup's: nothing changes until a theme sets them.

### Fixes

- egui-pop-api: The activity bar is a zone of the shell's layout instead of an egui side panel: a pane named "the activity bar" for screen readers and tests, of a fixed breadth with no sash, refusing a dragged tab. It looks the same.
- egui-pop-core: `sections::band`'s example is compiled but not run: a bare context has
  no fonts loaded, so running it panicked in the doctest.
- egui-pop, egui-pop-api: The shell's zones that hold no dock (the title, top and status bars, the
  activity bar) refuse a dragged tab: released there, it goes back where it
  was, with no drop preview, instead of landing where the last area it
  crossed would have put it.
- egui-pop-api: The file browser's mode switcher no longer panics in a context without
  the icon font (a test harness, the first pass): its buttons show their
  labels alone until the font is in use.
- egui-pop, egui-pop-core: A window drawn with its own title bar keeps answering clicks after the
  compositor moved or resized it on Wayland (labwc, GNOME), which never
  hands back the release of the press that started the move: egui held the
  button down, nothing hovered, and the window buttons or a section's
  title answered only after another click. The window's next pass now starts
  with the button released (`frame::compositor_grab`, called after
  `StartDrag` and `BeginResize`).
- egui-pop, egui-pop-api, egui-pop-core: egui-pop moves to egui_stack 0.25.3, and a palette no longer gets narrower than its content. egui_stack's floating windows now stop at their least size and take drops over a dock, a folded one keeps the height of its band, and it adds `Section::max_height` and `max_share`, `DockSpace::no_drop_zone(s)` and `DockRules::accept_drops`. A palette whose content does not shrink (a row of tools that does not wrap) wider than its panels' least width could be resized below that content's width: its frame stopped shrinking while the buttons of its band kept moving left, away from its right edge. The palette now stops at the width its content takes, and its band's buttons stay at its right edge, while it is resized, once it is dropped and when it opens at its content's size.
- egui-pop-api: A file browser's entry clicked at the edge of its view, partly scrolled
  away (the filmstrip's next thumbnail, a grid's last row), scrolls whole
  into view.
- egui-pop-viewport: The node graph pans with a middle drag, or a drag with Space held,
  wherever the drag starts on it: over a node, a folded stack, a group's
  title, a port or a wire too. Before, those took the drag (a Space drag
  moved the node), so on a dense graph the drags seemed not to pan at all.
- egui-pop-core: `overlay::hit_at` says which overlay of the stack a press at a point lands in, given the egui layer on top there (an overlay's own popups count), or none, for code that dismisses on a press away while sharing the stack's notion of inside.
- egui-pop-api: The workbench's flyout and its side areas lying over the centre are drawn by the shell's egui_stack layout (0.25.6): the flyout through `LayoutArea::flyout`, its width still kept per panel, and lying over through `ZoneState::over`. The flyout stays an overlay of the stack, so Escape closes the top overlay first and a combo box or context menu opened in it counts as inside. Lying over is a lasting placement: a click away or Escape leaves it, and only its strip's grip folds it. Its edge on the centre's side resizes it, and it now keeps the same width as the area beside the centre.
- egui-pop-api: The workbench's areas are named after what the interface calls them, for screen readers and tests ("the centre") instead of their keys ("center"), which could clash with an application's own labels; their sashes and strip grips take their translated names from egui_stack 0.25.5's labels.
- egui-pop, egui-pop-views: `DataTable`'s cells draw their labels unselectable: a click on a cell's
  text selects its row instead of starting a text selection.
- egui-pop-test: A new `snapshot` feature compares a scenario's shots as images (with
  `wgpu`); without it a shot records the accessibility tree. `wgpu` alone no
  longer needs `egui_kittest`'s `snapshot`, so `cargo doc --all-features`
  without the gallery builds again, and the image-diffing tools stay out of
  the crate's normal dependencies.
- egui-pop-api: Toasts keep off what an interface asks them to (`toasts::keep_clear`):
  the Settings app's wizard footer does, so a toast in the default corner
  no longer covers the wizard's Finish button and takes its click.
- egui-pop-model: A pointer profile's navigation keys apply while no file browser holds
  the keyboard (`VIEW_KEYS_WHEN` adds `!fileBrowserFocused`): Photoshop's
  `Ctrl+1` (100 %) no longer clashes with a file browser's `Ctrl+1` (its
  first view mode) in the keymap's conflicts.

## 0.7.0 (2026-11-05)

Published: egui-pop-tokens 0.2.3, egui-pop-model 0.5.0, egui-pop-core 0.7.0, egui-pop-api 0.7.0, egui-pop-test 0.7.0, egui-pop-viewport 0.7.0, egui-pop-i18n 0.7.0, egui-pop-editors 0.7.0, egui-pop-platform 0.7.0, egui-pop-views 0.7.0, egui-pop-imaging 0.7.0, egui-pop 0.7.0.

### Breaking changes

- egui-pop, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: egui-pop moves to egui_stack 0.24: drops show as zones, and an area's groups are arranged in rows, columns and grids.

  - **Drop zones.** A tab dragged inside an area shows the region it would take on the group under the pointer itself, bordered and tinted, with no buttons: the half of the group near an edge, the whole group elsewhere. It is the kit's `dock-preview`, so it follows the theme; the same tokens feed egui_stack's `OverlayStyle::zone_fill`, `zone_stroke` and `zone_corner_radius`. A tab dropped outside the dock opens in a window of its own when its panel may detach. The cross of buttons is no longer used.
  - **Rows, columns and grids.** A drop on the edge of a group in a row or a column joins it rather than nesting a split. New commands "Arrange as grid", "Arrange as row" and "Arrange as column" (`workbench.arrange.grid`, `.row`, `.column`, in English and French) lay out the groups beside the focused panel's again, or beside the `panel` an agent names (`columns` for a grid); they go through the new `workbench.arrange` step, `AppHandle::arrange` from code (`workbench::Arrangement`).
  - **The layout document** saves a grid as a node of kind `grid` (`columns`, `col_shares`, `row_shares`, `children`): `layout::Node` has a new variant, `Node::Grid`. A row or column of more than two is saved as splits nested on their second side. Layouts saved before read as they did.

  Migration: a `match` on `egui_pop::model::layout::Node` needs a `Node::Grid` arm. egui_stack types re-exported by egui-pop are those of 0.24: see its changelog (`Node::Linear` and `Node::Grid` replace `Node::Horizontal` and `Node::Vertical`; `OverlayType::Zones` is the default).
- egui-pop, egui-pop-views: Tracks and clips on the timeline (`views::timeline`): `TimelineState::tracks` holds rows of `Clip`s (a start, a length, an offset into a source, a label, the source's name and length, a colour) under the ruler, never overlapping on a track, and `TimelineDoc` keeps them, so each change is a step of the history. A `ClipPainter` given with `Timeline::clips` draws a clip's content (a video's thumbnails, an audio waveform, a data plot; a closure is one too), the timeline its box, selection and trimming handles; `PlainClips`, the default, draws the labels. A click selects a clip (Ctrl toggles, Shift adds), a drag moves the selection along a track or across tracks, landing against the nearest edge where it would overlap, and a clip's edges trim it, stopping at its source's ends and its neighbours; clips snap to one another's edges (`Snap::clips`, `ruler::snap_span`). Keys: Page Up and Page Down walk a track's clips, Shift+Up and Shift+Down reach the clip at the playhead on the track above or below, Ctrl+Left and Ctrl+Right move the selection, Ctrl+Up and Ctrl+Down to another track, `[` and `]` trim to the playhead, Delete removes. `TimelineState` gains `add_track`, `add_clip`, `move_clips`, `trim_clip` and `remove_clips` (refusals as `ClipError`), and `Edit` the clip edits (it is now non-exhaustive). Each clip is an accessible button named with its track and times. Agents get `timeline.add_clip`, `move_clip`, `trim_clip`, `remove_clip` and `select_clips`, and the `timeline` collector lists the tracks and clips. New tokens `timeline.track.*` and `timeline.clip.*`. The gallery has a Tracks and clips page.

  Migration: `Snap`, `TimelineState`, `TimelineDoc`, `TimelineTokens` and `TimelineOutput` have new fields (`clips`; `tracks` and `selected_clips`; `tracks`; the track and clip colours and `track_height`; `tracks`): a struct literal needs them or `..Default::default()` (`Snap { grid: false, ..Snap::default() }`). `ruler::Snapped` has a `Clip` variant, and a `match` on `Edit` needs a `_` arm. `Timeline::lanes` is now the height under the tracks, the same as before when there are none.

### Features

- egui-pop-api, egui-pop-tokens: A kit may hold both its variants, light and dark: its manifest's
  `counterpart` (in `org.egui-pop.kit`) gives the other variant's name,
  label and tokens. It becomes a theme of its own, each variant naming the
  other as its counterpart, so the light, dark or system setting switches
  between them with one kit folder. The kit's other token files and its
  faces serve both variants. `KitData::counterpart` holds it,
  `Themes::add_kit` and `AppBuilder::kit` add both themes, and
  `KitData::infos` (and so `ThemeService::kits`) lists both; a counterpart
  that cannot be used is a manifest problem, the kit keeping one variant.
- egui-pop, egui-pop-core, egui-pop-tokens: Log levels have colours: `palette.log.trace`, `palette.log.debug`,
  `palette.log.info`, `palette.log.warn` and `palette.log.error` are system
  tokens (`egui_pop_tokens::LOG_LEVELS`), read in code through
  `Tokens::of(ctx).palette.log` (`LogPalette`). `pop-dark` aliases them to the
  muted text and the status colours (trace muted, debug `info`, info
  `success`, warn `warning`, error `danger`), so every built-in theme gives
  them; `gruvbox-light` darkens info's green for its canvas. Each is checked
  as text on `surface.canvas` and `surface.panel` (`contrast::PAIRS`).
- egui-pop-api: Three shell hooks for applications that lay out their own workbench:

  - `AppBuilder::layout` gives the layout an application starts with when
    none was saved (its panels' areas, tabs and splits, the closed ones,
    the folded areas), repaired as a saved layout is; the `Default`
    arrangement resets to it. Listing the shell's zone panels
    (`PANEL_SIDE_BAR`, `PANEL_MAIN`, `PANEL_INSPECTOR`) among the closed
    ones leaves them out, without setting a layout after `build`.
  - `AppBuilder::frameless` draws the areas it names without a frame: no
    margin around the area, and its panels' bodies without margin, border
    or rounded corners, so they run to the window's edges with the
    splitter's line between them (`AppHandle::frameless` reads it).
  - The `zones::TOP_BAR_END` zone puts widgets at the top bar's end,
    left to right, before the commands of `MENU_BAR_END`: a document's
    name, a readout. It keeps the width it took, and shows without the
    menu bar too.

## 0.6.0 (2026-11-05)

Published: egui-pop-tokens 0.2.2, egui-pop-core 0.6.0, egui-pop-api 0.6.0, egui-pop-test 0.6.0, egui-pop-viewport 0.6.0, egui-pop-i18n 0.6.0, egui-pop-editors 0.6.0, egui-pop-platform 0.6.0, egui-pop-views 0.6.0, egui-pop-imaging 0.6.0, egui-pop 0.6.0.

### Breaking changes

- egui-pop, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-tokens, egui-pop-viewport, egui-pop-views: Dense list items and property rows (egui-pop-views), in the style of Rerun's list items. `item::ListItem` is one row for lists, trees and panels: a drag handle, indent guides, a collapsing arrow, an icon, its label, weak trailing text and action buttons (`item::ItemAction`: a visibility eye, remove) shown while the row is hovered, focused or selected, or always, a pinned action at rest too. It is `selected`, `hover`, `active`, `focus` and `disabled`; its accessible node is a `ListItem` with its selected and expanded states, its level, and its actions as custom actions; Tab walks from the row through its buttons. `property::PropertyRow` splits the row into a name and a value (any widget, read-only or editable), the names of the rows sharing a column id taking the widest's width so that their values line up. The tree's and the list's rows are list items, looking as before: `TreeView::guides`, `TreeView::trailing` and `TreeView::actions` (a click runs the new `tree.action` step, then `TreeView::on_action`; Tab from the tree reaches the cursor's buttons), `ListRows::icon` and `ListRows::trailing`. Rows are `size.row.height` high, a new token (egui-pop-tokens, `Size::row_height` in egui-pop-core) kept apart from `size.control.height`, which it aliases by default: a theme makes rows denser or roomier than its buttons. The kit gains `list-item` (based on `list-row`: an `active` fill, `disabled` and `muted` text) and `list-guide` (the `outline` handler draws a line along a part with no width). The drag handle's name is translated (egui-pop-i18n, "Move { $name }").

  `kit::Kit` is now `#[non_exhaustive]`, so a later kit component is not a break.

  Migration: `kit::Kit` has two new fields (`list_item`, `list_guide`) and can no longer be built from a struct literal outside egui-pop-core; get one from `Kit::compile` or `Kit::of`, and change its fields on the value.
- egui-pop, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-tokens, egui-pop-viewport, egui-pop-views: Charts, and a categorical palette for them.

  - **A categorical palette.** `palette.category.0` to `palette.category.9`
    are system tokens: one colour per series, in order, aliasing a
    reference group named by hue (`chart.blue`, `chart.orange`...) that
    `pop-dark`, `pop-light` and `pop-high-contrast` each give for their
    surfaces. Every slot reads at 3:1 on the canvas, the panel and the
    raised surface (new pairs in `contrast::PAIRS`), and the slots are told
    apart: `contrast::check_category` measures them in OKLab (ΔE OK,
    `contrast::delta_e`), neighbours at 15, any two at 10, neighbours at 8
    with protanopia or deuteranopia (`contrast::Vision::simulate`).
    `Color::to_oklab` and `Color::to_linear` are new. Code reads the
    palette through `Tokens::palette` (`DataPalette`, `series(i)`).
  - **Two kit components**, `plot` (a chart's background and frame, its
    axis text and grid) and `plot-cursor` (its time cursor, a line across
    it). `Kit` gains the `plot` and `plot_cursor` fields, a breaking change
    for code building a `Kit` by hand (`Kit` is not `#[non_exhaustive]`
    yet); the crates depending on egui-pop-core take the major with it.
  - **`egui_pop_views::plot`**: `Plot` wraps egui_plot (MIT OR
    Apache-2.0) for time series, scatters and bars in the kit's colours and
    the palette, with an accessible summary (its series' names, kinds,
    point counts and ranges), the point under the pointer
    (`PlotOutput::hovered`), an optional time cursor
    (`Plot::time_cursor(Option<f64>)`), linked axes and cursors, and the
    `plots` collector (`PlotPlugin`). The gallery's new `plot` page shows
    them.
- egui-pop, egui-pop-views: The data table selects columns: `DataTable::select_columns(true)` makes a
  header click select its column (Ctrl toggles, Shift extends), through the
  new `table.select_columns` step, and moves the sort to the header's menu.
  Selected columns and the column under the pointer are tinted from header
  to last row. A right click on a header opens its menu (the sort entries,
  then the application's, `DataTable::header_menu`). `TableOutput` says
  `columns_selected`, `hovered_column` and `header_clicked`;
  `TableState::selected_columns` gives the columns. `DataTable::shared_columns`
  binds the column selection to the application-wide selection, a column
  being the item `column:<id>`.

  Breaking: `TableOutput` has new fields and is now `#[non_exhaustive]`
  (it is only ever built by the table), so later fields are additive.

### Features

- egui-pop-i18n: `egui_pop_i18n::install(&ctx, &i18n)` installs an `I18n` in an egui
  context without `App` or `I18nPlugin`: `t(ctx, ..)`, `text(ctx, ..)` and
  `of(ctx)` read it (with their Fluent arguments), `tr!` reads it as the
  global catalogues, and egui-pop's own text is translated through its
  strings provider. `I18nPlugin` installs its catalogues the same way.
- egui-pop-platform: A single instance without `App`: `Launches::take` (the launches handed
  over since the last call) and `Launches::set_waker` (the egui context a
  launch repaints) are public. An application takes the `Launches` from
  `Single::First(instance)` with `instance.launches()`, sets its context
  as the waker and takes the launches in its frame.
- egui-pop, egui-pop-api, egui-pop-test: The system's file chooser (feature `native-dialogs`) is a fallback, off at
  build time and at run time. Even built in, it is used only when the
  application allows it with `AppBuilder::system_file_chooser(true)` (read
  back with `AppHandle::system_file_chooser`); the `files.native` setting is
  declared only then. `FilesPlugin::default()` now gives the in-app picker,
  as `FilesPlugin::in_app()` does.

  It is never used under tests: `files::system_chooser_refused` (and
  `files::system_chooser_refusal`, which says why) refuses it under
  `cfg(test)`, once `files::refuse_system_chooser` was called, with
  `EGUI_POP_TEST` (`files::TEST_ENV`) or `NEXTEST` in the environment, or when
  the frames come with no window's focus (egui_kittest, a bare
  `Context::run`). Every harness of `egui-pop-test` calls
  `refuse_system_chooser`, so an application's own tests are covered whatever
  its features. The files service's debug snapshot gives `native_allowed` and
  `native_refused`.
- egui-pop-api, egui-pop-views: An application-wide selection: `selection::SelectionPlugin` provides a
  `SelectionService` (the `SELECTION` token) holding the selected items and
  the hovered one, as string ids (`SelectionItem`), shared by every panel.
  A click replaces, Ctrl toggles, Shift selects a range in the widget's order;
  subscribers and the journal (`selection.changed`) hear each change, and the
  context keys `hasSelection` and `selectionCount` follow. `selection.back` and
  `selection.forward` walk the past selections (Alt+Left and Alt+Right in a
  widget bound to the selection). Agents read the `selection` collector and
  run `selection.set`, `selection.add`, `selection.clear` and `selection.hover`.

  `TreeView::shared` and `ListView::shared` bind the tree and the list to it:
  their rows show what is selected and hovered anywhere, and what they select
  goes there. `TreeSource::item` and `ListRows::item` name a row's item.
- egui-pop-views: A timeline, `views::timeline::Timeline`: a ruler of time over a pluggable
  `TimeScale` (seconds; frames at a `FrameRate`, written as a timecode
  `HH:MM:SS:FF`; bars and beats at a `Tempo`, written `bar.beat.tick`), with
  an adaptive ruler whose labels never overlap, a view zoomed and panned
  (Ctrl+wheel, pinch, the wheel, Ctrl+drag), a playhead to click or scrub, a
  range set by Shift+drag or I and O that can loop, markers and cue points
  (added, moved, removed, reached with Up and Down), snapping to the grid,
  the markers and the playhead (Alt turns it off), and the transport keys
  (Space, J/K/L shuttle, the arrows, Home and End). Time is an `f64` in
  seconds. The application keeps a serializable `TimelineState` and moves
  the time while it plays (`TimelineState::advance`); the widget reports the
  play state and speed asked. With `Timeline::history`, each change of the
  document (markers, range, loop) is one step of the history. The timeline
  is an accessible slider over the time; `TimelinePlugin` adds the
  `timeline` collector and the `timeline.set_time`, `set_range`,
  `add_marker`, `remove_marker`, `play` and `pause` commands. Its look is
  the theme's `timeline.*` tokens, falling back on system tokens.

### Fixes

- egui-pop, egui-pop-api, egui-pop-core: Toolbars run on egui_stack's toolbar row (`egui_stack::toolbar::ToolRow`, egui_stack 0.22.3): it lays the tools out, cuts the row into More tools, takes the clicks and moves the focus (one Tab stop, the arrows, Home and End), and the kit paints the tools through its `DockPainter` (`tool_item`, `tool_more`, `tool_separator`), the painter of the docks and section stacks too. `toolbars::Toolbar` keeps its API, its tooltips, keys, greyed reasons, busy spinners and the `toolbars` collector. The rows of More tools take a menu's look but are now laid out by egui_stack: their labels start nearer the icon, the menu is narrower, and Align's submenu is egui's own. A tool with a title is rounded up to a whole point, so tools after it may move by less than a point.

## 0.5.1 (2026-11-05)

Published: egui-pop-api 0.5.1, egui-pop 0.5.1.

### Fixes

- egui-pop, egui-pop-api: The cross on a tip's card closes it again: it was drawn as a plain icon, so a
  click on it did nothing.

## 0.5.0 (2026-11-04)

Published: egui-pop-model 0.4.1, egui-pop-core 0.5.0, egui-pop-api 0.5.0, egui-pop-test 0.5.0, egui-pop-viewport 0.5.0, egui-pop-i18n 0.5.0, egui-pop-editors 0.5.0, egui-pop-platform 0.5.0, egui-pop-views 0.5.0, egui-pop-imaging 0.5.0, egui-pop 0.5.0.

### Breaking changes

- egui-pop, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-model, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: Collapsible sections (`core::sections`) run on egui_stack's `sections` module
  (egui_stack 0.22.2): the kit paints them as its `DockPainter`, the strings
  name their boundaries, the pointer map gives the pull's keys, and the look and
  the behaviour are unchanged. `Section`, `Stack`, `Laid`, `Remembered`,
  `laid_out` and `row_height` are egui_stack's, re-exported; `Laid` is now
  `#[non_exhaustive]`, so it can no longer be built outside the crate. The
  arithmetic is re-exported as `core::sections::plan` (with `DragMode`), and
  `model::sections` is deprecated, kept unchanged for one release. Layouts are
  remembered under egui_stack's memory key; one stored under egui-pop's old key
  moves there the first time its stack is shown or loaded.

  Migration: build a `Laid` from a real stack (`laid_out`) instead of a struct
  literal; take `DragMode` and the plan from `core::sections`, not
  `model::sections`.

### Features

- egui-pop-api: An application can say its id: `AppBuilder::app_id("org.example.App")`, read
  back with `AppHandle::app_id`. `run_native` and `run_native_with` take the
  window's (`ViewportBuilder::with_app_id`) when none is given. The viewer's
  YouTube player names the application with it.
- egui-pop-views: The viewer's YouTube page (feature `webview`) follows YouTube's terms. Its
  `Referer` names the application, `https://<app id>/`, from
  `AppBuilder::app_id` (`viewer::referrer_for`), in place of
  `https://localhost/`; `ViewerPlugin::embed_referrer` still replaces it, and
  without either YouTube links open outside. The player is never smaller than
  200 by 200 of the web view's pixels (`viewer::MIN_PLAYER`,
  `viewer::fits_player`): over a smaller panel a card says why, with Open
  outside, and the player comes back when the panel grows; its own window
  cannot be made smaller. `EmbedBackend::in_panel` says which of the two a
  backend does. `viewer::DEFAULT_REFERRER` is deprecated.

## 2026-11-04

Published: egui-pop-core 0.4.1, egui-pop-api 0.4.1, egui-pop-views 0.4.1.

### Features

- egui-pop-api: Help > Suggest an idea (`help.suggest`) sits beside Report a problem when the
  application says where issues go: an idea opens a new issue titled "Idea for
  <page>" with the page alone, in the idea form named by
  `AboutPlugin::idea_form("feature.yml")`, or in the body without one
  (`about::idea_url`, `Report::idea_url`). Report a problem keeps the bug form.
- egui-pop-views: A tree can be filtered: `TreeState::set_filter`, typed in a `FilterField`
  drawn above the tree. A node shows when every word of the query is in its
  match text (its name, plus the words `TreeSource::match_text` adds), as a
  substring, ignoring case and the accents of Latin letters. The matches show
  with their ancestors, opened for them without touching the fold the tree
  keeps; the rest is hidden, a "No match" row says when nothing is left, and
  the matched part of each label is underlined in the row's accent tone. The
  cursor goes to the first match when its row hides. The field shows "3 of
  57" and announces it; Ctrl+F or `/` in the tree goes to it (the `tree.filter`
  command of `ViewsPlugin`, rebindable), Escape clears it and then leaves it,
  Down goes to the tree. Agents read each tree's filter and rows in the new
  `trees` debug collector. New strings `egui-pop-views-tree-filter*`,
  translated in French.
- egui-pop-views: A `Video` widget (`egui_pop_views::video`) plays a local video file in place,
  each on its own player: `Video::new(path)` with `controls(Full | Compact |
  None)`, `autoplay`, `looping`, `muted`, `volume`, `fit(Contain | Cover)`, a
  `poster`, a `size` and an `id`. Its keys follow the viewer's (Space, Left and
  Right, Up and Down), its picture is an accessible video node, and
  `VideoPlugin` adds the `video.toggle`, `video.play`, `video.pause`,
  `video.seek`, `video.volume` and `video.mute` commands and the `videos`
  collector for agents. Without the `video` feature (or on the web) it draws a
  placeholder saying so, with Open outside. The viewer's video page is now this
  widget. GStreamer's player converts pictures on every core and makes egui's picture
  in one pass (4K VP9 decoded by the GPU now plays in real time, where it fell
  behind at about 20 frames a second), and loops without a gap through segment
  seeks (`VideoPlayer::set_looping`). The video types
  moved to `egui_pop_views::video`; they are still named under `viewer::`.

### Fixes

- egui-pop-api: A status item with neither text nor icon (nor spinner nor counts) is no
  longer drawn as an empty button without an accessible name: it takes no
  room until its reducer gives it something to show, and agents still list
  it.
- egui-pop-core: A plain key bound to a command whose text is a symbol (`/`, the key `Slash`)
  no longer types that symbol into the widget that gets the focus: the
  dispatcher takes its text as it does a letter's, also when it arrives a pass
  or two after the press.

## 0.4.0 (2026-11-04)

Published: egui-pop-model 0.4.0, egui-pop-core 0.4.0, egui-pop-api 0.4.0, egui-pop-test 0.4.0, egui-pop-viewport 0.4.0, egui-pop-i18n 0.4.0, egui-pop-editors 0.4.0, egui-pop-platform 0.4.0, egui-pop-views 0.4.0, egui-pop-imaging 0.4.0, egui-pop 0.4.0.

### Breaking changes

- egui-pop, egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-viewport, egui-pop-views: egui-pop is built on egui 0.37 (eframe, egui-wgpu, egui_kittest and
  egui_extras 0.37, egui_table 0.11, egui_commonmark 0.26), and the
  workbench draws its docked areas with egui_stack, the continuation of
  egui_dock, in place of egui_dock 0.21. An application moves to egui 0.37
  with egui-pop: its own egui code follows egui's changelog (`Id::unique`
  for `Id::new`, `Ui::scope_id` for `Ui::id`, `egui::Role` for
  `WidgetType`, whose names follow AccessKit's: `TextInput`, `CheckBox`,
  `Unknown`...). egui-pop's functions taking a widget type, such as
  `a11y::name`, take an `egui::Role`. `widgets::combo_box` and
  `combo_box_labelled` return `ComboBox<'static>`. With eframe, egui-pop
  turns on eframe's `clipboard` feature, a feature of its own since 0.37.

  New: `ui::set_scroll_offset` moves a scroll area by its id, egui 0.37
  having made the offset of its state private.

  egui_stack comes from crates.io (0.22).
- egui-pop, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: The application's options inside the in-app file picker (egui-pop-api;
  `docs/files.md`): `FileRequest::choice` adds a combo box and
  `FileRequest::check` a check box, in the desktop portal's `choices` shape,
  shown above the picker's buttons; `files::chosen_choices` reads each id with
  its value when the choice ends, and `file.chosen` carries them. A run-hook
  answers `choices` with its `paths` or calls `Files::set_choices`, and the
  debug bridge's `answer` takes `choices`, each checked against the request. A
  `FilePicker` drawn on its own gives them with `choices` and `set_choice`.
  `rfd` cannot show them, so a request with choices opens the in-app picker
  even where the system's chooser is used. To move: `FileRequest` is now
  `#[non_exhaustive]` (a field added later breaks nobody); build it with
  `FileRequest::open` and the others and their builders, not as a struct
  literal.
- egui-pop-api, egui-pop-model: A history snapshot can be pending: `Snapshot::pending` says its owner keeps it
  only at its next save, and loses it if the application quits first (an owner
  whose history is saved, as an image editor's). The history panel shows such a
  snapshot's name with "(not saved yet)" in italics, and its tooltip says when it
  is kept. A snapshot read from an owner that does not set the flag is not
  pending. `Snapshot` gains a field: an owner building one by its fields adds
  `pending`.
- egui-pop, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: A photo's facts in the file picker's preview pane (egui-pop-api;
  `docs/files.md`): `PhotoFacts` (when it was taken, camera, lens, shutter,
  aperture, ISO, focal length, rating), given by a provider with
  `Preview::photo`, shows in one order whichever provider read it: the exposure
  on one line (`1/250 s  f/5.6  ISO 200`), the rating as five stars, read "3 of
  5" by a screen reader. EXIF's date form reads as a date. Agents read them as
  `photo` in the preview's metadata. French included. To move: `Preview` gains a
  field and is `#[non_exhaustive]`; make one with `Preview::new` and its
  builders.
- egui-pop, egui-pop-api, egui-pop-editors, egui-pop-i18n, egui-pop-imaging, egui-pop-platform, egui-pop-test, egui-pop-views: Richer places in the in-app file picker's side bar (egui-pop-api;
  `docs/files.md`): the system's folders (Desktop, Documents, Downloads,
  Pictures, Music, Videos, from the XDG user directories on Linux), and the
  volumes mounted under Devices (mount points under `/run/media`, `/media` and
  `/mnt`, `/Volumes` on macOS, the drives on Windows), read when a picker opens
  (`files::places`, `Files::set_system_places` for an application's own). A
  bookmark's menu renames it, moves it up or down, or removes it
  (`files::rename_bookmark`, `files::move_bookmark`, kept in
  `settings/files.bookmark_names`). The side bar scrolls. French included. To
  move: `Places` gains fields and is `#[non_exhaustive]` (start from
  `Places::default()`), and `PickerAnswer` gains `RenameBookmark` and
  `MoveBookmark` and is `#[non_exhaustive]`: a `match` on it needs a wildcard arm.

### Features

- egui-pop-api: The line resizing a side or bottom area answers the keyboard: once Tab
  reaches it, an arrow across it moves it 16 points, Shift and an arrow 64,
  and Enter gives the area its default size back, as a dock separator does.
  It is named after its area for assistive technology ("Resize the start
  side bar"; new string `egui-pop-area-resize`, translated in French).
- egui-pop-api, egui-pop-core, egui-pop-views: Context menus open by the keyboard: Shift+F10 or the `Menu` key opens
  the context menu of the focused widget, under it rather than at the
  pointer, for `pointer::claim::context_menu` and so for
  `menus::context_menu_with`; a tree opens its cursor row's. New:
  `pointer::claim::menu_key` (whether the key was pressed),
  `pointer::claim::context_menu_opened` and `menus::context_menu_opened`,
  for a widget whose rows open menus while it keeps the focus itself.
- egui-pop-api, egui-pop-core, egui-pop-i18n: Devtools' keys no longer clash with the browsers' own, so a web build sees
  them: the devtools panel (`app.devtools`) moves from F12 to Shift+F12, the
  inspect mode (`devtools.inspect`) from Ctrl+Shift+C to Ctrl+Shift+F12.
  Firefox, Chrome and Safari take neither, on Linux, Windows or macOS.
  Ctrl+Shift+C can still be bound to the inspect mode in the keyboard
  shortcuts; egui-winit's copy event is given back as the key only then, so
  a text field copies with it otherwise. New `DevtoolsPlugin::on_by_default`:
  an application shown to developers (the gallery) turns the
  `developer.devtools` setting on by default; it stays off otherwise.
- egui-pop-api, egui-pop-core, egui-pop-editors, egui-pop-viewport, egui-pop-views: A focus you can see: with the focus plugin (an application has it), the
  widget the keyboard focused gets a ring of the `focus.ring` token, drawn
  inside the part of it that shows, egui's own widgets included. Only the
  keyboard shows it (Tab, an arrow, F6, a command, a screen reader): a click
  focuses without a ring, as `:focus-visible` has it. A widget showing its
  focus itself calls the new `focus::own_ring` each pass it has the focus;
  one painting a kit state from `State::from_response` has it said for it,
  and egui's text fields are left alone. `focus::ring_shown` says whether
  the keyboard moved the focus where it is.
- egui-pop-core, egui-pop-viewport: A large node graph is one Tab stop: from twelve nodes (`graph::ONE_STOP_FROM`),
  Tab enters the graph on the node or the canvas focused there last and leaves it
  from anywhere in it, the arrows go between nodes, Enter goes into a node's parts
  (chevron, ports, sliders, header) where Tab goes round, and Escape comes back to
  the node. `GraphEditor::tab_stops` chooses (`TabStops::Auto`, `One`, `Each`).
  In egui-pop-core, `tab::parts` makes a widget's parts entered by Enter and left
  by Escape, `tab::Axis::Own` a roving group whose widgets move the focus with the
  arrows themselves, and a roving group takes in what it draws on other layers
  (a scene's) below menus and popovers, which keep their own.
- egui-pop-api, egui-pop-core: An inspect picker in the menu bar, and a crosshair while inspecting. The
  menu bar's end shows the command items of a new menu,
  `app::MENU_BAR_END`, as icon buttons (`menus::bar_end`): each the
  command's icon, pressed while its `checked` clause holds, its title and
  key binding in the tooltip, left out where the command does not apply.
  `devtools.inspect` goes there with the `phosphor:cursor-click` icon, so
  it shows while the devtools setting is on, pressed while the mode is (a
  new `inspecting` context key, `inspect::CONTEXT_INSPECTING`); pressed
  again, it leaves the mode rather than being picked
  (`egui_pop_core::inspect::pass_through`). While inspecting, the pointer
  is a crosshair (`inspect::CURSOR`) everywhere but over the inspect
  dialog.
- egui-pop-api, egui-pop-core: The kit paints the workbench's docks through egui_stack's `DockPainter`
  (`Kit` implements it): the tabs, as wide as the kit measures them (no
  longer at least their label plus 16 points), the tab bars, the
  separators between docked panels (the `splitter` component, no longer
  egui's colours) and the drop overlay inside an area (`dock-preview`, its
  buttons `button`). The tabs are painted once, where egui_stack lays them
  out, instead of over its invisible ones.
- egui-pop-api: More keys in the in-app file picker (`docs/files.md`): `Alt+Left` and
  `Alt+Right` go back and forward through the folders shown, `Ctrl+H` shows or
  hides hidden files, `F5` reads the folder again, and `Alt+P` is now a command
  too. All are commands of the keymap (`file.back`, `file.forward`,
  `file.toggle_hidden`, `file.reload`, `file.toggle_preview`), so they can be
  rebound, and the check boxes' tips say their keys. `FilePicker::go_back`,
  `go_forward` and `reload` do the same for a picker drawn on its own. `Back` and `Forward`
  hold in a modal (the picker's, a dialog's), where the context stack's
  `nav.back` (also `Alt+Left`) no longer applies (`!modalOpen`).
- egui-pop-api, egui-pop-i18n: Reporting a problem opens a prefilled issue. With `AppInfo::issues` set, a
  `help.report` command (Help > Report a problem, the palette, a Report…
  button beside Copy in the inspect dialog, the About dialog's link) opens
  `<issues>/new` in the browser through the links service, with a title,
  the version info, the platform, the page shown (`AboutPlugin::page`) and
  the last inspect pick: one parameter per field of the issue form named by
  `AppInfo::issue_form` (`template=bug.yml`), or a Markdown body without
  one. Values are percent-encoded and the URL stays under 8000 bytes, the
  pick trimmed first. Without an issues URL the command is not declared.
  On the web, the platform line names the browser and its system, read
  from the user agent (`web (wasm32), Firefox 132 on Linux`). The gallery
  reports to egui-pop's repository, which now has a bug form and a
  suggestion form. New strings `command-help-report`,
  `egui-pop-inspect-report` and `egui-pop-inspect-report-hover`, translated
  in French.
- egui-pop-api: The activity bar and the status bar are each one Tab stop: Up and Down go
  between the activity bar's buttons, Left and Right between the status bar's
  items, round from one end to the other, Home and End to their ends, and Tab
  coming back lands on the one focused there last. The status bar's background
  is no longer an empty Tab stop.
- egui-pop-api, egui-pop-core: A toolbar is one Tab stop: Tab from any tool leaves it, Tab coming back lands
  on the tool focused last, and the arrows along it go from tool to tool, round
  from one end to the other, Home and End to its ends, a greyed tool passed
  over. The helper is `tab::roving` (with `tab::Axis` and `tab::rovings`), for
  any row or column of widgets, with the focus plugin.
- egui-pop-api: New commands `workbench.tab.next` (Ctrl+Page Down) and
  `workbench.tab.previous` (Ctrl+Page Up): they show and focus the tab
  beside the focused panel's in its group, wrapping, as VS Code does,
  through the `workbench.focus` step.

### Fixes

- egui-pop-core: With the focus plugin, a plain arrow no longer takes the focus out of the
  F6 region holding it (a side area, the centre, a palette, the status
  bar): egui's move to the nearest widget that way is undone when it
  crosses into another region, and the focus stays. Tab and F6 cross
  regions; a widget outside every region keeps egui's rule.
- egui-pop-api: The menu bar answers F10, which opens its first menu (the arrows then go
  through it), and underlines each menu's access letter while Alt is held,
  as Windows and Qt show it.
- egui-pop-api: The `overlayOpen` context key is true while an egui popup is open (a
  menu, a combo box's list), not only while egui-pop's overlay stack holds
  something. Tab with a menu open and nothing focused no longer hides the
  floating palettes behind it, and Escape there closes the menu rather
  than leave zen mode or pop a pushed mode.
- egui-pop-core: The Phosphor icon font comes from `egui-pop-phosphor` 0.15 on crates.io,
  a fork of egui-phosphor carrying its pending update to egui 0.37, in
  place of a git patch: egui-pop no longer needs a `[patch.crates-io]`
  entry, in its workspace or in an application depending on it. The
  library is still `egui_phosphor`, and the icons are unchanged. egui-pop
  returns to egui-phosphor once upstream releases for egui 0.37 (#146).
- egui-pop-api: The in-app file picker reads better with a screen reader (`docs/files.md`):
  its entries, in the list or the grid, are a list box named by the folder (`Files in Photos`)
  (several selectable when choosing several files), each entry an option of it,
  the highlighted one its current option. The preview pane is a group named
  Preview, and another folder is announced with how many entries it shows.
  French included. Tests finding an entry as a `Button` find it as a
  `ListBoxOption` now.
- egui-pop-core: Enter and Space click a focused plain widget (a button, a checkbox, a
  row sensing clicks only) only when pressed alone and once: with Ctrl,
  Alt, Shift or Command held, or repeated while held down, the key
  dispatcher takes them out of the input after the keymap had its turn, as
  a native button does. A binding on such a key still runs; a widget
  sensing drags (a slider, a splitter, a text field) reads its own keys as
  before.

## 0.3.0 (2026-11-03)

Published: egui-pop-tokens 0.2.1, egui-pop-win32 0.2.1, egui-pop-model 0.3.0, egui-pop-core 0.3.0, egui-pop-api 0.3.0, egui-pop-test 0.3.0, egui-pop-viewport 0.3.0, egui-pop-i18n 0.3.0, egui-pop-editors 0.3.0, egui-pop-platform 0.3.0, egui-pop-views 0.3.0, egui-pop-imaging 0.3.0, egui-pop 0.3.0.

### Added

- YouTube in the viewer, a trial (egui-pop-views, egui-pop-model, egui-pop-api;
  ADR 0017, `docs/links.md`): with the opt-in `webview` feature (the facade's
  `views-webview`, Linux only), a YouTube link plays in the viewer in a web view
  (wry over the system's WebKitGTK), YouTube's privacy-enhanced player loaded
  with a referrer (`ViewerPlugin::embed_referrer`): a child window over the
  panel on X11, a window of its own on Wayland. Without the feature, or with
  Ctrl+click, it opens outside as before; a web view that cannot open ends on
  the error page with Open outside. `Caps::web_video`,
  `Inside::plays_web_video`, `Target::youtube_id`, `viewer::EmbedBackend`
  (`ViewerPlugin::web_video`) and `frame::x11_window`; `frame::record_native_window`
  is public and records the main window's X11 id. Building with the feature
  needs WebKitGTK's development packages, and brings one crate under MPL-2.0
  (`option-ext`), allowed in `deny.toml` as a narrow exception; cargo-deny now
  checks only the platforms egui-pop builds.
- Toasts (egui-pop-api, egui-pop-core, egui-pop-tokens; `docs/notifications.md`),
  with ideas from egui-notify (MIT): they slide in from their corner's side and out
  again in `motion.toast.slide` (200 ms; a fade in the middle of an edge), and
  appear and go at once under reduced motion; a thin bar in the level's colour
  empties as a toast's time runs and stops while the pointer is over it (the time
  now stops there, and goes on from where it stopped); they show in the corner the
  new `appearance.toast_corner` setting chooses (the four corners, the middle of the
  top or bottom edge; `AppBuilder::toast_corner` gives its default, bottom right
  otherwise), the newest the nearest to the edge; and they cast the shadow overlays
  cast (`toast.shadow-*`, aliases of `shadow.popup.*`; it was none). `Shown` gains
  `since`, `phase`, `left` and `held`; `Toasts::leaving` lists those sliding out
  (in the `toasts` collector too); toasts keep their time on the motion clock
  (`core::motion::now`), so a frozen clock holds them.
- Devtools' inspect mode (egui-pop-api, egui-pop-core; `docs/debugging.md`):
  `devtools.inspect` (Ctrl+Shift+C, View menu, palette, devtools panel; with the
  `developer.devtools` setting on) outlines the widget under the pointer in every
  window, detached panels included; a click picks it without reaching it, Tab, the
  arrows and Enter pick by the keyboard, Escape leaves. A dialog shows its role,
  name, egui id, rectangle and window, the zone, block or panel and the plugin
  drawing it, the theme, kit, density and kit part, focus and enabled state, and
  what the application adds (`DevtoolsPlugin::describe`; the gallery: its page and
  story). Copy puts a text block with its JSON form on the clipboard; the last pick
  is the `inspect` collector's. `egui_pop_core::inspect` is the picker;
  `kit::Component` gains a `name` field. While the devtools setting is on,
  egui-winit's Ctrl+Shift+C copy event is given back as the key.
- `docs/agents.md`: how an agent reaches an application through the debug bridge
  (in process; egui-pop opens no socket), discovering and running commands, reading
  state and the journal, the replies' shapes with an example run in consumer-smoke,
  what is refused and how to keep an action off the agent surface, and the known gaps.
- Local video in the in-app viewer (egui-pop-views, egui-pop-model, egui-pop-api;
  `docs/links.md`, ADR 0017): with the new opt-in feature `views-video`
  (`egui-pop-views/video`), a local video file plays in the viewer through the
  system's GStreamer, with sound: Play and Pause, position, volume, the time,
  Space and the arrows on the picture, on an error page with Open outside when it
  cannot play. Decoding stays off the interface's thread, and leaving the page or
  hiding its panel stops the player. The feature is off by default, and neither
  default builds nor the web build need GStreamer; a binary built with it needs
  GStreamer's libraries to start. Without it a local video opens outside as before,
  and `Kind` now says `video` for it where it said `file`; `Caps` has a new `video`
  field. Remote video stays outside. `VideoBackend` replaces the player.
- Wheel speed (egui-pop-model, egui-pop-core, egui-pop-api, egui-pop-platform;
  `docs/pointer-gestures.md`): `input.wheel_speed`, in Settings, multiplies how far
  a mouse wheel's notch goes, in scroll areas and on canvases. A trackpad's points
  are left alone. `AppBuilder::system_wheel_lines` seeds it, and
  `egui_pop_platform::wheel_lines::read` reads the lines on Windows. A map published
  with `pointer::set_map` now sets egui's `line_scroll_speed`.
- `docs/linked-panels.md`: a selection in one view driving a preview in another panel,
  which layer owns what, what each view says of its selection, panels moved, closed
  or detached, slow previews, and how others do it.
- A `linked-panels` page in the gallery (egui-pop-gallery; `docs/gallery.md`): a list
  on the page drives a slow preview in a panel of its own, closed, moved or detached.
- `Libraries::cursor` (egui-pop-views): the cursor a library published, beside its
  selection, for a preview in another panel.
- `Files::highlighted` (egui-pop-api): the entry highlighted in the in-app picker of
  a choice, for another panel to follow. A picker the `Files` service holds had no
  way to say it but the debug bridge.
- `latest::Latest` (egui-pop-core): a slow load that follows a selection. A panel
  asks for the current key each time it draws; the latest asked wins, a load asked
  in between never starts, one running is told through `Cancel` and its result
  dropped, one load runs at a time, and nothing runs while the panel is hidden.
  A load that panics says so instead of blocking the next one.
- The wheel stays in what nests (egui-pop-core, egui-pop-views, egui-pop-editors,
  egui-pop-api; `docs/inputs.md`): a wheel past the end of a list, a tree, a grid, a
  table, an editor or the file picker's preview no longer moves the panel around it.
  With nothing to scroll they still hand it on. `UiPop::scroll_area_contained` and
  `ui::contain_wheel` ask the same of an application's own areas; plain areas keep
  chaining.
- Keys on scroll areas (egui-pop-core, egui-pop-views; `docs/inputs.md`):
  `UiPop::scroll_area` answers Page Up and Down (its height less a row), Home, End
  and the arrows, holding the focus or, with nothing focused, under the pointer,
  the innermost first. An area that overflows with nothing focusable inside is now
  a Tab stop, "Scrollable content" with a ring; with something to focus or nothing
  to scroll it is none. A focused text input or widget sensing drags keeps the keys,
  and `focus::takes_keys` says so for another, as the list, the grid and the rating
  do. Bindings go first, and what a bound key sends while held no longer reaches
  the widgets. Only areas drawn through `UiPop::scroll_area` have this.
- A popover keeps Tab (egui-pop-core, egui-pop-api; `docs/inputs.md`): Tab past its
  last stop comes back to its first, Shift+Tab the other way, where it used to walk
  the window behind with the popover still open. Tab from outside goes in, and a
  popover with no stop closes as Tab goes on. A focused widget taking Tab keeps it.
  An `overlay::show` popover on top of the stack and the status bar's popovers do
  it; `focus::keep_tab` asks for it in an `egui::Popup`. Menus and flyouts are
  unchanged.
- Grouped files in the in-app file picker (egui-pop-api, egui-pop-core;
  `docs/files.md`): a RAW with its sidecars as one entry, in the list and the
  grid, with badges (`+XMP`, `+JPEG`). An application declares the rule
  (`FilesPlugin::grouping`, `Files::groupings`, a `FileGrouping` or a
  `SidecarRule` by extension); egui-pop has none, and nothing changes without one.
  Choosing the entry gives the main file in `paths`, and
  `files::chosen_groups` the others, whoever answered the choice. Columns, order
  and selection go by the main file, the field also finds a group by its members'
  names, and a filter refusing the main file leaves the members entries of their
  own. A member's image stands in where no provider previews the main file.
  A Group files switch, kept in `settings/files.grouped`, shows every file; saving,
  choosing a folder and `FileRequest::ungrouped` never group. `Indicator::measure`
  says how much room a mark takes. French included.
- Breadcrumbs for the in-app file picker's folder (egui-pop-api; `docs/files.md`):
  the monospace path is now clickable segments, each opening its folder, with a
  chevron listing its subfolders, as Windows' address bar. Every part is a named
  stop, and the menus go by the keyboard. `Ctrl+L` (`file.edit_path`, rebindable),
  or `/` or `~` typed on an entry, puts a path into the existing field. French
  included.
- A setting for the scroll bars (egui-pop-api, egui-pop-tokens;
  `docs/kit.md`): `appearance.scroll_bars` under Appearance. `auto` leaves them
  to the theme; `always` shows full bars beside the content, with a track even
  where the theme has none; `hover` shows nothing until the pointer is over the
  area. It reaches every scroll area with the theme and stays when the theme
  changes. `ThemeSpec::scroll_bars` is the same outside an application, and
  `AppBuilder::system_always_shows_scroll_bars` raises `auto` to `always` for an
  application that knows the system always shows its bars; nothing lowers it, and
  egui-pop reads no system yet.
- F6 and Shift+F6 go through an application's regions (egui-pop-api,
  egui-pop-core; `docs/inputs.md`): the activity bar, the side and bottom areas,
  the centre, each palette, an open flyout, the status bar, as the commands
  `workbench.next_region` and `workbench.previous_region`. A region remembers
  its last focus, one with nothing focusable is passed over, and nothing moves
  behind a modal or with a menu or popover open. Tab is unchanged: where palettes
  float and nothing is focused it still hides them, and F6 is the way in. A panel
  `tab::scope` takes its region's turn and F6 goes on out of it, where it used to
  cycle among such scopes alone. `focus::region` and `regions::next` give the same
  outside an application.
- Columns in the in-app file picker's list, sortable (egui-pop-api;
  `docs/files.md`). The list shows when an entry last changed, its size and its
  type; a click on a header sorts, another turns it, and the headers stay above
  the grid, which follows the same order. The order is remembered
  (`settings/files.sort`, `files::sort_order`). Folders stay first, unless the
  Folders first box or the `files.folders_first` setting says otherwise, and
  names sort naturally (`IMG_9` before `IMG_10`,
  `files::sort::natural_cmp`). The highlight stays on its entry through a new
  order. While the field filters, the best matches come first and the headers
  say so. The list now draws only the rows in view, as the grid does, and reads
  their facts once per listing: Tab walks the rows drawn, the arrows go on through
  the whole folder. `PICKER_WIDTH` is 960 points (it was 880), for the columns beside
  the pane, and `PICKER_MIN_SIZE` is 640 points wide (it was 520), for the new box
  in the row of buttons; a size kept below it goes back to the default.
  `widgets::SortHeader` (egui-pop-core) is the column header the data table uses
  too, and `SelectableRow::name` names a row whose atoms say more than its name.
- A thumbnail grid in the in-app file picker (egui-pop-api; `docs/files.md`).
  With previews, a switch shows the entries as a list or as a grid of the
  providers' images, a slider, `Ctrl`+wheel or `Ctrl` `+`/`-` setting their
  size; both are remembered (`settings/files.view`,
  `settings/files.thumbnail_size`). Only the cells in view ask for a thumbnail,
  with a placeholder until it is made: `Previews::want` and
  `Previews::thumbnail` are a queue for what a grid has in view, behind the
  preview asked with `get`, what leaves the view leaving it, and the cache keeps
  what is in view over its cap. In the grid the arrows move in two dimensions,
  `Home` and `End` go to the ends, and Enter is the list's. The list is as it
  was. The drawing of thumbnails moved down to `egui_pop_core::thumbnail`
  (`egui_pop_viewport::thumbnail` re-exports it), with a new `ThumbnailGrid`
  (where it scrolls, its height, a cell to bring into view, its columns) and
  `Thumbnail::caption` and `Thumbnail::icon`; `thumbnail_grid`'s rows no longer
  shift by a few points as it scrolls.
- The focus keeps its place (egui-pop-core; `docs/inputs.md`). With the focus
  plugin, which an application has, Tab and Shift+Tab after Escape, or after the
  focused widget went away, go on from where it was instead of the window's
  first stop or its last. A focused widget removed hands the focus to the stop
  nearest to where it was, in the same scope first: the row taking its place, the
  next tab, a button rebuilt where it stood when a button opens or closes panels.
  A row scrolled away or a widget removed by the pointer hands nothing on, Tab
  going on from the place; a press on nothing forgets it.
- The focus comes into view (egui-pop-core; `docs/inputs.md`). With the focus
  plugin, which an application has, a widget focused by anything but the pointer
  (Tab, an arrow, a command, a screen reader) comes into view in the scroll areas
  around it, nested ones included, whatever the panel: no widget has anything to
  do. It moves by the least that shows it, once per move, never animated. A click
  on a half-visible row does not make it jump. Windowed rows follow, Tab going
  through them as each one reached draws the next. An area with hidden bars is
  not followed.
- Scroll bars thin and quiet at rest (egui-pop-core, egui-pop-tokens;
  `docs/kit.md`). `scroll-bar.visibility` takes `rest`: whenever the content
  overflows, the bar is drawn at rest at `scroll-bar.width-rest` (4 points) and
  `scroll-bar.opacity-rest` (0.45, 0.6 in `pop-light`) with no track, widens to
  `width` over the bar, and has `scroll-bar.room` (6 points) of the content's
  width kept for it. `scroll-bar.min-length` sets the thumb's shortest length.
  `ScrollBarKit::seen_at_rest` gives it to a bar that must be seen in any
  theme: the sections' stack's bar, loud until now, takes it, as do the
  gallery's pages.
- One focused panel (egui-pop-api, egui-pop-core; `docs/workbench.md`).
  `workbench.focus` and each panel's `.focus` command now give the panel the
  widget focus: the widget it names with `focus::prefer` (the image viewport,
  the library's grid and a text editor do), else its first focusable widget,
  else the panel itself, a stop of its own that shows nothing and that Tab
  leaves behind. `AppHandle::focused_panel`, now also the context key
  `focusedPanel`, follows the widget focus however it arrived (Tab, a press, a
  command), so `when` clauses follow the keyboard; each change is published
  once as `workbench.focused`. The menu, the status bar, a dock's tabs or nothing
  holding the focus leave the last panel focused. A floating palette or a
  flyout only borrows the keys: a press in it moves nothing, a widget of it
  taking the focus does, and they go back when it lets go. A press on a
  palette no longer focuses the dock lying under it. New in `focus`:
  `prefer`, `preferred`, `take_moved`, `Moved`; a widget now belongs to the
  scopes it was drawn in, even scrolled out of their rectangle.
- The in-app file picker's selection (egui-pop-api; `docs/files.md`). A click
  selects and a double click or Enter opens: a single click no longer enters
  a folder. Choosing several files, `Ctrl`+click, `Shift`+click, `Shift`+arrows
  and `Ctrl+A` select, and a line under the list counts the selection, each
  change announced to screen readers; going to another folder leaves the
  selection behind. Choosing a folder, a click or an arrow selects one, and the
  line says what the button and Enter do with it. Saving, a selected folder is
  gone into by Enter and by the button, which reads Open then. New commands:
  `file.select_all` (`Ctrl+A`) and `file.toggle_selection` (`Ctrl+Space`, a key
  the picker read itself so far), bound only while a picker offers them. Tab
  through the rows moves the highlight, and Enter on a row opens it.
- The last folder per purpose (egui-pop-api; `docs/files.md`).
  `FileRequest::purpose(key)` keeps the folder of each choice under `key`
  (`settings/files.last_folders`, `files::last_folder`), in the in-app picker
  and for the system's chooser through `rfd`'s `set_directory`, so an import
  and an export do not share one. The next choice of that purpose starts
  there: `directory` becomes the first-time default, and what follows a
  folder that is gone, before home. `FileRequest::force_directory(dir)` starts
  in `dir` whatever is remembered. Without a purpose nothing changes.
- A keyboard walk in the test kit (egui-pop-test; `docs/testing.md`):
  `walk::walk`, `reach`, `press` and `focused` press real keys through the
  harness (Tab, Shift+Tab, F6, Escape...) and record what holds the focus
  after each, its role, its name and whether it is on screen, until the
  walk loops or the focus is lost.
- A tree for navigating (egui-pop-views; `docs/tree.md`).
  `TreeView::activate_on_click`: a click acts as Enter does, opening a leaf
  or folding a branch. `TreeState::reveal` brings a node's row into view.
  walk loops or the focus is lost. `walk::hold` and `release` keep a key down
  and let it go, each further `hold` a repeat.
- Stacked sections' gestures (egui-pop-model, egui-pop-core;
  `docs/sections.md`, `docs/pointer-gestures.md`). `Sections::grab_titles`:
  a press on a title that moves resizes as a boundary does, one that does
  not folds, and a double click drops the heights set by hand.
  `gesture.sections.pull`, in the new `surface:widget.sections` scope, bound
  to `Ctrl+PrimaryDrag` in every pointer profile and rebindable in the
  shortcuts editor (`DragMode::Pull`): a drag moves the sections below as a
  block, keeping their heights, and pressing or releasing the keys during it
  changes the mode with no jump. Empty room under the last section is kept
  by `model::sections::fit` and in `Layout::empty`, until a drag takes it or
  a double click drops it. `Sections::keep_titles`: folding or opening a
  section leaves its title where it is (`model::sections::keep_title`). Both
  options are off by default. `Laid` says the empty room and how a drag
  resizes a section.
- Stacked sections' rows and scroll (egui-pop-model, egui-pop-core;
  `docs/sections.md`): `Stack::rows` windows a section of rows of one
  height (`Section::row_height`, the theme's by default) through egui's
  `show_rows`, drawing those in view alone, its least height two rows or
  all of them when fewer. `Stack::bare` leaves a body without a scroll
  area, for an application's own scrolling view. A wheel past the end of
  a body's scroll now stops there, moving neither the stack nor a parent;
  over a band, or a body with nothing to scroll, it still scrolls a stack
  too tall. `Laid` says how far a body is scrolled and which rows it drew.
- Saving in the in-app file picker (egui-pop-api; `docs/files.md`). It asks
  before replacing an existing file, through the dialogs plugin; an
  application that asks itself turns this off with
  `FileRequest::confirm_overwrite(false)` (a new public field; the system's
  choosers keep their own question, which `rfd` cannot turn off, and are
  not asked twice). `PickerAnswer` gains `Replace` and `FolderCreated`:
  a `FilePicker` drawn on its own asks its way. The active filter's first
  extension is appended to a name without one, and follows the filter when
  it changes (`FilePicker::set_filter`) as long as a filter of the request
  names the extension; one the person typed stays. The name's stem is
  selected when the field gets the focus. New folder, saving or choosing a
  folder: a button and the `file.new_folder` command (Ctrl+Shift+N,
  rebindable), through `FileSystem::create_dir`. `MemoryFs`, and so the web
  build, is read-only: the button is disabled and the key says why. A typed
  folder's name no longer stays in the field after entering it: the proposed
  name comes back.
- Stacked sections push (egui-pop-model, egui-pop-core; `docs/sections.md`):
  a boundary now moves the stack as a code editor's split view does. Its
  sections have heights set by hand, in points, the others sharing the
  rest and the last open one taking what is left. Dragged, the border
  follows the pointer and sections give way in turn, the nearest first,
  never in proportion, to a hard stop. In a panel too short, those sized
  by the list give first, then those set by hand; when even the least
  heights do not fit, the whole stack scrolls, with a scrollbar then only.
  A boundary takes the focus (Up and Down move it, Enter drops the heights
  set by hand), Left and Right fold and open a focused band, and
  `sections::Laid` gains `height` and `by_hand`. The arithmetic is
  `model::sections` (`fit`, `plan_drag`, `pin_plan`). `Remembered::share`
  gives way to `Remembered::height`: a layout stored with shares keeps its
  fold state, and its sections read as sized by the list.
- The in-app file picker is resizable (egui-pop-api): its dialog is
  dragged by its edges and corners, down to `PICKER_MIN_SIZE` and within
  the window, a splitter between the list and the preview pane sets the
  pane's width (focusable, with the arrow keys; a double click or Enter
  gives the default back), and both are remembered
  (`settings/files.dialog_size`, `settings/files.pane_width`). A size
  that no longer fits the window at opening goes back to the default.
  The list now takes the height of the dialog, and the pane scrolls when
  it is taller. Tab out of a typed path leaves the field for the next
  widget (in a path it still completes), and while another widget has
  the focus the plain keys are its own. The list of file types is named
  for screen readers ("File type").
- Resizable modals (egui-pop-core): `OverlaySpec::resizable(size, min)`,
  with `overlay::modal_size`, `modal_resizing` and `modal_max_size`.
  Edges and corners take the pointer, the bottom right corner is a
  handle for the keyboard, a splitter named "Resize" and the overlay's
  label (`egui-pop-dialog-resize`). Kit component `dialog-grip`. Other
  modals do not change.
- `widgets::Splitter` (egui-pop-core): the line between two panes side
  by side, with a role, a name, a value and its limits, arrow keys, a
  double click for the default. Kit component `splitter`.
- The gallery says which egui-pop it shows (egui-pop, egui-pop-gallery):
  its version, in Help > About, its version info, its crash reports and
  its `ready` announce, is the egui-pop it is built from, with the short
  commit when known (`0.2.0 (abc1234)`): git's, else the
  `EGUI_POP_GALLERY_COMMIT` variable, else none. The facade gains
  `egui_pop::VERSION`.
- The viewer shows a safe subset of HTML (egui-pop-views, feature `html`,
  the facade's `views-html`; ADR 0017): pages the application ships
  (`Docs::page("about.html", ...)`) and pages on its documentation hosts,
  parsed by html5ever (MIT OR Apache-2.0) and mapped to the same blocks as
  markdown, with find in page, anchors and links through the links
  service. Scripts, forms, frames, audio, video and foreign SVG go with
  their content and are named in a bar over the page; `on*`, `style` and
  other attributes are never read; a link or an image whose scheme the
  policy does not allow (`javascript:`, `data:`) is left as its text.
  `docs:` links find `.html` pages and `index.html`, and `viewer.state`
  gains `links` and `dropped`.
- The in-app viewer (egui-pop-views, feature `markdown`, the facade's
  `views-markdown`; ADR 0017): `viewer::ViewerPlugin`, opt-in, a panel
  of the end side bar (detachable) showing one page at a time: the
  `docs:` pages the application ships (`viewer::Docs`), markdown pages
  on its documentation hosts and local images. Back and forward over
  the session's history, reload, an address bar showing the real
  target, find in page (Ctrl+F, F3, Shift+F3), the page's own zoom
  (Ctrl+plus, Ctrl+minus, Ctrl+0), anchors, links in a page opened
  through the links service. Remote pages and images come through a
  `viewer::Fetch` the host gives (none by default); a remote image
  loads only after a click on "Load images from `host`", the host then
  remembered in the `viewer.image_hosts` setting. A page that cannot be
  shown gets an error page with Retry, Open outside and Copy link.
  Agents read it through
  `viewer.state` and the `viewer` collector. It brings egui_commonmark
  0.25 (MIT OR Apache-2.0, on egui 0.36), pulldown-cmark (MIT) and
  egui_extras' image loader (MIT OR Apache-2.0, decoding PNG, JPEG and
  GIF through image).
- The links service shows pages inside (egui-pop-api): `links::Inside`,
  installed with `Links::set_inside`, receives what the policy sends
  inside (`docs:` pages, documentation pages, local images); with one,
  `docs:` links open there instead of their online copy, and
  `Links::caps` says so. The lint checks declared `docs:` links against
  the viewer's pages (`lint::check` takes them).
- The inline subset for short texts (egui-pop-model, egui-pop-api):
  `egui_pop_model::links::inline::runs` reads emphasis, strong, code and links
  (`[label](target)`, `<…>`, a bare `https://` address) and
  `links::Inline` draws them, each link with the link widget; tips,
  toasts and settings descriptions use it. A text without any of it is
  drawn as before.
- The gallery's `viewer` page (egui-pop-gallery): its own help pages,
  an anchor, a page that is not there, a remote image waiting for the
  user (fetched from a pretend network), short texts in the inline
  subset.
- The gallery's `links` page (egui-pop-gallery): declared links, links
  that ask first (from content, a text showing another address, an
  internationalised host), local files, a blocked scheme, egui's own
  hyperlink through the same policy, an agent's request and the
  requests so far; with `--platform` the gallery opens local files
  through the system opener.
- The system opener (egui-pop-platform, feature `open`, the facade's
  `platform-open`): `open::SystemOpener` opens local files and folders
  with the system's default application and shows a file in its folder
  (the freedesktop file manager interface, else the OpenURI portal;
  `open -R`; Explorer's selection), from a thread; `open::OpenPlugin`
  installs it in the links service. It brings `opener` (MIT OR
  Apache-2.0, over zbus already in the tree). The single-instance
  plugin adds its schemes to the links policy and declares a hidden
  `deeplink.open` command, so a click on an application link inside
  opens it in-process.
- The links service (egui-pop-api, ADR 0017): `links::LinksPlugin`, in
  `DefaultPlugins`, opens every link through one policy and the
  `link.open` step (veto, redirect, replace), with a replaceable
  `Opener` (`EguiOpener` by default, `RecordingOpener` for tests,
  `NullOpener` for a headless node); egui's own `OpenUrl` (a
  hyperlink, `ctx.open_url`) is taken out of each frame and opened
  through it. Declared web and mail links open at once; a link found in
  content asks while its host is not trusted (with "Trust <host> for
  this session"); a local file is always confirmed and a program
  refused, Show in folder offered; an agent's request is always
  confirmed by the user, one at a time, five queued. Failures end in a
  warning toast with Copy link. The widget `links::link` shows the real
  target on hover (punycode too), has a context menu (Open, Open
  outside, Show in folder, Copy link), opens on Enter and Space,
  outside on Ctrl+click and middle click. Agents get `links.open` (with
  a dry run) and `links.check`; `files.reveal`; the `links` collector;
  `links::lint` and `egui_pop_test::assert_links_clean` check the links
  an application declares. `Dialogs::is_open` and
  `AppHandle::menu_ids` are new. Guide: `docs/links.md`.
- Links' pure parts (egui-pop-model, ADR 0017): `links::Target` (a URL
  or an absolute path, its host in Unicode and punycode),
  `links::Request` (target, how, source, the text it was shown under,
  who asks) and `links::Policy::decide`, the one rule every link
  follows: the kind of target, how it opens, whether the user confirms
  first, or why it is refused; `links::find` (the links in a short
  text) and `links::check_declared` for the lint. It brings `url` and
  `idna` (MIT OR Apache-2.0, already in the tree through eframe's
  `links`).
- Links open on the desktop (egui-pop-api, egui-pop-gallery): eframe is
  built with its `links` feature, so `Context::open_url` (About's links,
  the gallery's Help links, a terminal's links) opens the system's
  browser instead of doing nothing; it brings `webbrowser` (MIT OR
  Apache-2.0).
- A landing page for the site (https://quazardous.github.io/egui-pop/):
  a static page at the root saying what egui-pop is, with screenshots
  from the gallery's snapshots and links to the gallery, the docs, the
  API, the repository and the licences (`tools/site/index.html`, light
  and dark, no script nor external resource; its links checked by
  `tools/site/links.py`). The gallery moves to `/gallery/`; the docs'
  header links to both.
- The gallery turns About on (egui-pop-gallery): Help > About egui-pop
  gallery, and Help > "egui-pop on GitHub" and "Documentation"; the
  `about` page draws the dialog's body and opens the dialog.
- About the application (egui-pop-api; docs/about.md): the opt-in
  `about::AboutPlugin` adds Help > About *application* (the `about`
  command), a dialog with the name, icon, version, one-line
  description, licences, authors and links (repository, website, docs,
  issues, opened with `Context::open_url`) the host gives in an
  `AppInfo`, and a "Copy version info" button (the application's,
  egui-pop's and egui's versions, the platform, the renderer) copying
  plain text through the `clipboard.copy` step when the clipboard
  plugin is connected; `about.read` gives agents the same as JSON. Its
  text is in English and French.
- A command's title may say `{ $application }` (egui-pop-core,
  egui-pop-api): menus, the palette and the shortcuts editor fill it
  with the application's name (`AppBuilder::name`), in English and in
  translations; `strings::set_application` and `strings::application`
  hold it per context. The extractor keeps it a Fluent placeable in the
  English catalogue (egui-pop-i18n, `extract::plain_with`).
- The system clipboard over arboard (egui-pop-platform, feature
  `clipboard`, on by default; the facade's `platform-clipboard`; #73):
  `clipboard::SystemClipboardPlugin` installs `clipboard::Arboard` as
  the clipboard's system backend. A copy writes its richest standard
  representation (files as `file://` URIs, else an image, else HTML
  with its text, else text: arboard writes one per copy); a paste reads
  all four as one external item; the primary selection is read and
  written on X11 and Wayland. The clipboard opens on first use. On
  Wayland it goes through XWayland, or with `clipboard-wayland`
  (`platform-clipboard-wayland`: arboard's `wayland-data-control`,
  through wl-clipboard-rs, MIT OR Apache-2.0) through the data-control
  protocol where the compositor offers it; the `clipboard` collector
  says which (`Arboard::path`). English and French strings.
- The paste key with no text on the system clipboard (egui-pop-api;
  #73): egui-winit makes no paste event when the clipboard holds only
  files or an image, and drops the key's press; egui-pop recognises the
  chord by its release (a release of the paste key whose press egui
  never saw, no paste since, the command modifier held) and runs
  `edit.paste` with `no_text` (`PasteRequest::no_text`), so the system
  backend reads what the clipboard holds. With the default backend,
  which reads nothing, such a paste is refused when the owner's text is
  no longer there. docs/upstream.md says what egui 0.37's
  `NativeOptions::clipboard_shortcuts` and `Event::PasteImage` will
  replace.
- The clipboard's system backend (egui-pop-api, egui-pop-model; #73):
  `clipboard::SystemBackend` writes one copy's representations to the
  system clipboard at once (every one it writes, `writes`: the
  sanitised fallbacks and the private type itself where it can) and
  reads back what other applications left there, every format it can,
  as one external item with several representations
  (`ClipItem::external`: files as `text/uri-list`, an image as
  `image/png`, HTML, text), so negotiation picks the richest the target
  accepts. The default, `clipboard::EguiText`, writes text through egui
  and reads nothing, as before; a host gives its own
  (`Clipboard::system`), an application installs one
  (`clipboard::set_backend`). With a backend that reads, Edit > Paste
  from the menu pastes what the system clipboard holds, and the paste
  command is enabled for a target taking what it may read
  (`SystemBackend::readable`). The primary selection goes through it
  too (`clipboard::primary_text`, `clipboard::set_primary_text`); the
  `clipboard` collector names the backend and its platform path.
- Deferred clipboard pastes (egui-pop-api; #73): a target whose edit
  goes through the application's own loop implements
  `ClipTarget::apply` and answers `Pasted::Later` with a result to come
  (`host::pending`). The paste's history group stays open until the
  result arrives (one undo step still), the `clipboard.paste` step
  answers `"pending": true`, and the result is published as
  `clipboard.pasted` (the summary with the target's `changes` or its
  `error`), a failure or a loss shown to the user in a toast;
  `clipboard::pending_pastes` and the `clipboard` collector count those
  waiting. Dry runs still go through `ClipTarget::paste`.
- Clipboard transforms that see the target (egui-pop-api; #73):
  `Transform::for_target` receives the target's name, the element
  pasted into and what the target says of itself (`ClipTarget::context`,
  nothing by default), so a mask scaled to the image it lands on, a
  value clamped to the target's range or a name made unique is a
  transform, its loss in the toast and in paste special's preview,
  rather than an adaptation hidden in `ClipTarget::paste`.
- Clipboard endpoints over elements and areas (egui-pop-api; #73): in
  a node graph, a tree or a list of sliders the focus sits on each
  node, row or slider, so `clipboard::bind_element` binds each one's
  widget with its key and `clipboard::bind_area` any focused widget
  whose centre lies in an area (a widget bound alone wins, then the
  smaller area). The source and the target receive the element's key
  (`ClipSource::copy_element`, `Cut::element`, `Paste::element`;
  `clipboard::element` says the focused one), and agents name one with
  `element` in `clipboard.copy` and `clipboard.paste`. The focused
  widget's rectangle is read from egui's lists of widgets, never through
  `Context::read_response`, which surrenders the focus of a widget not
  hovered during a press. `clipboard::ways_for` and
  `clipboard::paste_special_for` take a whole request (its element
  included). Breaking: `Cut` and `Paste` have an `element` field.
- Translatable clipboard titles (egui-pop-api, egui-pop-model,
  egui-pop-i18n; #73): a type's title is a declaration under
  `clip-<format>.title` (`clipboard::type_title_key`), listed by the key
  extractor; an item carries its title as a catalogue message with its
  arguments (`ClipItem::title_key`), its English `title` the fallback;
  the undo step's label ("Paste { $title }", "Cut { $title }") and plain
  text's name in paste special are catalogue strings
  (`clipboard::title_of`, `clipboard::format_title`). English and French
  strings.
- Snapshots, the hover preview, "Undo this step" and the replaced
  steps in the history (egui-pop-model, egui-pop-api, ADR 0014;
  docs/history.md): `History` gains `features`, `snapshots`,
  `snapshot`, `restore`, `forget`, `undo_step`, `replaced` and
  `preview`, each with a default (unsupported, or nothing), so an owner
  implementing none of them keeps working. `StoreHistory` supports them
  all over the value store (`Store::take_snapshot`,
  `Store::restore_snapshot`, `Store::undo_step_in`, `Store::replaced_in`,
  `Store::values_at`; a jump reaches a replaced step). The history
  panel lists the snapshots above the steps (a click restores one, a
  context menu restores or deletes it, a "Take a snapshot" button),
  previews the row under the pointer (the owner's answer, what differs,
  in its tooltip; ended in the pass the pointer leaves, and a pointer
  resting on a row lets the window idle; `history::hover_in` and
  `history::rows_drawn` give a host's own rows the same), offers "Undo this
  step" in a step's context menu (a refusal says why in a toast) and
  shows the replaced steps behind a "Show replaced steps" toggle. New
  steps `edit.restore` and `edit.undo_step`; agents get
  `history.snapshot`, `history.restore`, `history.drop_snapshot` and
  `history.undo_step` (with `scope`, `if_rev` and `dry_run`), and
  `history.read` lists the snapshots, the replaced steps and the
  features. The gallery's `history` page shows them all, with a
  snapshot taken as an agent.
- `file.preview` for agents (egui-pop-api, docs/files.md): a path's
  preview metadata (folder or not, size, modification time, provider,
  kind, dimensions, pages, a folder's counts, the provider's facts, or
  why there is none), no pixels and no text; `files::preview_metadata`
  from code. The gallery's `files-preview-pop-dark` snapshot shows the
  picker previewing an image; tests drive the pane, `Alt+P` and the
  command with a fake provider and the demo folder.
- The gallery's demo folder has real files (egui-pop-gallery): its
  images (PNG and JPEG, drawn with the `image` crate), a text file, a
  Markdown document and a CSV table are made by code at start, with a
  fixed modification time, instead of placeholders holding the bytes
  `demo`; on the web the picker reads the same files from memory, so
  the files page shows previews there too.
- The system's thumbnails in the file picker (egui-pop-platform,
  feature `thumbnails`, off by default; the facade's
  `platform-thumbnails`, part of `platform`): `thumbnails::ThumbnailsPlugin`
  registers a preview provider of the lowest priority reading the
  freedesktop thumbnail cache, else running the installed thumbnailer
  for the file's MIME type, with a timeout and a cancel (Linux and the
  BSDs). Windows (the shell's thumbnails) and macOS (QuickLook) are not
  done yet and say so; the web has none. The gallery registers it.
- Built-in file previews (egui-pop-api, docs/files.md), registered by
  the files plugin (`FilesPlugin::without_builtin_previews` leaves them
  out): PNG and JPEG images scaled down with their dimensions (feature
  `image-previews` of egui-pop-api and the facade, on by default,
  through the `image` crate eframe already uses), Markdown drawn simply
  by a small renderer of egui-pop's own, the first lines of text and
  code files, and folders with their item count and first images.
- A preview pane in the in-app file picker (egui-pop-api,
  docs/files.md): beside the list, the highlighted entry's preview and
  its facts (size, a folder's items, dimensions, pages, modification
  time, the provider's own); `Alt+P` or the Preview box shows or hides
  it, remembered in the `files.preview` setting (on by default).
  `FilePicker::with_previews` gives the pane to a picker of one's own;
  the `files` collector says the highlighted entry's preview state. The
  picker's modal is wider with the pane; snapshots showing the picker
  change.
- Pluggable file previews (egui-pop-api, docs/files.md):
  `files::preview::PreviewProvider`, registered on
  `Files::previews`, chosen by file extension, MIME type, magic bytes or
  folder with a priority (a provider may pass to the next); previews
  are made on a worker thread (in the frame on the web), the one asked
  before cancelled when another is asked, cached by path, size and
  modification time up to a size, and a provider's error or panic is
  shown as a reason. The `files` collector lists the providers and the
  cache.
- The in-app file picker reads through a file system (egui-pop-api,
  docs/files.md): `files::fs::FileSystem`, the system's (`StdFs`) by
  default or a folder held in memory (`MemoryFs`), given with
  `FilesPlugin::file_system` or `Files::set_file_system`, so that the
  picker shows files on the web build too; `FilePicker::new_in` makes a
  picker on one. `files::PLUGIN` names the plugin.
- Toolbars (egui-pop-api, egui-pop-core, egui-pop-tokens;
  docs/toolbars.md, docs/icons.md decision 8): `toolbars::Toolbar` draws
  a menu's items, contributed as any menu's, as a row or a column of
  buttons. Each shows its command's icon (`icon_on` while checked), its
  title and first key in the tooltip, and is on (framed, announced as
  toggled) while its `checked` clause holds, greyed with the reason where
  it does not apply, busy while its run waits; groups are separated, a
  submenu opens its menu, a list gives a button per entry. `Labels`
  shows icons (the default), icons with their titles, or titles; the
  tools that do not fit go into a "More tools" menu, named after the
  toolbar (`Toolbar::name`: "More tools: Formatting"). Sizes follow
  `size.icon.toolbar` and `space.xs`, so the density moves them. A new
  kit component, `toolbar-button` (based on `icon-button`), paints the
  buttons. `toolbars::layout` and the `toolbars` debug collector give
  agents every tool drawn, its state and whether it overflowed. The
  gallery's new `toolbars` page shows them, egui-pop's Edit commands
  included.
- Status bar items show icons (egui-pop-api; docs/status-bar.md):
  `Indicator::icon` (by name; `IndicatorState::icon` lets a reducer
  change it) draws an icon before the item's text, in its colour; an
  item without one that runs a command shows the command's (its "on"
  icon while the command is checked). An item with an empty text shows
  its icon alone, named by its label for screen readers. The names are
  checked like other declarations (`unknown-icon`), and
  `strips::status` gives each item's `icon`. The gallery's strips page
  puts an icon on its node item and adds a sync item shown by its icon
  alone.
- `Ctx::command_icon` (egui-pop-api; docs/icons.md, section 4.2): a
  plugin sets the icon (and the "on" icon) of a command it does not
  own, egui-pop's own or another plugin's; the last one wins, it goes
  with its plugin, a command not declared is reported
  (`unknown-command`), and the `commands` collector says who set it
  (`icon_set_by`; `AppHandle::icon_set_by`).
- egui-pop's own commands carry icons (egui-pop-api, egui-pop-editors,
  egui-pop-platform, egui-pop-core; docs/icons.md, section 4.2), shown
  by menus and the palette: Undo and Redo, Cut, Copy, Paste and Paste
  special, Settings, the command palette, Full screen, the light and
  dark toggle, the window's buttons and menu, Back and Up, the editors'
  Find and Save, the terminal's Copy, the resets of the palettes and
  the arrangement, and the log and crash report commands. Three
  built-in icons are new for them: `cut` (scissors), `paste` (a
  clipboard) and `paste-special` (a clipboard holding lines), drawn
  from the icon font or painted.
- The gallery's `history` page (egui-pop-gallery): values bound to the
  store, a button making a change as an agent, and the history panel's
  list beside them, a click jumping to a step; the History panel is in
  the gallery too.
- The history panel and the `history.*` commands (egui-pop-api, ADR
  0014): `history_view::HistoryPlugin` brings a `History` panel (closed
  until asked for, in the end side bar; `history_view::show` draws it
  anywhere) listing the scopes as chips, then the chosen scope's steps
  under a "Start" row: the head selected, the steps a redo would make
  again muted, a step made by an agent, a script or another process
  named with its origin; a click jumps there through `edit.jump`. For
  agents, `history.list`, `history.read`, `history.undo`, `history.redo`
  and `history.jump` (each with `scope`, else where the keys go,
  `if_rev` and `dry_run`; kept out of the palette) run through the same
  steps as the keys (a dry run changes nothing and publishes no
  `edit.undone` nor `history.changed`); `history::ask` is
  the same request from code.
- Tips declared in files (egui-pop-api; docs/tips.md): `tips/<id>.md`, a
  header (`id`, `surface`, `command`, `target`, `contextual`), a
  `# Title` and the text, registered with `Tips::add_files` (built in
  with `include_str!`) or `Tips::add_dir`, which report each file that
  could not be read with its line. A tip's text shows `**bold**` and
  `` `code` ``, and `{key}` / `{key:<command>}` become the key bindings
  in force, so a rebound key shows rebound (`{ $key }` and
  `{ $key-<command> }` in a catalogue). `Tip` gains `surface`,
  `command`, `target` and `origin`. The gallery's tips of the day are
  files now (`crates/egui-pop-gallery/tips`).
- Tips chosen by rules and shown beside what they are about
  (egui-pop-api; docs/tips.md): with `Tips::set_auto(true)`, a tip
  comes by itself five seconds after the start, then the first time a
  tip's `surface` holds. The rules skip a tip dismissed, one whose
  command a person already used (`tips.used`, read from the journal),
  one whose surface does not hold and one shown in the last day
  (`tips.seen`), then take the one shown longest ago (`Tips::pick`,
  `Tips::refusal`, `tips::pick::Rules`). Its card ("Did you know?",
  Got it, Next tip, No more tips, Not now) never takes the focus; it
  goes beside its `target` without covering it, with a halo around it
  (`tips::mark` and `tips::target` name what a tip may point at; the
  theme's optional `tip-card.halo-color` and `tip-card.width`), and in
  the bottom corner at the start without one. Commands `tips.show`,
  `tips.next`, `tips.gotIt`, `tips.notNow` (Escape), `tips.off` and,
  for agents, `tips.current`; the `tipShown` context key and a
  `tip.shown` event. `tips.reset` ("Show every tip again") also forgets
  which tips were shown today; the commands used stay recorded. The
  gallery's tips page shows a tip pointing at a button.
- A tips browser with a switch per plugin (egui-pop-api;
  docs/tips.md): "Tips…" in the Help menu (`tips.browse`, in a dialog)
  lists every tip by the plugin that declared it, with its text, whether
  it was dismissed or its command used, and a Show button; each
  plugin's group turns its tips off alone (`tips.off`,
  `Tips::set_origin_on`, `tips.origin` for agents), for the tip of the
  day, hints and the cards alike. `tips::browser` draws it anywhere.
- A lint for tips (egui-pop-api, egui-pop-test; docs/tips.md):
  `tips::lint::problems` reports a tip whose command (or one a
  `{key:<command>}` names) is not declared, a `{key}` without a command,
  a surface that does not parse, a target never named, an id not
  prefixed by its origin; `egui_pop_test::assert_tips_clean` fails a
  test with them. The gallery's tips are checked.

- The extension template's command declares an icon
  (`CommandSpec::icon("plus")`), shown by menus and the palette.
- The command palette shows a command's icon (egui-pop-api;
  docs/icons.md, section 7): `CommandSpec::icon` in a column before the
  title, as JetBrains' Find Action does, kept on every row while one of
  the matches has an icon so the titles align. The icon is decorative
  and recorded in the icon registry's drawn list (`palette`).
- Menus show the commands' icons in an aligned gutter (egui-pop-api,
  egui-pop-model, egui-pop-core, egui-pop-tokens; docs/icons.md,
  section 5): every row starts with a column of fixed width holding the
  command's icon (`CommandSpec::icon`, or `icon_on` while checked), and
  its label starts after it whether it has an icon or not. A checked
  command with an icon shows it framed, as Word does; one without an
  icon gets the tick there. Radio items are new (`MenuItem::radio`): the
  chosen one of a group gets a dot, and AccessKit reads them as radio
  buttons. A disabled entry's icon is greyed with its label, and the
  reason stays in the tooltip. Shortcuts keep a right-aligned column
  before the submenu arrows' one. The gutter is a new kit part,
  `menu-item-gutter`: its `width` (else the inline icon size plus
  `space.s` on each side, 24 points comfortable, 16 compact) and its
  `selected` state, the frame. A `menus.icons` setting picks `on` (the
  default), `off` (no icons; the gutter is kept only in a menu with a
  check or radio item) or `platform` (off on GNOME, as KDE Plasma's
  `ShowIconsInMenuItems` says, on elsewhere). `menus::rows_drawn` gives
  agents and tests each row's icon, mark and where its label starts.
  The gallery's menus page shows icons, framed toggles, ticks, a radio
  group and a disabled entry.
- The history contract (egui-pop-api, ADR 0014): `history::History`,
  the owner of the application's histories, reached through
  `Host::history()` (the kernel's) or egui-pop's `StoreHistory` over the
  value store; its scopes, their steps (`line`, `tips`, `rev`) and the
  requests `undo`, `redo`, `jump` (all with `if_rev` and `dry_run`),
  `group` and `close`. Local scopes (`history::LocalScope`, registered
  for a focus surface with `Ctx::local_scope`; `StoreScope` over one of
  the store's histories) keep a component's own history. Ctrl+Z,
  outside a text field, undoes in the innermost focused surface with a
  local scope, else the newest step among the owner's scopes active in
  the window (`history::target`); redo goes back to the scope last
  undone. Undo, redo and the new jump are vetoable steps (`edit.undo`,
  `edit.redo`, `edit.jump`) naming their scope, a before-hook may
  redirect them, a gesture in progress refuses them; each answer
  publishes `history.changed` or `history.refused`, and the owner's own
  moves are published at the next pass. The application gives the store
  a clock and seals merging when the focus moves. The `history`
  collector lists the scopes and where the keys go.
- Undo histories by scope (egui-pop-model, ADR 0014): the pure parts
  of the history contract in `history` (`ScopeId`, `ScopeInfo`,
  `StepInfo`, `Label`, `Line`, `Request`, `Refusal`, the merge rule
  `merges` with its one-second `MERGE_WINDOW`, the routing rule
  `newest`, `plan_jump`). The value store keeps one history per scope:
  a write's step goes to the application's (`APP`) unless it names
  another (`Set::history`) or one was entered on the thread
  (`enter_history`); each step has an id, its time on the store's
  clock (`Store::set_clock`), the place it was made in
  (`Store::set_place`) and its group. Writes with the same merge key
  (`Set::merge`) from one origin less than a second apart are one step,
  until `Store::seal`. `undo_in`, `redo_in`, `jump_in` (all or nothing),
  `check_walk` (a dry run), `history_rev` and `gesture_open` reach each
  history.
- A `scroll-bar` kit component (egui-pop-tokens, egui-pop-core): a
  theme gives scroll bars a `width`, a `margin` to the edge, a
  `placement` (`over` the content, floating, or `beside` it, taking
  room), a `visibility` (`always`, on `hover`, while scrolling), a
  `track-fill` (transparent for none), and the thumb's fill at rest,
  under the pointer and dragged, and its radius. The terms become
  egui's `ScrollStyle` with the theme (`Kit::scroll`,
  `ScrollBarKit::style`), so every scroll area follows them, an
  application's own and a scoped theme's included; the colours, which
  egui shares with buttons, come in a `ScrollBar` scope
  (`Stock::ScrollBar`, `UiPop::scroll_area`). The defaults are egui's
  own floating bars: the built-in themes look as before. What egui
  cannot draw is in the kit's problems. The theme editor lists the
  tokens with the components', `docs/kit.md` gives a thin bar shown at
  rest as an example, and the gallery's `scoped` page shows one.
- One icon registry (egui-pop-core, egui-pop-api, egui-pop-views;
  docs/icons.md, section 4): an icon is named from one vocabulary,
  egui-pop's names (`settings`), the Phosphor glyphs' as
  `phosphor:<name>` (`phosphor:grid-four`, about 1,500 with the
  `phosphor` feature) and the registered SVGs, a plugin's prefixed by
  its id (`my-plugin:mask-circle`, `Ctx::icon`,
  `icon_set::register_for`). Names are resolved once
  (`icon::registry::lookup`); an unknown one is logged, listed
  (`icon::registry::unknown`) and drawn as a placeholder instead of
  nothing. Widgets taking an icon accept a name too (`ListItem::icon`,
  `Input::leading_icon` and `trailing_icon`, `Attached::icon`,
  `Indicator::icon` and `toggle`, `Source::named` for a tree's rows);
  list entries are serialised with their icon's name for agents, and
  the icons tree rows and inputs draw are recorded by name each pass
  (`icon::registry::drawn`).
- Command icons, checked and shown to agents (egui-pop-model,
  egui-pop-api): a command declares its icon once, with an optional
  icon shown while it is checked (`CommandSpec::icon`,
  `CommandSpec::icon_on`). The `unknown-icon` diagnostic names each
  command, panel or place whose icon does not resolve. The `commands`
  collector gives each command's `icon`, `icon_on` and `unknown_icons`;
  a new `icons` collector lists the vocabulary, every declared icon and
  whether it resolves, the unknown names with who asked for them, and
  the icons drawn by name in the last pass; its `search` action finds
  names.
- Icons on the breadcrumb (egui-pop-api): a place declaring an icon
  (`FrameSpec::icon`) shows it before its crumb, except in the compact
  density; `contexts::crumb_icons` and the `strips` collector's
  `breadcrumb_icons` give them by name.

- A real-window scenario under wbox (`tools/wbox/windows.py`): the
  gallery with its notes detached into a window of their own, the
  command palette opened there and a dialog blocking the other windows,
  checked from the debug bridge. The new `windows` collector
  (egui-pop-api, `AppHandle::describe_windows`) says which window is
  active, each window's overlays and the modal blocking the others, and
  where the palette and the popup menu are; `overlay::stacks`
  (egui-pop-core) lists every window's overlays. The gallery's new
  `--detach <panel>` (`GALLERY_DETACH` in wbox) detaches a panel at
  start.
- Collapsible sections stacked in a panel (egui-pop-core):
  `sections::Sections` lays out sections, each a title band (the
  disclosure mark, the title in capitals, a count) over its own
  scrolling body. A click, Space or Enter folds or opens a section; the
  line between two open sections resizes them, and a double click on it
  gives the heights back; each keeps a least height (two rows by
  default). What is folded and the heights are remembered with the
  window's layout (`sections::Layout`). A band is a button named by its
  title and count, expanded or not; a boundary a splitter ("Resize
  Live"); `sections::laid_out` gives the stack as drawn, for agents and
  tests. Drawn by three new kit components, `section-band` (handler
  `section`, lines above and under it), `section-disclosure` (the
  `disclosure-*` glyph roles) and `section-count` (based on
  `indicator-badge`). The gallery's `sections` page shows them; the
  survey and the classic apps compared are in `docs/sections.md`.
- VS Code's layout controls in the title bar (egui-pop-api):
  `FramePlugin::own().layout_controls(true)` puts at the end of the bar,
  before the window's buttons, a "Customize layout" button and a toggle
  per area (the primary side bar, the panel, the secondary side bar),
  its icon filled while the area shows and outlined while it is folded
  or hidden, its tooltip giving its key, drawn by the kit's
  `icon-button` (`layout_controls::show`, the `egui_pop.frame.layout`
  block of the `app.caption` zone). The button opens the layout menu
  (`layout_controls::MENU_LAYOUT`, also View > Customize layout): the
  area toggles, the arrangements (the application's templates and the
  saved ones, the current one ticked), "Save the current arrangement
  as…", the primary side bar on the left or the right, and the panel
  under the editors or across the full width. The options are the
  commands `workbench.layout.sideBarPosition` and
  `workbench.layout.panelAlignment`, each change a write of its setting
  and one undo step; `workbench.layout.customize` (the `layout` icon)
  opens the menu.
  `workbench.arrangement.save` without a name asks for one in a dialog,
  suggesting a new name. English and French strings. The gallery has a
  Layout controls page, and its own title bar shows them.
- VS Code's area toggles (egui-pop-api): `workbench.toggle.primarySideBar`
  (`Ctrl+B`), `workbench.toggle.panel` (`Ctrl+J`) and
  `workbench.toggle.secondarySideBar` (`Ctrl+Alt+B`) fold a shown area to
  its strip or show it again through the `workbench.fold` step, keeping
  its panels; an area with nothing left to show gets its first closed
  panel back (`workbench.show`). They are in the View menu, ticked while
  their area shows, and the context keys `sideBarVisible`,
  `panelVisible` and `auxiliaryBarVisible` say so
  (`layout_controls::area_shown`, `toggle_area`). Their icons are the
  layout icons (`CommandSpec::icon` and `icon_on`: `layout-left-off`
  and `layout-left`, and so on), filled while their area shows. English
  and French strings.
- The primary side bar on the left or the right (egui-pop-api): the
  `workbench.side_bar_position` setting (`left` by default, or `right`)
  draws the start side area on the window's right and the end one on
  its left, with their strips, the open areas lying over the centre and
  the activity bar beside the primary one, as VS Code's "Primary Side
  Bar Position". Panels keep their areas; a change is one undo step.
  English and French strings.
- Layout icons (egui-pop-core): `Icon::Layout`, and `LayoutLeft`,
  `LayoutBottom`, `LayoutRight` with their `-off` twins (`layout-left`,
  `layout-left-off`...): a frame whose area is filled while it shows and
  outlined while it is folded or hidden, as VS Code's layout toggles.
  Always painted, on the pixel grid.
- A widget's own secondary button (egui-pop-core): a widget that needs
  the right click for something else claims the secondary click, the
  drag or both on its rect (`pointer::claim::claim_secondary` with a
  `SecondaryClaim`). Where it does, no context menu opens, neither a
  declared one on a parent (egui-pop-api's `menus::context_menu`) nor
  egui-pop's own (the node graph's, the status bar's, a tree's, the
  title bar's system menu), and the canvases' profile bindings for that
  gesture do not fire (the image viewport's secondary clicks and drags,
  the graph's secondary drag under the Blender / node editors profile).
  `claim::context_menu` is egui's `Response::context_menu` obeying
  claims. The curve editor claims its secondary click (egui-pop-viewport):
  deleting a point no longer opens a menu around it. The shortcuts
  editor lists the uses widgets said under *Widgets' own gestures*
  (egui-pop-api), and the debug bridge's new `pointer` collector shows
  the profile in force, the hint, the claims in force and the uses.
  This settles the pointer gestures' last open question.
- The root crumb named by the application (egui-pop-api):
  `ContextsPlugin::root_label` says what is open at the root of the
  breadcrumb (a workspace, a project), asked each time the crumb is
  said and given the translated title, so it follows the application's
  state and its language; `ContextsPlugin::root_key` gives the root's
  title as a string of the application's catalogue, translated. The
  breadcrumb, the status bar, `context.read`, the announcement of where
  the user is and the undo toast say it.
- The node graph exported as an SVG image (egui-pop-viewport,
  egui-pop-imaging): `graph::GraphExport` draws the graph from its model
  and layout, not from the screen, so it is crisp and the same graph
  gives the same text: group frames, wires in the graph's `WireStyle`,
  nodes with their ports, and stacks, in the theme's colours
  (`ExportTheme`). `ExportOptions` picks the whole graph or the
  selection, the level (the overview, the ports by default, or the
  detail with each parameter's value), the background and the title.
  `GraphEditor::export_svg` exports what an editor would draw;
  `GraphExport::capture` exports from a model and a `GraphState`.
  Agents run `graph.export` on an editor shown with `show_graph`, which
  keeps a copy at each frame (`GraphEditor::keep_export`). The
  gallery's node graph page has an Export menu.
- The node graph exported as PNG and PDF (egui-pop-viewport,
  egui-pop-core, egui-pop), each behind a feature:
  `graph-png` gives `GraphExport::png(&options, scale)`, the SVG export
  rendered by resvg with its text support at `scale` pixels per point;
  `graph-pdf` gives `GraphExport::pdf(&options)`, converted by svg2pdf
  with the fonts embedded as subsets and the text kept as text. Both
  draw the labels in the theme's installed faces
  (`fonts::installed_faces`, carried by `GraphExport::faces`), egui's
  bundled faces behind them, never the system's, and give the same
  bytes for the same graph (the PDF with fixed metadata and its objects
  in a canonical order).
- `graph.export` writes PNG and PDF (egui-pop-imaging, egui-pop): its
  `format` argument is `svg` by default, `png` (with a `scale`) or
  `pdf` with the `graph-png` and `graph-pdf` features, the image
  base64-encoded.
- The gallery's node graph page exports PNG and PDF too: its Export
  menu offers each format built in (the gallery's `graph-png` and
  `graph-pdf` features, on by default), for the whole graph and for the
  selection.
- The gallery's `workbench` page folds either side bar to its strip,
  opens its panels as flyouts, and feeds the outline's indicator (new
  headings) shown on its strip icon.
- Strip icons and flyouts (egui-pop-api, `docs/workbench.md`): a side
  area's strip shows one icon per panel in tab order, from
  `PanelSpec::icon` (a vector icon tinted by the kit's
  `activity-bar-item`) or the title's first letter, its tooltip giving
  the title and the panel's key. On a folded area a click opens the
  panel alone as a flyout over the centre without moving the layout
  (`workbench.flyout`, `AppHandle::open_flyout`); Escape or a click away
  closes it, a double click or its pin button unfolds the area with the
  panel shown, and its free edge resizes it, the width kept per panel
  and saved with the layout (`Layout::flyouts`,
  `workbench.flyout_size`). A panel's indicator
  (`strips::Indicator::panel`) shows on its icon as a badge or a dot
  while the panel is not shown, instead of in the status bar. Agents
  read the icons, their indicators and the flyout in the `workbench`
  collector and `workbench::strip`. The centre never folds:
  `workbench.fold` refuses it. Overlays drawn by their owner join the
  stack's rules through `overlay::hold` (egui-pop-core).
- The text size starts from the system's text scaling (egui-pop-api,
  egui-pop-platform): `AppBuilder::system_text_scale` makes the
  desktop's "larger text" factor (`text::SystemTextScale`) the default
  of `appearance.text_size`, rounded to a step, separate from the
  display's scale. A value the user chose always wins, and the seeded
  one is never saved as theirs. `platform::text_scale::read` (feature
  `platform-text-scale`) reads it in-process: GNOME's
  `text-scaling-factor` through the Settings portal, KDE's forced font
  DPI from its files, Windows' "Make text bigger" through the registry
  API; nothing on X11, where `Xft.dpi` already carries it, nor
  elsewhere. `EGUI_POP_TEXT_SCALE` stands in for the system. Agents
  read it in the new `text_scale` collector (`text::describe`,
  `text::user_set`). Guide: docs/fonts.md.
- Device tiles (egui-pop-viewport, feature `wgpu`): a source that
  renders on the GPU hands the viewport a tile already on the render
  device, `TileSink::deliver_device` with a `device::DeviceTile`: a 2D
  texture of any float-sampled format, or a storage buffer of `f32`
  values (one to four channels, rows and offset given by
  `BufferLayout`, a tile cut from a whole image by its origin), read in
  place by the GPU path's shader. Scene values go through the display
  stage as uploaded tiles do, display values are shown as they are.
  Each tile is checked against the render device (`gpu::render_device`,
  `TileSink::render_device`): one from another device, without a GPU
  path or that does not fit is refused with the reason
  (`DeviceTileError`, `ViewportState::last_error`) and falls back to
  the source's CPU pixels when it offers some (`DeviceTile::fallback`),
  made on the delivering thread, never on the interface thread: a tile
  refused when the interface takes it in is asked for again. The
  render device is read when needed, so a GPU path installed after the
  first frame takes over: tiles served from fallback pixels are asked
  for again as device tiles. `DeviceTile::keep` attaches what the
  producer needs alive while the tile is held (its image and the
  charge it carries in a GPU memory ledger), dropped when the tile is
  replaced, evicted or refused, or the viewport's state is dropped.
  The loupe, the before and after sides, the Wayland image surface and
  what the `under_overlays` hook paints draw over device tiles as over
  uploaded ones. Upload counters: `ViewportState::transfers` and
  `frame_transfers` count the tile bytes copied to the GPU where the
  copy happens and the device tiles bound in place, shown in the
  `viewport` collector (`tiles.uploads`, `tiles.last_error`, and the
  `device` and `refused` counters of `tiles.stats`). Buffers need an
  adapter that reads storage in a fragment shader
  (`gpu::reads_fragment_storage`): on WebGL 2 the GPU path builds no
  buffer pipeline, refuses buffer tiles with
  `DeviceTileError::BuffersUnsupported` and says so in
  `RenderDevice::buffers` and the collector's `tiles.device`; textures
  and uploaded tiles work everywhere. See
  [device tiles](docs/viewport.md#device-tiles).
- Status items with alignment, priority, live states, popovers and
  hover cards (egui-pop-api): `strips::Indicator::align` puts an item
  at the bar's start (after the breadcrumb and the chips) or its end;
  `Indicator::priority` says what stays on a narrow bar, the items that
  give way going into a `…` menu instead of vanishing.
  `IndicatorState::errors` and `warnings` show as counts with their
  icons in the danger and warning tones; turning to errors pulses once
  and is announced once, politely. `Indicator::popover` opens a small
  layout next to the item on a click or Enter (Tab goes into it; Escape
  or a click outside closes it, the focus back on the item), and
  `Indicator::hover` gives a rich hover card in place of the tooltip,
  `Ctrl+K Ctrl+I` opening it on the focused item. Agents run
  `status.item.open` and `status.item.hover`, and read each item's
  alignment, priority, busy state, counts, popover and card in
  `strips::status`, the `strips` collector (with the popover open) and
  `context.read`. A press on a popover's anchor is no longer a click
  outside it (egui-pop-core, `OverlayStack::set_anchor`): the widget
  that opened it toggles it closed instead of reopening it.
- Rich hover cards (egui-pop-core): `hover_card::HoverCard` shows a
  `Card` next to any widget, the tier between a tooltip and a popover:
  formatted text (`**bold**`, `` `code` ``, `- ` list lines), rows of
  key and value, progress, separators and command links. It opens
  after the hover delay, stays while the pointer moves onto it, closes
  on leave after a short grace, on Escape or a click elsewhere;
  `hover_card::open` opens it from the keyboard with the focus on its
  first link. The card is the widget's accessible description, and as
  data (`Card::plain_text`, serialised) agents read it without
  hovering.
- The gallery's `clipboard` page: two palettes copying a typed colour
  between them (Ctrl+C, Ctrl+X, Ctrl+V and the Edit menu), a grey
  palette taking it only through a lossy transform, paste special's
  ways with their previews, and a text field keeping egui's own copy
  and paste.
- The clipboard (egui-pop-api, ADR 0015, `docs/clipboard.md`): the
  `Clipboard` contract (one item per slot, the user's and each agent
  session's own, a revision, `clipboard.changed` on the journal),
  reached through the new `Host::clipboard` with `LocalClipboard` as
  the default, kept by `ClipboardPlugin`. Components register
  endpoints (`clipboard::register`, `Ctx::clip_endpoint`, `bind` to the
  widget drawing them) with a `ClipSource` and a `ClipTarget`; plugins
  declare types (fallbacks, parts, migrations), transforms (lossy or
  not) and sanitisers per boundary (`Ctx::clip_type`,
  `Ctx::clip_transform`, `Ctx::clip_sanitiser`). The `clipboard.copy`
  and `clipboard.paste` steps can be vetoed and redirected; a paste is
  one undo step (the new `Host::begin_group` and `Host::end_group`, the
  store's by default), a cut copies only once its delete is accepted.
  `edit.cut`, `edit.copy`, `edit.paste` and `edit.pasteSpecial` (a
  choice of every format, transform and part, each with its preview)
  sit in the Edit menu, greyed (`canCut`, `canCopy`, `canPaste`) when
  nothing focused answers, and run from egui-winit's copy, cut and
  paste events too; text fields keep egui's own. Agents have
  `clipboard.copy`, `clipboard.paste` (with `format`, `transform`,
  `parts`, `if_rev`, `dry_run`), `clipboard.offers`, `clipboard.read`
  and `clipboard.write`, and the debug bridge a `clipboard` collector.
  `CtxError` gains `Clipboard`.
- The clipboard's model (egui-pop-model, ADR 0015): `clipboard::FormatId`
  (MIME-like formats, an application's private types
  `application/x-<app>.<type>+json`), `ClipItem` (a typed item with its
  readable fallbacks, its origin and what sanitisers left out), `Slot`
  (the user's, or a session's own), `Boundary`, `TransformSpec`, and
  `negotiate`, `choose` and `candidates`, which pick how a paste goes
  from what a copy offers and what a target accepts (one transform,
  never a chain), or say why nothing fits; `strip_controls` and
  `html_to_text` for content coming in from outside.
- Custom pages in the settings window (egui-pop-api), closing E5 of the
  mount contract: `Ctx::settings_page` mounts a `SettingsPage` a plugin
  draws itself, in the tree under a section or a page of its own
  (`under`, `order`), found by the search through its title, its
  `keywords`, its description and the `settings` it edits (which leave
  the generated sections; `settings_window::setting_row` draws one as
  the window does). Its reset takes them back to their defaults as one
  undo step, with a reset of its own for the rest (`reset_with`). It is
  checked against the new settings page host (`mounts::SETTINGS_PAGE`,
  column T of `docs/hosts.md`): a component that does not fit is
  refused and reported. Its body is drawn in a focus scope and a fault
  boundary. Agents see the tree and the pages in the new
  `settings_window` collector and open one with `app.settings.page`
  (`{"page": "<id>"}`). English and French strings. The gallery's
  settings plugin adds a "Greeting preview" page under its section.
- Font previews and the system's faces given (egui-pop-core):
  `fonts::set_preview` makes each role's preview families
  (`pop.preview.ui.400` and the other weights) draw a list of families
  before it is applied, the theme's fonts untouched; every install
  defines them, so a preview never vanishes when the theme switches
  while it is shown. `fonts::with_preview` draws a `Ui` in them (its
  text styles and the text roles), `fonts::shown_font_id` gives a
  role's font where it is drawn, `fonts::preview_family` and
  `fonts::preview` read them. `fonts::set_system_faces` gives the
  system's fonts of a context in place of fontdb's (tests that must
  not depend on the machine, or an application finding fonts its own
  way); `fonts::origin_of` says where a family a theme names would be
  found, `None` when it is missing here, and `fonts::is_generic` names
  the generic families.
- The theme editor previews a font before it is applied (egui-pop-api):
  the Fonts tab has its own preview pane, drawing the sampler and
  a sample line per role in the draft's theme and in the families
  edited, while the rest of the application keeps the fonts installed.
  Resting the pointer on a family draws it first
  (`ThemeEditor::preview_face`, `ThemeEditor::font_preview`); "Apply
  the fonts" applies, and the new "Cancel the font edits"
  (`ThemeEditor::cancel_fonts`) drops the edits. Settings › Appearance
  › Fonts draws the family the pointer rests on in its picker in the
  preview before it is picked. `theme_editor::font_sample` draws in the
  preview families inside `fonts::with_preview`. English and French
  strings. Closes #49.
- The theme editor picks a face installed on the system (egui-pop-api,
  egui-pop-tokens): the Fonts tab lists the families installed (egui's,
  the application's, the user's font files and the system's with
  `system-fonts`), with a search and the role they are for
  (`ThemeEditor::installed_families`, `ThemeEditor::set_face_search`).
  Resting the pointer on one previews it; picking one puts it first in
  the role's families, the others its fallbacks and a generic family
  added when there is none (`ThemeEditor::choose_face`), applied with
  "Apply the fonts". A theme names the face by its family name: where
  it is missing, the next family of its list draws, the Fonts tab marks
  it "Not installed here", and opening or importing the theme warns
  with the new `Warning::FontMissing` (egui-pop-tokens), naming the
  family drawing instead. English and French strings. Closes #50.

### Changed

- **Breaking (debug bridge, commands):** the bridge has a mode, commands a read-only
  flag (egui-pop-core, egui-pop-model, egui-pop-api, egui-pop-editors,
  egui-pop-imaging; `docs/agents.md`, ADR 0024). `AppBuilder::debug_bridge` takes a
  `BridgeMode`: `On` (the default, as before), `ReadOnly` (only calls that change
  nothing) or `Off` (every call refused); the user's calls (devtools,
  `debug_call_as(.., Origin::User)`) are never held to it, and refusals are on the
  journal (`debug.call.refused`). `CommandSpec::read_only` marks a command that only
  reads; `commands.run` reports `mutates: false` for one, and the commands
  collector shows `read_only`. Marked: `value.get`, `value.list`, `about.read`,
  `clipboard.read`, `clipboard.offers`, `context.read`, `history.list`,
  `history.read`, `links.check`, `file.preview`, `tips.list`, `theme.read`,
  `editor.read`, `terminal.read`, `graph.read`. A call that only reads is now also
  published (as a failed `debug.call`) when it fails, so a refused `commands.run`
  is on the journal once whatever its command. `Collector::mutates` and
  `FnCollector::mutates_when` say per call whether an action mutates;
  `DebugBridge::refusal` takes the call's arguments. **Migration:** a `Collector`
  implemented by hand keeps working (`mutates` has a default); code calling
  `DebugBridge::refusal` passes the arguments; an application's own commands that
  only read add `.read_only()` to be run by a read-only bridge.

- **Breaking (terminal, agents):** `terminal.send` is no longer offered to agents
  (egui-pop-editors, egui-pop-api; `docs/editors.md`, `docs/agents.md`). It types
  into the terminal's program, in a PTY shell any command the user could run; an
  agent's `terminal.send` is now refused (`command.refused` on the journal), the
  user's works as before, through `terminal.input`. An application offers a command
  kept from agents with the new `AppBuilder::offer_command_to_agents` (a command not
  declared is reported, `agent-offer-unknown`). **Migration:** an application whose
  agent typed into terminals adds
  `.offer_command_to_agents(egui_pop::editors::terminal::steps::CMD_SEND)`, and may
  narrow what it types with a before-hook on `terminal.input` (`kind` `agent`).

- **Breaking (host, undo):** every command goes through `Host::dispatch`, and history
  walks are held to the writers (egui-pop-api, egui-pop-model; `docs/agents.md`, ADR
  0023). The 29 commands whose handler calls the host itself (`edit.undo`,
  `edit.redo`, `history.*`, the context stack's `nav.*` and `context.*`, the
  clipboard's `edit.cut/copy/paste/pasteSpecial` and `clipboard.*`) are dispatched
  too: `Dispatch::deferred` says so, `run_local` approves them and answers `null`
  at once, and their handler runs once the dispatch returns. A host guarding
  `dispatch` (refusing agents) now guards them. An undo, redo, jump, snapshot
  restore, out-of-order undo or walk to a replaced line writes by the walker's
  writer (`Origin::writer`): an agent's is refused on a value it may not write,
  all or nothing (`Store::undo_in_by`, `redo_in_by`, `jump_in_by`). **Migration:**
  a host that ran every command itself without `run_local` answers these 29 with
  `run_local` (or its own result); a host that timed `run_local` reads
  `Dispatch::deferred`. An application whose agents undo values they do not own
  names them among the values' writers (`Descriptor::writers`).

- **Breaking (commands, deep links):** the origin goes along the chain of commands
  (egui-pop-api, egui-pop-platform; `docs/agents.md`, `docs/instance.md`, ADR 0021).
  While a command's handler runs, `AppHandle::acting_origin` is its origin, and
  `AppHandle::run` runs the commands it starts for that origin, no longer as the
  user. While a command runs for anyone but the user, `AppHandle::run_as` refuses
  `Origin::User`, and one running for an agent refuses any origin but an agent's:
  `command.refused` on the journal. `App::run` (and so every queued run) refuses a
  command not offered to agents for an agent origin (`command.refused`). A deep
  link from a launch runs the links command for `Origin::Remote("deeplink")`
  (`instance::deeplink_origin`), with `origin` in the `deeplink.open` step's
  arguments; a link clicked inside the application runs for the click's origin.
  **Migration:** a handler that ran other commands as the user while serving an
  agent, a script or a deep link asks the user instead (a dialog: the user's
  answer runs as the user), or lets them run for its own origin. A links command
  that acted on a deep link as the user's gesture reads `Call::origin` and asks
  before it changes anything. Code that ran a `no_agent` command with an agent
  origin through `App::run` gets an error.

- **Breaking (dialogs, file choices, debug bridge):** answers carry their caller
  (egui-pop-api; `docs/agents.md`, `docs/files.md`, ADR 0020). The `dialogs.answer`,
  `files.answer` and `contexts` actions act as their caller instead of a fixed
  `debug-bridge`: the user's call from devtools answers, requests and holds as the
  user. Accepting a dialog whose command is not offered to agents
  (`CommandSpec::no_agent`) is refused to anyone but the user, even when
  `dialogs.answer` is offered, and whoever answers (`Dialogs::answer` included):
  the journal says `dialog.answer.refused` and the dialog stays open; cancelling it
  stays allowed. A file choice carries who made it: `files::chosen_origin` on its
  result, `origin` in the `file.chosen` step's arguments, `by` in the `files`
  collector's last choices; `Files::deliver_as` answers as an origin. A choice an
  agent cancels resolves to `{ "cancelled": true, "origin": .. }` instead of `null`
  (`files::chosen` reads both). **Migration:** an agent that accepted confirmations
  of commands kept from agents now gets an error; offer the command to agents if it
  should, or leave the answer to the user. A consumer of file choices that should
  act only on a person's choice checks `files::chosen_origin`. A hook on
  `file.chosen` reads `origin`.

- **Breaking (debug bridge, value store):** collector actions and value writes act as
  their caller (egui-pop-model, egui-pop-core, egui-pop-api; `docs/agents.md`, ADR
  0019). `Collector::call` takes the call's origin; `FnCollector::action_as` gives it
  to an action (`FnCollector::action` keeps the old closure). `commands.run` runs the
  command as its caller, no longer always as `debug-bridge`: the user (devtools,
  `debug_call_as(.., Origin::User)`) runs it as the user, a command kept from agents
  included. `store.set`, `store.undo` and the `value.set`, `value.reset`,
  `value.undo` and `value.redo` commands write as `Origin::writer()`: the framework
  for the user, as before, and the caller itself for anyone else
  (`agent:debug-bridge`, `script:<name>`...), held to the value's declared writers
  (ADR 0016). An undo or redo by a writer is checked for every path of its step
  (`Store::undo_by`, `Store::redo_by`). **Migration:** an agent that wrote values it
  does not own is now refused (`not_writer`): name it among the value's writers
  (`Descriptor::writers(&[Origin::Agent("debug-bridge".into()).writer()])`), or let
  anyone write it (`any_writer`). A `Collector` implemented by hand adds the
  `origin` argument to `call`. Code that relied on `commands.run` from devtools
  running as the agent now gets the user.

- **Breaking (debug bridge):** every collector action says whether agents may call
  it, and the bridge's calls are the agent's (egui-pop-core, egui-pop-api,
  egui-pop-gallery; `docs/agents.md`, `docs/debugging.md`, ADR 0018). `ActionSpec`
  has a new field `agent`, shown by `debug_describe`: by default an action that only reads is
  offered to agents and one that writes is not (`FnCollector::agent` says
  otherwise; only `commands.run` does, the command's own flag still checked). An
  agent's call (`DebugBridge::call`, `AppHandle::debug_call`, `App::debug_call`, as
  `Origin::Agent("debug-bridge")`) to an action not offered is refused before it
  runs, in the bridge's log and on the journal (`debug.call.refused`): among them
  `store.set`, `store.undo`, `plugins.set_enabled`, `dialogs.answer`,
  `files.answer`, `toasts.dismiss`, the `contexts` and `jobs` actions,
  `focus.clear`, `overlays.close_top`, `announcements.announce`,
  `screen.set_interface_zoom`, `i18n.set_locale`, `i18n.clear_missing` and
  `viewport.set_view`. Every other call goes through the new `debug.call` step
  (`STEP_DEBUG_CALL`), which a plugin may veto for every caller; the devtools panel
  calls as the user (`devtools::call`), through `devtools.call` and then
  `debug.call`. A call that only reads is published and traced only when vetoed.
  **Migration:** code that calls a writing action as the user (a debug page, a
  test acting as the person) calls `debug_call_as(collector, action, args,
  Origin::User)` (`DebugBridge::call_as` without an application); an application
  that lets its agents call one offers it with
  `AppBuilder::offer_to_agents("dialogs.answer")` (`DebugBridge::offer_to_agents`);
  an agent sets values with the `value.set` command and acts on jobs with the
  `job.*` commands. Code building `ActionSpec` by hand sets `agent`.

- Scroll bars show at rest in every built-in theme (egui-pop-tokens;
  `docs/kit.md`, `docs/scrolling-survey.md`). `scroll-bar.visibility` is now
  `rest`: whenever the content overflows, a bar 4 points wide and quiet (at least
  3:1 on the theme's surfaces, held by a test), 10 points wide over the bar, its
  thumb at least 24 points long (`scroll-bar.min-length`, 12 until now). Content
  in a scroll area that overflows is narrower by 6 points (`scroll-bar.room`),
  so that the bar does not lie over it: an application's snapshots change. The
  high contrast themes take `always`, 14 points wide, `beside` the content. A
  theme that wants egui's own bars back sets `visibility: hover`, `min-length`
  12.

- Gallery pages and playgrounds scroll in a short window (egui-pop-gallery;
  `docs/gallery.md`), each page keeping its place, but for those that stay inside
  the zone themselves. The shell panels' being bare is now explained in
  `docs/workbench.md`.
- The gallery's side bar starts 20 points wider, so that no page title is cut in
  any theme or density (egui-pop-gallery).
- The gallery keeps the folds of its page list, its stacked sections, its panels'
  sizes, its layout and the window's size and place across a restart, in a file on
  the desktop and in local storage on the web (egui-pop-gallery; `docs/gallery.md`).
  `--no-persistence`, or `--quit-after`, keeps nothing and reads nothing.
- The gallery's list of pages is a tree (egui-pop-gallery; `docs/gallery.md`),
  through egui-pop's own tree view: its groups fold, with one scroll for all
  and one Tab stop. The folds are kept with the window's layout, and the group
  of the page shown opens by itself. Arrows walk the list, Left and Right fold,
  Enter or a click opens a page. The page "Node graph from a file" is now
  "Graph from a file", which fits the indented column.
- The in-app file picker keeps one size with the preview pane on or off
  (egui-pop-api): its modal is `files::PICKER_WIDTH` (880 points) wide
  either way, and the pane takes its width from the list's instead of
  widening the dialog. The list keeps at least `files::LIST_MIN_WIDTH`
  (240): with less room the pane shrinks, and under
  `files::PANE_MIN_WIDTH` (120) it is not drawn. Without the preview,
  the picker is wider than before (880 instead of 640).
- `AppHandle::local` is public (egui-pop-api): a host or a plugin keeps
  its own state on the application side, one value per type, as
  egui-pop's own services do (a clipboard endpoint's state, for one).
- `history::RefusalKind` has an `Unsupported` kind, and `history::Walk`
  `Restore` and `UndoStep` (egui-pop-model, egui-pop-api): a `match`
  over either needs the new arms. The value store keeps the redo list a
  new step drops (as replaced steps, as many as the cap), and the
  history panel's refusals now show in a toast.
- The terminal's Ctrl+click on a link (egui-pop-editors) opens it
  through the links service, as content found in a program's output:
  a web page asks first while its host is not trusted, a `file://` link
  is a confirmed open (never a browser's), a program is refused.
- The "Undone in <place>" toast reads the place from the step itself
  (egui-pop-api, ADR 0014): the context stack tells the value store
  where new steps are made (`Store::set_place`), and an undo, a redo or
  a jump (`edit.jump`) that walks a step made out of sight (its
  `StepInfo::place`) says where, with "Go there". A host owning its own
  histories gets the toast by filling `place`; the stack no longer
  counts the store's steps beside it, and the `contexts` collector no
  longer reports `undo_stamps`. A local scope (the theme editor, the
  settings window) is undone where it is shown, without a toast.
- `Host::undo`, `Host::redo`, `Host::can_undo`, `Host::can_redo`,
  `Host::undo_label` and `Host::redo_label` are replaced by
  `Host::history()` (ADR 0014): a host with its own undo implements
  `history::History` for its scopes. `AppHandle::undo`, `redo`,
  `can_undo` and the labels follow the focus. The `edit.undo` and
  `edit.redo` steps name their `scope`, and their result adds `scope`,
  `steps`, `rev` and `head`.
- The theme editor's draft and the settings window are local scopes:
  while the editor has the focus, Edit > Undo and its keys undo its
  changes (`theme.undo` and `theme.redo` lose their own keys, kept for
  agents); what the settings window's form writes goes to the store's
  `SETTINGS` history, undone by Ctrl+Z and the window's buttons while
  the focus is in the window, and no longer by the application's undo.
  Edit > Undo's and Redo's keys now pass through a modal, where only a
  focused local scope takes them: the application's history behind a
  modal is never undone.
- egui-pop bundles a default font pair (egui-pop-core, egui-pop-api,
  egui-pop; docs/fonts.md): Inter for interface text and JetBrains Mono
  NL for values and code, subset to Latin, Greek and Cyrillic (about
  620 KB, SIL Open Font License 1.1, its text shipped with the fonts in
  egui-pop-core's `fonts/`), behind the `bundled-fonts` feature, on by
  default; without it, egui's own pair (Ubuntu Light and Hack) is the
  default as before. The built-in themes now name only generic families
  (`font.family.ui` is `["sans-serif"]`, `font.family.mono`
  `["monospace"]`), which draw the bundled pair at every weight (Inter
  through its `wght` axis). Values (`font.numeric`, still `"mono"`) take
  JetBrains Mono's tabular digits. Inter, JetBrains Mono NL, Ubuntu and
  Hack can all be named by a theme or picked on the Fonts page; a name
  is still found on the system before a bundled face. egui-pop-core's
  licence is now `(MIT OR Apache-2.0) AND OFL-1.1`. The workspace
  depends on egui-pop-core without its default features, so the facade's
  feature decides. Every gallery snapshot changes.
- Undo histories are capped: the value store keeps its newest 500
  steps (`values::HISTORY_CAP`), the theme editor's draft its newest
  500 edits (`DRAFT_HISTORY_CAP`), the oldest dropped first, where they
  grew without end; edits recorded together (a generated scale) are
  dropped or kept as one change. A host sets another cap with
  `Store::set_history_cap` (`ThemeDraft::set_history_cap` for a draft
  and its pair); `Store::dropped_steps` counts what the cap dropped, so
  the context stack drops the places it kept beside those steps and
  "Undone in" keeps naming the right one.

- Palette groups follow the classic docking conventions (egui-pop-api),
  as in Photoshop, Krita, GIMP, Qt docks and VS Code. The group's band
  has a menu with Close group, a menu entry rather than a button, run
  as the new vetoable `palette.close_group` step (`{panel}`, published
  as `palette.group_closed`). A tab dragged out of its tabs comes out of
  them through `palette.ungroup`, alone where it is dropped or into the
  palette it is dropped on (the member's band still drags it). Closing
  the shown tab shows its right neighbour, or its left one at the end.
  A palette dropped on the top or bottom edge of a group of tabs stacks
  beside them and the tabs stay tabs, drawn as one member of the stack
  whose band holds them; that band drags the tab group out whole
  (`palette.ungroup` with `tabs: true`, `Change::UngroupTabs`). A
  middle drop on a member of a stack now makes that member a tab group
  instead of turning the whole stack to tabs. English and French
  strings.
- Floating groups nest one tab group in a stack (egui-pop-model): a
  `Member` is a palette or palettes held as tabs (`Member::tabs`, the
  shown one `Member::shown`), one level deep. `Layout::group` stacks a
  palette above or below a group of tabs with the tabs kept as one
  member, a middle drop on a member of a stack makes that member alone
  a tab group, and a whole group of tabs moved onto a stack's edge keeps
  its tabs; `Layout::ungroup_tabs` takes a nested tab group out of its
  stack whole; docking a group whole and floating it back keeps the
  nesting. A tab taken out, or closed, while shown gives way to its
  neighbour on the right, or the left one at the end (it was the one
  before it). Saved as the first tab with the others under `tabs`:
  layouts load unchanged, and an application that predates nesting
  reads the first tab and floats the others again as new palettes.
- Two pointer profiles replace Adobe (egui-pop-model, egui-pop-api):
  Photoshop (`photoshop`) and Lightroom Classic (`lightroom`), each
  following its application, with sources in the design note; where
  the application has no equivalent, the gesture is left unbound. Under
  Photoshop the wheel scrolls, Ctrl + wheel scrolls sideways, Alt +
  wheel zooms and neither a click nor a double click on the image zooms;
  under Lightroom Classic a click toggles fit and 100 %, the plain wheel
  leaves the image alone, Ctrl + wheel zooms and a double click leaves
  the view. **Migration:** the id `adobe` stays accepted, as an alias
  of `lightroom` (`pointer::ALIASES`, `pointer::canonical_id`), the
  closest for a photo editor: `AppBuilder::pointer_profile("adobe")`,
  `pointer::set_profile` and a saved setting naming it get Lightroom
  Classic. The `settings` document is now version 2, whose migration
  rewrites a saved `adobe`; pickers list six profiles, not the alias.
  A profile may give a value's arrow keys their own modifiers
  (`Profile::value_keys`, `PointerMap::value_keys`), read by the slider
  (egui-pop-core: `slider::Gestures` gains `key_fine` and `key_coarse`).
- Icons by name (egui-pop-core): `Icon` gains a `Phosphor` variant
  (the enum is non-exhaustive) and is serialised as its name;
  `Icon::by_name` also resolves `phosphor:<name>` and keeps its answers.
  `ListItem::icon`, `Input::leading_icon`, `Input::trailing_icon`,
  `Attached::icon`, `Indicator::icon` and `Indicator::toggle` take
  `impl Into<IconRef>` instead of `Icon`: calls passing an `Icon` are
  unchanged. `icon_set::register` refuses names under `phosphor:`.

- `TileSink::deliver_texture` (egui-pop-viewport, a prototype) is
  replaced by `TileSink::deliver_device`, which checks the device and
  takes any float-sampled format: `DeviceTile::texture(&device,
  texture)` is what it delivered. `source::Stats::snapshot` returns nine
  counters (`device` and `refused` added).
- Hidden components keep bounded memory (egui-pop-viewport,
  egui-pop-views, egui-pop-editors, egui-pop-model): a component its
  host stops drawing (a tab behind another, a palette hidden) no longer
  lets its workers' queue grow. The image viewport folds its source's
  changes past `source::NOTICES` (256) into one change of the whole
  image and drops readouts past it (`coalesced` in its stats,
  `ViewportState::notices_waiting`); a tree drops its edits past
  `tree::EDITS_WAITING` (4096) and loads every branch again at its next
  pass (`TreeState::dropped`, `TreeState::waiting`, and a
  `tree.overflowed` event); the library's command inbox counts what it
  drops (`dropped` in the `libraries` collector, `INBOX` public); a
  `Console` no terminal started keeps its latest `CONSOLE_PENDING`
  bytes (1 MiB) from a line's start (`Console::dropped`,
  `Console::waiting`). The terminal and the jobs already took their
  input off-draw. Components declare it with the new
  `Mountable::bounded_workers` (`Workers::Bounded`); `docs/hosts.md`:
  c11 closed for egui-pop's components, and `docs/threading.md` lists
  each queue.
- The command palette, popup menus and toasts open in the window in use
  (egui-pop-api), as dialogs already did and as VS Code's auxiliary
  windows do: in a detached panel's window, the palette and a menu
  opened with `menus::popup_at` show over it (`menus::popup_window`,
  `Palette::window` say where), and the toasts show in the active
  window; each goes to the main window when its window closes. The
  palette blocks the other windows while it is open, as a modal. Their
  blocks move to the `WINDOW_OVERLAYS` zone; `AppHandle::overlay_rects`
  reports the window being drawn. `docs/hosts.md`: E4 closed.
- `Ctrl+B` is the workbench's (egui-pop-api): the strips plugin's
  `view.side_bar.toggle` ("Fold the side bar") loses its `Ctrl+B` and
  its View menu item to `workbench.toggle.primarySideBar`, which does the
  same as VS Code's; the command stays, without a key, for code that
  runs it.
- The bottom panel lies under the editors by default (egui-pop-api):
  the `workbench.panel_alignment` setting now defaults to `center`,
  between the side bars, as VS Code's panel alignment does; `justify`
  (the window's whole width) was the default before. An application
  keeps the old look with
  `AppBuilder::panel_alignment(PanelAlignment::Justify)`.
- Palettes are resizable (egui-pop-model, egui-pop-api, egui-pop-tokens):
  their right edge, bottom edge and corner drag their size, between the
  new `palette.min-width`, `palette.min-height`, `palette.max-width` and
  `palette.max-height` tokens (and their panels' least width), the edges
  `palette.grip` wide; the content scrolls when taller than the room
  left, and a double click on an edge gives the content's size back.
  The size is the group's, `FloatingGroup::size` (a new field, saved in
  the layout; layouts without it load sized by their content), kept as
  palettes join the group and dropped for one coming out of it; a
  resize anchors the group again. The new `palette.resize` step
  (`{panel, size}`, `Change::ResizePalette`) publishes
  `palette.resized`; `palettes::resize_by` computes a size;
  `palettes.reset` gives every palette its content's size back. The
  palette's host offer is resizable and keeps its size
  (`docs/hosts.md`: E2 closed).
- Detached panels' windows get the keymap and their dialogs
  (egui-pop-api): the key dispatcher runs in each window's pass, in that
  window's context (its focus chain, and the new `window` context key,
  `app::CONTEXT_WINDOW`, holding the detached panel's id; empty in the
  main window). A dialog comes up over the window the user worked in
  last (`AppHandle::active_window`), a detached panel's included, and
  every other window is blocked while it is open; a window closed with
  a dialog open gives it to the main window. The dialogs' block moves to
  the new `zones::WINDOW_OVERLAYS` zone, drawn in every window.
  `AppHandle::window_panel` names the panel a window shows. The
  auxiliary window's offer says the keymap reaches it (`docs/hosts.md`:
  E3 closed, E4 closed for dialogs).
- Focus chains and overlay stacks are kept per window (egui-pop-core):
  in a detached panel's window, `focus::when_context` says what has the
  keyboard there, and an overlay belongs to the window it is shown in
  (Escape and outside clicks there close only its overlays).
  `overlay::modal_open` says whether a modal is open in any window;
  `overlay::stack` and `overlay::rects` are the current window's. New:
  `overlay::block_window` blocks a window while a modal is open in
  another (its keys dropped, a backdrop taking the pointer, a click
  bringing the modal's window to the front), `overlay::modal_windows`,
  `overlay::window_of` and `overlay::retain_windows`.

### Fixed

- A section a drag shrank grew back when the pointer returned in the same drag
  (egui-pop-core, egui-pop-model): in a stack of three, dragging the middle
  title down past its least shrank the last one, which bounced back on the way
  up. Each move now starts from the stack as shown, as a fresh drag would: what
  the drag shrank stays shrunk, and the room goes to the first open section
  below the boundary. The boundary still stays under the pointer.
- The pull's keys pressed or released during a section drag past a stop left
  the boundary away from the pointer, or made it jump to it (egui-pop-core):
  the drag started again from where the pointer was, not from the boundary.
  Past a stop nothing moves until the pointer is back on the boundary, and a
  boundary the new mode lets go further catches up no faster than the pointer
  moves.
- The in-app file picker keeps the end of a long path (egui-pop-api): in a narrow
  dialog the controls cut the deepest folders, the ones that matter most. The
  start of the path now collapses behind a menu.
- A click on List, Grid, Up or the bookmark button in the in-app file picker left
  nothing focused, so typing reached no field (egui-pop-api): the keyboard goes
  back to the field.
- A typed `../` in the in-app file picker stayed in its folder's path, where Up
  then went wrong (egui-pop-api): the folder's path no longer holds `.` or `..`
  after a named folder.
- A terminal's keys go by the focus of the window they were typed in
  (egui-pop-editors, egui-pop-core). The routing read the focus of another
  window: typed in a detached window, keys went to a terminal focused in the main
  window, past that window's own text field, Shift+Escape there made the main
  window's terminal leave, and a terminal in a detached window got none of its
  keys. With three windows opened at different times, a terminal could also miss
  its keys in its own window. `focus::focused_in_window` is new: what a window's
  last pass left with the focus, for a plugin's input hook. A terminal now
  installs the focus plugin if the host did not, and in a host running passes with
  `Context::begin_pass` and `end_pass` by hand it gets no keys.
- Escape in a detached window goes by that window's focus (egui-pop-core). The
  focus plugin read the focus of another window: pressed in a detached window,
  Escape made a text field of the main window let go and the press was lost, and
  a text field of the detached window did not get the first step of the Escape
  order, so the press also went on to what closes on Escape. A host running
  passes with `Context::begin_pass` and `end_pass` by hand no longer gets that
  first step.
- No Tab stops that show nothing (egui-pop-core, egui-pop-api;
  `docs/inputs.md`). The window frame's caption, a flyout's edge and the edge of
  a side area lying over the centre are no longer stops: focused, they showed
  nothing and answered no key. They work as before with the pointer. With the
  focus plugin, Tab and Shift+Tab pass over the frame of a popup, a menu's, a
  context menu's or a combo box's list, so File's first item is one Tab from File. A side area's resize line is still a stop.
- A page in the viewer reads fewer images (egui-pop-views; ADR 0017). A page
  from the network no longer reads the files the application ships: its `docs:`
  images show their alt text and are named in the bar over the page and in
  `viewer.state`'s `dropped`, like its `file:` images; its links to `docs:`
  pages stay. A policy removing `http` or `https` now holds back a markdown
  page's images too, which only HTML pages did, and HTML pages name what it
  held back. An indented code block no longer loses its indent when drawn,
  which made its text an image or a link no check had read.
- A markdown page in the viewer keeps the same links as an HTML page
  (egui-pop-views; ADR 0017): what the page may not link to (`file:` and
  `command:` on a page from the network, `javascript:`, a scheme the policy
  removed, on any page) stays as plain text instead of asking on a click.
- A very deeply nested HTML page no longer freezes the viewer (egui-pop-views):
  parsing is quadratic in the depth and runs on the interface's thread, about
  half a minute at 20,000 levels in a debug build. A page nested more than 512
  levels deep, or too long to parse at the depth it keeps, is refused while it
  is parsed and shows the error page, with Open outside; `viewer.state` and
  `viewer.failed` say why. Past 48 levels the mapping flattens to text as
  before, and now says so in the bar over the page.
- A code block in the viewer has an accessible name, "Code block"
  (egui-pop-views): egui_commonmark draws it as an unnamed text field.
- A data table scrolled out of a scroll area around it no longer panics
  (egui-pop-views).
- A row a tree or a list is asked to bring into view before its first pass
  shows (egui-pop-views): with no height yet it stopped just above the view.
- The key that opens a dialog no longer answers it (egui-pop-core). Enter on
  a button opening a confirmation also accepted it, in the same pass: the
  command ran and the question never showed; held, Enter or Space then
  answered it at the first repeat, Cancel included. A modal overlay coming up
  now ignores every key already down until it is released, whatever opened it
  (a button, a key binding, the palette, the dialog before it in a queue);
  a fresh press answers as before.
- A dialog and the command palette give the focus back when they close
  (egui-pop-core), to the widget that held it when they opened, as a popover
  already did: egui takes the focus off a widget drawn under a modal's layer,
  which stays on top a pass longer, so the focus asked for on closing was
  undone and Tab started over. The next dialog of a queue inherits the place. A
  command run by the answer that takes the focus itself keeps it. The key that
  closes a modal does not reach what is behind it until released: held, the
  Enter that accepts a dialog does not click its button again.
- Closing a dialog whose focus was to go back to a widget gone since no longer
  leaves the focus on that widget (egui-pop-core): with AccessKit on, it
  panicked (`Focused ID is not in the node list`), as the second dialog of a
  queue did when answered.
- `Alt+Up` goes to the parent folder in the in-app file picker
  (egui-pop-api), as documented: egui also matches a plain key with Alt held,
  so the plain Up key took it first and moved the highlight instead.
- A rebound key keeps how its command's key listens (egui-pop-model): the
  `when` clause and the options (`through_modal`, typing) of the binding it
  replaces. `Keymap::rebind` and `rebind_all` kept only the scope, so a rebound
  key fired where the command does not apply and swallowed the key, and one
  declared through modals was blocked by them. Rebinding changes the keys
  only. A keymap saved earlier keeps the bindings it holds until they are
  rebound again.
- The gallery's page list scrolls (egui-pop-gallery): its 57 pages ran past
  the window's bottom with no way to them. It has a scroll area of its own,
  with its bar shown at rest, and the page shown comes into view when it
  changes.
- A page from the network no longer loads local files (egui-pop-views;
  ADR 0017): a markdown page on a documentation host read its `file:`
  images from the disk, whatever the page's origin, or drew them when an
  earlier local page had loaded them. Its `file:` images now show their
  alt text and are named in the bar over the page and in `viewer.state`'s
  `dropped`, on HTML pages too, which refused them without saying so. Both
  read one policy (`file:` only on `docs:` and `file:` pages). A `docs:`
  page's own images are unchanged, and so are a page's links. An image in
  another's alt text no longer escapes the viewer's checks, and images
  waiting for a host's click stay with their page instead of following to
  the next one. `viewer::Page` has `html: bool` and `dropped`.
- `On::Pass` handlers run once per pass (egui-pop-api): under eframe
  and kittest's `build_eframe`, the `logic` hook and `App::show` both
  ran `App::logic`, so every handler ran twice a frame. A second call
  in the same pass (the same viewport and `cumulative_pass_nr`) now
  skips the handlers but still settles: the theme asked for, requests
  and declarations are taken in, so a host calling `logic` again after
  a theme switch or a request has it in place before the pass draws.
  `App::show` still runs it for hosts without the hook (plain egui,
  kittest's `build_ui`), and calls between passes (eframe's ticks of a
  hidden window, a test calling `logic` alone) always run the
  handlers. A host driving egui through `begin_pass` and `end_pass`
  itself rather than `run_ui` keeps the unguarded behaviour.
- A theme change asks for a repaint (egui-pop-api):
  `ThemeService::set` and `update` request one from the application's
  context when the spec changes, so a theme set outside a pass (an
  agent, a timer) shows in an idle window without waiting for input.
- A widget in a palette keeps the focus it takes when a click lands on
  one of its children (a tree focused through its clicked row), so its
  keys (Delete, F2, the arrows) reach it as they do when the panel is
  docked (egui-pop-api, egui-pop-core): the palettes' Escape check
  looks for Escape first, and it, the focus chain and F6 find the
  focused widget's place through `focus::peek_response`, which reads a
  response without egui's "clicked elsewhere" rule dropping the focus.
- The layout controls' side bar icons mirror with the primary side bar
  on the right (egui-pop-api), as VS Code's: the toggle commands' icons
  in the layout menu, the View menu and the palette now show the
  primary side bar's toggle on its side and the secondary one's across
  from it (`layout_controls::command_icon`), as the title bar's toggles
  already did; the commands and their keys are unchanged. The title
  bar's buttons record their icons for the debug bridge's `icons`
  collector (the `layout controls` surface).

- The GPU path's tile textures are released (egui-pop-viewport): those
  of a dropped `ViewportState` at the next paint of any viewport on the
  same renderer, and a tile replaced before its first paint is no
  longer bound and kept.
- Ctrl+Z in the theme editor undoes the editor's last change instead of
  an unrelated step of the value store: the editor is a focus surface
  (`theme_editor::SURFACE`), where `theme.undo` takes Ctrl+Z and
  `theme.redo` Ctrl+Shift+Z and Ctrl+Y.

- An undo or a redo can no longer write into a drag the user still has
  in progress: the value store refuses it (`Refused::Held`) while a
  gesture holds a value the step would change, the user's own gesture
  included, as it already did for another origin's.

- The key extractor reads a path-qualified constructor (egui-pop-i18n):
  a pattern such as `Message::new` now takes `app_core::Message::new(…)`,
  `crate::strings::Message::new(…)` and `::app::Message::new(…)`, the
  path and arguments laid out over several lines, where it skipped them
  without a word and the catalogue check later failed as "out of date".
  A constructor call (a pattern ending in `::new`) it cannot read, its
  key or English not a string literal or the key not a Fluent key, is
  now reported with its file and line: `extract::scan` and
  `extract::scan_tree` return them in `Scan::unread` beside the keys,
  each is logged as a warning, and `extract::out_of_date`, the
  catalogue check, lists them in its failure message.
- A font family name resolves to the system's font before egui's bundled
  face (egui-pop-core): `font.family.*` names are looked up in the faces
  the application registered, then the system's fonts, then egui's
  bundled faces, as platforms resolve a font stack. A theme naming
  `Ubuntu` drew egui's bundled Ubuntu-Light (a light face) even where
  the system has Ubuntu, and shadowed the names after it; a bundled
  face is now reached by its name only when the system has no family of
  that name. `fonts::origin_of` and `fonts::families` follow the same
  order. The install's report says where each name was found
  (`Report::resolved`: `Ubuntu → bundled Ubuntu-Light`), and so does
  the `fonts` debug collector (`resolved`).
- A place that declares no arrangement no longer takes on the layout of
  the place the user came from (egui-pop-api): entered for the first
  time, it starts from the nearest enclosing place's layout (as it was
  left, else its arrangement), else the root's, so it looks the same
  whichever place it is entered from. With nothing remembered at all it
  keeps the layout shown, as before. Debug builds log a warning naming
  the place, to declare an arrangement for it.
- egui-pop-win32 builds again with windows-sys 0.61.2, whose
  `DwmSetWindowAttribute` takes the attribute as an unsigned value.
- Popups opened inside a scoped theme are drawn in it (egui-pop-core,
  egui-pop-api): a combo box's list, a tooltip, a context menu or a
  menu opened in the theme editor's preview (a `theme::ScopedTheme`)
  was drawn in the theme installed, because egui builds popups from
  the context's style. While a scope draws, the context's style is now
  the scoped theme's as well, put back when it ends, so egui's popups
  and egui-pop's (menus, popovers, hover cards, the kit's pickers)
  follow it. The new `ScopedTheme::within` applies a scoped theme to
  the context without a `Ui`, for a popup drawn after its scope ended:
  `menus::popup_at` records the scope it was opened in and is drawn in
  it (`docs/upstream.md`).
- A combo box's list, a context menu or an egui menu opened inside an
  overlay (a flyout, a popover, a dialog) no longer closes it when
  clicked: the layers an overlay opens while it is drawn are part of
  it, and Escape closes such a popup before the overlay
  (egui-pop-core: `overlay::show`, and `overlay::hold`, which now takes
  the closure drawing the overlay).
- Text typed with an AccessKit focus reaches the field (egui-pop-core):
  when a screen reader or an agent focuses a text field and types in
  the same pass, egui 0.36 dropped what was typed. The focus plugin
  (installed by every `App`) now holds that input back for the next
  pass, when the field has the focus. Every text field is covered,
  egui-pop's and an application's own (`docs/upstream.md`).
- The loupe's readout keeps its size (egui-pop-viewport): it was sized
  from its text on every frame, so its values lines vanished for a
  frame while the source answered for the next pixel and its width
  followed the digits, and the loupe jumped when it sat above the
  pointer. The block is now measured from the widest values of its
  mode, and while the readout lags the pointer the last values stay,
  dimmed (`LoupeFrame::stale`, `loupe::stale`,
  `loupe::readout_templates`). Scene values now show one per line.
- A double-click hook no longer swallows "leave the view"
  (egui-pop-viewport): with an `on_double_click` hook installed, the
  profile's leave action (darktable's double click) sent no
  `Signal::Leave`, even when the hook called the default action. The
  signal is now sent whenever the default runs, without a hook or
  through the hook's call; a hook that handles the click without
  calling the default still sends nothing (#53).
- A specimen asked twice in a frame no longer panics (egui-pop-core):
  `fonts::specimen` gave its family once installed, but egui takes new
  fonts at its next pass, so a second ask in the same frame drew with a
  family egui did not have yet. It now waits until egui has it.
- Zen mode shows its way out (egui-pop-api): once the title, menu and
  status bars were hidden, nothing said how to come back. On entering,
  a strip at the top centre says "Zen mode: Escape to leave" (the key
  bound to `workbench.leave_zen`) next to a "Leave zen mode" button for
  three seconds, then fades over `motion.duration` (at once under
  reduced motion); screen readers hear it once. Afterwards, the pointer
  at the top edge brings the strip back until it leaves it. In full
  screen, it stands in for full screen's own strip. Both strings are in
  the English and French catalogues. `Shift+F11` now toggles zen mode
  (Sublime Text's distraction free key; `docs/workbench.md` shows how an
  application binds its own, such as VS Code's `Ctrl+K Z`).
- Fine and coarse modifiers follow Adobe's applications
  (egui-pop-model): the Adobe pointer profile made Shift + drag finer
  and Ctrl + drag coarser, the other way round from Photoshop. Its
  successor Photoshop makes a value ten times coarser with Shift and
  ten times finer with Alt (Option), for a drag, the arrow keys and the
  wheel, with no Ctrl value gesture; Lightroom Classic's makes a Shift
  drag finer and, with the arrows, Shift coarser and Alt finer (#57).

## 0.2.0 (2026-10-21)

### Changed

- A floating panel is now a group of floating panels (egui-pop-model):
  `Layout::floating` holds `FloatingGroup`s (members, each rolled up or
  not, arranged as a stack or as tabs, with the group's place, pin and
  anchor), a palette alone being a group of one; `Floating` is gone,
  `FloatingGroup::cascade` replaces `Floating::cascade`, and
  `floating_of` returns the panel's group (`rolled(panel)` says whether
  a member is rolled up). `Layout::group`, `ungroup` and `dock_group`
  change groups; `Layout::docked_groups` keeps a group docked whole so
  that floating one of its panels gives it back. Layouts load unchanged,
  and a group is saved as the floating panel it was before (its other
  members under `group`), so applications that predate groups still
  read it.
- The theme editor edits a light and dark pair as a pair
  (egui-pop-api): the draft holds both variants, each with its own
  changes and history, and both stay installed, so the light or dark
  toggle and "follow the system" keep working; switching (the editor's
  new "Variant edited" switch, `ThemeEditor::switch_variant`, the
  `theme.switch` command, the application's toggle or the system's
  mode) edits the other variant instead of the first edit splitting the
  pair. A pair is saved, exported and packaged as a new pair, one file
  carrying both variants, and opens back as a pair. "Generate the other
  variant" (`ThemeEditor::propose_counterpart`, `apply_counterpart`,
  the `theme.counterpart` command) computes the other variant from the
  one edited and shows it, with the preview pane, before it is applied.
  The `theme.load` step gains a `counterpart` argument.
- egui-pop is now licensed under MIT OR Apache-2.0, at your option, like
  egui and most of the Rust ecosystem (it was MIT only). `LICENSE` became
  `LICENSE-MIT`, `LICENSE-APACHE` is new, and every crate's `license` field
  says `MIT OR Apache-2.0`. Apache-2.0 adds an explicit patent grant;
  anything that used egui-pop under MIT still can.
- The image viewport follows the pointer profile, Document by default
  (egui-pop-viewport): the wheel pans and Ctrl with the wheel zooms (the
  wheel zoomed and Shift with it panned); a pinch, two fingers and the
  middle button work as before. The node graph no longer pans with a
  secondary drag under the default profile. `viewport::Gestures` carries
  the pointer's gestures as a `ViewGestures` table in place of `wheel`,
  `wheel_other`, `pan_button_anywhere` and `double_click`
  (`WheelAction` and `DoubleClick` are gone); `Signal::Leave` and
  `Cause::Click` are new variants. `core::slider::Gestures` gains
  `wheel_steps` and `panel`, and both take their default from the
  profile. The keymap document is at version 3 (version 2 reads
  unchanged). Part of #47.
- egui-pop's slider draws its value in the numeric font
  (`font.numeric`, the monospace family by default), so the digits do
  not jitter while it is dragged. Snapshots showing a slider changed.

### Added

- A place's crumb from its payload (egui-pop-model, egui-pop-api):
  `FrameSpec::label` names a place whose payload says nothing by itself
  (a sub-workspace, `{"id": "darkroom"}`), given the payload and the
  translated title; the breadcrumb, the announcement of where the user
  is and the undo toast say it. `context.read` now lists the crumbs
  (`projection.crumbs`).
- A place's arrangement from its payload (egui-pop-model,
  egui-pop-api): `FrameSpec::arrangement_for` chooses the arrangement an
  entry starts from, falling back to `FrameSpec::arrangement`; the layout
  a place was left with still wins on later entries.
- The top place's payload as context keys (egui-pop-model,
  egui-pop-api): `payload` for a text, a number or a boolean,
  `payload.<field>` for an object's fields, so a `when` clause (a key
  binding) can name one sub-workspace: `payload.id == 'darkroom'`.
- Orthogonal wires in the node graph (egui-pop-viewport):
  `GraphEditor::wires` picks a `WireStyle`, `Curves` (the default, as
  before), `Orthogonal` (routed around the nodes by `ortho-router`,
  wires sharing a channel spread apart) or `Straight`. Routes are
  cached in the `GraphState` by layout; `GraphState::wire_style` and the
  graph's snapshot (`wires`, `routes`) say what was drawn. The
  gallery's node graph page has the three styles in its playground.
- `ortho-router` 0.1.0, a new standalone crate without dependencies (no
  egui): orthogonal connector routing around rectangular obstacles, for
  any project that draws wires between nodes. `Router::route` and
  `Router::route_all` turn connectors (two `Port`s, a point and the side
  it leaves from) into polylines of horizontal and vertical segments
  that keep `Options::margin` away from the obstacles, with few bends
  (`Options::bend_penalty`): A* over the Hanan grid of the grown
  obstacles. Routes are deterministic; when no way exists a documented
  fallback (one elbow) comes back with `Route::routed` false.
  `Router::fingerprint` keys a cache of routes by layout.
  `Router::route_all` nudges wires that share a channel
  `Options::spacing` apart (within the margin, ordered to add few
  crossings).
- A pair's other variant generated from the one edited
  (egui-pop-tokens): `ThemeDraft::generate_counterpart` proposes the
  edits, without making them (`GeneratedVariant`): colours mirrored by
  `palette::mirror` (the same OkHsl hue and saturation, the lightness
  `1 - l`), aliases and other values carried as they are, a seeded
  scale generated again from its seed for the other scheme, the other
  variant's own changes not among them taken back.
- Theme drafts over a light and dark pair (egui-pop-tokens):
  `ThemeDraft::pair`, `for_theme` and `from_pair_spec` hold both
  variants, each with its own changes, history and seeds; `switch`
  edits the other one, `pair_spec` installs both (the counterpart with
  overrides of its own). A pair is saved as one token file, the first
  variant's, carrying its counterpart under the root
  `org.egui-pop.counterpart` extension (`COUNTERPART_EXTENSION`,
  `TokenFile::counterpart_file`, `set_counterpart_file`,
  `set_extension`); `ThemeDraft::import` reads it back as a pair, and
  `Themes::add_text` and `add_path` add both themes, linked.
- A counterpart with overrides of its own (egui-pop-tokens):
  `ThemeSpec::counterpart_overrides`, when set, replaces the spec's
  overrides for its counterpart (`ThemeSpec::counterpart_override`,
  `ThemeSpec::counterpart_variant`), so the two variants of a pair can
  differ while both stay installed. `None`, the default, keeps the
  overrides applying to both.
- A reference graph model in a YAML file (egui-pop-viewport, the new
  `graph-yaml` feature; the facade's `graph-yaml`):
  `graph::yaml::YamlGraph` implements `GraphModel` for applications
  without a graph model of their own. The file declares groups, kinds
  (ports and parameters a node of that kind has), nodes and wires
  (`load.image -> blur.image`), and is stamped in its root
  `$extensions` (`org.egui-pop.graph: {version: 1}`,
  `FORMAT_EXTENSION`, `FORMAT_VERSION`). `YamlGraph::apply` is its one
  mutation point: each edit changes the text where it lands (a `pos`, a
  parameter's value, the items deleted, new items after the last), so
  an untouched file comes back byte for byte and an edited one keeps
  its comments, key order, quoting and the keys egui-pop does not know.
  A part in flow style that an edit reaches is written again in block
  style. A malformed file is refused with its line and column
  (`YamlGraphError`). Part of #31.
- The gallery's `graph-file` page: the node graph editor over a YAML
  graph file, the file's text beside it, each edit landing in the text.
- The gallery's `contexts` page shows the status bar following the
  stack: the breadcrumb and the orientation and compare chips at its
  start, a photo count in an album, the picks while culling, the mask
  being painted. The design note `docs/status-and-context.md` is
  decided and built.
- Agents read what the status bar shows (egui-pop-api): `context.read`
  gains a `status` field, each visible item's id, text, tone, count and
  progress; the new `strips` debug collector shows the breadcrumb, the
  chips, every item with why it is hidden (`hidden_by`: the `when`
  clause that does not hold, `user`, `narrow`) and the choices of the
  place shown; `strips::status` and `strips::visible` in code.
- The status bar's choices kept per place (egui-pop-api): an item's
  context menu hides it or moves it one step (only status items can be
  muted), agents use `status.item.hide` and `status.item.move`, code
  `strips::hide`, `strips::move_item` and `strips::choices`. The choices
  go into the context stack's `view` document per place, a place
  without its own taking the root's; without the context stack they
  last the session. The `view` document gains `places`, values kept per
  place (`contexts::place_value`, `place_value_of`, `set_place_value`).
  New strings `egui-pop-status-hide`, `-show`, `-move-start`,
  `-move-end` (in French too).
- The status bar says where the user is and what is active
  (egui-pop-api): with the context stack installed, `StripsPlugin`
  starts the bar with the breadcrumb (a crumb goes back to its place)
  and a chip per active mode of a group declared visible
  (`FrameSpec::visible`, coloured by `FrameSpec::tone`). A chip leaves
  its mode, a pushed mode's goes back to what it replaced, and a mode
  whose guard refuses keeps its chip with the reason in its tooltip. On
  a narrow window the middle crumbs collapse into a `…` menu first,
  then the heaviest indicators give way; chips never hide.
  `StripsPlugin::breadcrumb(false)` turns it off. New:
  `contexts::crumbs`, `contexts::chips`, `contexts::why_not`, and the
  strings `egui-pop-context-go-to`, `-here`, `-more-places`,
  `-back-from-mode`, `-cannot-leave` (in French too).
- Status bar indicators that follow the context (egui-pop-api):
  `strips::Indicator::when` takes a `when` clause over the context keys
  (`place == 'photos.album'`, `mode.edit == 'masks'`) and the bar shows
  the indicator only where it holds; `Indicator::during(&frame)` writes
  a frame's clause. A hidden indicator keeps reducing events. A clause
  that does not parse keeps it hidden and is a diagnostic
  (`indicator-when`).
- Pointer gesture profiles (egui-pop-model, egui-pop-core, egui-pop-api,
  egui-pop-viewport): a chord's key may be a pointer gesture (`Wheel`,
  `Scroll`, `Pinch`, `PrimaryClick`, `MiddleDrag`...), bound to gesture
  commands per canvas kind (`gesture.image.zoom`, `gesture.graph.pan`,
  `gesture.value.step`) in the same keymap as the keyboard shortcuts.
  Five profiles ship as documents: Document (the default), darktable,
  Adobe, Blender / node editors and Trackpad; an application picks one
  (`AppBuilder::pointer_profile`), the user another
  (`input.pointer_profile`), with the wheel over sliders, a double
  click on the image and the wheel device as settings. The shortcuts
  editor shows the profile, filters the gestures, removes a trigger and
  adds one done on a pad, reports conflicts per canvas; a change of
  profile asks whether to keep the user's changes. The image viewport,
  the node graph and sliders read the wheel raw (unit and modifiers
  kept) and do what the profile says, with a hint for the keys held
  (`ViewportOutput::hint`, `GraphOutput::hint`, `core::pointer::hint_now`).
  The web gallery takes Ctrl and the wheel and a pinch from the browser
  (`core::pointer::web_prevent_default`). A gallery page and
  `docs/pointer-gestures.md`. Part of #47.
- The docs online: the guides in `docs/` as an mdBook with search, at
  <https://quazardous.github.io/egui-pop/docs/> beside the gallery,
  built and deployed by the Pages workflow (`book.toml`,
  `docs/SUMMARY.md`). Links leading out of `docs/` point to GitHub, and
  a link to nothing fails the build (`tools/book/links.py`). Part of #30.
- The API documentation online: every crate's rustdoc with every feature
  on (docs.rs documents the default features only, so the facade's
  optional crates were missing there), at
  <https://quazardous.github.io/egui-pop/api/>, linked from the docs
  site's top bar and the README. Closes #30.
- Palette ramps from one seed colour (egui-pop-tokens):
  `palette::ramp(seed, Scheme::Light | Scheme::Dark)` gives the twelve
  steps of a colour scale in the reference tier's step model, and
  `palette::Ramp` adds the text that reads on step 9 (`contrast`) and
  writes the scale as tokens (`Ramp::tokens`). It works in OkHsl
  (`palette::Okhsl`), with lightness targets per step, saturation limits
  per hue band and hue shifts with lightness; step 9 is the seed when
  text reads on it, else its lightness moves until it does (APCA Lc 60
  and WCAG 5:1). `palette::clamp_seed` brings a seed into what gives a
  usable ramp. `apca::lc` is the APCA lightness contrast, informative
  only: the contrast pairs stay on WCAG 2.x. Part of #33.
- An accent from any colour (egui-pop-tokens): `ThemeSpec::accent_color(seed)`,
  or an accent written `#rrggbb`, generates the accent's scale when the
  theme is resolved (`SEED_SCALE`, `custom.1` to `custom.12` and
  `custom.contrast`), for the theme's light or dark scheme, so a pair's
  two variants each get their own ramp from the same seed. The ramp is
  fitted to the theme (`palette::Ramp::fitted`, `palette::Backdrop`):
  the accent reads on its surfaces and is seen on its tracks, and the
  selection keeps its text readable. `ThemeSpec::accent_seed` reads the
  seed back. Part of #33.
- An accent colour in applications (egui-pop-api): the
  `appearance.accent_color` setting (`SETTING_ACCENT_COLOR`, `#rrggbb`,
  empty for the theme's own accent) and `ThemeService::accent_color`
  and `set_accent_color` generate the accent from a colour, for the
  theme and its counterpart. Part of #33.
- The theme editor generates a scale from a colour (egui-pop-api,
  egui-pop-tokens): with a palette token picked, a seed picker and its
  hex field, the ramp it gives for the variant edited, and "Generate",
  writing the scale's twelve steps and `contrast` at once
  (`ThemeEditor::generate`, the `theme.generate` agent command,
  `theme_editor::scale_of`). Edits recorded together undo as one change
  (`ThemeDraft::record_joined`, `undo_group`, `redo_group`,
  `ThemeDraft::scale_edits`). Part of #33.
- The theme editor's contrast table shows each pair's APCA lightness
  contrast beside its WCAG ratio, for information (egui-pop-api:
  `Readout::lc`, `lc` in `theme.read`). Part of #33.
- A theme in one part of a window (egui-pop-core): `theme::ScopedTheme`
  draws a theme's tokens, kit and egui style in a child `Ui` without
  installing it (`ScopedTheme::new`, `show`, `current`); while it
  draws, `Tokens::of` and `Kit::of` give the scoped theme's. Scopes
  nest and are restored after a panic. Fonts stay the installed
  theme's. Part of #36.
- The theme editor previews a draft before applying it (egui-pop-api):
  a preview pane draws the draft in its own theme (a `ScopedTheme`),
  with a sampler of widgets (`theme_editor::sample`, or the
  application's, `ThemeEditor::set_sampler`). "Preview only"
  (`ThemeEditor::set_preview_only`) keeps changes in the pane while the
  editor and the window keep the installed theme; "Apply"
  (`ThemeEditor::apply`) installs the draft, "Discard"
  (`ThemeEditor::discard`) drops it, `ThemeEditor::pending` says
  whether there is one. A hex field sits beside every colour picker.
  "Open a file" and "Save as a file" use the host's file chooser
  (`ThemeEditor::set_file_dialog`, `theme_editor::FileDialog`) or the
  files plugin's (`ThemeEditor::open_file`, `save_file`). Live editing
  stays the default. Part of #36.
- Font files a user adds, kept as paths (egui-pop-core):
  `fonts::FontFile` (a path, a family, a weight, serialisable),
  `FontFile::read` (checked with skrifa, egui's own font reader, now a
  direct dependency, and its family and weight read from its tables),
  `fonts::register_files` (each file read again; an unreadable one is
  reported and its previous face stays), `fonts::reinstall` and
  `fonts::installed_families`; `fonts::Weight` is serialisable.
- The theme editor has a Fonts tab (egui-pop-api): each role's families
  in priority order (move up and down, remove, add by name), the user's
  font files through the host's file chooser, a sample per role, and one
  explicit "Apply the fonts" rebuilding the atlas once
  (`ThemeEditor::apply_fonts`, `families`, `set_families`,
  `add_font_file`, `remove_font_file`, `edited_font_files`,
  `fonts_pending`; `theme_editor::Tab`, `ThemeEditor::tab`, `set_tab`).
  The files are kept as paths for the host to save
  (`ThemeEditor::font_files`, `set_font_files`). Part of #36.
- Critical tests (egui-pop-test, the new egui-pop-test-macros):
  `#[egui_pop_test::critical]` marks a test that guards a rule any change
  can break, so a selective run still runs it; `#[critical(gpu)]` marks
  one that renders. The mark renames the test with the prefix
  `critical_` (or `critical_gpu_`), which runners select by name. Ten of
  egui-pop's tests carry it (layering, the token contract, contrast, the
  default kit, the catalogues, document migrations, the gallery's
  accessible names), listed in `docs/testing.md`. Part of #10.
- A cache of compiled files (egui-pop-tokens, egui-pop-api,
  egui-pop-platform): `egui_pop_tokens::cache`, a general store keyed by
  a source's path, a hash of its contents and the compiler's version
  (`Cache`, `Compiler`, `Cache::get`, `Cache::put`, `CacheError`), in
  the platform's cache directory under the application's id
  (`Cache::for_app`, `cache::platform_dir`, `dirs::cache_dir`), or
  elsewhere (`Cache::at`), or off (`Cache::off`, the default until the
  application calls `cache::set_default`). User kits and themes read at
  run time compile their YAML through it, never next to it: a kit read
  twice parses its YAML once (`KitData::load_with`,
  `kit::discover_with`, `TokenFile::parse_cached`, `TokenFile::read`,
  the new `Themes::add_path` and `Themes::add_path_with`,
  `AppBuilder::cache` for the user's kits). An edited file or a new
  egui-pop compiles again; a cache that cannot be written reads the
  file uncached and says so (`kit::Problem::NotCached`,
  `Warning::NotCached`). A file that cannot be read is the new
  `Error::Io`. Closes #38.
- Spacing by intent and text by role (egui-pop-tokens, egui-pop-core):
  the system tokens `space.inline`, `space.group`, `space.section` and
  `space.page`, aliases of the spacing scale's steps (so densities scale
  them), and `text-role.{title, section, body, muted, meta}`, each a
  size on the size scale, a text colour and a weight, in every built-in
  theme and in the contract and contrast pairs. Typed as
  `Tokens::space.{inline, group, section, page}` and
  `Tokens::text_role` (`TextRoles::get(TextRole)`). Part of #35.
- A `card` kit component and button tones (egui-pop-tokens,
  egui-pop-core): `card` is an application's card (`Kit::card`, handler
  `card`), the raised surface at rest, by tone an edge in the status
  colour or (`muted`) a sunken well; `button.tone.*` gives a button in
  the accent (a primary action), a status colour as fill (`info`,
  `success`, `warning`, `danger`, `record`) or no box at rest (`muted`).
  Both are in the contract and the contrast pairs. Part of #35.
- Layout helpers named by role (egui-pop-core, egui-pop): the `UiPop`
  extension trait on egui's `Ui` (`egui_pop_core::ui`, in the prelude
  with `Space`, `TextRole` and `Tone`): `section_title`, `muted`,
  `meta` and `text_role` (labels in a text role; `ui::role_text` for
  other widgets), `space_role(Space)` (spacing by intent), `card(Tone,
  ..)` (the kit's card) and `button_tone(Tone, ..)` (egui's button in a
  tone of the kit's `button`). "Laying out by role" in the getting
  started guide. Part of #35.
- egui's own widgets restyled by a kit in a scope (egui-pop-tokens,
  egui-pop-core, egui-pop): the `scoped` handler maps a kit component's
  states onto egui's visuals (widget states, the selection, the text
  field background) when the kit is compiled, per tone
  (`kit::ScopedKit`, `kit::ScopedVisuals`, `Kit::scoped`), and
  `Kit::scope` / `UiPop::scoped(Stock, Tone, ..)` sets them in a
  `ui.scope`, so egui keeps drawing the widget. `kit::Stock` names the
  kinds: `Button` (`button`, by tone; `UiPop::button_tone` is now this
  scope, and egui's global widget states come from the same mapping),
  `ComboBox` (the new `combo-box` component, the box of egui's combo
  box; `UiPop::combo_box(combo, ..)`), `ToggleButton` (the new
  `toggle-button`, `Button::selected` and egui's selectable labels) and
  `Field` (`field`, by tone, egui's `TextEdit`; `field.focus` now gives
  the outline with the keyboard). What egui cannot draw of them is in
  the kit's problems. "egui's widgets in a scope" in `docs/kit.md`.
  Part of #35.
- egui-pop's combo boxes (settings, forms, the file chooser's filter,
  the theme editor, parameters) take their box from the kit's
  `combo-box`, and the navigator's zoom buttons (fit, 100 %) from
  `toggle-button` (egui-pop-core, egui-pop-api, egui-pop-viewport).
  Part of #35.
- The gallery's `scoped` page (egui widgets by kit): egui's buttons by
  tone, buttons on or off, a combo box and text fields by tone, each in
  its kit component's scope; the `scoped-kit-restyled` snapshot
  restyles them with data only. Closes #35.
- The gallery's `roles` page (Layout by role): text roles, spacing by
  intent, cards and buttons in every tone; the gallery's section titles,
  the jobs centre's titles and details and a placeholder gap use the
  helpers. Part of #35.
- One writer per value (egui-pop-model): a path's descriptor says who
  may write it besides its owner (`Writers`: `Owner`, the default,
  `Also(...)`, `Any`; `Descriptor::writers`, `Descriptor::any_writer`).
  A write names the scope issuing it (`Set::by`, the new `Set::by`
  field), or takes the one `values::enter_scope` set on its thread
  (`current_scope`, `ScopeGuard`). A scope that is not the owner, not
  a writer named and not the framework (`OwnerId::FRAMEWORK`, acting
  for a person) is refused (`Refused::NotWriter`) with a
  `not-a-writer` diagnostic (`Store::diagnostics`), each path and scope
  once; `Store::set_writer_check(WriterCheck::Warn)` applies it with a
  warning instead. A write naming no scope is the application's own and
  is not checked; undo, redo, cancelling a gesture and restoring saved
  values are never refused. `Entry::writer` keeps the last write's
  scope, `Store::stray_writes` lists the writes from scopes that are not
  writers, `Store::may_write` asks. The `value.*` commands write as the
  framework and describe `writers` and `writer`. Part of #29.
  Migration: `Set` and `Entry` have a new public field, `Refused` a new
  variant; a `Set` written as a struct literal needs `by: None`.
- One writer per value in an application (egui-pop-api, egui-pop-core,
  egui-pop-views, egui-pop-i18n): what a plugin writes while it
  connects, in its command handlers (in the interface or through
  `Dispatch::run_local`; `Dispatch::owner`) and in its lifecycle hooks
  is written as that plugin, and `Ctx::writer` gives a `ValueWriter`
  that writes as it from anywhere (a panel, a block, a thread). The
  settings form, bound widgets, the debug bridge's `store.set`, the
  `value.*` commands and egui-pop's own helpers (zoom, theme
  preference, window place, dialogs, recent files, tips, arrangements,
  table sort and widths) write as the framework, so a setting stays
  writable by the settings form without opening it to every plugin;
  the language helpers write as the i18n plugin. `AppBuilder::writer_check`
  chooses refusing (the default) or warning; `AppHandle::diagnostics`
  includes the store's `not-a-writer` diagnostics. The `store` debug
  collector lists each path's owner, `writers` and last `writer`, the
  check, and the writes from scopes that are not writers (`stray`).
  Part of #29. Migration: a plugin writing a value another plugin
  declared, from its connect, a command or a lifecycle hook, is now
  refused; the owner names it (`Descriptor::writers`), or the
  application passes `writer_check(WriterCheck::Warn)` while it
  migrates. `Dispatch` has a new private field (it is built by
  egui-pop only).
- Declared writes in tests (egui-pop-test): `undeclared_writes` lists
  the writes from a plugin to a value it neither owns nor is named a
  writer of, `assert_writes_declared` fails on any, so a test of a
  plugin set asserts it writes only what it declared. Part of #29.
- Documentation: ADR 0016 (one writer per value), "Who writes a value"
  in the state-or-event guide, with a compiled example. Part of #29.
- egui's small widgets drawn through the kit (egui-pop-core,
  egui-pop-tokens): `widgets::Checkbox`, `RadioButton`, `SelectableRow`
  and `ToggleChip`, with `checkbox`, `radio`, `radio_value`,
  `selectable_label`, `selectable_value`, and `combo_box` /
  `combo_box_labelled` (egui's `ComboBox` with the kit's arrow,
  `paint_combo_arrow`). They keep egui's layout, clicks, keyboard and
  accessibility; the kit paints them through five new components,
  `checkbox` (based on `button`, `selected` while checked), `radio`
  (based on `checkbox`, handler `pill`), `combo-arrow`,
  `selectable-row` (based on `list-row`) and `toggle-chip` (based on
  `selectable-row`), and their marks are glyph roles (`check`,
  `indeterminate`, `radio`, and the new `dropdown`). The default kit
  looks like egui's own widgets; `check` and `indeterminate` must now
  draw different icons. Docs: [kit.md](docs/kit.md#eguis-small-widgets).
- Token file versions (egui-pop-tokens): a file says which format and
  contract it was written for with a stamp in its root `$extensions`,
  `"org.egui-pop.format": { "version": 1, "contract": 1 }`
  (`FORMAT_EXTENSION`, `FormatStamp`, `TokenFile::stamp`); a file
  without one is read as current. `CONTRACT_VERSION` is a number of its
  own, raised by a release that renames or removes a contract token.
  `RENAMED` (empty for now) maps a token's former name to its new one,
  keyed by the contract that dropped it: `TokenFile::upgrade` reads a
  file stamped with an older contract under the new names, aliases
  included, and says so in `Warning`s, as it does for a file stamped
  newer than this egui-pop knows. The theme editor's export writes the
  stamp. Part of #37.
- Light or dark (egui-pop-api, egui-pop-i18n): the
  `appearance.theme_preference` setting (`system`, the default, `light`,
  `dark`; Appearance section) chooses between a theme and its
  counterpart, applied before the next frame without installing again;
  a theme alone keeps its mode. The theme service exposes it
  (`ThemeService::preference`, `set_preference`), says which theme is
  shown (`shown`, `counterpart`, `is_dark`), picks a theme as a picker
  does (`pick`: the theme picked is shown, the preference following
  when it must) and switches (`toggle`); the
  `view.theme.toggle_light_dark` command (View menu, when the
  `themePaired` context key is true) does it. The theme editor edits
  the variant shown, and its first change makes it the theme, alone.
  Strings with their French. Migration: an application whose theme has
  a counterpart now follows the system's light or dark mode; set the
  preference (`set_preference`) or give `ThemeSpec::alone()` to keep
  one variant. The gallery starts in the mode of the theme it is given.
- The gallery's theme picker shows the theme drawn, its pair (marked
  in the list and named in the tooltip) and the light or dark choice
  (follow the system, always light, always dark) at the top of its
  list; picking a theme shows it.
- Theme counterparts (egui-pop-tokens): a theme names its other
  variant, light or dark, in its root `$extensions`
  (`"org.egui-pop.variant-of": "pop-dark"`, `VARIANT_OF_EXTENSION`; one
  side is enough), or a spec names it (`ThemeSpec::pair(dark, light)`,
  `ThemeSpec::counterpart`, `ThemeSpec::alone`, the new
  `ThemeSpec::counterpart` field, a `Counterpart`). `Themes::counterpart_of`,
  `Themes::counterpart` and `Themes::resolve_counterpart` (the spec's
  density, accent, reduced motion and overrides applied to it too),
  `ResolvedTokens::is_dark`. The built-in themes come in pairs: pop
  dark and light, and the GitHub-, Catppuccin-, One-, Solarized- and
  Gruvbox-inspired ones (GitHub's high-contrast ones together); pop high
  contrast stays alone.
- State slots (egui-pop-core): `state::Slot<T>` names a value kept in
  egui's memory, per context (`Slot::new`, `Slot::opaque` for values
  without a `Debug` form) or per instance (`slot.keyed(id)`), with
  `get`, `set`, `remove`, `get_or_insert_with` and `update`. A slot
  touched inside another slot's `update` panics with its name instead of
  deadlocking egui's context. The debug bridge's new `state` collector
  lists every slot written: name, type, scope, entries held and a
  summary of the first values; its `slot` action summarises every entry
  of one slot. egui-pop's own state goes through slots.
- A menu bar that overflows (egui-pop-api): in a narrow window, the
  main menu keeps the menus that fit and moves the rest into a "…"
  menu, or becomes one entry when none fits besides it (the `more` and
  `menu` icons, "More menus" and "Main menu"). Labels are measured once
  per language, kit and scale. Each menu has an access key (the first
  free letter of its label): Alt and that letter open it, inside "…"
  when it is hidden. `menus::bar_within` keeps room at the bar's end
  (the top bar's blocks), `menus::bar_layout` and the `menu_bar` debug
  collector say which menus are in the bar and which in "…". Strings
  with their French.
- Keys changed for the workspace (egui-pop-api): `AppHandle::rebind_in` and
  `reset_keys_in` change a command's keys in the user's or the
  workspace's layer (the `keys.rebind` step says which, `layer`),
  `rebound_in` says whether one did, `key_sources` gives each live
  binding with its layer. The shortcuts editor offers to change keys for
  the workspace once the application asks (`offer_workspace_keys`), and
  says where each key comes from (workspace, user, or the application's
  own name, `name_key_sources`).
- Zen mode (`egui-pop-api`): the `workbench.zen` command (View > Zen
  mode, no default key) shows the centre alone, without the title, menu
  and status bars, the activity bar, the side and bottom areas or the
  palettes; Escape leaves it (`workbench.leave_zen`). A step,
  `workbench.zen` (`{ "zen" }`), on the journal and open to vetoes;
  `AppHandle::set_zen` and `zen`, the `workbenchZen` context key,
  `zen` in the debug bridge's `workbench` collector. Not saved with the
  layout. Strings with their French.
- Full screen keeps the application's title bar (`egui-pop-core`,
  `egui-pop-api`): `FramePlugin` draws it with its `CAPTION_START` and
  `CAPTION` zones, so the menus and the application's items stay. Close
  stays; minimize goes, and a button leaving full screen takes
  maximize's place (`FrameRequest::ExitFullscreen`, the
  `frame.exit_fullscreen` step), published as client area so Windows
  shows no Snap Layouts; the caption no longer moves the window, a
  double click on it does nothing, and the hit table publishes no
  resize edge (`HitRegions::fullscreen`, `FrameLayout::fullscreen`;
  on Windows the caption answers as client area). `TitleBar::full_screen`
  draws a preview as in full screen. The window plugin's strip at the
  top edge shows only when no bar is drawn. Auxiliary windows follow.
  The `window.bar_in_fullscreen` setting (on by default) gives the
  former behaviour back. Strings with their French.
- A `window-exit-fullscreen` glyph role in the kit (`egui-pop-core`,
  `egui-pop-tokens`, `glyph.window-exit-fullscreen`, the
  `exit-fullscreen` icon by default): the mark of the title bar's
  button leaving full screen.

- Kit component `tab-preview` (`egui-pop-tokens`, `egui-pop-core`): the
  ghost of a dragged tab where it would land. Based on `tab` (its
  handler, sizes and radius), its fill is the selected tab's at 60 %
  alpha, its border the accent.
- Workbench (`egui-pop-api`): a tab dragged over another area it may go
  to, or a palette over an area it docks in, shows a ghost of its tab
  (`tab-preview`) after the last tab of that area's tab bar, where the
  drop puts it; none when the drop is refused. `DropHint::preview` and
  the `workbench` collector's `drop_hint.preview` give its area, index
  and rect.
- Micro-indicators (`egui-pop-core`, `core::indicator`), drawn by the
  kit like every component: dots and LEDs (off, on, busy, warning,
  error, each a shape of its own), count badges capped at `99+` (zero
  hidden unless asked) or a short text, activity pips (busy, a
  fraction, done, failed, delayed like `motion::Busy`), flags
  (modified, pinned, required, invalid, or a shape of the
  application's), colour swatches over egui's alpha checkerboard (or
  none, or mixed), and built-in icons by state. Passive by default: on
  a widget (`IndicatorExt::with_indicator`, `Indicator::on`) the
  meaning joins the widget's accessible name, inline it is read as an
  image. `interactive(action)` makes one a button (a 24-point target at
  least, focus ring, Space and Enter, tooltip, its own AccessKit node,
  a check box for a toggle, `disabled(reason)`, a `command` the `App`
  runs). Anchored on a corner (overhanging on a layer above the host,
  never clipped), an edge or the centre, with a direction for right to
  left. A pulse for busy LEDs and `attention`, still under reduced
  motion. Kit components `indicator-dot`, `indicator-badge`,
  `indicator-flag`, `indicator-swatch`, `indicator-outline` and
  `indicator-button`, system tokens `motion.pulse.period` and
  `motion.pulse.count`, contrast pairs in every built-in theme; strings
  with their French. Marks with an id are recorded each pass
  (`indicator::drawn`), shown by the debug bridge's new `indicators`
  collector and by the test kit's `indicators` and `assert_indicator`
  (`egui-pop-test`). `progress::paint_ring_on` and `paint_spinner_on`
  paint with a painter of their own. A gallery page (`indicators`).
  Guide: docs/indicators.md.
- A `font-size` term in the kit's vocabulary (`egui-pop-core`,
  `egui-pop-tokens`): the size of a component's text
  (`ComponentKit::font_size`), a kit sizing text with data; the badge
  of the micro-indicators reads it.
- The micro-indicators' LED and flag shapes are glyph roles of the kit
  (`egui-pop-core`, `egui-pop-tokens`): `glyph.led-off`, `led-on`,
  `led-busy`, `led-warning`, `led-error`, `flag-modified`,
  `flag-pinned`, `flag-required` and `flag-invalid`, drawn by default
  with new painted icons (`Icon::Circle`, `Disc`, `Square`, `Triangle`,
  `Asterisk`, `Corner`; `icon::paint_mark`). Two states a kit maps to
  the same icon are reported (`kit::DISTINCT_GLYPHS`,
  `kit::same_glyphs`, `Problem::SameGlyph`) and drawn with egui-pop's
  shapes, so colour never carries a state alone.
- Components based on another (`egui-pop-tokens`, `egui-pop-core`): a
  component's `based-on` term names its base, and when the theme is
  resolved the component receives every token of the base it does not
  give, as an alias of it: states, tones, component terms and the
  `shape`, its own tokens applying over them. A kit restyling the base,
  or an override of it, restyles every component based on it. Chains
  are followed; a cycle (`Error::BasedOnCycle`) or a base no token
  names (`Error::UnknownBase`) is reported, at install and by
  `kit::check`, and the component keeps its own tokens. A handler
  registered for the base under the inherited `shape` draws the
  component too. `BASED_ON` names the term. Guide: docs/kit.md.
- A side area's separator line that egui cannot draw is reported
  (`egui-pop-core`): a `side-area.rest.border-width` other than 0 or the
  button's, or a `border-color` other than `border.default`, is in
  `Kit::problems`, since egui draws the line with its own stroke.
  docs/kit.md lists the bridges to egui that remain and what each loses.
- A guide on how a plugin shares data, state or event
  (docs/state-or-event.md): which of the value store, commands, steps,
  the journal, the context stack, services and alter hooks to use for
  each need, the per-frame trap of immediate mode, and one example done
  both ways.
- How long a renamed token is read (egui-pop-tokens): each `RENAMED`
  entry records the release that renamed the token (`Renamed::since`)
  and stays for two minor releases after it (`RENAME_WINDOW`): renamed
  in 0.N, read with the "update your file" warning in 0.N to 0.N+2,
  dropped in 0.N+3. A test fails once an entry outlives its window
  (`Renamed::expired_at`). Part of #37.
- Kit files carry the format stamp too (egui-pop-tokens): each token
  file of a kit (`kit.yaml` and the component files) is read by its own
  `"org.egui-pop.format"` stamp, as a theme file is: a token renamed
  since its contract is read under its new name, a file stamped newer
  than this egui-pop is read best-effort, and an unreadable stamp counts
  as current, each a `Problem::Format` warning rather than an error.
  Part of #37.
- A colour scale saved as its seed (egui-pop-tokens, egui-pop-api): a
  token file may give a scale by its seed colour and scheme in its root
  `$extensions` (`"org.egui-pop.seeds": { "blue": { "seed": "#8e44ad",
  "scheme": "light" } }`, `palette::SEEDS_EXTENSION`, `palette::Seed`,
  `TokenFile::seeds`, `TokenFile::set_seed`); the scale is generated
  when the theme is resolved, fitted to the theme's surfaces and text,
  and a step the file also gives keeps the file's value. A file with the
  twelve values written out works as before. The theme editor's
  "palette from a colour" records the seed (`ThemeDraft::seeded_ramp`,
  `ThemeDraft::set_seed`), and its export writes the seed in place of
  the steps still at the value it gives; import reads it back. Part of
  #33.
- Theme packages (egui-pop-tokens): a theme using font files travels as
  a folder or a `.zip` archive holding its token file and the faces by
  relative path, listed in the token file's root `$extensions`
  (`"org.egui-pop.fonts"`, `package::ThemePackage`,
  `package::FONTS_EXTENSION`). `ThemePackage::read` takes a folder, an
  archive or a lone token file (its faces beside it); a face missing or
  not a font is a `Warning::Font`, never an error. Archives need the new
  `zip` feature (zip, MIT, deflate only, through the flate2 already in
  egui's tree). Part of #37 and #36.
- The theme editor saves a theme with the user's font files it names
  (egui-pop-api): as a folder beside the path chosen, or a `.zip`
  archive when the path ends in `.zip` (`ThemeEditor::save_file`, which
  now returns where it wrote, `ThemeEditor::package`); "Open a file"
  takes a token file, a package's token file or an archive, and makes
  its faces the user's font files, copied to the host's font folder
  when it gives one (`ThemeEditor::set_font_dir`). A `theme-zip`
  feature (egui-pop, on by default; egui-pop-api and egui-pop-core)
  turns archives on. Part of #37 and #36.
- Palettes stick to the workbench's edges (egui-pop-model,
  egui-pop-api): a palette dropped on an edge (snapped or kept against it)
  is anchored there (`FloatingGroup::anchor`, start or end on each axis, with
  its distance), and keeps that distance when the window is resized or a
  saved layout is restored; dragged away, it no longer is. A palette off
  the edges, or snapped to another palette, is still only kept inside.
  Layouts saved before load unanchored. `palettes::anchor_of` and
  `palettes::anchored_pos` compute it.
- Palettes stack into groups (egui-pop-api, egui-pop-tokens): a palette
  dropped on another one's top or bottom edge (with the tabs' drop
  hint, `palettes::group_hint`) stacks above or below it, each member
  keeping its own band and roll-up. The group's band moves, pins and
  anchors the group as one, and docks every member on a side bar or
  the bottom panel as tabs (`palette.dock` with `group: true`); floating
  one of them again gives the group back. A member's own band drags it
  out of its group. New steps `palette.group` and `palette.ungroup`
  (journal: `palette.grouped`, `palette.ungrouped`), the
  `palette.group.gap` token, and a button on the gallery's palettes
  page stacking two of them.
- Palettes group as tabs too (egui-pop-api): a palette dropped on the
  middle of another one joins its group as a tab, shown; the group's
  band holds the tabs, a click shows another one, and the shown
  member's own band drags it out of the group.
- A text size setting (egui-pop-tokens, egui-pop-api): Settings ›
  Appearance › Fonts › Text size, in seven steps from 85 % to 200 %
  (`appearance.text_size`, `egui_pop_api::text`). It multiplies the
  theme's size scale (`ThemeSpec::text_size`, `TEXT_SIZES`), each step
  rounded to half a point, without moving the spacing, and grows
  `size.control.height` with the body text so labels are not clipped.
  `ThemeSpec` also takes the user's own families
  (`ThemeSpec::font_ui`, `font_mono`), put first in `font.family.ui` and
  `font.family.mono`. The `theme` debug collector reports them.
- Families drawn by name (egui-pop-core): `fonts::specimen(ctx, name,
  weight)` installs and gives an egui family for any family a face is
  found for, outside the theme's roles; `fonts::families` lists the
  families there are (egui's, registered, the user's files, the
  system's) with their `fonts::Origin` and whether each is monospace;
  `fonts::registered` gives the faces registered, and `Face::origin`,
  `tabular_digits` and `monospace` describe one. The install `Report`
  adds each family's fallback chain, the specimens and whether each
  role's face has tabular digits.
- The gallery's `fonts` page (Font pairs): candidate pairs of a
  proportional and a monospace family side by side, egui's own as the
  baseline (Inter + JetBrains Mono NL, Noto Sans + Noto Sans Mono, IBM
  Plex Sans + Plex Mono): interface text, weights, a slider, numbers in
  a table, code and scripts, with each pair's size and whether its
  digits are tabular. The candidate files are gallery assets
  (`crates/egui-pop-gallery/assets/fonts`, OFL 1.1, sources in its
  README and the NOTICE), in no published crate. The bundled pair is
  chosen there.
- Aligned numbers (egui-pop-tokens, egui-pop-core): the `font.numeric`
  token (`"mono"` by default, or `"ui"`) says how values line their
  digits up: in the monospace family at the size matching the text
  around (lowered so its advance is whole pixels: columns do not drift),
  or in the interface family, its digits each in a cell as wide
  as the widest when its default digits are not tabular (egui applies
  no `tnum`). `fonts::number_font`, `number_job` and `number_galley`
  lay a value out; `Tokens::font.numeric` reads the token.
- A `fonts` debug collector (egui-pop-core, among the core collectors,
  `fonts::collector`): the families asked, the faces registered with
  their origin, each egui family's fallback chain, the specimens, the
  sizes, the text size, how values line up, the atlas and the problems;
  `check { text, family }` lists the chars no face of a family covers.
- A Fonts page in the settings window, under Appearance (egui-pop-api,
  `settings_window::FONTS`): the text size, an interface font and a
  monospace font picked among the families there are (only monospace
  ones for numbers and code, each drawn in its own face but the
  system's; `appearance.font_ui`, `appearance.font_mono`,
  `text::font`, `text::set_font`), put before the theme's families and
  kept across themes, and a preview. `theme_editor::font_sample` draws
  the sample line per role both pages show. French strings included.

### Changed

- For contributors: CI runs on a pull request only the jobs and the
  tests its change can affect, plus the critical tests, with
  cargo-nextest (`.config/nextest.toml`); `main` and the `ci:full` label
  run everything. `cargo xtask affected` gives the selection and why,
  prints its commands (`--plan`) and runs them (`--run`); the rules are
  in `docs/testing.md`. The one check to require is the new `CI` job.
  Closes #10.
- For contributors: a pull request touching `docs/`, `book.toml` or
  `tools/book/` builds the docs site and checks its links in CI (the
  new `book` job), and `tools/book/summary.py` fails when a page linked
  from `docs/README.md` is missing from `docs/SUMMARY.md`; a broken docs
  link no longer waits for the deploy on `main` to show.
- egui-pop's own checkboxes, radio buttons, selectable labels and combo
  boxes are its kit-drawn widgets (`egui_pop_core::widgets`): the
  settings, dialogs, the file picker, contexts, devtools, the theme
  editor, parameters, the decorated input's list, the library's tag
  suggestions, the assist card's rows, the find bar's toggles (now
  `toggle-chip`s) and the gallery. The default look is egui's, with
  these deliberate changes: a chosen row under the pointer keeps its
  resting outline (egui drew the hover outline over the selection); a
  focused selectable row shows `list-row`'s focus ring inside it rather
  than egui's pressed look; a checkbox's colours follow its state in the
  same pass rather than the previous one; a checkbox in egui's menu bar
  (the gallery's top bar) keeps its box's border, which egui's menu bar
  drops from egui's own widgets. A `Choose` dialog's rows are
  `SelectableRow::steady`. A kit restyling `list-row` now restyles
  selectable rows too (they are based on it).
- One loading rule for theme files (egui-pop-tokens, egui-pop-api,
  egui-pop-i18n; breaking): `Themes::add_text`, the theme editor's
  import and the new `Themes::check_file` load a file over its base
  theme the same way. A token whose value does not load (unreadable, an
  alias to nothing or in a cycle, another type than the base's or the
  contract's) is left out, so the base theme's value stays rather than
  `pop-dark`'s; a token under a contract group the base does not have
  is kept and reported as a likely typo; renamed tokens are read under
  their new names; a file stamped newer than this egui-pop loads
  best-effort. Each is a `Warning` with the token's path and why; only
  a file that cannot be read is an error. `Themes::add_text` returns
  `Result<Vec<Warning>, Error>` (was `Result<(), Error>`);
  `ThemeDraft::import` and `ThemeEditor::import` return warnings instead
  of the paths left out, and no longer refuse a file from a newer
  editor. The `theme.import` command adds `warnings` next to `skipped`,
  and the editor's import message lists them (a string with its
  French). Migration: `themes.add_text(..)?` keeps compiling; to see
  what the resolver does with a broken token, add the parsed file with
  `Themes::add`. Part of #37.
- A theme with a counterpart is installed with it (egui-pop-core,
  breaking in behaviour): `theme::install` and `install_with` resolve
  the spec's counterpart and write each variant into its own egui style
  (`ctx.style_mut_of`), with its own kit; `Tokens::of` and `Kit::of`
  give the ones of `ctx.theme()` at draw time, so `ctx.set_theme` or the
  system's light or dark mode switches tokens, egui's style and the kit
  without installing again. The theme installed is still shown first
  (its mode is set, and is egui's fallback when the system says
  nothing). New: `theme::install_variants`, `theme::Variants`,
  `theme::variants`, `theme::is_paired`, `theme::set_preference` (a
  theme alone keeps its mode), `Tokens::of_theme`, `Tokens::egui_theme`,
  `kit::Kits`, `kit::install_variants`; the debug bridge's `theme`
  collector gives the counterpart and egui's preference. Migration:
  egui's other style was the same theme, it is now the counterpart's;
  install `ThemeSpec::new(..).alone()` to keep one theme in both. A
  cache keeping what it drew from the tokens or the kit across frames
  keys on the kit's address or the colours, not on the install.
- `Request::Rebind` carries the layer changed, and `Request::ResetKeys`
  is a struct with its command and layer (egui-pop-api).
- The window frame's types grow for full screen and zen mode
  (`egui-pop-core`, `egui-pop-api`, breaking): `frame::FrameRequest`
  gains `ExitFullscreen`, `frame::HitRegions` and `frame::FrameLayout`
  gain `fullscreen` (struct literals add it or `..Default::default()`),
  and `workbench::Change` gains `Zen`. A match on them adds the new
  arm. By default the title bar now stays in full screen; set
  `window.bar_in_fullscreen` off for the former behaviour.
- One tone for every mark (`egui-pop-core`, `egui-pop-api`,
  `egui-pop-views`, breaking): `kit::Tone` gains `Record` (recording,
  the danger colour unless a kit tells them apart through
  `component.tone.record.*`), serializes by its token name and reads one
  back (`Tone::from_name`). The status bar's `strips::Tone` and the
  library's badge `library::Tone` are now re-exports of it. To move:
  `Quiet` is `Neutral` (still drawn muted in the status bar), `Active`
  is `Accent`, `Error` is `Danger`; a status item's state serializes the
  new names. `status-indicator` gives the `record` tone. Icons keep
  their own `icon::Tone`, whose `Strong` and `OnAccent` are colours of
  content rather than tones (`IconWidget` maps it with `kit_tone`).
  `spinner`, `progress-ring` and the library's `pill` give the `record`
  tone as well.

- The default kit's components that copied another's values are based
  on it (`egui-pop-tokens`): `command-button` on `button`,
  `command-palette-row` on `menu-item`, `dialog-header` on
  `header-band`, `band-icon-button` and `find-bar-button` on
  `icon-button`, `thumb-overlay-badge` on `pill` and `thumbnail` on
  `thumb-cell`, each giving only what differs. A kit restyling the base
  now restyles them; `pop-high-contrast` no longer repeats
  `command-button.rest.border-color`. A kit that gave one of these
  components a value of its own keeps it. What the default kit draws
  changes in two states no snapshot shows: a band's and the find bar's
  icon buttons are muted when disabled, and the find bar's brighten
  under the pointer, as every icon button does.

- Each crate has its own version and is published only when it changes;
  the `egui-pop` facade keeps one minor per egui minor.
  `cargo xtask publish --dry-run` names the crates changed since the
  commit their version was published from, whose version is still to
  raise. Only the facade's minor releases are tagged.

### Deprecated

- `DRAFT_EXTENSION` and `DRAFT_VERSION` (egui-pop-tokens): the theme
  editor stamps its files with `FORMAT_EXTENSION` now
  (`FormatStamp::CURRENT`); the former stamp is still read on import.

### Removed

- The former token names are no longer read (`egui-pop-tokens`,
  breaking): `egui_pop_tokens::RENAMED`, the step moving their values to
  the kit's names and `Error::Renamed` are gone. They were kept through
  0.1 (GOVERNANCE.md's one-minor window). A theme still giving an old
  name now carries an ordinary token nothing reads, and `kit::check`
  reports it as outside the vocabulary when its component is a kit's.
  The system tokens `size.titlebar.height` and `size.titlebar.button`
  are renamed in the same move, after the components they size (the
  last two rows). To move, rename each token; where a row names several
  tokens, give each of them:

  | Former name | Name now |
  |---|---|
  | `field.background` | `field.rest.fill` |
  | `field.background-read-only` | `field.tone.muted.fill` |
  | `field.text` | `field.rest.text` |
  | `field.placeholder` | `field.tone.muted.text` |
  | `field.border` | `field.rest.border-color` |
  | `field.border-hover` | `field.hover.border-color` |
  | `field.modified` | `field.tone.accent.border-color` |
  | `field.required` | `field.tone.warning.border-color` |
  | `field.invalid` | `field.tone.danger.border-color` |
  | `field.pending` | `field.tone.info.border-color` |
  | `menu.item.background-hover` | `menu-item.hover.fill` |
  | `menu.item.text` | `menu-item.rest.text` |
  | `menu.item.text-muted` | `menu-item.tone.muted.text` |
  | `button.background` | `button.rest.fill` |
  | `button.background-hover` | `button.hover.fill`, `button.selected.fill` |
  | `button.background-active` | `button.active.fill` |
  | `button.text` | `button.rest.text` |
  | `button.border` | `button.rest.border-color` |
  | `button.radius` | `button.rest.radius` |
  | `titlebar.background` | `title-bar.rest.fill` |
  | `titlebar.text` | `title-bar.rest.text`, `window-button.hover.text` |
  | `titlebar.text-muted` | `window-button.rest.text`, `window-close.rest.text` |
  | `titlebar.button-hover` | `window-button.hover.fill` |
  | `titlebar.close-hover` | `window-close.hover.fill` |
  | `titlebar.close-text` | `window-close.hover.text` |
  | `titlebar.height` | `title-bar.height` |
  | `titlebar.button-width` | `window-button.width`, `window-close.width` |
  | `titlebar.grip` | `window.grip` |
  | `progress.track` | `progress-bar.rest.fill`, `progress-line.rest.fill`, `meter.rest.fill`, `progress-ring.rest.fill`, `spinner.rest.fill`, `status-indicator.rest.border-color` |
  | `progress.fill` | `progress-fill.rest.fill`, `progress-fill.tone.accent.fill`, `progress-ring.rest.indicator-color`, `progress-ring.tone.accent.indicator-color`, `spinner.rest.indicator-color`, `spinner.tone.accent.indicator-color` |
  | `progress.height` | `progress-bar.height`, `meter.height` |
  | `progress.line` | `progress-line.height` |
  | `progress.ring` | `progress-ring.width`, `spinner.width` |
  | `dialog.background` | `dialog.rest.fill` |
  | `dialog.border` | `dialog.rest.border-color` |
  | `dialog.radius` | `dialog.rest.radius` |
  | `dialog.padding` | `dialog.padding-x`, `dialog.padding-y` |
  | `dialog.backdrop` | `backdrop.opacity` |
  | `dialog.header` | `header-band.rest.fill` |
  | `dialog.header-text` | `dialog-header.rest.text` |
  | `palette.header` | `header-band.rest.fill` |
  | `palette.header-text` | `header-band.rest.text` |
  | `palette.background` | `palette-window.rest.fill` |
  | `palette.border` | `palette-window.rest.border-color` |
  | `palette.padding` | `palette-window.padding-x`, `palette-window.padding-y` |
  | `toast.background` | `toast.rest.fill` |
  | `toast.border` | `toast.rest.border-color` |
  | `toast.text` | `toast.rest.text` |
  | `toast.padding` | `toast.padding-x`, `toast.padding-y` |
  | `editor.background` | `editor-frame.rest.fill` |
  | `terminal.background` | `terminal-frame.rest.fill` |
  | `slider.track` | `slider.rest.fill`, `slider-toggle.rest.fill` |
  | `slider.fill` | `slider-fill.rest.fill`, `slider-toggle.selected.text` |
  | `slider.thumb` | `slider-thumb.rest.fill` |
  | `skeleton.fill` | `skeleton.rest.fill` |
  | `skeleton.shimmer` | `skeleton-shimmer.rest.fill` |
  | `thumbnail.background` | `thumbnail.rest.fill`, `thumb-cell.rest.fill`, `compare-pane.rest.fill` |
  | `thumbnail.hover` | `thumbnail.rest.border-color`, `thumb-cell.rest.border-color` |
  | `thumbnail.selected` | `thumbnail.selected.border-color`, `thumb-cell.selected.border-color` |
  | `library.selected-background` | `thumb-cell.selected.fill` |
  | `library.overlay` | `pill.rest.fill`, `thumb-overlay-badge.rest.fill` |
  | `library.overlay-text` | `pill.rest.text`, `thumb-overlay-badge.rest.text` |
  | `library.dim` | `thumb-layer.tone.muted.fill` |
  | `library.stack` | `thumb-layer.tone.accent.indicator-color` |
  | `library.best` | `compare-pane.selected.ring-color` |
  | `library.chip` | `tag-chip.rest.fill` |
  | `library.chip-text` | `tag-chip.rest.text` |
  | `font.size.small` | `font.text-style.small` |
  | `font.size.body` | `font.text-style.body`, `font.text-style.button` |
  | `font.size.heading` | `font.text-style.heading` |
  | `font.size.mono` | `font.text-style.monospace` |
  | `size.titlebar.height` | `size.title-bar.height` |
  | `size.titlebar.button` | `size.window-button.width` |

- `Tokens` keeps the system tier only (`egui-pop-core`, breaking): the
  per-widget structs `ButtonTokens`, `SliderTokens`, `FieldTokens`,
  `MenuItemTokens`, `DialogTokens`, `ToastTokens`, `TitlebarTokens` and
  `PaletteTokens`, and the `Tokens` fields holding them, are gone. They
  read kit tokens under names of their own. To move, read the kit
  component (`Kit::of(ctx)`): `tokens.button.background` is
  `kit.button.style(State::REST).fill` (`background_hover` the `HOVER`
  box, `background_active` the `ACTIVE` box, `text`, `border` and
  `radius` the `REST` box's `text`, `border_color` and `radius`);
  `tokens.field.background` is `kit.field.style(State::REST).fill`,
  `background_read_only` and `placeholder` are the `Tone::Muted` box's
  `fill` and `text` (`style_toned`), `border_hover` the `HOVER` box's
  `border_color`, and `modified`, `required`, `invalid` and `pending`
  the `border_color` of the tones `Accent`, `Warning`, `Danger` and
  `Info`; the slider's, menu item's, dialog's, toast's, title bar's and
  palette's are the boxes and terms of `slider`, `slider-fill`,
  `slider-thumb`, `menu-item`, `dialog`, `header-band`,
  `dialog-header`, `backdrop`, `toast`, `title-bar`, `window-button`,
  `window-close` and `palette-window`. A token outside the kit
  (`palette.magnet`, `window.grip`) is read with
  `tokens.resolved().dimension(path)`. `field::color` takes the kit
  instead of the tokens.

### Fixed

- Dock tab labels no longer come out scrambled after a theme that installs
  other fonts (for example a switch to a light theme): a tab's label was
  kept laid out across passes and pointed into a font atlas that the
  switch had rebuilt. It is now laid out each pass through egui's own
  galley cache.
- The logs and crash reports no longer panic on the web
  (egui-pop-platform): the time of a line comes from the browser's clock
  (`web-time`), and where `std::env::temp_dir` and `std::process::id`
  panic there, the new `dirs::temp_dir` and `dirs::pid` give an empty
  path (where writes fail and are given up) and 0.
- The gallery starts in a browser again: its simulated platform and demo
  folder no longer reach for a temporary directory on the web, which
  panicked at start-up and left a black page. On the web it now logs to
  the browser's console, and when it cannot start or panics, the page
  says why instead of staying black.
- The gallery's "Notify from a thread" button (platform page) no
  longer panics on the web, where there are no threads: the
  notification is posted from an asynchronous task there, as its
  tooltip says. The gallery's other threads (the tree's slow source, the
  code editor's completions, the viewport's demo workers) already had
  a path for the web.
  says why instead of staying black.
- Docked panels no longer stay drawn in the other variant after a few
  theme switches (egui-pop-api): the frame where a theme is installed,
  or its light or dark variant chosen, is drawn with the new style from
  its start, and the workbench's tab cache and the menu bar's labels
  keep the kit and egui style they were made from rather than their
  addresses, which a dropped kit could hand to the next one. `Kit::of`
  says to keep the `Arc` too.
- A cut in the code editor no longer copies when its delete is refused
  (egui-pop-editors): a read-only editor or an `edit.change` before-hook
  vetoing the cut leaves the clipboard as it was; the text is copied
  once the delete is accepted.
- Ctrl+Shift+C in the terminal no longer interrupts the program when
  nothing is selected (egui-pop-editors): egui-winit delivers it as a
  copy event, like Ctrl+C, which then sent ^C; with Shift held it now
  only copies the selection, and does nothing without one.
- The terminal's documentation no longer says Shift+Insert pastes
  everywhere: egui-winit maps it to paste on Windows only; elsewhere
  Ctrl+V (Command+V on macOS) or the Paste key paste.
- `indicator::drawn` and `indicator::find` (egui-pop-core) no longer
  return an older frame's marks after a frame that drew none (zen mode
  hiding every bar): the list is kept per pass, and a pass that recorded
  no mark reads as empty.

### Security

- Theme packages read `.zip` archives with `zip` 9 instead of 8.6, which
  had three advisories (RUSTSEC-2026-0367, 0368, 0369) about extracting
  to disk. egui-pop never extracted to disk (entries are read one by one,
  bounded), so no theme package was exposed.
- A paste into the terminal can no longer end its bracketed paste early
  (egui-pop-editors): when the program asked for bracketed paste, the
  markers `ESC[200~` and `ESC[201~` are removed from the pasted text
  before it is wrapped, so text copied from elsewhere cannot close the
  bracket and have the rest run as typed commands.

## 0.1.1 (2026-10-18)

### Added

- Every published sub-crate has a README on crates.io (what it holds,
  how the `egui-pop` facade re-exports it, links to the guides), and
  every crate links to the repository as its homepage.
- `cargo xtask publish` publishes the workspace's crates in the order of
  their dependencies, skipping versions already on crates.io and waiting
  out its rate limit (`--dry-run`, `--interval SECS`).

### Fixed

- The `egui-pop` page on crates.io shows its images and its links work:
  the README links absolutely, since crates.io resolves relative links
  from the crate's folder; a test keeps every published README so.

## 0.1.0 (2026-10-18)

The first release: the tokens and themes, the framework (plugins,
commands, keymaps, zones, the host), the components of the paved road
and the workbench; the visual kits (every themable component drawn
from data per state and tone) and YAML token files compiled at build
time. On egui 0.36.

### Added

- Devtools (`egui_pop_api::devtools::DevtoolsPlugin`, opt-in): the
  debug bridge's collectors in the application, in a bottom panel behind
  the `developer.devtools` setting (off by default) and `F12`: key
  resolutions, the journal, steps and their hooks, focus and overlays,
  each window's scale, and every collector as JSON with its actions,
  run through the `devtools.call` step a plugin may veto. A core
  `screen` collector gives each window's scale and rectangles.
- Application hooks around the shell: `AppBuilder::main_edge_to_edge`
  (the centre without margins), `AppBuilder::wrap` (draws around the
  whole application, `App::show_wrapped`), `AppBuilder::on_exit` and the
  `app.exit` step whose default saves (`App::exit`, run by eframe's
  `on_exit`), `AppBuilder::run_native_with` (the application's own
  `eframe::App` around egui-pop's), and `window::restore`, the window's
  kept place given to `NativeOptions`.
- The keymap at run time: `AppHandle::declare` and `undeclare` (a
  command declared or removed after build, owned by a named owner, its
  keys, menus and palette entry following with no plugin reconnected);
  `AppHandle::export_keymap(layer)` and `load_keymap(doc, layer)` (and
  `App::load_keymap`), a full keymap document with its scopes, `when`
  clauses and every key, with a `KeymapDiff` (added, removed, changed,
  skipped, conflicts). Steps `keys.rebind` and `keys.load`; the signal
  `keys.conflict` for each new conflict. The shortcuts editor shows
  conflicts by scope, searches by key and removes every key of a
  command (`No key`).
- Arrangements (`egui_pop_api::arrangements::ArrangementsPlugin`, in
  `DefaultPlugins`): named layouts of the workbench saved, switched and
  reset, kept in the host's store (`settings/workbench.arrangements`);
  templates offered by plugins (`Ctx::arrangement`), removed with them;
  a saved layout is repaired when switched to. Steps
  `arrangement.save`, `arrangement.switch`, `arrangement.reset`,
  `arrangement.delete`; commands under View. Gallery page:
  Arrangements.
- Menus: list providers (`Ctx::list_provider`) fill a menu's lists
  (`MenuItem::list`) when it opens, never on every frame, each entry
  (`ListItem`: label, icon, command, arguments, tick) running its
  command; the `lists` collector shows what each gave last.
  `menus::popup_at` opens a declared menu as a popup under a rectangle
  or at a point (a logo, `Alt+Space`), drawn until an item is chosen, a
  click lands outside or Escape. `menus::context_menu_with` merges
  arguments of the moment (the clicked row's path) into every item's
  command and into the `when` context as `args.<key>`. Opening either
  runs the `menu.open` step, which a plugin may veto or redirect.
- Auxiliary windows: a panel detached into a window of its own (its own
  scale, the application's frame when it draws one), docked back, or its
  window closed, through the steps `workbench.detach`,
  `workbench.attach` and `workbench.close_window` (whose default docks
  the panel back; a veto keeps the window open). Its place is kept in the
  layout and repaired (`WindowState::repair`) before the window opens;
  `scale.changed` names the window. `AppHandle::detach_panel`,
  `attach_panel`; the tab menu offers Detach.
- `AppHandle::overlay_rects()`: every overlay on screen with where it
  was drawn (dialogs by their id, other modals, popovers, menus, the
  toast stack, egui's popups), and the same list in the debug bridge's
  `overlay_rects` collector, so an application keeps its hit-testing
  and pictures right without egui-pop's internal ids.
- Slim strips (`egui_pop_api::strips::StripsPlugin`, opt-in): the
  activity bar (an icon per panel of the start side bar in the new
  `ACTIVITY_BAR` zone: it shows its panel, or folds the side bar to its
  strip; `Ctrl+B`), and status bar indicators fed by the host's journal
  (`Indicator`, a reducer over the events of a prefix, `Ctx::indicator`;
  text, tone, count, progress). Areas fold through the `workbench.fold`
  step; `Layout::folded` keeps them. `Icon::by_name`. Gallery page:
  Strips.
- Dialogs: a choice's options carry values of their own
  (`ChooseOption { label, value, hint }`, `Choose::with_options`,
  `value_key`), and the answer is the chosen value; a filter field above
  them narrows the list as one types (fuzzy, on label and hint), arrows
  move through it and Enter takes the highlighted one. An agent answers
  by value (`{"answer": "choose", "value": ...}`). A form's description
  adds its values as a plain map (`values`). The steps `dialog.show` and
  `dialog.answer` let a plugin stop a dialog, stop or change an answer,
  and the journal says `dialog.chosen`, `dialog.cancelled` and
  `dialog.filtered`.
- The workbench (`egui_pop_api::workbench`): panels in areas (centre,
  start and end side bars, bottom) as tabs and splits over `egui_dock`,
  projected from the versioned layout document and read back from it;
  placement rules from each panel's declaration (`only_in`, `min_size`,
  `default_size`, `closed`, `detachable`, `icon`); a tab dragged onto
  another area moves there when its rules allow it, the drop hint says
  why not, a refusal is reported (journal and toast). The layout changes
  through the steps `workbench.move`, `workbench.show`, `workbench.hide`
  and `workbench.focus` (`AppHandle::move_panel`, `focus_panel`,
  `set_panel_visible`, `set_layout`, `layout`); each panel gets
  `<id>.focus` and `<id>.toggle` commands; the layout is saved with the
  settings and repaired at the next start. The shell's side bar, main and
  inspector zones are panels of their areas (`app.side-bar`, `app.main`,
  `app.inspector`), drawn without a tab bar when alone. Gallery page:
  Workbench.
- Test kit: one wgpu device per test process (`SharedGpu::shared_wgpu`,
  `gpu_lock`, feature `wgpu`); the gallery's and the facade's rendering
  tests use it, as parallel device creation crashes the Vulkan loader
  1.4.341 (`docs/testing.md`).
- Scale per window (`egui_pop_core::scale`): `Scale::of` (native scale,
  interface zoom, pixels per point of the window being drawn), `snap`,
  `stroke` and `hairline` for lines that stay whole pixels at 1.25 or
  1.5, and `changed`, the window's scale change once per pass. The theme
  snaps its stroke widths for the scale and is installed again when it
  changes; `scale.changed` is published on the journal. The interface
  zoom (`egui_pop_api::zoom`): a setting in fixed steps (67 % to 200 %),
  commands bound to `Ctrl+Alt+=`, `Ctrl+Alt+-` and `Ctrl+Alt+0`, the
  `interface.zoom` step; egui's own zoom keys are turned off. Test kit:
  `SCALES`, `app_at`, `set_native_scale`, `at_scales`, `rects_of`.
  Gallery page: Scale and zoom, and an overview snapshot at 2x.
- Undo and redo through the host: `Host::undo`, `Host::redo`,
  `can_undo`, `can_redo`, `undo_label` and `redo_label` (by default the
  store's). The `edit.undo` and `edit.redo` commands (`Ctrl+Z`,
  `Ctrl+Shift+Z`, `Ctrl+Y`) run the steps `edit.undo` and `edit.redo`,
  which plugins can veto, redirect, replace or follow; their `when`
  checks the new `canUndo` and `canRedo` context keys, their menu items
  name the step ("Undo drag exposure"), and the journal says
  `edit.undone`, `edit.redone`, `edit.undo_failed` or
  `edit.redo_failed`. A `history` debug collector shows what they would
  do.
- The window's own frame: `egui_pop_core::frame` draws a title bar
  (caption to drag, double click to maximize, minimize, maximize and
  close buttons, room for leading and trailing items) and resize edges
  never thinner than 6 physical pixels, and publishes each window's hit
  regions in physical pixels (`HitTable`, `HitRegions::hit`) for a
  platform layer answering the system's hit tests (Windows Snap
  Layouts). `egui_pop_api::frame::FramePlugin` (opt-in) puts it in the
  new `TITLE` zone above the menu bar, with a system menu (`Alt+Space`,
  `MENU_SYSTEM`), the `CAPTION` zone for the application's items, a
  `window.frame` setting (own or system), the steps `frame.minimize`,
  `frame.maximize`, `frame.close` and `frame.system_menu`, and a `frame`
  debug collector. Titlebar tokens: `size.titlebar.{height, button}`,
  `size.frame.grip`, `titlebar.*`. Gallery page: Window frame.
- Steps (ADR 0011, `egui_pop_api::steps`): a feature's moments
  (`frame.close`, `workbench.detach`...) declared with `Ctx::step` and
  run with `AppHandle::step`; plugins observe them on the journal, veto
  or redirect them (`Ctx::before`), replace them (`Ctx::replace`) or
  follow them (`Ctx::after`). The debug bridge's `steps` collector shows
  each step's hooks and the last runs; hooks on unknown steps and two
  replacements of one step are reported.
- `egui-pop-viewport` (facade feature `viewport`), a generic image
  viewport, first its view model: the zoom counts physical screen pixels
  per image pixel, so 100 % is exactly `1.0` in every window whatever
  its scale; `Mapping` is the one image-to-screen mapping (origin snapped
  to whole physical pixels) that drawing, hit tests and the pixel readout
  share; the zoom ladder (whole ratios first), fit, and a wheel that
  stops at 100 % when it crosses it. Drag, Space-drag or middle-drag
  pans as one gesture, Escape puts the view back, a double click fits,
  keys walk the ladder; the gestures are data (`gestures::Gestures`).
  Every change is a `Signal` with its phase and cause; `before_view`,
  `on_double_click` and `after_paint` hooks let the application veto,
  redirect, replace or extend, and the `viewport` debug collector shows
  views, hook decisions and signals and moves a viewport. Component
  tokens `viewport.*`. A Viewport page in the gallery.
- Viewport: the display-transform hook. `display::DisplayTarget` says
  what a window's surface expects (primaries, transfer, SDR white,
  headroom, surface format, where the description comes from), per
  window (`display::set_target`); only sRGB is drawn faithfully for now,
  other targets are drawn as sRGB, and the type is ready for wide gamut
  and HDR. A `DisplayTransform` (the application's colour management,
  `LinearSrgb` or `Matrix` built in) turns a target into a `Stage`
  (matrix, clamp, transfer) the GPU path runs in its shader and the CPU
  path runs with the same arithmetic. A new target is a
  `Signal::Display`.
- Viewport: tiles from an asynchronous, live `source::TileSource` the
  application implements. The viewport asks for a proxy of the whole
  image (a power of two at or below fit) and, once the view has settled,
  the exact tiles of what is visible at the view's scale (one texel per
  physical pixel below 100 %); requests no longer wanted are cancelled
  through their token, late tiles dropped; the source delivers through a
  `TileSink` from any thread and announces changed regions, whose tiles
  stay on screen until replaced. A texture cache with a budget (never
  evicting what is drawn), tiles within the device's largest texture
  side. With `gpu::install` (feature `wgpu`, on by default) scene tiles
  are `Rgba16Float` textures (`Rgba32Float` where half floats cannot be
  sampled) drawn by a paint callback whose shader runs the display
  transform's stage; without it, the CPU path. `Signal::Tiles`, the
  counters in `Stats` and the debug collector show what moved.
  `demo::Procedural` (worker threads, `wait_idle`) feeds the gallery's
  Viewport page; `egui_pop_test::viewport::TestSource` (feature
  `viewport`) serves tests without threads or sleeps. Tests check that
  at 100 % every physical pixel shows its image pixel, on both paths.
- Viewport: overlays in image coordinates with one handle kit
  (`overlay::Overlay`, `Shape`: point, line, box, circle, path; handles
  move, point, corner, edge, size, rotate, feather, drawn small with a
  24-point hit target). A drag on a handle is one gesture (`Handle`
  signals: begin, update, end, or cancel on Escape) and never pans;
  Space-drag still pans over a handle; a double click on a handle asks
  for its reset and the wheel over it adjusts it, never the zoom; the
  `before_handle` hook vetoes or snaps a move; `Overlay::apply` follows
  the signals for the standard shapes. Before and after
  (`Viewport::before`, `Compare::Split` with a draggable divider,
  `Compare::Before`, and the gestures' `before` key held as a
  quasimode, through the `before_compare` hook). A pixel readout fed by
  the source (`TileSource::readout`, answered through the sink, in the
  output and as a `Readout` signal, drawn in a corner with
  `Viewport::readout`, its text replaceable with the `on_readout` hook).
- Image widgets in `egui-pop-viewport`: `thumbnail::Thumbnail` (an
  image supplied as a texture, fitted with its aspect, or a flat
  placeholder in its average colour until it is there; selected, hover
  and focus rings; named and selectable for screen readers) and
  `thumbnail_grid`, virtualised (only the rows in view are built);
  `histogram::Histogram`, filled curves from bins the application
  computed, linear or logarithmic. Component tokens `thumbnail.*` and
  `histogram.*`; an Image widgets page in the gallery.
- `egui-pop-viewport`'s `viewer` example: an application implementing
  `TileSource` (a Mandelbrot set computed on a thread, scene pixels,
  the GPU path on eframe's wgpu device); the README shows a source in a
  few lines, and a headless screenshot of the gallery's Viewport page.
- Twelve editor-inspired built-in themes (`github-light`, `github-dark`,
  `github-light-high-contrast`, `github-dark-high-contrast`,
  `catppuccin-latte`, `catppuccin-mocha`, `one-light`, `one-dark-pro`,
  `solarized-light`, `solarized-dark`, `gruvbox-light`, `gruvbox-dark`),
  extending the `pop-*` themes with the original editors' workbench
  colours, moved in OKLCH lightness only where a contrast pair required
  it; every one passes the contrast pairs in every density (7:1 for the
  high-contrast pair) and with every accent. A theme may bring hue scales
  of its own (Catppuccin's `purple`), offered as accents. `theme_label`
  gives people's names ("GitHub-inspired Dark"); `POP_THEMES` lists
  egui-pop's own. Sources and licences are in `NOTICE` (also shipped in
  `egui-pop-tokens`). The gallery's picker lists them by label.
- `docs/stability.md`: what a release promises, in three tiers (stable,
  supported, experimental); CI packages every published crate (a dry
  run of `cargo publish`). A workflow builds the gallery with Trunk and
  deploys it to GitHub Pages (by hand until the repository enables it).
- An application template for `cargo generate` (`template/`) and the
  `minimal` example it is made from (`cargo run -p egui-pop --example
  minimal`): one plugin with a panel, a setting and a command over
  `DefaultPlugins`; a test runs the example headless and keeps the
  template identical to it. `egui_pop::eframe` re-exports the eframe
  `run_native` uses.
- Test kit: `harness_for(plugin)` runs a plugin in an application with
  the default plugins; `keymap_problems` and `assert_keymap_clean` find
  keys two commands claim in one scope and bindings running a command
  nobody declares. The gallery's keymap is checked.
- The window's place as a plugin (`egui_pop_api::window::WindowPlugin`,
  in `DefaultPlugins`): size, position, maximized and full screen kept in
  the store (`settings/window.*`, saved with the settings, no undo step;
  `Set::untracked`) and restored by `AppBuilder::run_native` after a
  repair (`WindowState::repair`: back onto a screen, shrunk to it and
  under 8192 points). Full screen (`F11`, View menu) shows a strip with
  the title and "Exit full screen" when the pointer reaches the top edge.
- The settings window as a plugin
  (`egui_pop_api::settings_window::SettingsPlugin`, in `DefaultPlugins`;
  `Ctrl+,` or File > Settings): a search over a list of sections on one
  side, the form on the other (each setting's editor bound to the store,
  applied live, with its reset and description), and a shortcuts
  editor: every command with its keys, changed by pressing the new ones
  (the dispatcher stands aside meanwhile; Backspace: no key, Escape:
  cancel), the conflicts said, each change taken back by its reset and
  kept in the user's keymap. `Keymap::rebind`, `reset` and `rebound`;
  `AppHandle::rebind`, `reset_keys`, `key_conflicts`, `capture_keys`;
  `OverlaySpec::width` for a wider modal.
- A darktable-style slider (`egui_pop_core::slider::Slider`): the label
  and the value inside the bar, a soft range the bar spans and a hard
  range a typed value may reach, drag (Shift: finer), arrows when
  focused (Shift: coarse, Ctrl: finer), the wheel only when focused,
  Enter to type a value with its unit (a comma is a point), a double
  click to reset; built from a value descriptor with
  `Slider::from_descriptor`. A parameter widget
  (`egui_pop_core::param::param`) draws the editor a descriptor calls
  for (slider, check box, drop-down, colour swatch, text) in the three
  binding modes (`Mode::Plain`, `Bound`, `Watch`); `binding::Choice`
  and `Vec<f64>` bind choices and colours. A gallery page shows them.
- Toasts as a plugin (`egui_pop_api::toasts::ToastsPlugin`, in
  `DefaultPlugins`): notices in the bottom-right corner that never take
  the focus, by level (information and success go after 4 s, warnings
  after 8 s, errors stay; the pointer over one holds it), with an
  optional command action and a close button, four on screen and the
  rest waiting. Screen readers hear them through the live region. The
  queue and the history are data (`Toasts::shown`, `history`), shown and
  dismissed through the debug bridge's `toasts` collector; each one is a
  `toast.shown` event in the journal. A gallery page shows them.
- Dialogs as a plugin (`egui_pop_api::dialogs::DialogsPlugin`, in
  `DefaultPlugins`): `Confirm` (named by its verb; `danger` styles it,
  starts the focus on Cancel and keeps Enter from accepting), `Form`
  (fields from value descriptors), `Choose` and `Info`, queued and shown
  one at a time on egui's `Modal`. Accepting runs the dialog's command
  with its arguments, the form's values or the choice merged in. A path
  field has a Browse button: the system's chooser with the
  `native-dialogs` feature (rfd), else an in-app picker of folders and
  accepted files. The `dialogs` collector of the debug bridge shows the
  open dialog and answers it as an agent; answers go to the journal.
  `Ctx::collector` adds a plugin's own collector, removed with it. A
  gallery page opens each kind.
- A host contract (`egui_pop_api::host`, ADR 0010): the application's
  kernel runs the commands (`Host::dispatch`, a result now or later from
  any thread), keeps an event journal (sequence, source, cause; read
  since a sequence number, and by the debug bridge's `journal`
  collector), holds the store and wakes the interface from any thread.
  `LocalHost` is the default and runs in-process handlers as before;
  `AppBuilder::host` takes another, `Ctx::declare` declares a command it
  runs. A command waiting for its result greys its menu items; a failed
  one says so on hover. `AppHandle::running`, `events_since`,
  `publish`; `App::settle` takes the results that arrived.
- The command palette is a plugin (`egui_pop_api::palette::PalettePlugin`)
  with fuzzy ranking (`egui_pop_model::fuzzy`: word starts, runs,
  matched characters highlighted), the commands run lately first, and
  prompts for a command's arguments (from its `args` example, the
  example's value by default); Escape steps back from a prompt, then
  closes. Plugin groups `DefaultPlugins` (the palette, and the next
  components as they come) and `MinimalPlugins` go to
  `AppBuilder::plugins`; a new `app.overlays` zone is drawn after the
  shell for blocks showing overlays. `focus::escape_passes` lets Escape
  through a search field that is a whole popup.
- Keyboard focus that follows the system's focus mode
  (`egui_pop_core::focus_mode`): in hover mode the surface under the
  moving pointer gets the keys (a widget focused elsewhere lets go) and
  text fields that call `focus_mode::follow_pointer` take the keyboard;
  never while a button is held, a drag runs or an overlay is open. The
  mode is read once from the desktop by `run_native` (GNOME
  `focus-mode`, KDE `FocusPolicy`, Windows active window tracking;
  click elsewhere), `EGUI_POP_FOCUS_MODE` (`click`, `hover`) stands in
  for it, and the user overrides it with the `appearance.focus` setting
  (`system`, `click`, `hover`, in the Appearance section). The
  `FOCUS_MODE` service and the debug bridge's `focus` collector report
  the mode and where it was read; `AppBuilder::system_focus` sets it.
- Escape leaves a text input first: with the focus plugin
  (`egui_pop_core::focus::install`, installed by the application), the
  first Escape in a text field drops its focus and goes no further, and
  the focus stays in the field's surface, so the second Escape reaches
  that surface's own bindings or closes the overlay around it. The order
  of Escape handlers (text input, drag, top overlay, key bindings from
  the innermost surface out, widgets) is documented in `focus`.
- Key bindings have a scope: `global`, or `surface:<name>` (a focus
  scope of that name, which must hold the focus, shown with a focus ring
  or not). The binding of the innermost focused surface wins over an
  outer surface's, which wins over a global one. Each binding says
  whether a text input keeps its key (`Typing`: `auto`, `always`,
  `unless-typing`; `auto` leaves plain keys to the text input and
  fires shortcuts with Ctrl, Alt or Meta and function keys), and a modal
  blocks global bindings unless they go `through_modal`. Traces name the
  winning scope and say why a binding did not fire (surface not
  focused, left to typing, blocked by a modal). `CommandSpec::key_with`,
  `Ctx::keybinding_with` and `Keymap::bind_with` take the options;
  saved keymaps keep them.
- Menus drawn from their declarations with egui's own menus
  (`egui_pop_api::menus`): `bar` (the shell's menu bar), `show` (a
  menu's items in place) and `context_menu` (a declared menu on a
  secondary click, evaluated and run in the context of the moment it
  opened). Items show the command's title (or their own label), its
  first live key, a painted tick when their `checked` clause holds (and
  a check-box role for screen readers), and are greyed with the reason
  where the command does not apply; submenus open on hover with a
  painted chevron. `CommandSpec::checked` ticks a command's menu
  entries; `MenuItem::label` names an item running a command with
  arguments. A gallery page shows the menu bar and a context menu.
- Icons by role (`egui_pop_core::icon::Icon`: check, chevrons, close,
  search, settings, folder, warning, undo... 39 in all), never by
  codepoint. With the `phosphor` feature (on by default in `egui-pop`)
  they are drawn from the Phosphor icon font through `egui-phosphor`,
  installed with the theme in a font family of its own; without it they
  are painted with lines and fills. A gallery page shows them all, in a
  size and a tone, next to their painted fallbacks.
- `egui-pop-model` (no egui): typed ids serialized as strings and checked
  at compile time for literals; diagnostics that log and collect what
  registration ignored or changed; owner-tagged registries removable by
  owner; `when` clauses with focus depth; commands declared once (keys,
  menus, palette, agent surface) with a bounded run history and a ranked
  palette search; a layered keymap with chords, focus-depth precedence,
  command removal (`"-id"`), key unbinding (`null`) and a resolution
  trace; declared menus and panels; layouts and their repair; a value
  store (descriptors, soft and hard ranges, steps, gestures, `if_seq`,
  undo, change listeners, a journal, settings export and import with
  values kept for paths declared later) and its `value.*` commands;
  versioned documents with migrations (`layout` v2 renames the areas to
  start and end); plugin ordering with typed errors.
- `egui-pop-core` (egui): focus scopes and a focus chain rebuilt each
  pass, giving context keys their depth; a key dispatcher (chords with a
  timeout, keys consumed when they resolve, the last traces kept); an
  overlay stack (Escape closes the top only, outside clicks stop at a
  modal, closing closes what is above, focus restored) and overlays drawn
  as modals or placed popovers; placement with flip, shift and shrink;
  accessible names and an announcer with live regions; a `Strings`
  provider with English fallbacks; icons by role and tone (glyphs,
  images, painted shapes); a persistence driver (atomic writes, one
  backup, migrations on load); fault boundaries showing an error card
  with Retry; plain, bound and watch-only value binding.
- `egui-pop-api` (its own semver): plugins with requirements,
  priority, `enabled`, `connect` and `disconnect`, sorted at start-up
  with typed errors (missing, cycle, duplicate, failed connection), whose
  registrations are all removed when they disconnect (dependents first);
  one `Ctx` facade (`command`, `keybinding`, `menu_item`, `panel`,
  `zone`, `block`, `setting`, `service`, `on`, `on_change`, `hook`,
  `story`); a command declared once yields its key bindings, menu
  entries, palette entry and agent surface; zones with blocks added,
  replaced, extended or wrapped, resolved at build time with diagnostics
  for what cannot apply; alter hooks over menus, the palette and settings
  ordered by priority and `after`; lifecycle events; typed service
  tokens; gallery stories; an `AppBuilder` over eframe or headless, with
  a shell (menu bar, zones, panels in fault boundaries and focus scopes,
  a command palette), the theme as a service, a settings form applied
  live with per-field reset, settings and the user's keymap persisted.
- A debug bridge (`egui-pop-core::debug`): collectors describe
  themselves, snapshot as JSON and offer actions flagged `mutates`;
  every call returns a feedback block. Core collectors: focus, overlays,
  faults, announcements, theme, store; the app adds commands (with
  `run`), keys (the last resolution traces), zones, plugins (with
  `set_enabled`) and diagnostics.
- `egui-pop-test`: harnesses for an app or a themed `Ui`, a check that
  every interactive node has a name, an accessibility tree dump, and a
  double click that registers.
- The gallery is a plugin application: a shell plugin (page list, page,
  playground, theme switchers, next and previous page on Alt+Down and
  Alt+Up, next theme on Ctrl+Shift+T) and one plugin per page. New
  pages: zones and blocks (one plugin replacing, extending and wrapping
  another's blocks, switched with Ctrl+E), settings applied live with
  per-field reset, and the debug bridge (collectors, key traces, a
  popover, an announcement, a panel that panics). `--dump-debug` prints
  the bridge's snapshot when quitting. Every page is checked for unnamed
  interactive nodes.
- `consumer-smoke` (not published) runs the README's code as doctests
  against the `egui-pop` crate alone.
- `egui-pop` re-exports `model`, `core` and `api`, with a `prelude`.
- A layering test reading `cargo metadata`: dependencies between
  workspace crates point down the layers of ADR 0001.
- `egui-pop-tokens`: a DTCG 2025.10 token parser and resolver with no egui
  dependency: groups, inherited `$type`, `$description` and `$extensions`
  kept, whole-value aliases, `$extends` between theme files, colours in
  sRGB, OKLCH and OKLab. Alias and `$extends` cycles, unknown aliases,
  wrong types and missing contract tokens are reported and fall back to
  `pop-dark`; resolving never panics.
- Three tiers of tokens (palette, system roles, component tokens) and a
  contract of the system and component tokens every theme provides.
- Built-in themes `pop-dark`, `pop-light` and `pop-high-contrast`;
  densities `comfortable` and `compact`; accents `gold`, `blue`, `green`,
  `amber` and `red`; reduced motion; per-token overrides, composed by a
  `ThemeSpec`.
- WCAG 2.x contrast checks over an explicit list of token pairs, holding
  every built-in theme, density and accent to 4.5:1 for text and 3:1 for
  interface parts (7:1 for text in high contrast).
- `egui-pop`: `theme::install` turns resolved tokens into egui's `Visuals`
  and `Style` and stores a typed `Tokens` set in the context
  (`Tokens::of`); `egui` and `egui-pop-tokens` re-exported.
- `egui-pop-gallery` (not published): a catalogue application with theme,
  density, accent and motion switchers, pages for the theme overview, the
  token table and egui's built-in widgets, and options for scripted runs;
  it builds for the web too.
- Snapshot tests of the gallery per theme (egui_kittest on wgpu), a wbox
  workspace to run the gallery offscreen, and CI: format, clippy, tests on
  lavapipe, cargo-deny, the web build and semver checks.

- Kits: placeholders (`skeleton`, `skeleton-shimmer`, `empty-state`): a
  skeleton's shapes and the band crossing them are drawn by the kit; an
  empty state's box (none in the default kit), its `padding-y`, and its
  icon and sentence colour (`text`, the `danger` tone when something
  went wrong) come from it. The default look is unchanged.
- Kits: icon buttons (`icon-button`): an `IconWidget` made clickable is
  drawn by the kit, its icon in the box's `text` per state (hover,
  focus ring, disabled) and by tone (the icon's tone, except `Strong`
  and `OnAccent`, which keep their colour at rest).
  `IconWidget::selected` makes it a toggle, `selected` while on and
  announced as toggled. The focus ring follows the box's corners (one
  point rounder than before).
- Kits: sliders (`slider`, `slider-fill`, `slider-thumb`,
  `slider-value`, `slider-toggle`): the bar, its fill strip (`height`,
  15 % of the bar by default), its thumbs, its value (the `warning` tone
  past the soft range) and the square button at its end are drawn by the
  kit, per state (hover, active, focus; `selected` for a toggle that is
  on), range sliders included; the gradient tracks stay content. The
  default look is unchanged, except that a focused slider's fill and
  thumb now stay whole over its ring.
- The shipped token files are compiled from YAML to JSON when egui-pop is
  built: the built-in themes load in 3 ms instead of 24 (release build),
  and an unquoted `#colour` or `{alias}` in them fails the build. A
  component's token file is found by the build; `KIT_FILES` is no longer
  kept by hand.
- Kits: the application's chrome is drawn by the kit, with tokens per
  state: `header-band` (a movable dialog's and a palette's band, `hover`
  under the pointer and `active` while dragged, which a kit may now
  show), `dialog-header` (a dialog's title), `band-icon-button` (the
  band's buttons, `selected` for a pinned palette, with a focus ring),
  `find-bar-button`, `activity-bar-item` (now with a focus ring),
  `dock-preview` (`disabled` where a panel may not dock),
  `command-button` and `command-palette-row`. The close buttons draw
  the `close` glyph role. The gallery's `palettes-kit-band` snapshot
  restyles the bands with data only.
- Tokens: a colour token aliasing another may carry
  `$extensions: {org.egui-pop.alpha: 0.85}`, the aliased colour with its
  alpha multiplied (`docs/tokens.md`); a value outside 0 to 1, or on a
  token that is not a colour, is a reported problem.
- Kits: the photo library and the viewport's widgets are drawn by the kit
  (`thumb-cell`, `thumb-layer`, `thumb-overlay-badge`, `pill`, `tag-chip`,
  `mark-toggle`, `search-field`, `compare-pane`, `thumbnail`, `readout`,
  `viewport-focus`; a `pill` handler with round ends); the default look
  is unchanged. The library's search field shows a focus ring while its
  text has the keyboard, and a focused thumbnail's ring is no longer
  clipped away.
- Workbench: a side area may lie **over** the centre instead of beside
  it (`workbench.place`, `{ "area", "placement" }`, a step a plugin may
  veto; `AppHandle::place_area`, `area_placement`, `AppBuilder::over`):
  its folded strip keeps the room, so the centre keeps its width, and
  the area lies above the centre with the kit's `side-area` shadow; a
  click on the strip folds or unfolds it, its inner edge resizes it.
  The placement is saved with the layout (`Layout::over`,
  `layout::Placement`).

- Shadows from tokens: `shadow.popup`, `shadow.window` and `shadow.side`
  (`offset-x`, `offset-y`, `blur`, `spread`, `color`) become egui's
  popup and window shadows (menus, popovers, dialogs, palettes) with
  egui's values by default; kit components cast one through the
  `shadow-*` terms (`ComponentKit::shadow`), `side-area` aliasing
  `shadow.side`; `theme::shadow` reads a group as egui's `Shadow`.

- Typography: a size scale in tokens, `font.size.xs`, `s`, `m`, `l`
  and `xl`, that egui's five text styles sit on
  (`font.text-style.small`, `body`, `button`, `heading`, `monospace`,
  aliases of a step) and component tokens may alias; built-in themes
  keep their sizes. `fonts::font_at(tokens, role, weight, step)` gives
  the `FontId` of a step (`fonts::Step`), `Tokens::font.scale` its sizes.

- Kits: the window buttons' glyphs are glyph roles (`glyph.window-minimize`,
  `window-maximize`, `window-restore`, `window-close`), so a kit can draw
  them with its own icons, `indicator-size` across.
- Kits: `window.rest.border-width` and `border-color`, a line around a
  window the application draws, inside its edges (none in the default
  kit; not drawn when maximized or full screen).
- Token and kit files may be written in YAML, for comments
  (`docs/tokens.md`): `TokenFile::parse` reads JSON when the text starts
  with `{` and YAML otherwise. An unquoted `#colour` (a YAML comment) or
  `{alias}` (a YAML map) is refused with its line instead of being lost.
  JSON is still read, and is what egui-pop writes.
- Visual kits, first component (`egui_pop_core::kit`, `docs/kit.md`): the
  workbench's tabs and tab bars are drawn by the kit, from `tab.*` and
  `tab-bar.*` tokens per state (`rest`, `hover`, `active`, `focus`,
  `selected`, `disabled`) and a `shape` naming the handler that draws them
  (`box`, the default, or `underline`; applications register their own
  with `kit::register_tab_shape`). The kit is compiled when the theme is
  installed: drawing resolves nothing. egui_dock keeps the layout and
  docking. Tabs are prepared once (title translated, label laid out, width
  measured) and again only when the theme, the scale, the language or a
  panel's title changes: a frame of the workbench costs no more than with
  egui_dock's own tabs (measured, `docs/kit.md`).
- The title bar and window buttons are kit components (`title-bar`,
  `window-button`, `window-close`); `title-bar.align: start` puts the
  title after the bar's leading items instead of centring it.
- `AppBuilder::shell_panel_size` (the side bar's and inspector's
  starting size) and `AppBuilder::folded` (areas folded at the first
  start; a saved layout wins); `AppHandle::area_rect`.
- Kits: a `side-area` component (`border-width` 0: no separator line
  along the area; `padding-x` and `padding-y` between its edges and its
  panels) and a vocabulary term `offset` (how far a part sits
  from the edge it is drawn on: a side area's grip, off its edge).
- Side areas: a folded side area shows a strip (the kit's `area-strip`,
  12 px, the drag-handle glyph) whose click unfolds it, instead of
  vanishing; an open side area can show a resize grip at the middle of
  its edge (`area-grip`, invisible in the default kit). New glyph role
  `drag-handle` and icon `grip`.
- Window buttons per platform flavour: `title-bar.buttons-side`
  (`start`/`end`) puts them at the start of the title bar, close first,
  the title still centred, Snap Layouts following them; a
  `traffic-light` handler and `title-bar.buttons-hover: group`; window
  buttons carry tones (minimize `warning`, maximize `success`, close
  `danger`). An example data-only kit, `examples/kits/flavour-macos`.
- On Windows 11, a window drawn by the application gets the system's
  rounded corners, chosen by `window.corners` (`round`, `small`,
  `square`); the outcome is in the `frame` debug collector.
- Kits: `button` and `field`; egui's own widgets (every egui and
  third-party widget) take their states from the kit's `button` (rest,
  hover, active, selected for an open menu) and text fields their
  background from `field` (`theme::style_with`). What egui cannot draw
  (an indicator or a ring on a button, a field outline other than the
  button's) is reported in the kit's problems.
- Kits: menu items (`menu-item`): egui lays them out and draws their
  label, the kit paints their box under it (`Component::paint_under`);
  the shortcut is the muted tone. The look is unchanged.
- Kits: dialogs, popovers and menus, toasts, palettes, tip, fault and
  job-log cards, the full screen strip, the editor, terminal, find bar
  and code assist frames are kit components (`dialog.rest.fill`,
  `toast.padding-x`...), drawn by a `card` handler or, through
  `Component::frame`/`show`, as egui frames; a text or code editor shows
  a focus ring while it has the keyboard. New terms `padding-y` and
  `opacity`, new system token `scrim`.
- Kits: tones, a second axis beside the states
  (`component.tone.<tone>.<term>`: accent, info, success, warning,
  danger, muted), compiled ahead per state; a component without tones
  pays nothing. Progress bars, lines, meters, rings, spinners and the
  status bar's indicators are drawn by the kit by tone (`progress-bar`,
  `progress-line`, `progress-fill`, `progress-caption`, `meter`,
  `meter-tick`, `progress-ring`, `spinner`, `status-indicator`).
- Kits as packages: a kit folder (`kit.json` with a manifest, more token
  files, `fonts/`, `LICENSE`) read at run time
  (`egui_pop_tokens::kit::KitData::load`) or embedded (`kit!`), its
  problems reported and never fatal; `kit::check` for application tests
  and a `kit-check` example. `AppBuilder::kit` adds a kit (theme, faces,
  handlers) in one line, `KitSource` carries a kit's handlers,
  `AppBuilder::user_kits` reads `<persist>/kits` and `ThemeService::kits`
  lists them. The default kit (`themes/kit/`) is a kit folder read by
  the same loader; an example kit, `examples/kits/underline-tabs`.
- Tables: the sort direction is the kit's glyph after the column title.
- Kits: the rows of trees, lists and tables (`list-row`), a focused
  view's outline (`list-view`), a table's header cells
  (`table-header-cell`) and stripes (`table-stripe`) and the tree's drop
  marker (`tree-drop-marker`) are drawn by the kit, from the theme; the
  default look is unchanged. Two handlers: `box` (a free-standing box)
  and `outline` (a border only).
- Kits: glyphs by role (`kit::Glyph`: disclosure, sort, check, radio,
  bullet, submenu, chevrons, close, more, expand, collapse), each mapped
  by the kit to an icon (`glyph.<role>` tokens). The tree's disclosure,
  the menus' check and submenu marks and the find bar's toggle ask for a
  role. New painted icons `triangle-right`, `triangle-down`,
  `triangle-up`.
- An application's own icons (`egui_pop::core::icon_set`, feature
  `svg`): SVG files registered by name, single-colour (tinted) or
  full-colour, rasterised with resvg when the theme is installed, drawn
  as textures; usable as `Icon::Custom` and by a kit's glyphs.
- Kit vocabulary: the focus ring as data (`ring-color`, `ring-width`,
  `ring-offset`, drawn by every shipped handler) and
  `kit::State::from_response`, the state egui sees on a response.
- Renamed tokens: a theme giving a former name still works, its value
  moved to the new name, with a reported problem (`RENAMED`). New system
  token `transparent`.

- Fonts from the theme (`egui_pop_core::fonts`): the families named by
  `font.family.ui` and `font.family.mono` become egui's fonts, at four
  weights each (`fonts::family(role, weight)`, `fonts::font_id`), egui's
  `Proportional` and `Monospace` being the regular ones. Names are looked
  for among faces the application registers (`fonts::register`), egui's
  bundled faces, and the system's fonts (feature `system-fonts`, through
  fontdb); a name found nowhere or a missing weight is in
  `fonts::report`, and egui's bundled fonts stay last in every chain.
  A variable face draws every weight its `wght` axis covers, instead of
  its one registered weight.
- `AppBuilder::menu_bar(false)`: an application without a menu bar
  (its menus stay in the palette, under their keys and in menus it
  opens itself); the top bar's zone is then drawn only when it has
  blocks.
- A preview dialog (`imaging::preview`): an image viewport in a custom
  dialog over a `Clear` backdrop, movable and kept in place, sRGB
  first; Enter runs its command with the view it was left at, Escape
  cancels it except during a drag of its view. The interface behind,
  its own viewport included, keeps receiving and drawing tiles while
  the dialog is modal. Gallery page: `preview`.

- A custom dialog (`Dialog::Custom`, opened with
  `Dialogs::open_custom`): a body of its own, drawn by a closure kept
  on the application's side, in a size of its own, a `dialog` focus
  scope and a fault boundary, every frame. It keeps the dialog rules
  (a primary button saying what it does, Cancel, Enter and Escape,
  steps, the debug bridge, movable, closable, a kept place, the
  backdrop); keys its body claims go to it first (Ctrl+Enter accepts
  when it claims Enter; Escape goes to it while it has something to
  cancel). A body declaring its needs is checked against the custom
  dialog's offer (`dialogs::custom_host`) and recorded as a mount.
  Guide: docs/widgets.md, section 6.

- Every component declares what it needs (`mounts` in
  `egui-pop-viewport`, `egui-pop-views` and `egui-pop-editors`: the
  image viewport, navigator, node graph, curves, wheels, histogram,
  thumbnail, library grid, filmstrip, compare view, tree, table, text
  and code editors, terminal), and the viewport's overlays declare
  their offer (data, no `Ui`). The facade gathers them
  (`egui_pop::mounts::components`, `hosts`, `page`), and
  `egui_pop::mounts::MountsPlugin` declares them to an application.

- The mount contract in the application (`api::mounts`): the offers
  of the hosts `egui-pop-api` builds (docked panel, floating palette,
  auxiliary window, the four-kind dialog, raw modal, popover, line
  zone, status bar, gallery story) and the needs of its components and
  `egui-pop-core`'s (sliders, forms, progress, the jobs centre, the
  theme editor, tips). `AppHandle::where_can` gives every host's
  verdict for a component, `AppHandle::mount` records a mount with its
  conditions or refuses it with its rule (reported as `mount-refused`),
  `Ctx::mountable` and `Ctx::host_offer` declare a plugin's own, and
  the debug bridge's `mounts` collector shows them and answers
  `where_can` and `check`.

- The mount contract (ADR 0013) in `egui-pop-model` (`model::mount`):
  a component declares what it needs (`Mountable`: keyboard and claimed
  keys, pointer, workers, display, size, instances, view state, the
  application, a question, a session, popups), a host what it offers
  (`HostOffer`: size, focus policy and owned keys, what dismisses it,
  lifetime, window, keymap reach, projection, what it keeps and gives,
  display), and `check` matches them with eleven named rules: it fits,
  fits under named conditions, or does not fit with a reason by design,
  an egui-pop limit or an upstream limit, each written once (`CODES`).
  `mount::page::render` writes `docs/hosts.md` from the declarations.

- The context stack (ADR 0012, guide: docs/contexts.md): places
  (drill-downs, shown as a breadcrumb) and modes (global states, one
  per group, set or pushed, shown as chips) on one stack owned by the
  application's kernel. `egui_pop_model::context`: frames
  (`FrameSpec`, guards, transient frames), the state with its
  revision, the pure `apply` and `restore`, the `context` and `view`
  documents. `egui_pop_api::contexts`: the `Contexts` contract
  (`Host::contexts`), `LocalContexts` by default (the stack written
  inside each transition), `ContextsPlugin`; every transition is the
  `context.request` step, the owner publishes `context.changed`,
  `context.entered`, `context.left`, `context.refused`,
  `context.restored`, `context.held`, `context.released`. The
  projection keeps a layout, the focus and view values per place and
  mode (`view_value`, `scroll_area`), and sets the context keys
  `place`, `placeDepth`, `modePushed` and `mode.<group>`;
  `Ctx::frame` and `Ctx::frame_keybinding` (a frame's own keys). The
  breadcrumb, mode chips, a mode switch and a toggle; the commands
  `nav.back` (Alt+Left, Escape while a mode is pushed), `nav.up`
  (Alt+Shift+Up), `nav.enter`, `context.read`, `context.request`
  (`if_rev`, `dry_run`), `context.go`, `context.set_mode`,
  `context.hold`, `context.release`; the `contexts` collector; an
  undo made out of sight says where, with "Go there". Strings with
  their French. Gallery page: `contexts`.

- Context stack frame titles are translated like other declarations,
  under the key derived from the frame's id (`frame-<id>.title`,
  `egui_pop_core::strings::frame_title`): the breadcrumb, the mode
  chips and switches, the screen reader's "Now in" and the toast of
  frames not restored read the catalogue; the extractor lists them.
  The gallery's frames with their French.

- The current arrangement belongs to where the user is in the context
  stack: the last active mode declaring an arrangement (a mode may now
  declare one, `FrameSpec::arrangement`, shown while it is on), else
  the top place, else the root. Switching or saving in a place keeps
  the choice for that place (`settings/workbench.arrangement.frames`),
  and the next entry of the place starts from it; the root's stays in
  `settings/workbench.arrangement`, so existing settings files read the
  same. `arrangements::arranged_frame`, `by_frame` and `layout_of`.

- A plugin setting the context stack's own keys by hand (`place`,
  `placeDepth`, `modePushed`, `mode.<group>`, through
  `AppHandle::set_context`) is reported: a diagnostic the first time
  per key (`context-key-by-hand`) and the `contexts` collector's
  `warnings` (`ContextService::hand_writes`: the value, how many
  times, the command running and its plugin). `contexts::is_stack_key`.

- Two frames of the context stack that can be on together (a place and
  a mode, modes of different groups) binding the same keys are
  reported instead of the later one winning silently:
  `contexts::frame_clashes`, a diagnostic at start
  (`context-frame-key-clash`), the `contexts` collector, and the keymap
  check of `egui-pop-test` (`keymap_problems`), which names the frames.

- The context stack's `context` and `view` documents are kept beside
  the layout's document as the host names it, so a host with a layout
  per workspace has a stack per workspace (`contexts::documents`);
  `contexts::reload` reads them again when the host opens another
  workspace in the same window.

- A debounced document writer (`egui_pop_core::persist::Writer`,
  about a second after the last change, at most five): the settings,
  the user's keymap and the layout (through `layout.save`) are written
  while the application runs, not only at exit;
  `AppHandle::save_later`, `flush_documents`, `pending_documents` and
  `persist` for a plugin's own documents.

- Field states (`model::field::FieldState`, drawn by `core::field`): one
  model for every input, modified (against the saved or the default
  value, with "reset to default"), required, invalid with a message,
  disabled with a reason, read-only, pending. Each state has an edge
  colour from the new `field.*` tokens and a marker icon, never colour
  alone; assistive technologies get required, invalid, disabled with
  its reason, read-only and busy; agents read every field's state and
  disabled reason in the debug bridge's `fields` collector. Strings with
  their French. Guide: docs/inputs.md.

- Sliders and range sliders take a field state (`.state(..)`): the
  edge and markers on the bar; a read-only slider keeps the focus and
  refuses every change, a disabled one is greyed, skipped by Tab and
  says its reason on hover. Without a state they are unchanged.

- Tab order per focus scope (`core::tab`, `model::tab`): reading order
  (rows, then left to right) whatever the drawing order, explicit
  indices and groups, disabled fields skipped and read-only ones kept;
  Tab cycles inside a modal scope, F6 and Shift+F6 move between panel
  scopes, back to the stop focused there last.

- The decorated input (`core::input::Input`, for text, numbers, paths
  and search): a placeholder, leading and trailing icons, prefix,
  suffix and unit, a clear button reachable by Tab (one undo step when
  bound to a store), a reset arrow, attached buttons, split buttons
  (also on their own: `input::split_button`) and a dropdown of choices;
  a number field reads expressions as a slider's typed entry. The
  gallery's new "Inputs" page shows every decorator, every state and
  the Tab order (a form, two panels, a modal). The survey behind it is
  in docs/widgets.md.

- A theme editor (`api::theme_editor`, `ThemeEditorPlugin`, drawn by
  `theme_editor::show` in any `Ui`): the application's theme edited
  live, its tokens grouped by role (surfaces, text, accent, states,
  borders, shape and space, components, the palette), egui's colour
  picker and a value field taking a value or an alias, the contrast of
  every pair a token takes part in (AA, AAA, and 7:1 text in high
  contrast), starting from any built-in theme, undo and redo, export
  and import as a `.tokens.json` file that `$extends` its base. Each
  change runs the `theme.token` step (undo and redo too), a start or an
  import `theme.load`; agents read and set tokens through `theme.read`,
  `theme.set`, `theme.undo`, `theme.redo`, `theme.start`,
  `theme.export` and `theme.import`. Strings with their French. Guide:
  docs/theme-editor.md.

- Tips (`api::tips`, `TipsPlugin`): plugins register tips, shown as a
  tip of the day (`tip_of_the_day`: previous, next, "Don't show
  again", close) or as a hint where the application asks
  (`hint`: "Got it"). A dismissed tip is remembered in the settings
  (`tips.dismissed`, `tips.show` turns them off) through the
  `tips.dismiss` step; `tips.reset` shows them all again. Titles and
  texts are translated by keys derived from the tip's id. Guide:
  docs/tips.md.

- Theme drafts in `egui-pop-tokens` (`ThemeDraft`, `TokenEdit`): a base
  theme, the tokens changed over it and their history (undo, redo),
  values checked against the token's type and aliases against loops,
  exported as a token file stamped with the editor's version and
  imported back. `TokenFile::to_json` writes a token file out as DTCG
  JSON.

- The gallery's `theme-editor` and `tips` pages.

- `AppHandle::declared_panels`: every declared panel with the plugin
  that declared it (`Panels::owner`, `Panels::owned` in the model), so a
  host's layout or template check accepts the panels egui-pop's plugins
  declare, the jobs centre among them.

- A node graph editor (`viewport::graph`) over a graph the application
  keeps (`GraphModel`: nodes, typed ports coloured from tokens, wires,
  groups, parameters, kinds to add), drawn on egui's `Scene`: pan and
  zoom, a minimap sharing its state (`GraphMinimap`), nodes with a slot
  in the title bar and a collapsed state, groups framed or folded into
  stacks, bezier wires checked against the ports' types while they are
  drawn, a rubber band, moves snapped to a grid, delete and duplicate.
  The zoom picks the level: an overview of compact nodes, the ports, and
  a detail view where parameters are egui-pop sliders edited inline.
  Every edit comes back as a request (`Edit`) through an `on_edit` hook
  (allow, veto, redirect); the editor never changes the graph. A
  keyboard path goes through nodes and ports and connects them; nodes,
  ports, groups and stacks are AccessKit nodes with roles and values,
  and wires begun, made or refused are announced. New tokens `graph.*`
  and strings with their French. Guide: docs/node-graph.md.

- The node graph editor in an application (`imaging::show_graph`): each
  edit runs a step (`graph.connect`, `graph.disconnect`, `graph.move`,
  `graph.delete`, `graph.add`), the selection, the level and refused
  wires go on the journal, and agents read and edit a graph through the
  `graph.read`, `graph.edit`, `graph.select` and `graph.view` commands.

- The gallery's node graph page: fifty nodes from six sources to one
  output, with groups, masks and blends, the minimap, and a plugin
  refusing to delete the output.

- The viewport's tile intake off the interface thread, opt-in:
  `ViewportState::set_prepare_on_worker` converts each tile on the
  thread that delivers it (the display transform on the CPU path, the
  half-float texels on the GPU path), and
  `ViewportState::set_upload_budget` (`tiles::UploadBudget`, tiles or
  bytes a frame) uploads at most that much per frame, the visible
  area's tiles first; what is left waits for the next frames and is
  kept when the view moves. `ViewportState::upload_report` says what
  the last frame uploaded and what waits. See docs/threading.md.

- A prototype of tiles rendered on the GPU by the source:
  `TileSink::deliver_texture` (feature `wgpu`) hands the viewport a
  scene-referred texture the source's worker rendered on the GPU path's
  device; nothing is copied, the interface thread only binds it. The
  viewport crate's `gpu_tiles` example times the tile intakes (on the
  workers, on the interface thread, rendered on the GPU) on a real
  device, offscreen; docs/threading.md has the numbers.

- A photo library's widgets (`egui_pop::views::library`): a virtualised
  thumbnail grid and a filmstrip sharing its selection, over images the
  application lists (`LibraryItems`) and thumbnails it supplies
  asynchronously (`ThumbSource`, placeholders until they arrive), with
  keyboard navigation, the thumbnails' size by zoom, multi-selection
  (Shift, Ctrl, a rubber band), overlays (rating, colour labels, pick or
  reject flag, badges) and stacks collapsed or expanded; Lightroom's
  culling keys with auto-advance (`CullKeymap`); rating stars, colour
  label and flag toggles; a comparison of two to four images with zoom
  and pan synced and a "best" marker; tag chips and a tag input with
  completion; a search field with filter chips giving a structured
  `Filter`. Every change runs a step (`library.select`, `.rate`,
  `.label`, `.flag`, `.tag`, `.stack`, `.filter`) and agents have
  commands for them, declared by `LibraryPlugin`. Guide:
  docs/library.md; gallery page `library`.

- The image on a surface of its own on Wayland (`image_surface`, feature
  `wayland` of `egui-pop-viewport`, on by default): after
  `image_surface::install` (eframe's creation context, a transparent main
  window), the main window's viewports draw their image into a subsurface
  below the interface, tagged through `wp_color_management_v1` with the
  wanted encoding (BT.2020 with a 2.2 power, Display P3, PQ; KWin, sway,
  Weston), or presented in a colour space the driver declares where the
  driver holds the surface's colour itself (Display P3 on GNOME and
  Hyprland); the interface stays sRGB and is drawn over the image. The
  negotiation (`image_surface::negotiate`) is plain code tested with
  fake compositors; without the protocol, on X11 or another system the
  image stays sRGB and `display::Resolution::reason` says why
  (`Fallback::Unavailable`). The `viewport` collector reports it, with
  the compositor's preferred image description for the window; the
  `EGUI_POP_IMAGE_SURFACE` variable turns it `off` or `no-tag`. The
  Wayland side is a new crate, `egui-pop-wayland`. Guides:
  docs/viewport.md, docs/wayland-colour.md.

- The gallery's `--wide-gamut` option: a transparent window, image
  surfaces installed and BT.2020 with a 2.2 power wanted; the display
  page offers that wish and shows where the image goes and why, what the
  compositor announces and its preferred description.

- Profiling scopes (the `profiling` crate egui and wgpu already use) on
  the interface thread's heavy moments and on the locks a worker thread
  shares with it: the app's logic, settle and requests, the viewport's
  tile intake, uploads and GPU preparation, the terminal's painting,
  output and model lock, the editor's text area, highlighting and model
  lock. They compile to nothing unless a profiler backend is enabled
  (`profiling/profile-with-tracing`, `-with-puffin`...); the gallery's
  `threading` example measures them (`docs/threading.md`).
- Skeletons and empty states (`egui_pop_core::placeholder`): `Skeleton`
  stands in for content that loads, in its layout (a paragraph, list
  rows), with a shimmer that stops under reduced motion and in tests,
  its region busy for assistive technologies; `EmptyState` gives an
  icon, a title, a sentence and an action. New component tokens
  `skeleton.{fill, shimmer}`. Gallery page `placeholders`.

- The jobs centre (`egui_pop_api::jobs_centre`): every job as a panel
  (`Jobs`, closed until asked for) and as a popover from the status
  bar's jobs item, the same list in both: the estimated percentage as a
  bar (failed and skipped items stacked), "n of m", the step, the item,
  the time left, errors and refusals, Pause, Resume, Cancel, Retry and
  Dismiss, a batch's children folded under it, and the history. A
  chevron on each job opens its log console, collapsed by default and
  remembered per job everywhere. The console draws plain lines in the
  application layer; `egui-pop-editors`' `JobConsolesPlugin` makes it a
  pseudo-terminal (`Terminal` over a `Console` per job) through the new
  `JOB_LOG_VIEW` service, the layering keeping the editors above.
  `Toast::job` carries a job's progress and its Cancel or its first
  action, staying while the job runs. Translated in French. The
  gallery's jobs page shows the centre, its snapshots with a console
  open and with the popover.

- Busy state of command-bound controls: `busy::CommandButton` runs a
  command and, while the host has not answered, greys, shows a spinner
  in its icon's place after the delay (keeping its width and its name,
  AccessKit's `busy` flag set) and says why a failed run failed; menu
  items do the same. `AppHandle::running_since` (the motion clock's time
  a waiting run started). Status bar indicators show a delayed spinner
  while busy (`IndicatorState::busy`), their progress line on the
  `progress.*` tokens; `JobsPlugin` adds the jobs item (a ring with the
  overall estimate, how many jobs go on, how many failed). Translated in
  French. The gallery's host answers `gallery.slow.*` commands when the
  progress page says so.

- Progress widgets (`egui_pop_core::progress`): `ProgressBar`
  (determinate or indeterminate, a travelling segment that stands still
  as stripes under reduced motion; tones; stacked sections for failed
  and skipped items; a thin line; a caption), `Ring`, `Meter` (a value
  against thresholds, AccessKit role `Meter`) and `Spinner` (with a
  label; `delayed` waits `motion.spinner.delay` and stays
  `motion.spinner.min`). Each is a named AccessKit progress indicator,
  with a numeric value and its range when determinate and none when
  indeterminate. New component tokens `progress.{track, fill, height,
  line, ring}` with their contrast pair. Gallery page `progress`, its
  snapshots in two themes and under reduced motion.

- The motion clock (`egui_pop_core::motion`): spinners, travelling
  bars, shimmer and busy delays read it instead of the input's time; a
  test freezes and steps it (`freeze`, `set_clock`), reduced motion
  gives still frames (`phase`), and animations ask for their next frame
  without ever repainting at once (`animate`). `Busy`: nothing before
  `motion.spinner.delay` (300 ms), then shown at least
  `motion.spinner.min` (500 ms), counted from when the work started.
  New system tokens `motion.spinner.{delay, min, turn}`,
  `motion.progress.travel` and `motion.skeleton.shimmer`
  (`Tokens::motion`). The jobs model reads the same clock. Gallery
  page `motion`; the gallery's tests freeze it.

- Jobs: `JobsPlugin` (opt-in) folds the host's `job.*` events
  (`started`, `progress`, `item_failed`, `paused`, `resumed`,
  `cancelling`, `failed`, `finished`, `cancelled`, `log`) into the
  `egui_pop_model::jobs::Jobs` model behind the `JOBS` service, from the
  journal and never by polling. Every job carries an estimated overall
  percentage: declared steps and child jobs roll up weighted by their
  estimates, a job that cannot estimate is indeterminate until it can,
  and a hook on the new `jobs.estimate` step refines it. Time left from
  an injected clock (`egui_pop_model::clock`). Cancel, pause, resume and
  retry are commands the host runs (`job.cancel`...), or a runner the
  application gives; a job shows what it asked until the host answers.
  The `jobs` debug collector, and `egui_pop_test::jobs::FakeHost` to
  script jobs in tests. Gallery page `jobs`. Guide: `docs/progress.md`.

- `egui-pop-imaging`: the `cursor.resolve` step. `imaging::cursor`
  gives a viewport's `on_cursor` hook that asks the step each time the
  situation under the pointer changes; plugins give another cursor
  with a run-hook (or a redirect of `default`), a veto keeps the
  default.
- A cursors and loupe guide (`docs/cursors.md`): the cursor model, the
  tools' defaults, the `cursor.resolve` step, the brush outline,
  settings and accessibility, the loupe; its survey (winit's custom
  cursors, eframe 0.36, egui's cursor icons, GIMP, Krita and darktable,
  crates.io) and why the cursors and the loupe are egui-pop's own.
- Gallery: a Cursors and loupe page (the tool cursors, a viewport whose
  tool, brush, loupe and cursor settings are picked in the playground;
  the page's plugin shows a not-allowed cursor for the brushes outside
  the image through `cursor.resolve`).
- `egui-pop-imaging`: the `cursor.resolve` step. `imaging::cursor`
  gives a viewport's `on_cursor` hook that asks the step each time the
  situation under the pointer changes; plugins give another cursor
  with a run-hook (or a redirect of `default`), a veto keeps the
  default.
- Cursors over the viewport (`viewport::cursor`): `Viewport::tool`
  picks a tool (pan, zoom, picker, crosshair, move, rotate, brush,
  eraser, mask, disabled, or one of the application's) and the viewport
  shows its cursor, resolved again when the keys held, a drag or a
  handle under the pointer change it (Alt zooms out, a hand closes
  while dragging); `Viewport::on_cursor` gives another. Thirteen tool
  cursors drawn as bitmaps at the cursor size and the window's scale,
  in the theme's colours (`cursor.fill`, `cursor.outline`), handed to
  the system through egui's custom cursor image with a system cursor
  as the fallback; an application's bitmaps by name, at several sizes,
  with a dark variant and frames (still when motion is reduced); a
  brush outline sized in image pixels, with its hardness ring, the
  system cursor hidden, a crosshair when too small. `CursorSettings`
  turns painted cursors off and sets the size, which follows
  `XCURSOR_SIZE` by default.
- A loupe in the viewport (`viewport::loupe`): the displayed pixels
  under the pointer at 4 to 16 points each, with a grid, a marker on
  the centre pixel and a readout (RGB and Lab as displayed, or the
  source's values), beside the pointer and flipped at the edges. It
  draws the viewport's own tiles again: a second paint callback on the
  GPU path, with no read back, and the same egui textures on the CPU
  path. On from `ViewportState::loupe_mut` or a key
  (`Signal::Loupe`); tokens `loupe.*`.
- An image tools guide (`docs/image-tools.md`): the histogram, the curve
  editor and the targeted adjustment, the colour wheels, the zoom
  control and the navigator, their hooks and steps, accessibility and
  tokens; the widget survey records what was checked (egui_plot,
  egui's colour picker, colour, curve and minimap crates) and why the
  tools are egui-pop's own.
- Gallery: a Curves and wheels page (a tone curve over a histogram,
  with the targeted adjustment on a grey ramp, the lift, gamma and gain
  wheels and a picker; the page's plugin caps the gain's chroma through
  `wheel.change`) and a Zoom and navigator page (a viewport, its zoom
  control and its navigator on one state; the page's plugin keeps the
  zoom at 400 % at most through `zoom.change`). The Image widgets
  page's histogram shows its clipping and its drag adjusts an exposure.
- `egui-pop-imaging` (the facade's `imaging` feature,
  `egui_pop::imaging`): the image tools' changes as steps of an
  application. `histogram`, `curve`, `wheel` and `zoom` give a tool's
  hook that runs each finished change as `histogram.drag`,
  `curve.change`, `wheel.change` or `zoom.change`, where plugins veto,
  redirect, replace or follow it; `ImagingPlugin` declares them.
- A zoom control and a navigator (`viewport::navigator`), sharing a
  viewport's state: `ZoomControl` steps the zoom ladder, fits and shows
  100 %; `Navigator` shows the whole image (the application's proxy)
  with a frame around the part in view, which a drag pans, a press
  elsewhere centres, the wheel zooms and a double click fits, with keys
  when focused. Their changes go through their hook, then the
  viewport's `before_view`, and come out as the viewport's signals.
- Colour wheels (`viewport::wheel::ColorWheel`): `offset` for the lift,
  gamma and gain wheels of colour grading (neutral at the centre,
  relative drags, a signed luminance) and `picker` for hue and
  saturation (a press picks, a luminance from 0 to 1), each with a
  luminance slider from egui-pop's slider family. The value
  (`WheelValue`: hue, chroma, luminance) is the application's; every
  change, of the puck or of the luminance, goes through the wheel's
  hook. Keys move the puck, a double click resets; the disc is an
  AccessKit slider on the chroma.
- Palettes (`egui_pop_api::palettes`): toolboxes and palettes floating
  over the workbench, never modal. A panel declared `palette()` opens
  floating; dragged by the movable dialogs' header band, clamped inside
  the workbench and snapping to its edges and to the other palettes
  (the `palette.magnet` token, from the new `size.magnet`), it docks
  when dropped on a side bar or the bottom panel, with the drop hint,
  and floats again from its tab menu (Float). Its band has Pin, Roll up
  and Close. It takes the keyboard only when clicked into, and Escape
  gives it back. `palettes.toggle` (Tab, while some panel floats and no
  widget has the keyboard) hides and shows the unpinned palettes;
  `palettes.reset` puts them back; `set_stroke` fades them during a
  stroke with `palettes.fade_on_stroke`; `palettes.idle_opacity` makes
  them translucent away from the pointer. Steps `palette.open`,
  `palette.float`, `palette.dock`, `palette.move`, `palette.roll` and
  `palette.pin`, each published once done (`palette.moved`...); the
  workbench's `Change` gains the matching variants. Tokens
  `palette.*`.

- Floating panels in the layout: `PanelSpec::palette()` declares a
  panel that floats over the interface when it opens (its area is where
  it docks), `floatable(true)` lets any panel float. `Layout::floating`
  keeps each floating panel's place, rolled-up and pinned state
  (`Floating`), saved with the layout and repaired with it (a panel
  that may no longer float docks back); `Layout::float`,
  `floating_of`, `floating_mut`.

- Movable dialogs: `DialogSpec::movable(true)`, or the `dialogs.movable`
  setting for every dialog, gives a dialog a header band (its own tone,
  a separator, the move cursor, the ✕ when closable) to drag it by,
  kept inside the window and again when the window is resized; a
  double click on the band centres it again. The `dialogs.move` command
  (Alt+F7) moves it with the arrow keys (Shift for bigger steps), Enter
  keeping the place and Escape putting it back. A dialog comes up
  centred unless `remember_position(key)` keeps its place, in the
  host's store under `ui/dialogs/<key>`. `DialogSpec::backdrop` takes
  `Backdrop::Dim` (the default, from the `dialog.backdrop` token,
  fading while the dialog is dragged) or `Backdrop::Clear` (modal still,
  the interface untouched, for a dialog previewing on the image); a
  click on the backdrop never closes a dialog. The `dialog.move` step
  (veto or redirect a drop, a key move or a return to the centre) and
  the `dialog.moved` event; `Dialogs::offset`; the bridge's `dialogs`
  collector shows `movable`, `backdrop`, `offset` and `moving`.

- Modal overlays can be moved and keep their backdrop to a token:
  `OverlaySpec::offset` places a modal away from the window's centre,
  `OverlaySpec::dim` sets how much of the backdrop it shows (0: none,
  the interface still blocked), `overlay::rect` says where an overlay
  was drawn, and `OverlayStack::update` changes an open overlay's
  declaration in place (its Escape rule). New tokens: the system
  `opacity.scrim` (a number, egui's own backdrop by default) and the
  components `dialog.backdrop`, `dialog.header` and
  `dialog.header-text` (with its contrast pair).

- A curve editor (`viewport::curve::CurveEditor`): points added on the
  curve, dragged between their neighbours, deleted by a double or right
  click, and the whole curve reset by a double click elsewhere; the
  spline is the application's (`Spline`, with `MonotoneCubic` and
  `Linear` supplied); a histogram behind; the keys (next and previous
  point, arrows, Insert, Delete, R, remappable as `CurveKeys`); and the
  targeted adjustment, where the value picked under the pointer in the
  image selects or adds the point the application's drag then moves.
  Every change goes through its hook; it is an AccessKit slider on the
  selected point's output.
- Histogram: clipping markers (`Histogram::clipping`, lit in a bottom
  corner when shadows or highlights are clipped, and said to screen
  readers) and a drag handed back to the application
  (`Histogram::draggable`, `on_change`, `show` returning the changes):
  the histogram becomes an AccessKit slider whose drag, arrows and
  increment and decrement actions move a value the application owns,
  such as the exposure. `viewport::change` holds what the image tools
  share: `Change`, the `Cause`, the hook's `Verdict`, and `StepValue`,
  a value's form in a step.
- Component tokens for the image tools: `histogram.clip-shadows` and
  `histogram.clip-highlights` (the clipping markers), `curve.*` (the
  curve editor: background, grid, identity, line, point, selected point,
  pick), `wheel.*` (colour wheels: ring, puck, puck outline) and
  `navigator.*` (background, frame, veil). The curve and its points are
  contrast-checked against the editor's background.
- A sliders guide (`docs/sliders.md`): the gestures, typed expressions,
  the variants, hooks and the `slider.change` step, accessibility; the
  widget survey records why the family is egui-pop's own.

- The gallery's sliders page: the compact row (soft and hard range,
  signed values, a quad toggle and a picker), a logarithmic bar, hue and
  temperature tracks, range sliders, and the `slider.change` step, which
  the page's plugin hooks to snap one slider to halves.

- The `slider.change` step (`egui_pop_api::sliders`): a slider's
  finished change (a drag's release, a key, a wheel notch, a typed
  value, a reset) runs through the application when the slider's hook is
  `sliders::hook(app, name)`. A before-hook vetoes it or redirects it
  (snap, clamp), a run-hook gives the value, and the journal gets
  `slider.change`; a drag's frames are not steps.

- The slider family, after darktable's bauhaus sliders
  (`egui_pop_core::slider`):
  - typed entries take an expression (`x * 2`, `(1 + 2) / 4`, `^`,
    `x` the current value) with either decimal separator and grouped
    thousands (`slider::expr::eval`);
  - the value text is written in the interface's language
    (`strings::number`), with an optional sign (`signed`: `+1.50 EV`);
  - a quad button at the bar's end: `quad(icon, label)` (a picker, its
    click in `SliderOutput::quad_clicked`) or `quad_toggle(icon, label,
    &mut on)`;
  - `logarithmic()` bars, gradient tracks (`gradient(Gradient::hue())`,
    `Gradient::temperature(from, to)`, any `Gradient::new`), and
    `RangeSlider`, two thumbs on one bar that never cross, each its own
    focusable, named AccessKit slider ("ISO, minimum");
  - `on_change` sees every change before it is written (thumb, from, to,
    cause, whether the gesture is done) and answers go, veto or
    redirect; `show(ui)` returns the changes written in the frame;
  - Page Up and Page Down take coarse steps; the AccessKit node carries
    the range, the step, the value text and the increment, decrement and
    set-value actions.

- Numbers in the interface's language for widgets: `Strings::number`
  (a provider writes a value with a fixed number of decimals, its
  thousands grouped) and `strings::number(ctx, value, decimals)`, which
  falls back to Rust's formatting. The i18n plugin's provider writes
  them with the locale's separators (`1 234,50` in French).

- `Icon::Picker`, an eyedropper (Phosphor's, or painted as a tube, a
  collar and a bulb): a slider's colour picker needs it.

- A close button on dialogs, off by default (Cancel and Escape are the
  way out): `DialogSpec::new(dialog).closable(true)`, or the
  `dialogs.closable` setting for every dialog, puts a ✕ at the right end
  of the title row, with no header band. It is Escape: the same cancel
  through `dialog.answer` and its hooks, refused when Escape is. Named
  "Close" (translated), a target of at least 24 points, never focused
  when the dialog opens. `Dialogs::open` takes a `DialogSpec`, which
  every dialog converts into.

- Text and code editors, a new crate `egui-pop-editors` (L4, feature
  `editors` of the facade): `TextSurface` and `CodeEditor` over a shared
  `EditorState` (a line buffer, the selection, the editor's own
  history, marks, folds, search), virtualised (100 000 lines cost a
  screenful), text inputs for the focus rules (Escape leaves), their
  shortcuts commands bound on the `editor` surface. Search and replace
  (case, whole word, regular expressions), go to line. The code editor
  adds line numbers, a gutter of diagnostics, breakpoints and diff
  marks the application pushes, the cursor's line, matching brackets,
  indentation guides, folding by indentation, and highlighting behind
  the `Highlighter` trait: syntect by default (feature `syntect`),
  tree-sitter behind `editors-tree-sitter`. Code assist through
  `AssistProvider` (completion, hover, signature help, code actions, go
  to definition, inline suggestions; asynchronous, with request ids and
  cancellation), the completion list, the hover and signature cards
  and ghost text drawn from the theme; `WordCompletion` by default.
  Steps `edit.change`, `edit.save`, `code.diagnostics`,
  `code.insert_completion` and `code.accept_suggestion`, journal events
  `code.cursor_moved`, `code.selection_changed`,
  `code.completion_requested` and `code.completion_accepted`,
  collectors `edit_changes`, `edit_saves` and `code_diagnostics`, and
  commands an agent reads and writes the buffer with (`editor.read`,
  `editor.write`, ...). Translated in French. Guide: `docs/editors.md`.

- A terminal in `egui-pop-editors`: `Terminal` draws a `TerminalState`
  (vt100's emulator: ANSI colours from the theme's `terminal.*` tokens,
  the 256-colour cube and RGB, bold, dim, italics, underline, inverse,
  the cursor) fed by a `TerminalSource` the application picks: a
  program in a pseudo-terminal (`PtySource`, portable-pty, ConPTY on
  Windows; feature `pty`, `editors-pty` on the facade) or a read-only
  `Console` it writes logs and agent output to. Scrollback (wheel,
  Shift+Page Up and Down), selection and copy, links (Ctrl+click), the
  program told its size. While focused every key goes to the program,
  Escape and Tab included; Shift+Escape leaves, Ctrl+Shift chords stay
  the application's. Steps `terminal.spawn`, `terminal.input` and
  `terminal.exit` (veto, redirect, replace), collectors
  `terminal_sessions` and `terminal_io`, and commands for agents
  (`terminal.read`, `terminal.send`, `terminal.clear`,
  `terminal.copy`, `terminal.close`, `terminal.restart`) from
  `TerminalPlugin`. Translated in French.

- Theme tokens for the terminal: `terminal.*` (background, text, bold
  text, cursor, selection, links) and the 16 ANSI colours by number
  (`terminal.ansi.0` to `terminal.ansi.15`), each an alias of a system
  token, with their contrast pairs.

- Theme tokens for editors: `editor.*` (background, gutter, line
  numbers, the cursor's line, selection, cursor, guides, brackets,
  search matches, folds, breakpoints, diagnostics, diff) and `syntax.*`
  (one per kind of code), each an alias of a system token, with their
  contrast pairs.

- Gallery: a Terminal page (a coloured build log on a console source,
  an echoing demo program whose input a redirect upper-cases and whose
  close a veto refuses, and on the desktop a shell in a
  pseudo-terminal, on demand).

- Gallery: Text editor and Code editor pages (a veto on the title line;
  diagnostics, breakpoints, diff marks, 100 000 lines on demand, and a
  demo assist provider answering from a thread).

- Tree drops refused by the source (`TreeSource::can_drop`, allowing
  everything by default) and at the call site (`TreeView::can_drop`),
  besides `tree.drop`'s hooks: asked while dragging, where a refused
  target is marked in the danger colour under a "not allowed" pointer,
  and by `tree.drop`'s default, whose refusal comes back as
  `Signal::Vetoed` with the reason. The gallery's tree page refuses
  drops into its offline drive and moves of locked nodes.

- `TreeState::set_selection` queues the nodes the tree has not loaded
  yet: the selection takes each as its branch loads, then brings the
  cursor's row into view; the user selecting drops what is queued, and
  `TreeState::pending_selection` tells what still waits. Before, such
  nodes left the selection at the next edit. The gallery's tree page
  selects a photo before its folder loads.

- A tree row's context menu, for the row right-clicked whatever is
  selected: `TreeView::context_menu(app, menu)` opens a declared menu
  whose commands get `{"tree", "key"}` merged into their arguments,
  `TreeView::context_ui` one the application draws, given the node.
  The new `tree.context` step runs first (a veto keeps the menu
  closed), and `Signal::Context` names the node. The gallery's tree
  page hides, locks or renames a row from its menu.

- A tree node's plain name apart from its label (`Node::with_name`,
  `Node::name`), for labels with decorations: a rename starts from the
  name, type-ahead searches names, and `tree.rename` and
  `Signal::Rename` carry names. The gallery's tree page decorates its
  documents with their size.

- Tree rows carry an icon and widgets of the application's:
  `TreeView::icon` gives each node's icon (`icon::Source`), drawn
  between the triangle and the label; `TreeView::row_widgets` adds
  widgets at the row's right end (a visibility toggle, a lock) that act
  on their row without selecting it, the label cut before them.
  `TreeView` now names the key's type (`TreeView<'a, K>`). The
  gallery's tree page shows an eye and a lock on every row.

- Icons: `Icon::Lock` and `Icon::Unlock` (a padlock closed and open),
  from the Phosphor font or painted.

- Viewport overlays, for editing masks: a style per overlay
  (`overlay::Style`: `Emphasis::Selected` or `Faint`, a dashed line;
  `Overlay::selected`, `faint`, `dashed`), an ellipse shape
  (`Shape::Ellipse`, its radii and rotation on handles), handles of an
  overlay's own (`Overlay::handles`) with a Bézier control kind
  (`HandleKind::Control`), a click on a handle (`Signal::HandleClick`)
  and on an outline away from the handles (`Signal::EdgeClick`, with
  `overlay::hit_edge`'s segment and the nearest point), and the
  `under_overlays` paint hook between the image and the overlays
  (`after_paint` stays above the handles). The gallery's viewport page
  shows a dashed ellipse and selects the shape touched.

- The bottom panel's alignment, as VS Code's: the
  `workbench.panel_alignment` setting (`justify`, the whole width, by
  default; `center`, `start`, `end`), `workbench::PanelAlignment`, and
  `AppBuilder::panel_alignment` for another default. The gallery's
  workbench page sets it. Translated in French.

- The layout's document comes from the host: `Host::layout_document`
  (`layout` by default, a workspace's own such as
  `workspaces/photos/layout`, or `None` when the host keeps the layout
  itself; `LocalHost::with_layout_document`). `App::load_layout` loads
  it again (switching workspaces), `App::save_layout` saves it; both run
  the new `layout.load` and `layout.save` steps (`{ "document" }`), which
  a plugin may redirect, veto or replace. `Persist` makes the folders of
  a document name holding `/`.

- `AppBuilder::name` gives the application's name apart from its main
  window's title (`AppHandle::name`): a detached panel's window is titled
  `{ $panel } — { $application }` with it, no longer with the whole main
  title (which may name a document). `run_native` takes its `app_name`
  when none is given, and `FramePlugin` shows it when it has no name of
  its own.

- The workbench's drop hint is published: `AppHandle::drop_hint` (the
  dragged panel, the area, the rect, the refusal), `overlay_rects`
  (`OverlayKind::DropHint`, named `drop:<panel>:<area>`), and a new
  `workbench` collector on the debug bridge (the layout, each area's
  rect, the focused panel, the dragged tab, the drop hint).

- The start of the window's own title bar is a zone,
  `zones::CAPTION_START`, declared by `FramePlugin`: its default block
  `frame::BLOCK_MENU` (`egui_pop.frame.menu`) is the system menu button
  and the application's name. An application puts its logo there with
  `Block::replace(BLOCK_MENU, …)` and keeps the menu with
  `frame::menu_button`, while the bar (`frame::BLOCK_TITLE`) still
  follows the `window.frame` setting. The gallery shows its logo there.

- Choosing files (`egui_pop_api::files`, `FilesPlugin` in
  `DefaultPlugins`): `Files::choose` returns a `Pending` and never holds
  a frame. The system's chooser (feature `native-dialogs` of the facade,
  through `rfd`; the xdg desktop portal on Linux) is made on the
  interface thread and awaited on its own; without it, without a session
  bus, or with the `files.native` setting off, an in-app picker answers:
  keyboard navigation, a typed path with `Tab` completion, the choice
  dialog's fuzzy filter, the request's filters, hidden files, recent
  places and bookmarks kept in the host store. Steps `file.choose` (a
  run-hook replaces the chooser) and `file.chosen` (veto or redirect);
  the `files` collector shows and answers choices. `FilePicker` works on
  its own in any `Ui`. A form's path field browses through it. The
  gallery's `files` page opens each kind of choice. Guide: docs/files.md.

- Windows hit testing for the window's own frame: `egui-pop-win32` (no
  egui dependency, the one crate allowed `unsafe`) subclasses a window
  and answers `WM_NCHITTEST` from the frame's hit regions; `FramePlugin`
  installs it on the main window when the application draws the frame
  (step `frame.hit_test`), so the maximize button shows Snap Layouts and
  the caption moves the window with Aero Snap, while button clicks and a
  double or right click on the caption still run the `frame.*` steps.
  `frame::set_native_window` for applications starting eframe
  themselves; the `frame` collector shows the layer's state. Guide:
  docs/workbench.md.

- Wide gamut and HDR in the viewport's display stage: Display P3 and
  BT.2020 primaries (matrices from their chromaticities,
  `Primaries::conversion`), the extended sRGB transfer, SMPTE ST 2084
  (PQ) and BT.2100 HLG, on the CPU (`Stage::encode`,
  `DisplayTransform::apply_f32`) and in the GPU shader; a `Linear`
  transform for scene pixels in other primaries. An application wants a
  target per window (`display::want`); the viewport draws for what the
  surface carries (`display::resolve`, `ViewportState::display_resolution`)
  and says why when that is less (`Fallback`), and the `before_display`
  hook may veto or redirect it. `DisplayTarget::is_supported` and
  `effective` now say whether a surface could be configured that way and
  declared so. `gpu::install` records what eframe configured;
  `gpu::install_for_surface` and `gpu::choose_surface` are for a host
  configuring its own surface (formats and colour spaces from wgpu). The
  gallery's `display` page shows it. Guide: docs/viewport.md.

- Data views (`egui-pop-views`, feature `views` of the facade,
  `egui_pop::views`), virtualised, each taking the keyboard focus as a
  whole (arrows, Page Up/Down, Home/End, Space, Ctrl+A, type-ahead),
  with a selection by key (single or multiple) that survives the rows
  changing. `TreeView` shows a tree the application implements
  (`TreeSource`): branches load on demand, from any thread, with a
  loading row and a retry on failure; a `TreeHandle` inserts, removes,
  moves, renames or reloads nodes at any time, keeping the selection
  and the expansion; drag and drop before, after or inside a node;
  rename in place (F2); 100 000 nodes cost a screenful. `ListView`
  shows rows the application draws. `DataTable` wraps `egui_table`
  (sticky header, resizable columns) with sorting from the header,
  the sort and the widths kept in the value store (`table::declare`),
  cells drawn by the application. Every moment is a step declared by
  `ViewsPlugin` (`tree.load`, `tree.expand`, `tree.select`,
  `tree.drop`, `tree.rename`, `tree.activate`, `list.select`,
  `table.select`, `table.sort`, `table.resize`) and a signal in the
  view's output. Their strings are in egui-pop's catalogues.
- Gallery: a Tree page (a simulated drive answered from a thread,
  edits while branches are open, a veto on drops into one folder, a
  branch of 100 000 files) and a Lists and tables page (10 000 photos
  sorted and resized through the value store, stars drawn by the page,
  a veto on one sort, a list of keywords).
- Guides for the tree (docs/tree.md) and for lists and tables
  (docs/table.md), their code run as doctests; the widgets survey
  records the decisions: the tree is egui-pop's own, the table wraps
  egui_table, egui_extras' `TableBuilder` is not used.
- Translations (`egui-pop-i18n`, feature `i18n` of the facade,
  `egui_pop::i18n`): `I18nPlugin` loads Fluent catalogues per locale
  (egui-pop's own, the application's, an override directory read at
  start-up), negotiates a fallback chain (the locale, its parents, a
  regional catalogue of its language, English, then the code's English,
  then the key), and installs the interface's strings provider. The
  `appearance.language` setting (`system` or a locale, each shown by its
  own name) switches the language at run time and publishes
  `locale.changed`; lookups are the `i18n.resolve` step, which `ShowKeys`
  replaces to show keys (`developer.show_keys`); the `i18n` collector
  lists the keys missing per locale. `t`, `text` and `tr!` look text up;
  numbers, dates (`DATETIME`) and plurals follow the locale. For tools,
  `extract` finds the keys of Rust sources and of a built application's
  declarations and writes or updates the English catalogue, and `check`
  reports coverage, missing, orphan and changed keys per locale. Guide:
  docs/i18n.md.
- egui-pop's own catalogues (`egui-pop-i18n/locales`): the English one
  generated from the interface's strings and the declarations of every
  egui-pop plugin (a test keeps it current), and a complete French one.
  They cover the platform services too: their settings, commands,
  plugin titles and the crash report's toast
  (`egui_pop_platform::strings`).
- Gallery: a Translations page (the language setting, egui-pop's strings
  and declared titles following it, plurals, numbers and dates, keys
  shown instead of text, the keys missing) and a `--lang` option
  (English by default, so pictures do not depend on the machine).
- Gallery: a Platform services page (a second launch's link showing a
  page, notifications with an action, the tray's declared menu, the
  global shortcut Ctrl+Alt+G, the log's tail, a crash in a past session
  offered, the focus mode), on a simulated desktop unless `--platform`
  is given; with it, the gallery is a single instance answering
  `gallery://page/<name>` links and its window's app id is
  `org.egui_pop.Gallery`.
- Gallery: a `--size <W>x<H>` option, the window's inner size in points
  (1100x720 by default; `GALLERY_SIZE` through wbox's `app.sh`).
- `On::Pass` (`Lifecycle::Pass`): a handler run at every pass of the
  application's logic, also while the window is hidden or minimized
  when something asked for a repaint, so what a background thread hands
  over (a second launch, a tray click) is taken without a frame.
- Key bindings in the system scope (`BindOptions::system()`,
  `KeyScope::System`, `system` in keymap files): global shortcuts that
  also run their command while the application is not focused, once a
  plugin registers them with the desktop (`Keymap::system_bindings`,
  `AppHandle::system_bindings`). Inside the window they fire as global
  bindings do. The `system_keys` module's `SYSTEM_KEYS` service says
  whether the desktop takes global shortcuts and how each registration
  went; the shortcuts editor shows it next to each command, including
  when nothing registers them.
- Platform services (`egui-pop-platform`, feature `platform` of the
  facade, `egui_pop::platform`; one feature and one opt-in plugin per
  service). A single instance and deep links: `instance::single`, at the
  top of `main`, makes the first launch listen on a local socket and a
  later one hand over its arguments, working directory and activation
  token, then exit. `InstancePlugin` turns them into the
  `instance.second_launch` step (the window comes to the front, links
  in the plugin's schemes run `deeplink.open`) and `deeplink.open`
  (runs the plugin's links command with `{ "url" }`), also for the
  first launch's own links. `dirs` gives the state, log and crash
  directories of each platform. Guide: docs/instance.md.
- Notifications (`platform::notify`, feature `platform-notify`):
  `NotifyPlugin` shows a `Notification` (title, body, level, actions
  running commands, a command for a click on its body) on the desktop
  through notify-rust, or as a toast when the `notifications.desktop`
  setting says so (`always`, `unfocused`, `never`), when the desktop has
  no notification server, or when showing it fails (`notify.failed`).
  Steps `notify.show` (the result says where it went) and
  `notify.action` (runs the action's command; the toast's button goes
  through it too). `notify::show` from the interface thread,
  `Notifier::post` from any thread; `Simulated` records them for tests.
  `Desktop::app_id` names the application to each desktop (the
  `desktop-entry` hint, the AppUserModelID, the bundle identifier).
  Guide: docs/notifications.md.
- A tray icon (`platform::tray`, feature `platform-tray`): `TrayPlugin`
  shows an icon through tray-icon (StatusNotifierItem through ksni on
  Linux, without GTK; Windows; macOS) whose menu is the declared menu
  `MENU_TRAY`, kept current at each pass (titles, ticks, greying,
  submenus, lists); a pick runs the command, a click runs the
  `tray.activate` step (by default the window comes to the front).
  `Simulated` records the menu and clicks for tests. Guide:
  docs/tray.md.
- Global shortcuts (`platform::keys`, feature `platform-keys`):
  `SystemKeysPlugin` registers the bindings of the system scope with the
  desktop at start and after each change (a rebinding included), through
  global-hotkey on Windows, macOS and X11 and the XDG GlobalShortcuts
  portal on Wayland, and fills the `SYSTEM_KEYS` service the shortcuts
  editor shows (registered, waiting, refused and why, or only in the
  window and why). A press runs the `keys.system` step, whose default
  runs the command. A sequence of chords is refused and said so.
  Guide: docs/global-shortcuts.md.
- Logs (`platform::logs`, feature `platform-logs`): `LogsPlugin` writes
  the `log` facade to `<log dir>/<name>.log` (the platform's log
  directory), rotated by size into numbered files, keeps a tail in
  memory, and declares the `developer.log_level` setting, the
  `logs.reveal` command and the `logs` debug collector; `Logs::write`
  feeds lines from another logger. Guide: docs/logs.md.
- Crash reports (`platform::crash`, feature `platform-crash`):
  `CrashPlugin` marks the running session and installs a chained panic
  hook writing the version, OS, thread, message, location, backtrace,
  last log lines and journal tail; a clean exit leaves nothing. On the
  next start a session that is gone becomes a report (its panics, or
  that it ended without closing) offered through the `crash.report`
  step: a before-hook adds data, an after-hook may send it, the default
  writes it and offers it in a toast. Nothing is sent anywhere.
  `crash.reveal`, `crash.dismiss`, the `CRASHES` service.
- The focus mode read in-process (`platform::focus`, feature
  `platform-focus`): `focus::read` asks GNOME through the Settings
  portal, reads KDE's `kwinrc` as a file and Windows' active window
  tracking bit through the registry API, instead of running `gsettings`,
  `kreadconfig` or `reg`; `FocusModePlugin` reads it again from a thread
  each time the window gets the focus back. Guide: docs/focus-mode.md.
- A packaging guide (docs/packaging.md): the desktop file, AppStream,
  icons and Flatpak's permissions on Linux, the manifest, icon,
  installers, AppUserModelID, URL protocol and code signing on Windows,
  the bundle and notarisation on macOS, and what each platform service
  needs from the package.
- An extension template (`templates/extension`): a minimal third-party
  crate with a plugin, a component drawn from component tokens with
  system tokens as fallbacks, its strings in English and French, a
  gallery story, a step, a command for agents and headless kittest
  tests. A workspace member, so every commit builds it; start from it
  with `cargo generate --git https://github.com/quazardous/egui-pop
  templates/extension`.
- A registry of extensions (docs/extensions.md): official, community
  and featured tiers with a promotion path, the entry format, how to get
  listed and the checks an entry passes (licence, versions, plugin
  rules, token contract, accessibility, strings), and the applications
  built with egui-pop.
- Governance (GOVERNANCE.md): who decides, decisions recorded as ADRs
  with a request for comments for the extension contract and
  `egui-pop-api`, what counts as breaking for an extension (the host
  contract, tokens, steps, commands, strings, the debug bridge), and
  deprecation windows of one minor (one egui cycle). CONTRIBUTING.md has
  a section for extension authors; docs/upstream.md says how a limit of
  egui is handled, from the workaround to its removal.

### Changed

- Removing every key of a command needs no placeholder key: a removal
  (`"-id"`) has empty keys; the keymap document is version 2 and older
  ones migrate.
- The README is short: a goal, a quickstart, four snippets, a gallery of
  screenshots. The rest moved to guides in `docs/` (getting started,
  themes, plugins and steps, the viewport, debugging, the gallery), listed
  in `docs/README.md`; their Rust blocks are doctests in `consumer-smoke`.
- A toast's text wraps in the width its close button and action leave,
  no longer running under them (gallery: a long warning in English and
  a long error in French).
- `Choose::options` holds `ChooseOption`s, no longer strings, and a
  choice's command gets the option's value (`value`) besides `choice`
  and `label`.
- A host's journal is its own business: `Host::journal` and
  `journal_mut` are optional (`Option`, `None` by default), and
  `publish`, `since` and the new `last_seq` answer `None` when the host
  keeps no journal, egui-pop then keeping one in memory as `LocalHost`
  does. A host journaling on its own bus answers them from it, and
  `AppHandle::last_event` reads the host's last sequence number instead
  of an empty journal.
- The application template's manifest is `template/Cargo.toml.liquid`
  (cargo-generate renders it to `Cargo.toml`): a workspace depending on
  egui-pop by git no longer reads a package named `{{project-name}}` and
  says "invalid character `{` in package name" on every cargo run. A
  test keeps placeholders out of the repository's manifests.
- The shell's side bar and inspector are resizable workbench areas; a
  panel's area is its default one, not where it must stay.
- Control heights and icon sizes are multiples of 4 points, so they
  are whole pixels at every quarter scale: controls 24 (compact 20),
  icons 16, 20 and 24 (compact 12, 16 and 20); a token test keeps it.
- Edit > Undo and Redo are now `edit.undo` and `edit.redo` and undo the
  application's history through its host, no longer the interface's
  store directly. The settings window has its own Undo and Redo buttons
  for the settings, running the store's `value.undo` and `value.redo`,
  now hidden from the palette.
- A broken token is reported once by the resolver, not again for each
  token aliasing it.
- `zones::SHELL` holds the new `TITLE` zone, drawn above the menu bar
  when it has blocks.
- The slider follows the shared interaction grammar: Ctrl (Cmd) is
  finer and Shift coarser for drags, arrows and the wheel alike; the
  wheel scrolls the panel and steps a slider only when it has the focus
  or Alt is held over it; Escape during a drag puts the value back with
  no undo step (`Store::cancel`, `binding::cancel_gesture`). The keys
  are data (`slider::Gestures`, `set_gestures`) a profile may remap.
- `App::run` and `App::run_in` return a `host::Reply` (`Reply::now()`
  for a result that is already there), as commands may answer later.
- The palette is no longer built into `App`: add `DefaultPlugins` (or
  `PalettePlugin`) to keep it; `AppHandle::palette_open` became
  `palette::is_open(app)`, and `CMD_PALETTE` moved to `palette`
  (re-exported from `app`).
- `egui_pop_core::icon`: the former `Icon` (a glyph, an image or a
  painted shape) is now `Source`, its size `Role` is now `Size`, and the
  `Shape` enum is folded into the new `Icon` roles.
- The gallery's combo boxes, text fields and sliders are labelled for
  screen readers.
- `theme` moved to `egui-pop-core`; `egui-pop` is now the facade and
  re-exports it at the same path, with `model` and `core`.

- The repository is a Cargo workspace; the `egui-pop` crate moved to
  `crates/egui-pop`.

- The input fields' tokens are the kit's `field` component: `field.rest.fill`,
  `field.rest.text`, `field.rest.border-color`, `field.hover.border-color`,
  and its tones for the states every field shows (`muted`: read-only fill
  and placeholder; `accent`: modified; `warning`: required; `danger`:
  invalid; `info`: pending). The flat names (`field.background`...) still
  work, each reported.
- The `dialog.header`, `dialog.header-text`, `palette.header` and
  `palette.header-text` tokens are renamed into the kit
  (`header-band.rest.fill`, `dialog-header.rest.text`,
  `header-band.rest.text`); a theme giving them still works, with a
  reported problem. `band::BandStyle` keeps only the band's place
  (`padding`, `gap`): the kit draws it, and `band::begin` tells the row
  the band's state. A refused dock preview is outlined in the danger
  colour over a dimmed area instead of a red wash; the band's buttons'
  focus ring is two whole pixels instead of a blurred 1.5 point line.
- `LibraryTokens` keeps the marks' colours only (stars, flags, labels,
  the rubber band) and `ThumbnailTokens` is gone: the boxes are the
  kit's. The `thumbnail.background`, `hover` and `selected` tokens and
  the optional `library.overlay`, `overlay-text`, `selected-background`,
  `dim`, `stack`, `best`, `chip` and `chip-text` were renamed into the
  kit (`egui_pop_tokens::RENAMED`): a theme giving them still works,
  with a reported problem.
- Tokens: `font.size.small`, `body`, `heading` and `mono` became
  `font.text-style.small`, `body` (and `button`), `heading` and
  `monospace`; a theme still giving an old name works, with a reported
  problem (`RENAMED`).
- The title bar's line is the kit's (`title-bar.rest.border-width`, 1 in
  the default kit): egui's panel line is no longer drawn under it, nor
  room kept for it when the title zone draws nothing.
- The shipped themes, densities and default kit are `.tokens.yaml`
  files; a kit folder's file is `kit.yaml` (`kit.yml` and `kit.json`
  are read too). `Themes::add_json` is now `Themes::add_text` and
  `KitData::from_json` is `KitData::from_text`: both read YAML or JSON.
- Renamed into the kit's grid: `button.{background, background-hover,
  background-active, text, border, radius}` (`button.rest.fill`...),
  `menu.item.*` (`menu-item.hover.fill`, `menu-item.rest.text`,
  `menu-item.tone.muted.text`). The high-contrast themes outline text
  fields as well as buttons.
- Renamed into the kit's grid, the former names still working with a
  reported problem: `progress.*` (`progress.track` is
  `progress-bar.rest.fill`...), `dialog.{background, border, radius,
  padding, backdrop}`, `palette.{background, border, padding}`,
  `toast.{background, border, text, padding}`, `editor.background`,
  `terminal.background`. `progress::Tone` is `kit::Tone` and gains
  `Neutral`.
- Renamed into the kit's grid, the former names still working with a
  reported problem: `slider.track` (`slider.rest.fill`), `slider.fill`
  (`slider-fill.rest.fill`), `slider.thumb` (`slider-thumb.rest.fill`),
  `skeleton.fill` (`skeleton.rest.fill`), `skeleton.shimmer`
  (`skeleton-shimmer.rest.fill`).
- `egui_pop_core::kit::paint_ring`: a ring inside its box follows its
  corners.
- `egui_pop_tokens::CONTRACT` is replaced by `contract()`: the default
  kit's components keep their contract and their tokens in one file each
  (`contract/kit/`, `themes/kit/`), so components can be added
  independently (`docs/kit.md`, "Adding a component").
- The `titlebar.*` tokens are renamed into the kit's grid:
  `title-bar.rest.fill`, `title-bar.rest.text`, `title-bar.height`,
  `window-button.{rest,hover}.{fill,text}`, `window-close.*`,
  `window-button.width`, `window.grip`.
- The viewport takes tiles in off the interface thread by default:
  `ViewportState` converts each tile on the thread that delivers it
  (`set_prepare_on_worker` is on) and uploads at most
  `UploadBudget::DEFAULT` (8 MiB) a frame, the visible area first; the
  rest goes up in the next frames. `UploadBudget::default()` is that
  budget. Opting out: `set_prepare_on_worker(false)` and
  `set_upload_budget(UploadBudget::UNLIMITED)`. A source delivering a
  whole view at once may now take a few more frames to show it; tests
  stepping a fixed number of frames may need more. The gallery's
  viewport page shows the tiles waiting for their upload, and the
  `threading` example measures the old intake as `tiles-ui`,
  `tiles-views-ui` and `all-ui`.

- `PanelSpec::refuses` takes a host (`PanelHost`: an area, floating
  or a window, with the host's offer) instead of an area, and a panel
  may declare its content's needs (`PanelSpec::content`): moving,
  floating or detaching a panel is refused, with the rule, when its
  content does not fit the host (ADR 0013).

- A display target declared `TargetSource::Tagged` needs no wgpu colour
  space: any sRGB, Display P3 or BT.2020 primaries with a transfer the
  Wayland colour-management protocol names (BT.2020 with a 2.2 power,
  for one), on a format that carries it, is drawn faithfully
  (`DisplayTarget::untaggable` says why not).

- The gallery page (`docs/gallery.md`) shows every snapshot the gallery's
  tests keep, page by page; a test keeps it complete.

- An application's catalogue defining a key egui-pop's own catalogue has
  overrides it with a warning (`I18n::overridden`, an `i18n.overridden`
  event) instead of failing the plugin; egui-pop's catalogues are base
  catalogues (`Catalogue::as_base`, `Catalog::add_base`). A key the
  application defines twice is still refused.
- Two bindings of one key whose `when` clauses can never both hold
  (`view == 'masks'` and `view == 'lighttable'`, `x` and `!x`) are no
  longer a conflict (`Keymap::conflicts`, the shortcuts editor);
  `When::excludes` tells, conservatively.
- `viewport::HandleMove` (what `before_handle` gets) carries where the
  handle was when the gesture began (`start`) and the keys held
  (`modifiers`).
- Viewport overlays: shape lines (1.5 points over a 3-point outline),
  handle outlines, the comparison's divider and the focus ring are
  snapped to whole physical pixels with `scale::stroke`, so they no
  longer blur at 125 % and 150 % (at 100 % the line is one pixel).
  `overlay::LINE_WIDTH`, `UNDER_WIDTH` and `OUTLINE_WIDTH` name the
  widths before snapping.
- The slider no longer lets the panel drift after the wheel stepped it:
  while it holds the wheel (focused, or Alt held over it) it eats what
  is left of a notch's smoothed scroll every frame, not only the frame
  of the notch.
- `AppBuilder::run_native_with` takes a fallible `make`: it returns
  `Result<Box<dyn eframe::App>, MakeError>`. An error is logged,
  published on the journal as `app.make_failed` and returned as eframe's
  `Error::AppCreation`. An infallible `make` wraps its result in `Ok`.
- A panel's commands (`<panel>.focus`, `<panel>.toggle`) no longer carry
  the English panel title in their translated texts: they read the
  shared `egui-pop-panel-focus-title`, `-focus-description`,
  `-toggle-title` and `-toggle-description` texts, whose `{ $panel }` is
  the panel's title in the interface's language
  (`strings::PanelCommand`). The extractor leaves their own keys out;
  a translation under them still wins. The English and French
  catalogues have the shared texts.
- The window's own title bar is not drawn in full screen (`F11`), in the
  main window and in a detached panel's; it publishes no caption then,
  so the system's hit test sees only the client area.
- The built-in themes' screenshots (docs/themes.md) are full size, 1282
  px wide at one pixel per point, each shown at the page's width and
  linked to its image; they were reduced to 400 px. docs/tokens.md
  points to them instead of three squeezed overviews.
- `Keymap::rebind` keeps the scope of the binding it replaces (the
  highest layer's below): the user's new keys for a surface or system
  shortcut stay in that scope instead of becoming global.
- A form's Browse button no longer opens the system's chooser on the
  interface thread (it held the frame): it goes through the file
  chooser, its in-app picker drawn inside the dialog.
- `display::Matrix` maps the scene to linear sRGB, then to the target's
  primaries (the same as before for sRGB targets); `Stage` has a
  `white_nits` field (SDR white for PQ) and `Transfer` the `ExtSrgb`
  variant; the GPU path's uniform grew by one vector.
- Strings (`egui_pop_core::strings`): keys are Fluent message ids
  (`egui-pop-retry`, was `egui-pop.retry`) and placeholders are written
  `{ $name }`, so a provider reads `.ftl` catalogues as they are.
  `Strings::get_args` lets a provider format arguments itself (plurals,
  numbers); `lookup` and `lookup_args` take any key, falling back to the
  English, then to the key. What plugins declare is translated through
  keys derived from stable ids (`command-<id>.title`, `panel-<id>.title`,
  `menu-<id>.label`, `setting-<id>.label`, `plugin-<id>.title`,
  `category-<english>`), with `command_title`, `panel_title` and their
  siblings.
- Core widgets show their text through `egui_pop_core::strings`: the
  window frame's buttons (`MINIMIZE`, `MAXIMIZE`, `RESTORE`, `CLOSE`) and
  a bound widget's missing value (`NO_VALUE`).
  `param::param_shown` draws a parameter with its choices shown through
  a function (a translation), the value kept raw.
- Viewport: its default accessible names and the histogram's value are
  read through `egui_pop_core::strings`; `egui_pop_viewport::strings::ALL`
  lists them.
- The application interface's own text (the palette's prompt, the
  settings window and the shortcuts editor, dialogs' and the file
  picker's buttons, toasts, devtools, the workbench's tab menu, menus'
  reasons, the frame's window menu, the way out of full screen) is read
  through `egui_pop_core::strings`, by the keys of the new
  `egui_pop_api::strings` module, whose `ALL` lists them for catalogues.
  English is unchanged.
- What plugins declare is shown in the interface's language where it is
  drawn, through the derived keys of `egui_pop_core::strings`: command
  titles, descriptions and categories (menus, context menus, the palette,
  the shortcuts editor, undo and redo labels through
  `AppHandle::command_title`), submenu labels (the menu bar), panel titles
  (tabs, the activity bar, detached windows, fault cards), settings'
  labels, descriptions and choice values, and their sections (a plugin's
  title). The palette ranks the label it shows (`palette::rank_with`,
  `palette::shown`). Specs, palette entries, settings entries, stored
  values, the journal and the debug bridge stay English.

### Fixed

- Kits: a frame egui lays out (`Component::frame`, now given the pixels
  per point, and `Component::show`) has its border snapped to whole
  physical pixels, as the kit's own painting does, instead of a blurred
  fraction at scales like 1.25; a box painted under a fading or disabled
  `ui` (`Component::paint_under`) fades once, not twice.
- An application icon drawn at a size the theme does not list (15 points,
  a kit's `indicator-size`) is rasterised at that size instead of scaled
  from the next one, which blurred it.
- The title bar's buttons and items are centred above its line, not on
  the line's row as well.
- The `Choose` dialog's rows keep their size as the pointer moves over
  them (the dialog no longer changes height by a few pixels), and their
  text is left-aligned and wraps, a single-line row included.

- Menus, context menus, command buttons, the tray and global shortcuts
  show a command's title without the trailing hint of its arguments
  (``Open a workspace (`path`)`` reads `Open a workspace`), in every
  language: the hint is dropped after translation, so an application no
  longer passes an English label to hide it. The palette keeps it. New
  `egui_pop_core::strings::without_argument_hint` and
  `AppHandle::command_menu_title`.

- A vetoed exit no longer saves: `App::save` ran before the `app.exit`
  step, whatever its hooks decided. The step's default now writes what
  is still waiting, and what changed was written a second after it
  changed, so saving no longer depends on the exit.

- The space between a slider's value and its unit (`EV`, `%`, `px`) is
  the interface language's: French puts a narrow no-break space
  (U+202F), English keeps a plain space. New `Strings::quantity` (a
  provider's say, a plain space by default) and
  `egui_pop_core::strings::quantity`; `egui_pop_i18n::format::quantity`
  and `Separators::unit` give the locale's.

- A slider's typed entry takes the keyboard only when it opens: a click
  on another widget (or Tab) now commits the value typed, closes the
  entry and leaves the keyboard there, where the entry used to take it
  back on the next frame. Escape still closes it with nothing.

- A plugin's own title key (`plugin-<id>`) counts as owned by the plugin,
  so `add_owned` accepts it.

- A slider's typed entry owns Escape and Enter while it is open:
  Escape cancels it and Enter commits it even in a host whose key
  dispatcher reads the keys before the widgets are drawn, and no key
  binding runs. With the focus plugin, Escape used to take the focus
  from the entry, which then committed what was typed. New
  `focus::claim_keyboard`, `focus::text_input_owns_keyboard` (a text
  field focused, or an open input's claim) and `focus::escape_left`;
  egui-pop's key dispatcher leaves Escape and Enter (without Ctrl or
  Alt) to a text input that owns the keyboard, and a host with its own
  dispatcher asks `text_input_owns_keyboard` the same way.

- A slider's typed entry commits only on a real blur: a click elsewhere,
  Tab, or the focus taken by another widget. A frame where nobody holds
  the focus (a panel redrawn for another writer's change, the field not
  drawn for a pass) no longer commits it: the entry takes the focus
  back and waits a frame, and commits if the focus is still gone.

- Icon strokes are whole physical pixels at the window's scale: the
  painted shapes (`icon::paint_fallback`, and `Icon::paint` without the
  icon font) snap their stroke width (`max(side / 11, 1.25)` points) with
  `scale::snap`, and so does a focused icon's ring, so lines stay crisp
  at 1x, 1.5x and 2x.

- The viewport draws "before" alone when the application passes
  `Compare::Before`; only the held `before` key did, and the "after"
  image was drawn instead (`egui-pop-viewport`).
