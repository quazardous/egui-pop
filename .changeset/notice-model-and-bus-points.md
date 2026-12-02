---
egui-pop-model: minor
egui-pop-core: minor
egui-pop-api: minor
---

Notices: one message for people, raised once. New `egui_pop_model::notice` (without egui, so a headless service or node raises the same fact): a `Notice` with an id, a time, a severity (info, success, warning, error), a kind (event, condition, ask), an origin (user, background, node, system), a headline, reason, hint and copyable details, its actions, a subject, a place and, for a remote notice, its node; a stable, versioned JSON shape; and a bounded `NoticeStore`. On the bus, `pop.notice.raised`, `pop.notice.resolved`, `pop.notice.seen` and `pop.notice.dismissed`, kept by egui-pop's `pop.notices.store` listener. New `AppHandle::report` raises a notice and returns its id; `resolve_notice`, `see_notice` and `dismiss_notice` say the others, `notices` reads the store. New `Note::from_notice` draws a notice as an inline note. Which views show a notice is not decided yet.
