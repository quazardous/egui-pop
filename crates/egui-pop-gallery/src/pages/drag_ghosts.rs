//! The drag ghosts page: what a drag carries under the pointer, from the
//! kit, as the drag session paints it (`egui_pop::api::bus::drag`): a
//! photo's thumbnail, a stack of several with their count, an object's
//! icon and name; each with the verdict of the target it hovers, a
//! symbol on its corner (add, move, copy, tag, link, or refused).

use egui::{Color32, ColorImage, Pos2, Sense, TextureHandle, TextureOptions, Ui, Vec2};
use egui_pop::api::bus::drag::{self, Action, Ghost, Verdict};

use super::section;

/// The page's picture: one thumbnail, made once.
#[derive(Default)]
pub struct State {
    thumb: Option<TextureHandle>,
}

impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("State").finish_non_exhaustive()
    }
}

/// A warm gradient, 3:2, standing for a photo.
fn thumb(ui: &Ui, state: &mut State) -> (egui::TextureId, Vec2) {
    let texture = state.thumb.get_or_insert_with(|| {
        let (w, h) = (48, 32);
        let pixels = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                Color32::from_rgb(
                    (150 + x * 2) as u8,
                    (90 + y * 2) as u8,
                    (70 + (x + y)) as u8,
                )
            })
            .collect();
        ui.ctx().load_texture(
            "gallery.drag-ghosts.thumb",
            ColorImage::new([w, h], pixels),
            TextureOptions::LINEAR,
        )
    });
    (texture.id(), Vec2::new(48.0, 32.0))
}

/// One row of ghosts, each painted where a pointer would be.
fn row(ui: &mut Ui, ghosts: &[(Ghost, Option<Verdict>)]) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 110.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let mut x = rect.left() + 8.0;
    for (ghost, verdict) in ghosts {
        let at = Pos2::new(x, rect.top() + 4.0);
        let took = drag::paint_ghost(&painter, at, ghost, *verdict);
        x = took.right().max(at.x + 60.0) + 40.0;
    }
}

pub fn show(ui: &mut Ui, state: &mut State) {
    ui.label("A drag carries its ghost beside the pointer: the source says what it is when the drag starts, the target it hovers says what a drop would do. The symbol on the ghost's corner comes first; the title of the action, or the reason of a refusal, shows in a tooltip under it (a refusal's at once, an action's after a short pause). The hovered target is outlined, in the accent where it takes the drag and in red where it does not.");
    let first = Some(thumb(ui, state));
    section(ui, "Photos");
    row(
        ui,
        &[
            (Ghost::thumbs(first, 1), None),
            (Ghost::thumbs(first, 3), None),
            (
                Ghost::thumbs(first, 12),
                Some(Verdict::Takes(Some(Action::Add))),
            ),
            (
                Ghost::thumbs(first, 2),
                Some(Verdict::Takes(Some(Action::Move))),
            ),
            (Ghost::thumbs(None, 5), Some(Verdict::Refuses)),
        ],
    );
    section(ui, "Objects");
    row(
        ui,
        &[
            (
                Ghost::object("phosphor:tag", "sea"),
                Some(Verdict::Takes(Some(Action::Tag))),
            ),
            (
                Ghost::object("folder", "Japan"),
                Some(Verdict::Takes(Some(Action::Move))),
            ),
            (
                Ghost::object("phosphor:images", "Trip"),
                Some(Verdict::Takes(Some(Action::Link))),
            ),
            (Ghost::object("folder", "Japan"), Some(Verdict::Refuses)),
        ],
    );
}
