---
egui-pop-api: patch
egui-pop-i18n: patch
egui-pop: patch
---

In a narrow jobs list, a row's actions (cancel, retry, its own) no longer
draw over its title and state: they take their room first, the title and
state are cut with an ellipsis and shown whole in their tooltip, and when
they would leave too little room the actions fold into one "…" menu,
named "Actions: title". A finished job's own actions are now named
"action: title" for assistive technologies, like the others.
