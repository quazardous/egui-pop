//! The workbench page: demonstration panels with placement rules,
//! opened, moved and closed through the workbench's steps, the layout as
//! it stands, and a veto on one move. Notes detach into a window of
//! their own, where a key of their own works and their dialog comes up.
//! A folded side area's strip shows its panels' icons: a click opens a
//! panel as a flyout over the centre, and the outline's indicator (new
//! headings) shows on its icon while the outline is not shown.
//! A tab dragged over a group shows the region it would take, bordered
//! and tinted; the bottom area's groups are arranged as a grid, a row or
//! a column by the workbench's commands. The scratch pad opens as many
//! times as asked (a panel declared with several instances), each with a
//! count of its own kept in the layout.
//! A second application window has a workbench of its own: the outline
//! and the console docked around its content, its side folding to a
//! strip whose icons open a flyout.

use egui::Ui;
use egui_pop::api::bus::{OpenPlace, PanelOpenAsk};
use egui_pop::api::dialogs::{Confirm, DIALOGS};
use egui_pop::api::steps::Before;
use egui_pop::api::stories::Story;
use egui_pop::api::strips::{Indicator, Tone};
use egui_pop::api::workbench::{self, STEP_MOVE};
use egui_pop::api::{AppHandle, Ctx, Plugin, PluginError};
use egui_pop::core::ui::UiPop;
use egui_pop::core::widgets;
use egui_pop::model::commands::CommandSpec;
use egui_pop::model::ids::{CommandId, PanelId, PluginId, StoryId};
use egui_pop::model::layout::Node;
use egui_pop::model::panels::{Area, PanelKind, PanelSpec};

use super::section;
use crate::shell::SHELL;

pub const WORKBENCH_PAGE: PluginId = PluginId::from_static("gallery.workbench");

pub const OUTLINE: PanelId = PanelId::from_static("gallery.outline");
pub const PROPERTIES: PanelId = PanelId::from_static("gallery.properties");
pub const CONSOLE: PanelId = PanelId::from_static("gallery.console");
pub const NOTES: PanelId = PanelId::from_static("gallery.notes");
/// The "multi" demo: a scratch pad declared with several instances.
pub const SCRATCH: PanelId = PanelId::from_static("gallery.scratch");

/// The second window of the window workbench demo.
pub const SECOND_WINDOW: &str = "gallery.second";

/// Opens the second window, its workbench holding the outline on its
/// start side and the console at its bottom (`pop.panel.open` asked from
/// that window, in each panel's declared area).
pub fn open_second_window(app: &AppHandle) {
    app.open_window(
        egui_pop::api::windows::WindowSpec::new(SECOND_WINDOW, "Second window")
            .size([720.0, 480.0]),
        |ui, _| {
            ui.heading("Second window");
            ui.label("Its own content, with panels docked around it.");
        },
    );
    for (panel, area) in [(OUTLINE, Area::StartSide), (CONSOLE, Area::Bottom)] {
        let ask = PanelOpenAsk::new(panel.as_str(), OpenPlace::Area(area), "gallery")
            .origin(SECOND_WINDOW);
        let _ = app.open_panel(ask);
    }
}

/// The home window of the window workbench demo: its middle is its
/// centre dock.
pub const HOME_WINDOW: &str = "gallery.home";

/// Opens the home window, a window of panels alone: its middle is its
/// centre dock (`WindowSpec::centre_dock`), the properties docked there,
/// no content of its own. A tab dropped in its centre docks there.
pub fn open_home_window(app: &AppHandle) {
    app.open_window(
        egui_pop::api::windows::WindowSpec::new(HOME_WINDOW, "Home window")
            .size([720.0, 480.0])
            .centre_dock(true),
        |_, _| {},
    );
    let ask = PanelOpenAsk::new(
        PROPERTIES.as_str(),
        OpenPlace::Area(Area::Center),
        "gallery",
    )
    .origin(HOME_WINDOW);
    let _ = app.open_panel(ask);
}

/// The context key the move veto reads.
const VETO: &str = "galleryVetoMoves";
/// The context key counting the notes cleared.
const CLEARED: &str = "galleryNotesCleared";

/// Asks before clearing the notes (Ctrl+Shift+Delete, in the notes' own
/// window only when they are detached).
const CMD_ASK_CLEAR: CommandId = CommandId::from_static("gallery.notes.ask_clear");
/// Clears the notes.
const CMD_CLEAR: CommandId = CommandId::from_static("gallery.notes.clear");

