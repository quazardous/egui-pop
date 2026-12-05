---
egui-pop-views: minor
egui-pop: minor
egui-pop-i18n: patch
---

A thumbnail grid lays out the images a query will give before they
arrive: `ThumbGrid::expected_len(total)` draws the cells the items still
lack as pending cells after the real ones, so the scroll bar and the
layout are final at once and nothing moves as rows come in; each
arriving image takes the next pending cell's place. A pending cell is a
skeleton drawn with the kit's `skeleton` part, said as "Loading image N
of M" (French included). It is not an item: it cannot be selected,
focused, opened or dragged, Ctrl+A and the rubber band leave it out,
the keyboard stops at the last real image, and it emits no signal.
Items as many as expected, or more, leave no pending cell.
