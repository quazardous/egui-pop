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

Admin sections keep their places across manifests: inserting a section in one scope of a manifest no longer moves the sections of its other scopes among another manifest's. A section may be anchored to another of its scope from any manifest, `after: "storage/volumes"` or `before: …` (`SectionBuilder::after`, `SectionBuilder::before`), resolved once every manifest is merged. Without an anchor, a section is ranked by its explicit `order` (`SectionBuilder::order`), or else by its position among its manifest's sections of the same scope (before: among all of them), then by the manifest's registration order. A tie of explicit orders between two manifests (`admin-order-tie`) and an anchor naming no section of the scope (`admin-unknown-anchor`, the section goes to the end of its scope) are diagnostics, given by `Tree::order_diagnostics` and logged once by the admin service. Breaking: `Section` gains the `after` and `before` fields and `Tree` private fields, so a struct literal of either needs `..Default::default()`; `Manifest::section` no longer writes its index into `order`, and a manifest whose sections span several scopes may see them ranked differently among another manifest's.
