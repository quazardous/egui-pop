---
egui-pop-model: major
egui-pop-api: major
egui-pop: major
egui-pop-agent: major
egui-pop-core: major
egui-pop-editors: major
egui-pop-i18n: major
egui-pop-imaging: major
egui-pop-platform: major
egui-pop-test: major
egui-pop-viewport: major
egui-pop-views: major
---

Admin tables have an icon cell: a column `kind: "icon"` (`Records::icon`) shows the record's `IconCell`, a registry icon's name with an optional tone and its reason (`tip`), plain text or a translated `CellText` key with arguments. The reason is the cell's tooltip and its accessible name, so a state is said by a symbol and screen readers and agents still read why. An unknown icon name draws the placeholder and is logged once. The admin `Tone` gains `Muted` (`tone_named("muted")`), which a row's tone key also accepts. Breaking: `CellKind` and the admin `Tone` gain a variant, so an exhaustive `match` on either needs an arm for `Icon` and `Muted`.
