---
egui-pop-tokens: patch
egui-pop-core: patch
egui-pop-api: patch
egui-pop-test: patch
egui-pop: patch
---

Every dock area, start, end, bottom and centre alike, in the main window
and in the other windows, now takes one set of margins from the kit's
new `dock-area` component (`padding-x`, `padding-y`, egui's side-panel 8
and 2 by default; `Kit::dock_area_margin`). The centre used egui's
central-panel margin, 6 points more at its top, so its tab strip sat
lower than the side areas' (a centre-dock window's sides and centre
were visibly misaligned). The padding moves from `side-area` to
`dock-area`: a theme that set `side-area.padding-x` or `padding-y` sets
them on `dock-area` instead. `MultiWindow::nodes_named` lists every node
of a window with a name.