/// The outline's indicator: the headings added since it was last read,
/// on its strip icon while it is not shown.
pub const OUTLINE_NEW: &str = "gallery.outline.new";

/// The workbench page and its panels.
#[derive(Debug, Default)]
pub struct WorkbenchPage;

impl Plugin for WorkbenchPage {
    fn id(&self) -> PluginId {
        WORKBENCH_PAGE
    }

    fn title(&self) -> String {
        "Workbench".into()
    }

    fn requires(&self) -> Vec<PluginId> {
        vec![SHELL]
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        ctx.panel(
            PanelSpec::new(OUTLINE, "Outline", Area::StartSide)
                .only_in(&[Area::StartSide, Area::EndSide])
                .min_size(140.0)
                .default_size(200.0)
                .icon("file")
                .closed(),
            |ui, _| {
                ui.label("Sections of the document.");
            },
        )?
        .panel(
            PanelSpec::new(PROPERTIES, "Properties", Area::EndSide)
                // It edits the selection: its tab carries the edits mark.
                .kind(PanelKind::Control)
                .min_size(180.0)
                .icon("settings")
                .closed(),
            |ui, _| {
                ui.label("Properties of the selection.");
            },
        )?
        .panel(
            PanelSpec::new(CONSOLE, "Console", Area::Bottom)
                .only_in(&[Area::Bottom])
                .min_size(80.0)
                .default_size(140.0)
                .icon("command")
                .closed(),
            |ui, _| {
                ui.monospace("> ready");
            },
        )?
        .panel(
            PanelSpec::new(NOTES, "Notes", Area::Bottom)
                .icon("edit")
                .closed(),
            notes,
        )?
        .instance_panel(
            PanelSpec::new(SCRATCH, "Scratch", Area::Bottom)
                .icon("edit")
                .closed(),
            scratch,
        )?;
        ctx.command(
            CommandSpec::new(CMD_ASK_CLEAR, "Clear the notes…", "Gallery")
                .description(
                    "Asks before clearing the notes; its key works in the notes' own window.",
                )
                .when("window == 'gallery.notes'")
                .key("Ctrl+Shift+Delete"),
            |call| {
                ask_clear(call.app);
                Ok(serde_json::Value::Null)
            },
        )?
        .command(
            CommandSpec::new(CMD_CLEAR, "Clear the notes", "Gallery"),
            |call| {
                let n: u32 = call.app.context().get(CLEARED).parse().unwrap_or(0);
                call.app.set_context(CLEARED, &(n + 1).to_string());
                Ok(serde_json::Value::Null)
            },
        )?;
        ctx.indicator(
            Indicator::new(OUTLINE_NEW, "No new headings", "gallery.outline.")
                .panel(&OUTLINE)
                .reduce(|state, event| {
                    let n = match event.name.as_str() {
                        "gallery.outline.heading" => state.count.unwrap_or(0) + 1,
                        _ => 0,
                    };
                    state.count = Some(n);
                    state.text = format!("{n} new headings");
                    state.detail = if n == 0 {
                        String::new()
                    } else {
                        "Headings added since the outline was read".into()
                    };
                    state.tone = if n == 0 { Tone::Neutral } else { Tone::Accent };
                }),
        );
        ctx.before(STEP_MOVE, |app, _| {
            if app.context().get(VETO) == "true" {
                Before::Veto("moves are vetoed on the workbench page".into())
            } else {
                Before::Go
            }
        });
        ctx.story(
            Story::new(StoryId::from_static("workbench"), "Workbench", show)
                .description("Panels in areas over egui_stack, each with its placement rules (where it may go, its smallest and default sizes), changed by named steps another plugin may veto.")
                .group("Framework", 102),
        )?;
        Ok(())
    }
}

/// The notes' field of a scripted run with real windows
/// (`--focus-detached`): shown only then, in egui's memory under
/// [`notes_field_id`], so a run can give it the keys and read back what
/// was typed into the detached window (`tools/window-smoke.py`).
#[derive(Clone, Debug, Default)]
pub struct NotesField {
    /// What was typed.
    pub text: String,
    /// The field takes the keys the next time it is drawn.
    pub focus_asked: bool,
}

/// Where the notes' field of a scripted run lives in egui's memory.
pub fn notes_field_id() -> egui::Id {
    egui::Id::unique("gallery.notes.field")
}

