---
egui-pop-model: minor
egui-pop-api: minor
egui-pop-views: minor
egui-pop-i18n: patch
egui-pop: minor
---

The Jobs panel is a data table when `ViewsPlugin` is connected
(`egui_pop_views::jobs`, provided as `jobs_centre::JOBS_LIST_VIEW`): a
click anywhere on a row selects its job, Up and Down move the selection
and Enter or a double click opens it (a row's `Open` action, which is no
longer a button there; a job's log console). The selection is the
panel's current item, `JobsService::selected` and `select`, said on the
journal as `jobs.selected`, so a detail panel follows it. The columns are
the state as a symbol, the job, its progress, When (its start, or its end
once finished: "5 min ago" under an hour, else the time of day; sorted
newest first), its duration and its actions; as the panel narrows the
duration folds first, then the progress, then the actions fold into one
"…" menu, then When, each while the title keeps less than 96 points. Repeated finished runs of the
same work fold into one row with their count ("×4") that opens to show
each run; a failed run never folds. A row source's `JobRow` says when it
`started` and `ended` (the wall clock) and the `fold` key of its runs.
