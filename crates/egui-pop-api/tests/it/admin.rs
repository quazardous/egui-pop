//! The administration app: the declared settings as generated pages,
//! opened by deep links, searched, edited in value scopes (a library
//! value over the user's, its origin said and its reset), the user's
//! file keeping the user's value; a manifest's section rendered from
//! data; every row a named node; the values loaded from, saved to and
//! followed in the host's store, its errors and its absence said.

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_pop_api::admin::model::hooks::Hook;
use egui_pop_api::admin::model::{
    Action, Callout, Clauses as _, Confirmation, FORMAT, Field, Manifest, Records, RowField,
    Status, Tone,
};
use egui_pop_api::admin::store::MemoryStore;
use egui_pop_api::admin::{
    self, ADMIN, AdminPlugin, CMD_OPEN, CMD_POP_OUT, CMD_RESET, CMD_SET, ExtraScope,
};
use egui_pop_api::{App, Ctx, DefaultPlugins, Plugin, PluginError};
use egui_pop_core::strings::StrKey;
use egui_pop_model::admin::ValueScope;
use egui_pop_model::commands::Origin;
use egui_pop_model::ids::{PluginId, SettingId};
use egui_pop_model::values::Descriptor;
use serde_json::{Value as Json, json};

const THREADS: SettingId = SettingId::from_static("compute.threads");
const LONG: SettingId = SettingId::from_static("compute.long");
const QUIET: SettingId = SettingId::from_static("compute.quiet");

/// The host's scopes, lowest first: a workspace's value wins over a
/// library's.
const LIBRARY: ExtraScope = ExtraScope::new(
    "library",
    StrKey::new("test-library", "This library"),
    StrKey::new("test-library-about", "while this library is open"),
);
const WORKSPACE: ExtraScope = ExtraScope::new(
    "workspace",
    StrKey::new("test-workspace", "This workspace"),
    StrKey::new("test-workspace-about", "while this workspace is open"),
);
const DEVICES: egui_pop_model::ids::CommandId =
    egui_pop_model::ids::CommandId::from_static("compute.devices");
const DISABLE: egui_pop_model::ids::CommandId =
    egui_pop_model::ids::CommandId::from_static("compute.disable");
const NODES: egui_pop_model::ids::CommandId =
    egui_pop_model::ids::CommandId::from_static("compute.nodes");
const NODE_SET: egui_pop_model::ids::CommandId =
    egui_pop_model::ids::CommandId::from_static("compute.nodeSet");
const NODE_REMOVE: egui_pop_model::ids::CommandId =
    egui_pop_model::ids::CommandId::from_static("compute.nodeRemove");

struct Compute;

impl Plugin for Compute {
    fn id(&self) -> PluginId {
        PluginId::from_static("compute")
    }

    fn title(&self) -> String {
        "Compute".into()
    }

