---
egui-pop-model: patch
egui-pop-api: patch
egui-pop: patch
---

The jobs centre no longer loses or resurrects jobs around a dismiss: dismissing a job forgets only its ended descendants, a child still going on becomes a top-level job and ends on its own; a job forgotten leaves a tombstone (256 at most, 60 seconds, `Jobs::with_tombstones`), so a late event for it is dropped instead of making it up again as a lone top-level job. A `job.started` for it is a new run. `Jobs::advance` and `Jobs::forgotten` are new.