/// The notes: detached, their window takes its own key (Ctrl+Shift+Delete)
/// and shows their dialog over it, the main window waiting meanwhile.
fn notes(ui: &mut Ui, app: &AppHandle) {
    ui.label("Free notes.");
    let cleared = app.context().get(CLEARED).to_string();
    if !cleared.is_empty() {
        ui.weak(format!("Cleared {cleared} times."));
    }
    if ui.button("Clear the notes…").clicked() {
        ask_clear(app);
    }
    let id = notes_field_id();
    if let Some(mut field) = ui.data(|d| d.get_temp::<NotesField>(id)) {
        let label = ui.label("Typed in this window");
        let edit = ui
            .add(egui::TextEdit::singleline(&mut field.text).id(id.with("edit")))
            .labelled_by(label.id);
        if std::mem::take(&mut field.focus_asked) {
            edit.request_focus();
        }
        ui.data_mut(|d| d.insert_temp(id, field));
    }
}

/// A scratch pad instance: its own count, kept in its payload (saved
/// with the layout, dropped when the instance closes).
fn scratch(ui: &mut Ui, app: &AppHandle, instance: &workbench::instances::Instance) {
    let count = app
        .instance_payload(&instance.id)
        .get("count")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0);
    ui.label(format!(
        "{} (instance {}): {count}",
        instance.title, instance.number
    ));
    if ui.button("Count").clicked() {
        let _ = app.set_instance_payload(&instance.id, serde_json::json!({ "count": count + 1 }));
    }
}

/// Opens the dialog asking before the notes are cleared.
fn ask_clear(app: &AppHandle) {
    if let Some(d) = app.service(&DIALOGS) {
        d.open(
            Confirm::new("Clear the notes?", "Clear the notes", CMD_CLEAR)
                .detail("Shown over the window the notes are in."),
        );
    }
}