    fn requires(&self) -> Vec<PluginId> {
        vec![PluginId::from_static("egui_pop.admin")]
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        ctx.setting(
            THREADS,
            Descriptor::int("Worker threads", 1, 64, 4)
                .description("Threads the pipeline uses.")
                .scopes(&[LIBRARY.scope, WORKSPACE.scope]),
        )?;
        ctx.setting(
            LONG,
            Descriptor::choice("Long words", &["one", "two"], "one")
                .description(
                    "A description long enough to run past the right edge of a narrow page if the row did not wrap it, which it must, so that every control of the row stays inside the page and none is cut off.",
                )
                .scopes(&[LIBRARY.scope]),
        )?;
        ctx.setting(
            QUIET,
            Descriptor::bool("Quiet fans", false).description("App-wide: no other scope."),
        )?;
        ctx.command(
            egui_pop_model::commands::CommandSpec::new(DEVICES, "Devices", "Compute").read_only(),
            |_| {
                Ok(json!({ "devices": [
                { "id": "gpu0", "name": "Main GPU", "level": "success", "speed": 12 },
                { "id": "cpu", "name": "Processor", "level": "warning", "speed": 1 }
            ], "state": { "text": "Two devices", "tone": "success" } }))
            },
        )?;
        ctx.command(
            egui_pop_model::commands::CommandSpec::new(DISABLE, "Disable a device", "Compute"),
            |call| Ok(json!({ "disabled": call.args["device"] })),
        )?;
        ctx.command(
            egui_pop_model::commands::CommandSpec::new(NODES, "Nodes", "Compute").read_only(),
            |_| {
                Ok(json!({ "nodes": [
                    { "id": "n1", "name": "Render box", "on": true, "pool": "fast",
                      "pools": [{ "value": "slow", "label": "Slow pool" }],
                      "share": 0.25, "shareText": "A quarter busy", "remote": true,
                      "state": { "icon": "success", "tone": "success", "tip": {
                          "key": "test-node-online", "text": "Online since { $since }",
                          "args": { "since": "Monday" } } } },
                    { "id": "n2", "name": "Desk", "on": false, "pool": "slow",
                      "share": 0.5, "shareText": "Half busy", "remote": false,
                      "state": { "icon": "test-admin:no-such-icon", "tone": "muted",
                          "tip": "Not reached yet" } }
                ] }))
            },
        )?;
        ctx.command(
            egui_pop_model::commands::CommandSpec::new(NODE_SET, "Set a node", "Compute"),
            |call| Ok(call.args.clone()),
        )?;
        ctx.command(
            egui_pop_model::commands::CommandSpec::new(NODE_REMOVE, "Remove a node", "Compute"),
            |call| Ok(call.args.clone()),
        )?;
        let admin = ctx.app().service(&ADMIN).expect("the admin service");
        admin.declare_scope(LIBRARY);
        admin.declare_scope(WORKSPACE);
        admin.hook(
            "compute.load",
            Hook::Status(Box::new(|| ("Idle".into(), Tone::Success))),
        );
        admin.manifest(
            Manifest::new(FORMAT)
                .scope("hardware", "Hardware", "chip")
                .section("hardware/compute", "Compute", |s| {
                    s.description("Where the pipeline runs.")
                        .callout(Callout::new("note", Tone::Info, "One device found."))
                        .group("workers", "Workers")
                        .field(Field::setting("compute.threads"))
                        .field(Field::setting("compute.missing"))
                        .status(Status::hook("load", "Load", "compute.load"))
                        .action(
                            Action::command("admin.open")
                                .title("Open the interface settings")
                                .args(json!({ "path": "interface" })),
                        );
                })
                .section("hardware/devices", "Devices", |s| {
                    s.status(Status::command(
                        "state",
                        "State",
                        "compute.devices",
                        "/state",
                    ))
                    .action(
                        Action::command("admin.close")
                            .title("Greyed")
                            .enabled("form.never", "Never available."),
                    )
                    .table(
                        Records::command("devices", "Devices", "compute.devices", "/devices", "id")
                            .column("name", "Name")
                            .column("speed", "Speed")
                            .tone("level")
                            .row_action(
                                Action::command("compute.disable")
                                    .title("Disable")
                                    .args(json!({ "device": "${row.id}" })),
                            ),
                    )
                    .list(
                        Records::command(
                            "none",
                            "Remote nodes",
                            "compute.devices",
                            "/remote",
                            "id",
                        )
                        .empty("No remote node yet.", None),
                    )
                    .action(
                        Action::command("admin.close")
                            .title("Shown when threads are many")
                            .when("form.compute.threads == 100"),
                    )
                    .field(Field::setting("compute.threads"));
                })
                .section("hardware/nodes", "Nodes", |s| {
                    let set = |key: &str| json!({ "node": "${row.id}", key: "${value}" });
                    s.table(
                        Records::command("nodes", "", "compute.nodes", "/nodes", "id")
                            .column("name", "Name")
                            .meter("share", "Load", "shareText")
                            .icon("state", "State", None)
                            .row_field(RowField::text(
                                "name",
                                "Node name",
                                "compute.nodeSet",
                                set("name"),
                            ))
                            .row_field(RowField::toggle(
                                "on",
                                "Enabled",
                                "compute.nodeSet",
                                set("on"),
                            ))
                            .row_field(
                                RowField::choice(
                                    "pool",
                                    "Pool",
                                    &[(json!("fast"), "Fast pool")],
                                    "compute.nodeSet",
                                    set("pool"),
                                )
                                .choices_from("pools"),
                            )
                            .row_action(
                                Action::command("compute.nodeRemove")
                                    .title("Remove")
                                    .args(json!({ "node": "${row.id}" }))
                                    .when("row.remote")
                                    .confirmation(
                                        Confirmation::new(
                                            "Remove ${row.name}?",
                                            "Its jobs go back to the queue.",
                                            "Remove the node",
                                        )
                                        .danger(),
                                    ),
                            ),
                    );
                }),
        );
        Ok(())
    }
}

fn app() -> App {
    App::builder()
        .plugins(DefaultPlugins)
        .plugin(AdminPlugin)
        .plugin(Compute)
        .build(&egui::Context::default())
        .unwrap()
}

fn harness() -> Harness<'static, App> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app());
    h.run();
    h
}

fn run(h: &mut Harness<'_, App>, cmd: &egui_pop_model::ids::CommandId, args: Json) -> Json {
    let out = h.state_mut().run(cmd, args, Origin::User).now().unwrap();
    h.run();
    h.run();
    out.unwrap()
}

fn threads(app: &App) -> i64 {
    app.handle().setting::<i64>(&THREADS).unwrap()
}

