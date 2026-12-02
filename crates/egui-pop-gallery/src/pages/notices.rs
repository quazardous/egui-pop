//! The notices page: the status bar's bell and the Notices panel's
//! content, over sample notices in every severity and from several
//! origins (a background job, another node, the system), one of them a
//! condition that ended; a button raises one more background error.

use egui::Ui;
use egui_pop::api::notices::{self, NoticesPlugin};
use egui_pop::api::stories::Story;
use egui_pop::api::{AppHandle, Ctx, Plugin, PluginError};
use egui_pop::model::ids::{PluginId, StoryId};
use egui_pop::model::notice::{Notice, Origin};

use super::section;
use crate::shell::SHELL;

pub const NOTICES: PluginId = PluginId::from_static("gallery.notices");

/// 2026-11-30 09:00 UTC: the samples' times, fixed for the snapshots.
const T0: u64 = 1_796_029_200_000;
const MIN: u64 = 60_000;

/// The gallery's notices plugin: the panel, without the status bar's
/// bell (the page draws it, so the other pages' status bar stays as it
/// is).
pub fn plugin() -> NoticesPlugin {
    NoticesPlugin::default().without_bell()
}

/// The sample notices, oldest first.
fn samples(app: &AppHandle) {
    app.report(
        Notice::info("Catalogue re-indexed")
            .origin(Origin::System)
            .at_ms(T0),
    );
    let offline = app.report(
        Notice::warning("cloudy is offline")
            .condition()
            .node("cloudy")
            .reason("It stopped answering at 09:05.")
            .at_ms(T0 + 5 * MIN),
    );
    app.resolve_notice(offline);
    app.report(
        Notice::success("Backup of 2,431 photos finished")
            .origin(Origin::Background)
            .at_ms(T0 + 20 * MIN),
    );
    app.report(
        Notice::warning("3 files were skipped")
            .origin(Origin::Background)
            .reason("They were open in another application.")
            .at_ms(T0 + 32 * MIN),
    );
    app.report(
        Notice::error("The backup could not reach cloudy")
            .node("cloudy")
            .reason("The network found no route to it.")
            .hint("Check that cloudy is on and on the same network.")
            .details("connect 192.168.1.12:7443: No route to host (os error 113)")
            .subject("node:cloudy")
            .at_ms(T0 + 47 * MIN),
    );
}

/// The notices page.
#[derive(Debug, Default)]
pub struct NoticesPage;

impl Plugin for NoticesPage {
    fn id(&self) -> PluginId {
        NOTICES
    }

    fn title(&self) -> String {
        "Notices".into()
    }

    fn requires(&self) -> Vec<PluginId> {
        vec![SHELL, notices::PLUGIN]
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let app = ctx.app();
        // The samples' times are fixed: kept whatever their age.
        app.set_notice_limits(500, u64::MAX);
        samples(&app);
        ctx.story(
            Story::new(StoryId::from_static("notices"), "Notices", show)
                .description("The history of notices: the status bar's bell counting the errors and warnings not seen yet, and the Notices panel listing every notice, newest first, filtered by severity, origin and node or searched, a row opening its note with its details and Copy; Mark all seen, Copy all, Clear seen.")
                .group("Components", 32),
        )?;
        Ok(())
    }
}

fn show(ui: &mut Ui, app: &AppHandle) {
    ui.label("A notice is raised once and kept: the bell in the status bar counts the errors and warnings not seen yet, and a click on it opens the Notices panel (View > Notices). Background errors never pop up; they wait here.");
    section(ui, "The bell");
    ui.horizontal(|ui| {
        notices::bell(ui, app);
        if ui.button("Open the Notices panel").clicked() {
            app.focus_panel(&notices::PANEL_NOTICES);
        }
        if ui.button("Raise a background error").clicked() {
            app.report(
                Notice::error("The export to cloudy failed")
                    .origin(Origin::Background)
                    .details("write /photos/2026/IMG_2041.NEF: disk quota exceeded"),
            );
        }
    });
    section(ui, "The Notices panel");
    ui.label("Its content, drawn here as a preview that leaves the notices unseen; the panel itself marks what it lists seen.");
    notices::panel_preview(ui, app);
}
