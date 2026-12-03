//! A row's detail sheet ([`Records::detail`]): a window-modal sheet over
//! the window it is opened from, listing the row's declared keys as
//! label and value lines, multi-line text kept. Its Close button and
//! Escape close it.

use egui::Ui;
use egui::accesskit::Role;
use egui_pop_core::a11y;
use egui_pop_core::theme::Tokens;
use egui_pop_model::admin::{CellText, Records, cell_text};
use serde_json::{Value as Json, json};

use super::Admin;
use super::shell::{builtin_text, cell_words};
use crate::app::AppHandle;
use crate::dialogs::{Custom, CustomPass, DIALOGS};

/// A detail sheet's size, in points (capped to its window).
const SIZE: [f32; 2] = [480.0, 360.0];

/// What a line shows for an empty value.
const NO_VALUE: &str = "—";

impl Admin {
    /// Opens the detail sheet of `row`, one of `records`' rows, over the
    /// window drawn (or the one whose command opened it): the sheet
    /// [`Records::detail`] declares, its title the row's, each line a
    /// label over its value. Returns the dialog's id; refused when the
    /// records declare no sheet or there are no dialogs.
    pub fn open_detail(
        &self,
        app: &AppHandle,
        records: &Records,
        row: &Json,
    ) -> Result<u64, String> {
        if records.detail.is_none() {
            return Err(format!(
                "the records `{}` declare no detail sheet",
                records.meta.id
            ));
        }
        let dialogs = app
            .service(&DIALOGS)
            .ok_or("a detail sheet needs the dialogs plugin")?;
        let title = records.detail_title(row);
        let custom = Custom::closing(&title).size(SIZE[0], SIZE[1]);
        let (records, row) = (records.clone(), row.clone());
        dialogs.open_custom(app, custom, move |ui, app, pass| {
            sheet(ui, app, &records, &row, pass);
        })
    }
}

/// A record's value as words: a keyed text in the interface's language,
/// anything else written out ([`cell_text`]).
fn value_words(ctx: &egui::Context, v: &Json) -> String {
    match serde_json::from_value::<CellText>(v.clone()) {
        Ok(t @ CellText::Key { .. }) if v.is_object() => cell_words(ctx, &t),
        _ => cell_text(v),
    }
}

/// The sheet's lines: each declared key's label and value.
fn lines(
    ctx: &egui::Context,
    app: &AppHandle,
    records: &Records,
    row: &Json,
) -> Vec<(String, String)> {
    records
        .detail
        .iter()
        .flat_map(|d| &d.lines)
        .map(|l| {
            let value = value_words(ctx, &row[l.key.as_str()]);
            (builtin_text(ctx, app, &l.title), value)
        })
        .collect()
}

/// The sheet's body: each line its label (muted) over its value, which
/// wraps, keeps its line breaks, and can be selected and copied. Each
/// value is named "label: value" for assistive technology.
fn sheet(ui: &mut Ui, app: &AppHandle, records: &Records, row: &Json, pass: &mut CustomPass) {
    let ctx = ui.ctx().clone();
    let t = Tokens::of(&ctx);
    let lines = lines(&ctx, app, records, row);
    egui::ScrollArea::vertical()
        .id_salt(("egui_pop.admin.detail", &records.meta.id))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (title, value) in &lines {
                ui.weak(title);
                let shown = if value.is_empty() { NO_VALUE } else { value };
                let resp = ui.add(egui::Label::new(shown).wrap().selectable(true));
                a11y::name(&resp, Role::Label, &format!("{title}: {shown}"));
                ui.add_space(t.space.s);
            }
        });
    pass.describe(json!({
        "records": records.meta.id,
        "row": cell_text(&row[records.key.as_str()]),
        "lines": lines
            .iter()
            .map(|(title, value)| json!({ "title": title, "value": value }))
            .collect::<Vec<_>>(),
    }));
}
