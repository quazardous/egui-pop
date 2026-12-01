//! The notes page: an inline message in each severity, with long text
//! that wraps, a reason, a hint, folded details and actions; and compact
//! notes, a line after a symbol.

use egui::Ui;
use egui_pop::core::note::Note;

use super::section;

/// What the actions did.
#[derive(Debug, Default)]
pub struct State {
    retries: u32,
}

pub fn show(ui: &mut Ui, state: &mut State) {
    ui.label("A note says something in sentences inside a page: its symbol says how serious it is, its text wraps and can be selected, its details fold, and Copy copies all of it with the time it was first shown. Screen readers hear it when it appears.");
    section(ui, "Severities");
    let r = Note::error("cloudy was not added: the computer could not reach it")
        .reason("The network found no route to cloudy when it tried to enrol it as a node of this library.")
        .hint("Check that cloudy is switched on and on the same network as this computer, then try again.")
        .details("cannot enrol with cloudy: connect to 192.168.1.20:7420: No route to host (os error 113)")
        .action("Try again")
        .show(ui);
    if r.action == Some(0) {
        state.retries += 1;
    }
    if state.retries > 0 {
        ui.label(format!("Tried again {} times.", state.retries));
    }
    Note::warning(
        "The backup disk is almost full: the next copies of this library may not fit on it",
    )
    .hint("Free some room on the disk, or choose a larger one in the backup settings.")
    .show(ui);
    Note::success("The library was copied to the backup disk, and every copy was checked against its original")
        .show(ui);
    Note::info(
        "Thumbnails are made in the background while you work; the library stays usable meanwhile",
    )
    .copyable(false)
    .show(ui);
    section(ui, "Compact");
    Note::error("The folder cannot be read: permission denied for this user account")
        .compact()
        .show(ui);
    Note::warning("Three photos were skipped because their files are already in the library")
        .compact()
        .show(ui);
}