fn show(ui: &mut Ui, app: &AppHandle) {
    ui.horizontal_wrapped(|ui| {
        if ui.button("Open the demonstration panels").clicked() {
            for p in [OUTLINE, PROPERTIES, CONSOLE, NOTES] {
                app.set_panel_visible(&p, true);
            }
        }
        if ui.button("Close them").clicked() {
            for p in [OUTLINE, PROPERTIES, CONSOLE, NOTES] {
                app.set_panel_visible(&p, false);
            }
        }
        if ui.button("Move Outline to the end side").clicked() {
            app.move_panel(&OUTLINE, Area::EndSide);
        }
        if ui.button("Move Console to the start side").clicked() {
            app.move_panel(&CONSOLE, Area::StartSide);
        }
        if ui.button("Detach Notes into a window").clicked() {
            app.detach_panel(&NOTES);
        }
        if ui.button("Dock Notes back").clicked() {
            app.attach_panel(&NOTES);
        }
        if ui
            .button("Open a second window with its workbench")
            .clicked()
        {
            open_second_window(app);
        }
        if ui.button("Fold its start side").clicked() {
            app.fold_window_area(SECOND_WINDOW, Area::StartSide, true);
        }
    });
    let mut veto = app.context().get(VETO) == "true";
    if widgets::checkbox(
        ui,
        &mut veto,
        "Veto moves (a before-hook on workbench.move)",
    )
    .changed()
    {
        app.set_context(VETO, if veto { "true" } else { "false" });
    }
    // egui_stack's tab bar controls the application turns on
    // (`AppBuilder::dock_controls`): off here by default, as there.
    let controls = workbench::dock_controls(app);
    let mut eject = controls.eject_group;
    if widgets::checkbox(
        ui,
        &mut eject,
        "Eject group buttons (a whole tab group into a window)",
    )
    .changed()
    {
        workbench::set_dock_controls(app, controls.eject_group(eject));
    }
    let mut menus = controls.group_menus;
    if widgets::checkbox(
        ui,
        &mut menus,
        "Group menus (a right click on a tab bar's empty part)",
    )
    .changed()
    {
        workbench::set_dock_controls(app, controls.group_menus(menus));
    }
    // A "+" on each tab bar, and opening a panel through `pop.panel.open`:
    // closed, a panel comes back where it was. One row, so the strip
    // controls below stay in view.
    ui.horizontal_wrapped(|ui| {
        let mut add = controls.add_buttons;
        if widgets::checkbox(ui, &mut add, "Add buttons (\"+\")").changed() {
            workbench::set_dock_controls(app, controls.add_buttons(add));
        }
        if ui.button("Close Console").clicked() {
            app.set_panel_visible(&CONSOLE, false);
        }
        if ui.button("Open Console where it was").clicked() {
            let ask = egui_pop::api::bus::PanelOpenAsk::new(
                CONSOLE.as_str(),
                egui_pop::api::bus::OpenPlace::Last,
                "gallery",
            );
            // The console may open anywhere: nothing refuses it.
            let _ = app.open_panel(ask);
        }
        // A panel opened several times: each new one `gallery.scratch#<n>`.
        if ui.button("New Scratch").clicked() {
            let ask = egui_pop::api::bus::PanelOpenAsk::new(
                SCRATCH.as_str(),
                egui_pop::api::bus::OpenPlace::Last,
                "gallery",
            )
            .instance("new");
            let _ = app.open_panel(ask);
        }
    });
    ui.weak("Drag a tab onto another area: it goes there when its rules allow it; the drop hint says why not.");
    ui.weak("Detached, the notes' window takes their key (Ctrl+Shift+Delete) and shows their dialog over itself; every other window waits for the answer.");
    ui.weak("Drop a tab on the notes' window, or pick Move to window in its tab menu: it joins the window's tabs.");
    // The bottom panel's alignment, a setting (as VS Code's).
    let store = app.store();
    let path = format!("settings/{}", workbench::SETTING_PANEL_ALIGNMENT);
    let descriptor = egui_pop::core::lock(&store)
        .get(&path)
        .map(|e| e.descriptor.clone());
    if let Some(d) = descriptor {
        egui_pop::core::param::param(ui, &d, egui_pop::core::param::Mode::Bound(&store, &path));
    }

    section(ui, "Strip icons and flyouts");
    strip_controls(ui, app);

    section(ui, "Drop zones, rows, columns and grids");
    arrange_controls(ui, app);

    section(ui, "Placement rules");
    egui::Grid::new("gallery.workbench.rules")
        .num_columns(4)
        .striped(true)
        .show(ui, |ui| {
            ui.strong_text("Panel");
            ui.strong_text("Default area");
            ui.strong_text("May go to");
            ui.strong_text("Sizes");
            ui.end_row();
            for spec in app.panels() {
                if spec.bare {
                    continue;
                }
                ui.label(&spec.title);
                ui.label(spec.area.name());
                ui.label(if spec.areas.is_empty() {
                    "any area".to_string()
                } else {
                    spec.areas
                        .iter()
                        .map(|a| a.name())
                        .collect::<Vec<_>>()
                        .join(", ")
                });
                ui.label(format!(
                    "min {} pt{}",
                    spec.min_size,
                    spec.default_size
                        .map(|d| format!(", default {d} pt"))
                        .unwrap_or_default()
                ));
                ui.end_row();
            }
        });

    section(ui, "The layout");
    let layout = app.layout();
    for (area, node) in &layout.areas {
        ui.horizontal(|ui| {
            ui.strong_text(workbench::area_name(*area));
            ui.monospace(shape(node));
        });
    }
    for aux in &layout.auxiliary {
        ui.horizontal(|ui| {
            ui.strong_text("window");
            ui.monospace(format!("{} on {} at {:?}", aux.panel, aux.screen, aux.rect));
        });
    }
    if !layout.hidden.is_empty() {
        ui.horizontal(|ui| {
            ui.strong_text("closed");
            ui.monospace(
                layout
                    .hidden
                    .iter()
                    .map(|p| p.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        });
    }

    section(ui, "The workbench's steps");
    let runs: Vec<String> = app
        .step_traces()
        .into_iter()
        .filter(|t| t.step.as_str().starts_with("workbench."))
        .rev()
        .take(4)
        .map(|t| match (&t.vetoed_by, &t.result) {
            (Some((by, why)), _) => format!("{} {}: vetoed by {by} ({why})", t.step, t.args),
            (None, Some(Ok(_))) => format!("{} {}: done", t.step, t.args),
            (None, Some(Err(e))) => format!("{} {}: refused ({e})", t.step, t.args),
            _ => t.step.to_string(),
        })
        .collect();
    if runs.is_empty() {
        ui.weak("Nothing yet.");
    }
    for r in runs {
        ui.monospace(r);
    }
}

/// A node as text: tabs joined by commas, a row's groups by `|`, a
/// column's by `/`, a grid in `grid(...)` with its number of columns.
fn shape(node: &Node) -> String {
    match node {
        Node::Tabs { panels, .. } => panels
            .iter()
            .map(|p| p.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        Node::Split { vertical, .. } => {
            // A row or column of more than two is splits nested on their
            // second side: one level shown.
            let mut parts = Vec::new();
            let mut at = node;
            while let Node::Split {
                vertical: v, a, b, ..
            } = at
                && v == vertical
            {
                parts.push(shape(a));
                at = b;
            }
            parts.push(shape(at));
            let join = if *vertical { " / " } else { " | " };
            format!("[{}]", parts.join(join))
        }
        Node::Grid {
            columns, children, ..
        } => format!(
            "grid {}({})",
            columns.map_or("auto".to_string(), |n| n.to_string()),
            children.iter().map(shape).collect::<Vec<_>>().join("; ")
        ),
    }
}

/// Puts Console, Notes and Properties in a row of their own in the bottom
/// area, then arranges the groups around Console as the workbench's
/// commands do (`workbench.arrange.grid`, `row`, `column`).
fn arrange_controls(ui: &mut Ui, app: &AppHandle) {
    ui.weak("Drag a tab over a group: the region it would take is bordered and tinted, half of the group near an edge, all of it elsewhere. A tab dropped outside the dock opens in a window of its own.");
    ui.horizontal_wrapped(|ui| {
        if ui.button("Three groups in the bottom area").clicked() {
            bottom_row(app);
        }
        for (label, command) in [
            ("Bottom: arrange as grid", workbench::CMD_ARRANGE_GRID),
            ("Bottom: arrange as row", workbench::CMD_ARRANGE_ROW),
            ("Bottom: arrange as column", workbench::CMD_ARRANGE_COLUMN),
        ] {
            if ui.button(label).clicked() {
                app.run(command, serde_json::json!({ "panel": CONSOLE }));
            }
        }
    });
}

/// Console, Notes and Properties side by side in the bottom area, after
/// what was there.
fn bottom_row(app: &AppHandle) {
    let mut layout = app.layout();
    for p in [CONSOLE, NOTES, PROPERTIES] {
        layout.remove(&p);
        layout.hidden.retain(|h| *h != p);
    }
    let row = Node::Split {
        vertical: false,
        ratio: 1.0 / 3.0,
        a: Box::new(Node::tab(CONSOLE)),
        b: Box::new(Node::Split {
            vertical: false,
            ratio: 0.5,
            a: Box::new(Node::tab(NOTES)),
            b: Box::new(Node::tab(PROPERTIES)),
        }),
    };
    match layout.areas.iter_mut().find(|(a, _)| *a == Area::Bottom) {
        Some((_, node)) => {
            let before = std::mem::replace(node, Node::tab(CONSOLE));
            *node = Node::Split {
                vertical: false,
                ratio: 0.25,
                a: Box::new(before),
                b: Box::new(row),
            };
        }
        None => layout.areas.push((Area::Bottom, row)),
    }
    app.set_layout(layout);
}

/// The strips' controls, near the top of the page so they show without
/// scrolling: fold either side, feed the outline's indicator.
fn strip_controls(ui: &mut Ui, app: &AppHandle) {
    ui.weak("A folded side area's strip shows an icon per panel. A click opens the panel alone over the centre; Escape or a click away closes it; a double click, or its pin, unfolds the area. Its free edge resizes it, the width kept per panel with the layout.");
    ui.horizontal_wrapped(|ui| {
        let folded = app.layout().folded;
        // Named apart from the strips themselves ("Unfold the start
        // side bar").
        for (area, fold, unfold) in [
            (Area::StartSide, "Start side: fold", "Start side: unfold"),
            (Area::EndSide, "End side: fold", "End side: unfold"),
        ] {
            let on = folded.contains(&area);
            if ui.button(if on { unfold } else { fold }).clicked() {
                app.fold_area(area, !on);
            }
        }
        if ui.button("Add a heading to the outline").clicked() {
            app.publish(
                "gallery",
                None,
                "gallery.outline.heading",
                serde_json::json!({}),
            );
        }
        if ui.button("Mark the outline read").clicked() {
            app.publish(
                "gallery",
                None,
                "gallery.outline.read",
                serde_json::json!({}),
            );
        }
    });
    let new = app
        .indicators()
        .into_iter()
        .find(|(i, _)| i.id == OUTLINE_NEW)
        .and_then(|(_, s)| s.count)
        .unwrap_or(0);
    ui.weak(format!(
        "The outline's indicator: {new} new headings, on its strip icon while the outline is not shown."
    ));
}
