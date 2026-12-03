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

An application window's workbench has the main window's chrome, and the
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
