---
egui-pop-core: minor
egui-pop-api: patch
egui-pop-views: patch
egui-pop-viewport: patch
---

A focus ring shows only when the keyboard is in use, by the web's `:focus-visible` rule: one flag per window turns on at Tab, Shift+Tab, an arrow, Home, End, Page Up or Page Down (or a focus moved without the pointer) and off at any press of the pointer. A click on the thumbnail grid, a list or a table no longer rings the whole view around the selected cell; an arrow brings the ring back. Every ring egui-pop draws follows it (the kit's `focus` state, views, grids, the file browser, the workbench's tabs and bars, the graph, the viewport and its tools); text inputs keep showing their focus. Where the keyboard goes and the focus AccessKit reports do not change. New `focus::shows_ring` tells a widget of your own whether to draw its ring.
