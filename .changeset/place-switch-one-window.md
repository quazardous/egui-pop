---
egui-pop-model: minor
egui-pop-api: patch
egui-pop: patch
---

A place or mode switch of the context stack changes only the main
window's workbench: panels docked in another application window stay
there, shown, instead of being taken back to the main window's default
areas (which left that window empty). A place keeps only the main
window's part of its layout, so coming back to it no longer puts the
other windows back as they were when it was left. The layout model
gains `MAIN_WINDOW`, `Layout::panels_in_window` and
`Layout::with_window_from` (a layout with one window's part taken from
another, every other window left alone).
