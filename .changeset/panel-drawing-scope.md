---
egui-pop-api: minor
egui-pop: minor
egui-pop-hooks: minor
---

While a panel draws, what runs inside its draw knows it:
`bus::drawing_panel()` gives the panel (an instance with its number,
`kind#2`), the layout's window holding it, the egui viewport, and the
topology the application puts it in (`AppHandle::set_panel_topology`,
asked only when read). An application observing its bus through
bus-kernel 0.4.1's trace tap (`bus::BusTrace::trace`, then
`observe`) reads it from its sink to tag each emit, listener heard and
ask with the panel that made it; asks are paired with their drain by
number, the drain being reported by the tap itself. egui-pop now
depends on bus-kernel 0.4.1.
