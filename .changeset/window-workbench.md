---
egui-pop-model: major
egui-pop-api: major
egui-pop: major
egui-pop-agent: major
egui-pop-core: major
egui-pop-editors: major
egui-pop-i18n: major
egui-pop-imaging: major
egui-pop-platform: major
egui-pop-test: major
egui-pop-viewport: major
egui-pop-views: major
---

Every application window can host a workbench of its own: a centre,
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