#[test]
fn a_library_value_wins_says_its_origin_and_leaves_the_users_file_alone() {
    let dir = std::env::temp_dir().join(format!("egui-pop-admin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut app = App::builder()
        .plugins(DefaultPlugins)
        .plugin(AdminPlugin)
        .plugin(Compute)
        .persist(&dir)
        .build(&egui::Context::default())
        .unwrap();
    let a = app.handle().service(&ADMIN).unwrap();
    // No library open: refused.
    let refused = app.run(
        &CMD_SET,
        json!({ "key": "compute.threads", "scope": "library", "value": 8 }),
        Origin::User,
    );
    assert!(refused.now().unwrap().is_err());
    a.offer(LIBRARY.scope, true);
    let ok = |r: egui_pop_api::host::Reply| r.now().unwrap().unwrap();
    ok(app.run(
        &CMD_SET,
        json!({ "key": "compute.threads", "scope": "app", "value": 6 }),
        Origin::User,
    ));
    ok(app.run(
        &CMD_SET,
        json!({ "key": "compute.threads", "scope": "library", "value": 8 }),
        Origin::User,
    ));
    assert_eq!(threads(&app), 8, "what everyone reads is the library's");
    assert_eq!(a.layers().origin("settings/compute.threads"), LIBRARY.scope);
    #[allow(
        deprecated,
        reason = "covers the deprecated export_layer until it is removed"
    )]
    let library = a.export_layer(LIBRARY.scope);
    assert_eq!(library["compute.threads"], json!(8));
    app.save().unwrap();
    let saved: String = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| std::fs::read_to_string(e.unwrap().path()).ok())
        .collect();
    assert!(saved.contains("compute.threads"), "{saved}");
    assert!(saved.contains('6') && !saved.contains('8'), "{saved}");
    // The library's reset gives the user's value back.
    ok(app.run(
        &CMD_RESET,
        json!({ "key": "compute.threads", "scope": "library" }),
        Origin::User,
    ));
    assert_eq!(threads(&app), 6);
    // A command line override is shown, never edited.
    a.set_run(app.handle(), &THREADS, json!(2)).unwrap();
    assert_eq!(threads(&app), 2);
    assert!(
        app.run(
            &CMD_SET,
            json!({ "key": "compute.threads", "scope": "run", "value": 3 }),
            Origin::User,
        )
        .now()
        .unwrap()
        .is_err()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_setting_a_manifest_places_is_not_also_generated() {
    let app = app();
    let a = app.handle().service(&ADMIN).unwrap();
    let tree = a.tree(app.handle());
    let places = |id: &str| -> Vec<String> {
        tree.fields()
            .into_iter()
            .filter(|(_, f)| f.setting_id() == Some(id))
            .map(|(path, _)| path)
            .collect()
    };
    // Placed twice by the manifest, never by its prefix.
    assert_eq!(
        places("compute.threads"),
        ["hardware/compute", "hardware/devices"]
    );
    // A setting no manifest places keeps its generated page.
    assert_eq!(places("compute.long"), ["general/compute"]);
}

#[test]
fn the_settings_open_as_generated_pages_and_deep_links_land() {
    let mut h = harness();
    let out = run(&mut h, &CMD_OPEN, json!({ "key": "compute.threads" }));
    assert_eq!(out["scope"], "hardware");
    assert_eq!(out["section"], "compute");
    assert!(admin::is_open(h.state().handle()));
    egui_pop_test::assert_all_named(&h);
    // Every row is a named node; the manifest's status and callout show.
    h.get_by_role_and_label(egui::accesskit::Role::Group, "Worker threads");
    h.get_by_label("Idle");
    h.get_by_label("One device found.");
    // A setting the manifest names that is not declared is left out,
    // and reported.
    let a = h.state().handle().service(&ADMIN).unwrap();
    assert!(
        a.diagnostics()
            .all()
            .iter()
            .any(|d| d.code == "admin-no-setting")
    );
    // The action runs its command: a deep link to a scope.
    h.get_by_label("Open the interface settings").click();
    h.run();
    h.run();
    assert_eq!(a.shown().0.as_deref(), Some("interface"));
    // A generated section by path.
    let out = run(&mut h, &CMD_OPEN, json!({ "path": "general" }));
    assert_eq!(out["scope"], "general");
    assert!(
        h.state_mut()
            .run(&CMD_OPEN, json!({ "path": "nowhere/at-all" }), Origin::User)
            .now()
            .unwrap()
            .is_err()
    );
    // Escape closes.
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(!admin::is_open(h.state().handle()));
}

#[test]
fn the_search_finds_settings_in_every_scope_and_a_row_edits_its_scope() {
    let mut h = harness();
    run(&mut h, &CMD_OPEN, json!({ "path": "general" }));
    let hint = "Search every setting";
    h.get_by_role_and_label(egui::accesskit::Role::SearchInput, hint)
        .click();
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::SearchInput, hint)
        .type_text("worker");
    h.run();
    h.run();
    // The hit, under its breadcrumb, editable in place.
    h.get_by_label("Hardware › Compute");
    h.get_by_role_and_label(egui::accesskit::Role::Group, "Worker threads");
    // A library value: the row says it is modified and where it comes
    // from.
    let a = h.state().handle().service(&ADMIN).unwrap();
    a.offer(LIBRARY.scope, true);
    a.set_in(h.state().handle(), LIBRARY.scope, &THREADS, json!(12))
        .unwrap();
    h.run();
    h.run();
    h.get_by_role_and_label(
        egui::accesskit::Role::Group,
        "Worker threads, modified, This library",
    );
    h.get_by_label("Where Worker threads is set");
    egui_pop_test::assert_all_named(&h);
    // Escape lets go of the search field first (egui-pop's Escape order),
    // then clears the search, then closes.
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(a.shown().2, "worker");
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(admin::is_open(h.state().handle()));
    assert_eq!(a.shown().2, "");
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(!admin::is_open(h.state().handle()));
}

#[test]
fn pop_out_is_remembered() {
    let mut h = harness();
    run(&mut h, &CMD_OPEN, json!({}));
    assert!(!admin::in_window(h.state().handle()));
    run(&mut h, &CMD_POP_OUT, json!({}));
    assert!(admin::in_window(h.state().handle()));
    run(&mut h, &CMD_OPEN, json!({ "mode": "overlay" }));
    assert!(!admin::in_window(h.state().handle()));
}

#[test]
fn rows_keep_their_controls_inside_the_page() {
    let width = 640.0;
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, 600.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app());
    h.run();
    let a = h.state().handle().service(&ADMIN).unwrap();
    a.offer(LIBRARY.scope, true);
    a.set_in(h.state().handle(), LIBRARY.scope, &LONG, json!("two"))
        .unwrap();
    let inside = |h: &Harness<'_, App>, what: &str| {
        let right = width - 1.0;
        for label in [
            "Reset Long words".to_string(),
            "Where Long words is set".to_string(),
        ] {
            let r = h.get_by_label(&label).rect();
            assert!(
                r.max.x <= right,
                "{what}: `{label}` ends at {} past the page ({right})",
                r.max.x
            );
        }
    };
    // On its page, and among the search's hits.
    run(&mut h, &CMD_OPEN, json!({ "key": "compute.long" }));
    h.run();
    inside(&h, "page");
    let hint = "Search every setting";
    h.get_by_role_and_label(egui::accesskit::Role::SearchInput, hint)
        .click();
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::SearchInput, hint)
        .type_text("long");
    h.run();
    h.run();
    inside(&h, "search");
}

