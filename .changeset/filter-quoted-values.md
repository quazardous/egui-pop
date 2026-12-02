---
egui-pop-views: minor
---

The library's search filter reads quoted values: `tag:"New York"` (or
`#"New York"`) is one tag, its spaces kept as typed, with `\"` for a
quote and `\\` for a backslash before a quote. `Filter::to_text` writes
a filter back as text that `Filter::parse` reads as it was (a recent
search kept as text), and `filter::split_terms`, `read_value` and
`value_text` give the grammar to applications writing their own terms.
Unquoted input reads as before; a quoted phrase among the words is
searched whole.
