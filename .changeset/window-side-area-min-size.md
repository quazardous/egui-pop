---
egui-pop-api: patch
---

An application window's side areas are sized as the main window's: never narrower than the largest least size of their panels (`PanelSpec::min_size`, or the one the application set with `AppBuilder::shell_panel_min_size` or `AppHandle::set_shell_panel_min_size`, which now widens a window's area while running too), never wider than `AppBuilder::shell_panel_max_size`, and first as wide as the panels' `PanelSpec::default_size`. They took a fixed share of the window before, whatever their panels asked, so a panel's content could be cut off in a narrow window.
