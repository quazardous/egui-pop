---
egui-pop-api: minor
egui-pop: minor
---

While a drag lasts, the drag session highlights every drop target that
takes its payload, wherever the pointer is (a faint outline, the
hovered one plain); a target that refuses it is not highlighted. Targets
nest: under the pointer the most specific one (the smallest containing
it) sees `Seen::Over` and takes the drop, whatever the order the targets
registered in; the targets around it see `Seen::Nothing`. `GhostShown`
lists the targets highlighted in `accepting`. A target's `refusal` is
now asked each pass of a drag of its payload type, not only while
hovered.
