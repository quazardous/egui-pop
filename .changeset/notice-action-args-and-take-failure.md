---
egui-pop-model: minor
egui-pop-api: minor
---

A notice's action may carry the arguments its command runs with
(`Notice::action_with`, `NoticeAction::with_args`): "Undo this restore",
"Show these photos". They are kept with the notice and saved in
`notices.json` (left out when there are none, so older files read as
before), and a toast, a notice site or the Notices panel runs the command
with them. `AppHandle::take_failure` gives the code that ran a command
the failure of its last run as a `CommandError`: the headline, reason,
hint and details its handler told with `Call::fail`, where the run's
result gives only the text.
