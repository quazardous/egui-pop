---
egui-pop-model: minor
egui-pop-api: minor
egui-pop: minor
---

A job can carry a badge before its title in the jobs centre: a registry icon, an optional tone and a tooltip, which is also its accessible name (`JobBadge`, `Job::badge`). It comes with `job.started` or `job.progress` as `badge: { "icon", "tone", "tip" }` (`null` in a progress takes it away), and is serialised with the job on the bus. An icon the registry does not know draws the placeholder and is logged once.
