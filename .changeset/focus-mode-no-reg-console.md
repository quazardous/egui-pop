---
egui-pop-core: minor
egui-pop-platform: patch
---

On Windows, `focus_mode::read_system` (what `run_native` calls when no
`system_focus` is given) no longer runs `reg query`, which flashed a
console window at every start: it takes click. The registry is read
in-process by `egui_pop_platform::focus::read` and its `FocusModePlugin`
(feature `platform-focus`); give `focus::read()` to
`AppBuilder::system_focus` to follow Windows' active window tracking.
The registry byte's mapping is `focus_mode::windows_mask`, shared by both.
