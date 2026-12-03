---
egui-pop-model: minor
egui-pop-api: minor
egui-pop-i18n: patch
---

A settings-manifest record list or table can declare a row **detail
sheet**: `Records::detail(Detail::new().line(key, label)…)`, its title
from `Detail::title(key)` or the row's title. Each row then shows a
Details button (an info symbol named and tipped "Details: <row>") that
opens a window-modal sheet over its window, listing the row's declared
keys as label and value lines; values wrap, keep their line breaks, can
be selected, and are named "label: value" for screen readers. Its Close
button and Escape close it. `Admin::open_detail` opens one from code;
`Records::row_title` and `Records::detail_title` give the titles.
French strings included.
