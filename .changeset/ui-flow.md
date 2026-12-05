---
egui-pop-core: minor
---

A flow in the `UiPop` helpers: `ui.flow(Flow::new(), |f| { f.cell(..); .. })` places whole cells left to right and moves a cell that does not fit to the next line, whole (`egui_pop_core::ui::layout`). Unlike egui's `horizontal_wrapped`, which never wraps a child `Ui`, it wraps toned buttons (`button_tone`) and `add_enabled_ui` scopes as any other cell: a bar of actions in a narrow panel keeps each button on one line. Each cell is placed at the size it had on the previous pass, its text unwrapped, with one more pass when sizes change, as rows and grids do; `Flow::gap` and `Flow::row_gap` take `Space` intents.