#[test]
fn records_and_statuses_read_commands_and_clauses_apply() {
    let mut h = harness();
    run(&mut h, &CMD_OPEN, json!({ "path": "hardware/devices" }));
    for _ in 0..3 {
        h.run();
    }
    // The status and the table read the read-only command.
    h.get_by_label("Two devices");
    h.get_by_label("Main GPU");
    h.get_by_label("Processor");
    // An empty source says so.
    h.get_by_label("No remote node yet.");
    // `when` hides, `enabled` greys.
    assert!(h.query_by_label("Shown when threads are many").is_none());
    assert!(h.get_by_label("Greyed").accesskit_node().is_disabled());
    egui_pop_test::assert_all_named(&h);
    // A row action runs with its row's values.
    h.get_all_by_label("Disable").next().unwrap().click();
    h.run();
    h.run();
    let last = h
        .state()
        .handle()
        .history()
        .into_iter()
        .rev()
        .find(|r| r.id == DISABLE)
        .expect("the row action ran");
    assert_eq!(last.args, json!({ "device": "gpu0" }));
    let a = h.state().handle().service(&ADMIN).unwrap();
    assert!(
        a.diagnostics()
            .all()
            .iter()
            .all(|d| d.code != "admin-bad-clause")
    );
}

#[test]
fn a_refresh_keeps_the_rows_shown_marked_until_the_new_answer() {
    let mut h = harness();
    run(&mut h, &CMD_OPEN, json!({ "path": "hardware/devices" }));
    for _ in 0..3 {
        h.run();
    }
    h.get_by_label("Main GPU");
    let a = h.state().handle().service(&ADMIN).unwrap();
    let ran = |h: &Harness<'_, App>| {
        h.state()
            .handle()
            .history()
            .iter()
            .filter(|r| r.id == DEVICES)
            .count()
    };
    let before = ran(&h);
    a.refresh();
    // Frame by frame: the rows never leave the page while they are read
    // again; the list says it is refreshing until the answer comes.
    let mut marked = false;
    for _ in 0..6 {
        h.step();
        assert!(
            h.query_all_by_label("Main GPU").next().is_some(),
            "a refresh blanked the list"
        );
        assert!(
            h.query_all_by_label("Two devices").next().is_some(),
            "nor its status"
        );
        marked |= h.query_all_by_label("Refreshing…").next().is_some();
    }
    assert!(marked, "the list said it was refreshing");
    h.run();
    assert!(ran(&h) > before, "the command was read again");
    assert!(!a.refreshing(DEVICES.as_str(), &Json::Null));
    assert!(h.query_all_by_label("Refreshing…").next().is_none());
    h.get_by_label("Main GPU");
}

fn last_run(h: &Harness<'_, App>, id: &egui_pop_model::ids::CommandId) -> Option<Json> {
    h.state()
        .handle()
        .history()
        .into_iter()
        .rev()
        .find(|r| r.id == *id)
        .map(|r| r.args)
}

#[test]
fn row_fields_write_through_their_command_and_actions_confirm_first() {
    let mut h = harness();
    run(&mut h, &CMD_OPEN, json!({ "path": "hardware/nodes/n2" }));
    for _ in 0..3 {
        h.run();
    }
    // The meter, a choice from the declared and the record's choices.
    h.get_by_label("Load: A quarter busy");
    h.get_by_label("Load: Half busy");
    h.get(
        egui_kittest::kittest::By::new()
            .role(egui::accesskit::Role::ComboBox)
            .label("Pool")
            .value("Fast pool"),
    );
    egui_pop_test::assert_all_named(&h);
    // A toggle writes the row's id and the new value.
    h.get_all_by_role_and_label(egui::accesskit::Role::CheckBox, "Enabled")
        .next()
        .unwrap()
        .click();
    h.run();
    h.run();
    assert_eq!(
        last_run(&h, &NODE_SET),
        Some(json!({ "node": "n1", "on": false }))
    );
    // A text is written when left.
    macro_rules! edit {
        () => {
            h.get_all_by_role_and_label(egui::accesskit::Role::TextInput, "Node name")
                .nth(1)
                .unwrap()
        };
    }
    edit!().click();
    h.run();
    h.key_press(egui::Key::End);
    edit!().type_text(" 2");
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.run();
    assert_eq!(
        last_run(&h, &NODE_SET),
        Some(json!({ "node": "n2", "name": "Desk 2" }))
    );
    // `when` reads the row: only the remote node can be removed, and
    // only after its confirmation.
    assert_eq!(h.get_all_by_label("Remove").count(), 1);
    h.get_by_label("Remove").click();
    h.run();
    h.run();
    assert!(last_run(&h, &NODE_REMOVE).is_none(), "asked first");
    h.get_by_label("Remove Render box?");
    h.get_by_label("Remove the node").click();
    h.run();
    h.run();
    assert_eq!(last_run(&h, &NODE_REMOVE), Some(json!({ "node": "n1" })));
}

