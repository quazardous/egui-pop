//! A row's detail sheet (`Records::detail`): a Details button on each row,
//! named after the row, opens a window-modal sheet titled by the row,
//! its declared keys as label and value lines (multi-line text kept,
//! each value named "label: value"); Escape and its Close button close
//! it, leaving the Settings app open.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use egui_pop_api::admin::model::hooks::Hook;
use egui_pop_api::admin::model::{Detail, FORMAT, Manifest, Records};
use egui_pop_api::admin::{self, ADMIN, AdminPlugin, CMD_OPEN};
use egui_pop_api::dialogs;
use egui_pop_api::{App, Ctx, DefaultPlugins, Plugin, PluginError};
use egui_pop_model::commands::Origin;
use egui_pop_model::ids::PluginId;
use serde_json::json;

struct Nodes;

impl Plugin for Nodes {
    fn id(&self) -> PluginId {
        PluginId::from_static("nodes")
    }

    fn requires(&self) -> Vec<PluginId> {
        vec![PluginId::from_static("egui_pop.admin")]
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let admin = ctx.app().service(&ADMIN).expect("the admin service");
        admin.hook(
            "nodes.list",
            Hook::Records(Box::new(|| {
                vec![
                    json!({ "id": "n1", "name": "NAS", "kind": "Headless", "status": "Up 3 days\nPhotos: 120 GB free" }),
                    json!({ "id": "n2", "name": "Laptop", "kind": "Desktop", "status": null }),
                ]
            })),
        );
        let detail = || Detail::new().line("kind", "Kind").line("status", "Status");
        admin.manifest(
            Manifest::new(FORMAT)
                .scope("storage", "Storage", "disk")
                .section("storage/nodes", "Nodes", |s| {
                    s.list(
                        Records::hook("nodes", "", "nodes.list", "id")
                            .titles("name", None)
                            .detail(detail()),
                    );
                })
                .section("storage/table", "Table", |s| {
                    s.table(
                        Records::hook("table", "", "nodes.list", "id")
                            .column("name", "Name")
                            .detail(detail().title("kind")),
                    );
                }),
        );
        Ok(())
    }
}

fn harness(path: &str) -> Harness<'static, App> {
    let app = App::builder()
        .plugins(DefaultPlugins)
        .plugin(AdminPlugin)
        .plugin(Nodes)
        .build(&egui::Context::default())
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1000.0, 700.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    h.run();
    h.state_mut()
        .run(&CMD_OPEN, json!({ "path": path }), Origin::User)
        .now()
        .unwrap()
        .unwrap();
    runs(&mut h);
    h
}

fn runs(h: &mut Harness<'_, App>) {
    for _ in 0..3 {
        h.run();
    }
}

fn dialog_title(h: &Harness<'_, App>) -> Option<String> {
    let d = h.state().handle().service(&dialogs::DIALOGS).unwrap();
    d.current().map(|(_, d)| d.title().to_string())
}

#[test]
fn a_rows_details_button_opens_its_sheet_and_escape_closes_it() {
    let mut h = harness("storage/nodes");
    // One button per row, named by its row.
    h.get_by_label("Details: Laptop");
    h.get_by_label("Details: NAS").click();
    runs(&mut h);
    assert_eq!(dialog_title(&h).as_deref(), Some("NAS"));
    assert_eq!(h.query_all_by_role(Role::Dialog).count(), 1);
    // Each line named by its label and value, the line breaks kept.
    h.get_by_label("Kind: Headless");
    h.get_by_label("Status: Up 3 days\nPhotos: 120 GB free");
    egui_pop_test::assert_all_named(&h);
    h.key_press(Key::Escape);
    runs(&mut h);
    assert_eq!(dialog_title(&h), None);
    assert_eq!(h.query_all_by_role(Role::Dialog).count(), 0);
    // Escape closed the sheet, not the Settings app.
    assert!(admin::is_open(h.state().handle()));
}

#[test]
fn the_close_button_closes_it_and_an_empty_value_shows_a_dash() {
    let mut h = harness("storage/table");
    // In a table too; this sheet is titled by its title key.
    h.get_by_label("Details: Laptop").click();
    runs(&mut h);
    assert_eq!(dialog_title(&h).as_deref(), Some("Desktop"));
    h.get_by_label("Status: —");
    // The sheet's Close, not the Settings app's.
    h.get_by_role(Role::Dialog).get_by_label("Close").click();
    runs(&mut h);
    assert_eq!(dialog_title(&h), None);
}

#[test]
fn records_without_a_sheet_refuse_to_open_one() {
    let h = harness("storage/nodes");
    let app = h.state().handle().clone();
    let a = app.service(&ADMIN).unwrap();
    let plain = Records::hook("x", "", "nodes.list", "id");
    assert!(a.open_detail(&app, &plain, &json!({ "id": "n1" })).is_err());
    let with = plain.detail(Detail::new().line("kind", "Kind"));
    assert!(a.open_detail(&app, &with, &json!({ "id": "n1" })).is_ok());
}
