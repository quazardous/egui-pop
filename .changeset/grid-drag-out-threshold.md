---
egui-pop-views: patch
egui-pop: patch
---

A thumbnail grid built with `drag_out(true)` signals `Signal::DragOut`
once the pointer has moved past egui's drag threshold, no longer on the
press itself: a plain click on a cell selects it and carries nothing,
so an application no longer has to wait for
`is_decidedly_dragging` before setting its drag payload.