#[test]
fn an_icon_cell_is_named_by_its_reason_shown_on_hover() {
    let mut h = harness();
    h.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
    run(&mut h, &CMD_OPEN, json!({ "path": "hardware/nodes" }));
    for _ in 0..3 {
        h.run();
    }
    // The accessible name is the tooltip's text: a keyed text with its
    // argument, and a plain one.
    let online = || {
        egui_kittest::kittest::By::new()
            .role(egui::accesskit::Role::Image)
            .label("Online since Monday")
    };
    h.get(online());
    h.get(
        egui_kittest::kittest::By::new()
            .role(egui::accesskit::Role::Image)
            .label("Not reached yet"),
    );
    egui_pop_test::assert_all_named(&h);
    assert_eq!(h.get_all_by_label("Online since Monday").count(), 1);
    // Hovered, it shows its reason.
    h.get(online()).hover();
    for _ in 0..4 {
        h.run();
    }
    assert_eq!(
        h.get_all_by_label("Online since Monday").count(),
        2,
        "the tooltip shows the reason"
    );
    // An unknown name is drawn as the placeholder, still named, and
    // reported once with the column that drew it.
    let unknown = egui_pop_core::icon::registry::unknown();
    let u = unknown
        .iter()
        .find(|u| u.name == "test-admin:no-such-icon")
        .expect("the unknown icon is reported");
    assert_eq!(u.surfaces, vec!["admin table column state".to_string()]);
    let drawn = egui_pop_core::icon::registry::drawn(&h.ctx);
    assert!(
        drawn
            .iter()
            .any(|d| d.label == "Not reached yet" && d.icon == "test-admin:no-such-icon"),
        "{drawn:?}"
    );
}

#[test]
fn ctrl_comma_opens_the_settings_app_with_the_window_s_own_pages() {
    use egui::{Key, Modifiers};
    use egui_pop_api::app::CMD_UNDO;
    use egui_pop_api::settings_window::{self, SHORTCUTS};
    // `DefaultPlugins` alone: the Settings app comes with them.
    let app = App::builder()
        .plugins(DefaultPlugins)
        .build(&egui::Context::default())
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::Comma);
    h.run();
    let handle = h.state().handle().clone();
    assert!(admin::is_open(&handle));
    assert!(!settings_window::is_open(&handle));
    // The shortcuts, gestures, fonts and Advanced pages are its own; the
    // text settings show once, on the Fonts page.
    let a = handle.service(&ADMIN).unwrap();
    let tree = a.tree(&handle);
    for path in [
        "input/shortcuts",
        "input/gestures",
        "interface/fonts",
        "general/advanced",
    ] {
        assert!(tree.section(path).is_some(), "{path}");
    }
    assert!(
        tree.fields()
            .iter()
            .all(|(_, f)| f.setting_id() != Some("appearance.font_ui")),
        "the Fonts page edits the families"
    );
    // Keys captured on its shortcuts page: Escape cancels the capture and
    // leaves the app open.
    run(&mut h, &CMD_OPEN, json!({ "path": "input/shortcuts" }));
    assert_eq!(a.shown().1.as_deref(), Some("shortcuts"));
    assert!(h.query_all_by_label(SHORTCUTS).count() > 0);
    h.get_by_label("Change the keys of Edit: Undo").click();
    h.run();
    h.run();
    assert!(handle.keys_captured());
    h.key_press(Key::Escape);
    h.run();
    h.run();
    assert!(admin::is_open(&handle), "the capture's Escape");
    assert!(!handle.keys_captured());
    assert_eq!(handle.keys_for(&CMD_UNDO), ["Ctrl+Z"]);
    egui_pop_test::assert_all_named(&h);
    // Advanced opens the settings window in its place.
    run(&mut h, &CMD_OPEN, json!({ "path": "general/advanced" }));
    h.get_by_label("Open the settings window…").click();
    h.run();
    h.run();
    assert!(settings_window::is_open(&handle));
    assert!(!admin::is_open(&handle));
    // `Ctrl+,` again: the Settings app, the window closed.
    run(&mut h, &settings_window::CMD_SETTINGS, json!({}));
    assert!(admin::is_open(&handle));
    assert!(!settings_window::is_open(&handle));
}

const DIVIDER: &str = "Resize the sections";

/// The divider's width as it says it (the tree's width).
fn divider_value(h: &Harness<'_, App>) -> f64 {
    h.get_by_role_and_label(egui::accesskit::Role::Splitter, DIVIDER)
        .accesskit_node()
        .numeric_value()
        .unwrap()
}

/// Drags from a point by so much, and lets go.
fn drag(h: &mut Harness<'_, App>, from: egui::Pos2, by: egui::Vec2) {
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    for i in 1..=4 {
        h.hover_at(from + by * (i as f32 / 4.0));
        h.run();
    }
    h.drop_at(from + by);
    h.run();
    h.run();
}

#[test]
fn the_tree_and_the_page_fit_a_narrow_and_a_wide_window() {
    for width in [420.0, 1100.0] {
        let mut h = Harness::builder()
            .with_size(egui::vec2(width, 600.0))
            .build_ui_state(|ui, app: &mut App| app.show(ui), app());
        h.run();
        let a = h.state().handle().service(&ADMIN).unwrap();
        a.offer(LIBRARY.scope, true);
        a.set_in(h.state().handle(), LIBRARY.scope, &LONG, json!("two"))
            .unwrap();
        run(&mut h, &CMD_OPEN, json!({ "key": "compute.long" }));
        h.run();
        let right = width - 1.0;
        // The scopes are in the tree, on the left, inside the window,
        // with their sections nested.
        h.get_by_role_and_label(egui::accesskit::Role::Tree, "Sections");
        let divider = h
            .get_by_role_and_label(egui::accesskit::Role::Splitter, DIVIDER)
            .rect();
        let r = h.get_by_label("Hardware").rect();
        assert!(
            r.max.x <= divider.min.x,
            "{width}: `Hardware` ends at {} past the divider ({})",
            r.max.x,
            divider.min.x
        );
        // The page is right of the divider and keeps inside the window:
        // its controls, and its text wrapped.
        for label in ["Reset Long words", "Where Long words is set"] {
            let r = h.get_by_label(label).rect();
            assert!(
                r.min.x >= divider.max.x && r.max.x <= right,
                "{width}: `{label}` at {r:?}, the page runs from {} to {right}",
                divider.max.x
            );
        }
        let description = h.get_by_label_contains("so that every control of the row stays inside");
        assert!(
            description.rect().max.x <= right,
            "{width}: the description is cut at {right}: {:?}",
            description.rect()
        );
        // The top row too.
        let close = h.get_by_label("Close").rect();
        assert!(close.max.x <= right, "{width}: Close at {close:?}");
        egui_pop_test::assert_all_named(&h);
    }
}

