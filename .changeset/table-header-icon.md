---
egui-pop-core: minor
egui-pop-views: minor
---

A data table's column header can be an icon: `DataTable::header_icon`
shows a registry icon with a tooltip in the title's place, for a narrow
column of states. The title stays the header's name for screen readers,
and sorting is unchanged. `SortHeader::show_icon` draws such a header.
