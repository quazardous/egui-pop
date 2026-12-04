---
egui-pop-api: major
egui-pop-agent: major
egui-pop: major
egui-pop-editors: major
egui-pop-i18n: major
egui-pop-imaging: major
egui-pop-platform: major
egui-pop-test: major
egui-pop-views: major
---

An application window's middle may be its centre area, as the main
window's is: `WindowSpec::centre_dock(true)` makes the panels docked in
the window's centre take the whole middle, between its sides and above
its bottom, and the window draws no content of its own (the content
given to `open_window` is not called). The centre is drawn even with no
panel in it, saying "Drop a panel here", and a tab dropped there docks
in it, from the same window or another one. The side and bottom areas
are unchanged, and so are windows opened without it: their content
keeps the start of the middle, their centre's panels beside it.

- **Breaking:** `WindowSpec` has a new public field, `centre_dock`: a
  struct literal gives it, or starts from `WindowSpec::new`.

The other crates take a major because they depend on `egui-pop-api`.