#[test]
fn the_divider_sets_the_tree_s_width_and_it_is_kept_across_a_reopen() {
    let dir = std::env::temp_dir().join(format!("egui-pop-admin-nav-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let build = || {
        App::builder()
            .plugins(DefaultPlugins)
            .plugin(AdminPlugin)
            .plugin(Compute)
            .persist(&dir)
            .build(&egui::Context::default())
            .unwrap()
    };
    let harness = |app: App| {
        let mut h = Harness::builder()
            .with_size(egui::vec2(1100.0, 720.0))
            .build_ui_state(|ui, app: &mut App| app.show(ui), app);
        h.run();
        let a = h.state().handle().service(&ADMIN).unwrap();
        a.offer(LIBRARY.scope, true);
        a.set_in(h.state().handle(), LIBRARY.scope, &LONG, json!("two"))
            .unwrap();
        run(&mut h, &CMD_OPEN, json!({ "key": "compute.long" }));
        h
    };
    let mut h = harness(build());
    assert_eq!(divider_value(&h), f64::from(admin::NAV_WIDTH_DEFAULT));
    let page_before = h.get_by_label("Reset Long words").rect();
    let line = h
        .get_by_role_and_label(egui::accesskit::Role::Splitter, DIVIDER)
        .rect();
    drag(&mut h, line.center(), egui::vec2(80.0, 0.0));
    assert_eq!(
        divider_value(&h),
        f64::from(admin::NAV_WIDTH_DEFAULT) + 80.0
    );
    assert_eq!(
        admin::nav_width(h.state().handle()),
        admin::NAV_WIDTH_DEFAULT + 80.0
    );
    // The page gave the tree its room: its right edge stays, its left
    // edge moved.
    let page_after = h.get_by_label("Reset Long words").rect();
    assert!((page_after.max.x - page_before.max.x).abs() < 1.0);
    let moved = h
        .get_by_role_and_label(egui::accesskit::Role::Splitter, DIVIDER)
        .rect();
    assert!((moved.center().x - line.center().x - 80.0).abs() < 1.0);
    // Closed and opened again: the same width.
    run(&mut h, &admin::CMD_CLOSE, json!({}));
    assert!(!admin::is_open(h.state().handle()));
    run(&mut h, &CMD_OPEN, json!({ "path": "general" }));
    assert_eq!(
        divider_value(&h),
        f64::from(admin::NAV_WIDTH_DEFAULT) + 80.0
    );
    // The keyboard moves it too, and Enter gives the default back.
    h.get_by_role_and_label(egui::accesskit::Role::Splitter, DIVIDER)
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.run();
    assert_eq!(divider_value(&h), f64::from(admin::NAV_WIDTH_DEFAULT));
    drag(&mut h, line.center(), egui::vec2(-40.0, 0.0));
    let kept = admin::NAV_WIDTH_DEFAULT - 40.0;
    assert_eq!(divider_value(&h), f64::from(kept));
    // Saved, and read back by the next run.
    h.state().save().unwrap();
    drop(h);
    let h = harness(build());
    assert_eq!(divider_value(&h), f64::from(kept));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_tree_nests_each_scope_s_sections_and_choosing_one_shows_its_page() {
    let mut h = harness();
    run(&mut h, &CMD_OPEN, json!({ "path": "general" }));
    let a = h.state().handle().service(&ADMIN).unwrap();
    // A scope's row shows its first section.
    h.get_by_label("Hardware").click();
    h.run();
    h.run();
    assert_eq!(a.shown().0.as_deref(), Some("hardware"));
    // The sections are listed under their scope, below it and indented.
    let scope = h.get_by_label("Hardware").rect();
    let devices = h.get_by_label("Devices").rect();
    assert!(devices.min.y > scope.max.y && devices.min.x > scope.min.x);
    h.get_by_label("Devices").click();
    h.run();
    h.run();
    assert_eq!(a.shown().1.as_deref(), Some("devices"));
}

#[test]
fn an_app_wide_setting_has_no_set_for_and_an_opted_in_one_names_the_host_s_scopes() {
    let mut h = harness();
    let a = h.state().handle().service(&ADMIN).unwrap();
    a.offer(LIBRARY.scope, true);
    a.offer(WORKSPACE.scope, true);
    run(&mut h, &CMD_OPEN, json!({ "key": "compute.long" }));
    // App-wide (no scope opted into): its editor and reset, no choice.
    h.get_by_role_and_label(egui::accesskit::Role::Group, "Quiet fans");
    h.get_by_label("Reset Quiet fans");
    assert!(h.query_by_label("Where Quiet fans is set").is_none());
    // Opted into the library only: the labelled choice, the app's and
    // the library's, never the workspace's.
    h.get_by_label("Set for");
    h.get_by_label("Where Long words is set").click();
    h.run();
    h.run();
    h.get_by_label("This library");
    assert!(h.query_by_label("This workspace").is_none());
    egui_pop_test::assert_all_named(&h);
    // Refused for a scope it did not opt into.
    assert!(
        a.set_in(h.state().handle(), WORKSPACE.scope, &LONG, json!("two"))
            .is_err()
    );
    assert!(
        a.set_in(h.state().handle(), LIBRARY.scope, &QUIET, json!(true))
            .is_err()
    );
}

#[test]
fn the_later_declared_scope_wins_when_several_hold_a_value() {
    let app = app();
    let a = app.handle().service(&ADMIN).unwrap();
    assert_eq!(a.extra_scopes(), vec![LIBRARY, WORKSPACE]);
    a.offer(WORKSPACE.scope, true);
    a.offer(LIBRARY.scope, true);
    assert_eq!(
        a.offered(),
        vec![ValueScope::App, LIBRARY.scope, WORKSPACE.scope]
    );
    a.set_in(app.handle(), ValueScope::App, &THREADS, json!(6))
        .unwrap();
    a.set_in(app.handle(), WORKSPACE.scope, &THREADS, json!(9))
        .unwrap();
    a.set_in(app.handle(), LIBRARY.scope, &THREADS, json!(8))
        .unwrap();
    assert_eq!(threads(&app), 9, "the workspace's, over the library's");
    assert_eq!(
        a.layers().origin("settings/compute.threads"),
        WORKSPACE.scope
    );
    a.clear_in(app.handle(), WORKSPACE.scope, &THREADS).unwrap();
    assert_eq!(threads(&app), 8, "then the library's");
    a.clear_in(app.handle(), LIBRARY.scope, &THREADS).unwrap();
    assert_eq!(threads(&app), 6, "then the app's");
}

/// Runs passes until `done` holds, the store's worker saving away from
/// the UI thread; fails past a deadline.
fn until(h: &mut Harness<'_, App>, what: &str, done: impl Fn(&Harness<'_, App>) -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !done(h) {
        assert!(std::time::Instant::now() < deadline, "timed out: {what}");
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.run();
    }
}

#[test]
fn the_values_round_trip_through_the_host_s_store() {
    let store = MemoryStore::new(&[ValueScope::App, LIBRARY.scope])
        .with(
            ValueScope::App,
            [("compute.threads".into(), json!(5))].into(),
        )
        .with(LIBRARY.scope, [("compute.threads".into(), json!(7))].into());
    let mut h = harness();
    let a = h.state().handle().service(&ADMIN).unwrap();
    a.attach_store(store.clone());
    h.run();
    assert_eq!(threads(h.state()), 5, "the user's own, loaded");
    assert!(
        store.saves().is_empty(),
        "what was loaded is not saved back"
    );
    a.offer(LIBRARY.scope, true);
    h.run();
    assert_eq!(threads(h.state()), 7, "the library's, loaded once offered");
    run(
        &mut h,
        &CMD_SET,
        json!({ "key": "compute.threads", "scope": "app", "value": 6 }),
    );
    run(
        &mut h,
        &CMD_SET,
        json!({ "key": "compute.threads", "scope": "library", "value": 9 }),
    );
    until(&mut h, "both scopes saved", |_| {
        store.values(ValueScope::App).get("compute.threads") == Some(&json!(6))
            && store.values(LIBRARY.scope).get("compute.threads") == Some(&json!(9))
    });
    // Back to the default: taken out of the store.
    run(
        &mut h,
        &CMD_RESET,
        json!({ "key": "compute.threads", "scope": "app" }),
    );
    until(&mut h, "the reset saved", |_| {
        !store
            .values(ValueScope::App)
            .contains_key("compute.threads")
    });
    assert!(!a.saving() || a.store_errors().is_empty());
}

#[test]
fn a_change_made_elsewhere_updates_the_window_and_is_not_written_back() {
    let store = MemoryStore::new(&[ValueScope::App]);
    let mut h = harness();
    let a = h.state().handle().service(&ADMIN).unwrap();
    a.attach_store(store.clone());
    run(&mut h, &CMD_OPEN, json!({ "key": "compute.threads" }));
    store.change(
        ValueScope::App,
        [("compute.threads".into(), Some(json!(11)))].into(),
    );
    h.run();
    h.run();
    assert_eq!(threads(h.state()), 11);
    // The row says its value is no longer the default.
    h.get_by_role_and_label(egui::accesskit::Role::Group, "Worker threads, modified");
    assert!(store.saves().is_empty(), "nothing goes back to the store");
}

#[test]
fn a_failing_save_is_shown_in_the_window() {
    let store = MemoryStore::new(&[ValueScope::App]);
    store.fail_saves(Some("the disk is full"));
    let mut h = harness();
    let a = h.state().handle().service(&ADMIN).unwrap();
    a.attach_store(store.clone());
    run(&mut h, &CMD_OPEN, json!({ "key": "compute.threads" }));
    assert!(
        h.query_by_label_contains("Changes made here last")
            .is_none()
    );
    run(
        &mut h,
        &CMD_SET,
        json!({ "key": "compute.threads", "scope": "app", "value": 3 }),
    );
    let shown = "Settings not kept: app: the disk is full";
    until(&mut h, "the error shown", |h| {
        h.query_by_label(shown).is_some()
    });
    // A save that succeeds clears it.
    store.fail_saves(None);
    run(
        &mut h,
        &CMD_SET,
        json!({ "key": "compute.threads", "scope": "app", "value": 5 }),
    );
    until(&mut h, "the error cleared", |h| {
        h.query_by_label(shown).is_none()
    });
    assert_eq!(store.values(ValueScope::App)["compute.threads"], json!(5));
}

#[test]
fn without_a_store_the_window_says_the_values_last_the_session() {
    let mut h = harness();
    run(&mut h, &CMD_OPEN, json!({ "key": "compute.threads" }));
    h.get_by_label("Changes made here last this session only: nothing keeps them.");
    egui_pop_test::assert_all_named(&h);
}

/// A read asked of [`Gated`]: its command, and where its answer goes.
type Ask = (String, std::sync::mpsc::Sender<Json>);

/// A host's transport whose reads wait for the test to answer them.
struct Gated {
    asked: std::sync::Mutex<std::sync::mpsc::Sender<Ask>>,
}

impl egui_pop_api::reads::ReadTransport for Gated {
    fn serves(&self, command: &str) -> bool {
        command.starts_with("disk.")
    }
    fn read(&self, command: &str, _: &Json) -> Result<Json, String> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.asked
            .lock()
            .unwrap()
            .send((command.into(), tx))
            .map_err(|e| e.to_string())?;
        rx.recv_timeout(std::time::Duration::from_secs(10))
            .map_err(|e| e.to_string())
    }
}

