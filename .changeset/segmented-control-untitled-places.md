---
egui-pop-core: minor
egui-pop-api: minor
---

Two widgets an application no longer has to fake. `widgets::Segmented` is a
segmented control: a row of exclusive options (`SegmentOption`, a label and an
optional registry icon), one selected, drawn by the kit's `toggle-chip`
component. It is a radio group for assistive technology, one Tab stop whose
Left and Right select the option before or after and Home and End the ends,
disabled options passed over. A row too narrow folds its last options into a
"More choices" menu, the selected one staying in the row, or wraps or scrolls
(`SegmentOverflow`). `PlaceSection::untitled(id, name)` is a places section
without a heading or a fold band, its rows shown directly, still one group
named `name` for screen readers.
