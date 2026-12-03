---
egui-pop-model: minor
egui-pop-api: minor
egui-pop-i18n: patch
---

The jobs centre takes rows from the application: a **row source**
(`egui_pop_model::job_rows`) is declared, its rows replaced, on the bus
by `pop.jobs.rows` (`JobRowsSet`, `AppHandle::request_job_rows`) and
taken away by `pop.jobs.source.drop` (`JobSourceDrop`), from any thread;
a plugin disconnected takes its sources with it. Each row has a title, a
state (queued, running, waiting, done, failed), an optional progress, a
detail (also its tooltip), a registry symbol, a group and actions
(cancel, retry, open, each a command with its arguments). The Jobs panel
and popover show each source's rows under its title beside the jobs and,
once a source is declared, a filter bar by source and state
(`JobsService::filter`). Rows are list items named "title, state", their
actions buttons named with their row. `bus::POINTS` grows to 34 points.
French strings included.