struct Disks;

impl Plugin for Disks {
    fn id(&self) -> PluginId {
        PluginId::from_static("disks")
    }

    fn title(&self) -> String {
        "Disks".into()
    }

    fn requires(&self) -> Vec<PluginId> {
        vec![PluginId::from_static("egui_pop.admin")]
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let admin = ctx.app().service(&ADMIN).expect("the admin service");
        admin.manifest(
            Manifest::new(FORMAT)
                .scope("storage", "Storage", "disk")
                .section("storage/volumes", "Volumes", |s| {
                    s.status(Status::command("use", "In use", "disk.use", "/summary"))
                        .table(
                            Records::command("disks", "Disks", "disk.list", "/disks", "id")
                                .column("name", "Name")
                                .column("free", "Free"),
                        );
                }),
        );
        Ok(())
    }
}

type Asked = std::sync::mpsc::Receiver<Ask>;

fn disks() -> (
    Harness<'static, App>,
    std::sync::Arc<egui_pop_api::reads::ReadKernel>,
    Asked,
) {
    use egui_pop_api::reads::{ReadKernel, ReadPolicy};
    let (tx, rx) = std::sync::mpsc::channel();
    let kernel = std::sync::Arc::new(ReadKernel::new(std::sync::Arc::new(Gated {
        asked: std::sync::Mutex::new(tx),
    })));
    kernel.policy("disk.list", ReadPolicy::new().invalidated_by(&["disk.*"]));
    let app = App::builder()
        .plugins(DefaultPlugins)
        .plugin(AdminPlugin)
        .plugin(Disks)
        .build(&egui::Context::default())
        .unwrap();
    app.handle()
        .service(&ADMIN)
        .unwrap()
        .attach_reads(kernel.clone());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    h.step();
    (h, kernel, rx)
}

