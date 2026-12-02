---
egui-pop-api: minor
egui-pop-model: minor
---

The history of notices in view, and kept between sessions. New `NoticesPlugin` (`egui_pop::api::notices`) adds a bell to the status bar, counting the errors and warnings not seen yet (red for an error, its tooltip in words, announced politely as it rises), and the Notices panel, closed by default: every notice kept, unresolved first and newest first, filtered by severity, origin and node or searched, a row opening its note with details, Copy and actions; Mark all seen, Copy all (the list as text for a bug report), Clear seen and dismiss. The store keeps 500 notices and 30 days, errors not seen yet until seen (`set_notice_limits`), and is saved in the `notices` document with the app's state.
