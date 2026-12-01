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

The in-app file picker's primary button is the suggested action, in the accent, and names its task: "Open", "Open 3 files", "Choose “Photos”", "Save". Opening, it still goes into a highlighted folder, as GTK does; saving, it never turns into Open: it saves the name in the folder shown, and is off (with a tooltip) without a name. A short readout of what it takes ("File: harbour.png", "Goes into 2025", "Selected: 3", the folder's path, "harbour.png in Photos") replaces the explanatory sentences under the list (`FilePicker::primary`, `Primary`). The list says why it is empty, in the list, with a way out: "Empty folder", "No results" with Clear filter, "No results" for a type filter with Show all files, "Cannot be read" with the reason, Retry and Go up (`FilePicker::empty_state`, `EmptyState`, `FileBrowser::filtered_out_count`). A form's path field gives its chooser a title of its own, a purpose and a readable filter name (`Descriptor::dialog_title`, `Descriptor::dialog_purpose`, `Descriptor::filter_name`, `PathHint::new` and its builders); its purpose defaults to the form's command and the field's key, so each field reopens where it was, and a value naming a folder still starts there. Admin path fields get a folder kind (`Field::open_folder`) and the same title, purpose and filter name (`Field::dialog_title`, `Field::dialog_purpose`, `Field::filter_name`). Breaking: `PathHint` is `#[non_exhaustive]` with `title`, `purpose` and `filter_name` (build it with `PathHint::new`); `FileInput` gains `folder`, `title`, `purpose` and `filter_name` (a struct literal needs `..Default::default()`); the strings `FILES_SELECTED_NONE`, `FILES_FOLDER_SELECTED` and `FILES_FOLDER_SHOWN` are gone.