/// Answers the reads asked of `rx` until both are, with `answer`, and
/// waits for them to land.
fn answer_reads(rx: &Asked, k: &egui_pop_api::reads::ReadKernel, answer: impl Fn(&str) -> Json) {
    while let Ok((command, tx)) = rx.recv_timeout(std::time::Duration::from_millis(200)) {
        tx.send(answer(&command)).unwrap();
    }
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while k.in_flight() > 0 {
        assert!(std::time::Instant::now() < until, "a read never landed");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

fn disk_answer(command: &str, free: &str) -> Json {
    match command {
        "disk.use" => json!({ "summary": { "text": "Caches hold 3 GB", "tone": "info" } }),
        _ => json!({ "disks": [
            { "id": "a", "name": "Archive", "free": free },
            { "id": "b", "name": "Scratch", "free": "9 GB" }
        ] }),
    }
}

#[test]
fn kernel_reads_draw_the_labels_at_once_and_fill_in_without_blanking() {
    let (mut h, k, rx) = disks();
    let a = h.state().handle().service(&ADMIN).unwrap();
    run(&mut h, &CMD_OPEN, json!({ "path": "storage/volumes" }));
    // Frame 0 of the page: the reads are in flight on the kernel's
    // threads, the frame did not wait for them: the labels are drawn,
    // the values not yet.
    h.get_by_label("In use");
    h.get_by_label("Disks");
    assert!(h.query_all_by_label("Archive").next().is_none());
    assert!(k.in_flight() > 0, "read away from the UI thread");
    answer_reads(&rx, &k, |c| disk_answer(c, "1 GB"));
    h.run();
    h.get_by_label("Caches hold 3 GB");
    h.get_by_label("Archive");
    h.get_by_label("1 GB");
    let before = k.fetches();
    // A disk event: the list is read again, its rows kept meanwhile.
    k.event("disk.changed");
    for _ in 0..4 {
        h.step();
        assert!(
            h.query_all_by_label("Archive").next().is_some(),
            "a refresh blanked the list"
        );
        h.get_by_label("Caches hold 3 GB");
    }
    assert!(a.refreshing("disk.list", &Json::Null));
    h.get_by_label("Refreshing…");
    answer_reads(&rx, &k, |c| disk_answer(c, "2 GB"));
    h.run();
    h.get_by_label("2 GB");
    assert!(h.query_all_by_label("1 GB").next().is_none());
    assert!(h.query_all_by_label("Refreshing…").next().is_none());
    assert_eq!(k.fetches(), before + 1, "only the list was read again");
}
