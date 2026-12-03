//! The activity wizard page: an import-like task in a window of its own,
//! three steps whose regions host registered panels (sources; photos with
//! the sources and a detail beside them; options), Finish the one moment
//! anything is kept.

use std::cell::RefCell;
use std::rc::Rc;

use egui::Ui;
use egui_pop::api::activity_wizard::{ActivityHooks, ActivityStep, ActivityWizard};
use egui_pop::api::stories::Story;
use egui_pop::api::windows::WindowSpec;
use egui_pop::api::{AppHandle, Ctx, Plugin, PluginError};
use egui_pop::model::ids::{PanelId, PluginId, StoryId};
use egui_pop::model::panels::{Area, PanelSpec};

use super::section;
use crate::shell::SHELL;

pub const ACTIVITY_WIZARD_PAGE: PluginId = PluginId::from_static("gallery.activity_wizard");

const SOURCES: PanelId = PanelId::from_static("gallery.wizard.sources");
const PHOTOS: PanelId = PanelId::from_static("gallery.wizard.photos");
const DETAIL: PanelId = PanelId::from_static("gallery.wizard.detail");
const OPTIONS: PanelId = PanelId::from_static("gallery.wizard.options");

const ALBUMS: [&str; 3] = ["Card A", "Holidays", "Scans"];

/// What the wizard prepares, and what the page kept once it finished.
#[derive(Default)]
struct Draft {
    source: Option<usize>,
    photos: usize,
    rename: bool,
    /// What Finish kept, one line per run.
    kept: Vec<String>,
}

/// The page's state, shared by its panels and its story.
#[derive(Default)]
struct State(RefCell<Draft>);

/// The activity wizard page.
#[derive(Debug, Default)]
pub struct ActivityWizardPage;

impl Plugin for ActivityWizardPage {
    fn id(&self) -> PluginId {
        ACTIVITY_WIZARD_PAGE
    }

    fn title(&self) -> String {
        "Activity wizard".into()
    }

    fn requires(&self) -> Vec<PluginId> {
        vec![SHELL]
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        ctx.panel(
            PanelSpec::new(SOURCES, "Sources", Area::StartSide).closed(),
            |ui, app| {
                let s = app.local::<State>();
                let mut d = s.0.borrow_mut();
                for (i, name) in ALBUMS.iter().enumerate() {
                    if ui.radio(d.source == Some(i), *name).clicked() {
                        d.source = Some(i);
                        d.photos = 12 * (i + 1);
                    }
                }
            },
        )?;
        ctx.panel(
            PanelSpec::new(PHOTOS, "Photos", Area::Center).closed(),
            |ui, app| {
                let s = app.local::<State>();
                let d = s.0.borrow();
                match d.source {
                    Some(i) => ui.label(format!("{} photos in {}", d.photos, ALBUMS[i])),
                    None => ui.weak("No source picked"),
                };
            },
        )?;
        ctx.panel(
            PanelSpec::new(DETAIL, "Detail", Area::EndSide).closed(),
            |ui, app| {
                let s = app.local::<State>();
                let d = s.0.borrow();
                ui.weak(d.source.map_or("No source", |i| ALBUMS[i]));
            },
        )?;
        ctx.panel(
            PanelSpec::new(OPTIONS, "Options", Area::Center).closed(),
            |ui, app| {
                let s = app.local::<State>();
                let mut d = s.0.borrow_mut();
                ui.checkbox(&mut d.rename, "Rename by capture date");
            },
        )?;
        ctx.story(
            Story::new(StoryId::from_static("activity-wizard"), "Activity wizard", show)
                .description("A task in a window of its own: steps, registered panels in fixed regions, nothing kept before Finish.")
                .group("Components", 56),
        )?;
        Ok(())
    }
}

/// The page's hooks: a source must be picked; Finish keeps the draft.
struct Hooks;

impl ActivityHooks for Hooks {
    fn ready(&mut self, app: &AppHandle, step: &str) -> Result<(), String> {
        let s = app.local::<State>();
        if step == "sources" && s.0.borrow().source.is_none() {
            return Err("Pick a source first".into());
        }
        Ok(())
    }

    fn finish(&mut self, app: &AppHandle) -> Result<(), String> {
        let s = app.local::<State>();
        let mut d = s.0.borrow_mut();
        let line = format!(
            "{} photos from {}{}",
            d.photos,
            d.source.map_or("?", |i| ALBUMS[i]),
            if d.rename { ", renamed" } else { "" }
        );
        d.kept.push(line);
        d.source = None;
        Ok(())
    }

    fn cancel(&mut self, app: &AppHandle) {
        let s = app.local::<State>();
        s.0.borrow_mut().source = None;
    }
}

fn wizard() -> ActivityWizard {
    ActivityWizard::new("gallery.wizard", "Import", Hooks)
        .step(ActivityStep::new("sources", "Sources").region(Area::Center, SOURCES))
        .step(
            ActivityStep::new("photos", "Photos")
                .region(Area::StartSide, SOURCES)
                .region(Area::Center, PHOTOS)
                .region(Area::EndSide, DETAIL),
        )
        .step(ActivityStep::new("options", "Options").region(Area::Center, OPTIONS))
        .finish_verb("Import")
}

fn show(ui: &mut Ui, app: &AppHandle) {
    ui.label(
        "An activity wizard is a window of its own: the steps on top, the step's panels in fixed \
         regions (no tab to drag, no drop), Back, Next and Finish below. Finish is the one moment \
         the application keeps anything; Cancel and closing the window keep nothing.",
    );
    section(ui, "Try it");
    if ui.button("Open the import wizard").clicked() {
        app.open_activity_wizard(
            WindowSpec::new("gallery.wizard", "Import").size([820.0, 520.0]),
            wizard(),
        );
    }
    section(ui, "Kept by Finish");
    let s = app.local::<State>();
    let d = s.0.borrow();
    if d.kept.is_empty() {
        ui.weak("(nothing yet)");
    }
    for line in &d.kept {
        ui.label(line);
    }
}
