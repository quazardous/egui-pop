//! The gallery renders every page under every theme, and its pages are the
//! snapshot fixtures (`tests/snapshots/`, thresholds in `kittest.toml`).
//! Regenerate with `UPDATE_SNAPSHOTS=1 cargo test -p egui-pop-gallery`.
//!
//! A shot is cut to what it tests (`shot.rs`): a page's to the page's
//! region, the bars around it in a suite of their own
//! (`the_bars_have_their_own_snapshots`, `chrome-*`).

// A submenu item in a menu drawn by hand: pointer, keyboard, Escape.
mod hand_submenu;
// Inputs keeping to a narrow panel, a picture at two widths.
mod input_widths;
// Every overlay opened and closed in the registry (ADR 0029).
mod overlays_bus;
// The detached windows' drop frames, a picture of each window.
mod window_drop;
// A second window with a workbench of its own, a picture of that window.
mod window_workbench;

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_pop::api::dialogs::ButtonOrder;
use egui_pop::model::ids::StoryId;
use egui_pop::theme::{BUILT_IN_THEMES, Density, POP_THEMES, Tokens};
use egui_pop_gallery::{Gallery, Options, PAGES};
use egui_pop_test::SharedGpu as _;

use crate::shot::{self, Shots as _};

fn harness(options: Options) -> Harness<'static, Gallery> {
    harness_from(Harness::builder(), options)
}

/// [`harness`] for the viewer's pages: egui_commonmark draws a code
/// block's copy button as a symbol egui 0.37's fonts lack.
// upstream: docs/upstream.md, "egui_commonmark: a code block's copy button
// is a symbol".
fn viewer_harness(options: Options) -> Harness<'static, Gallery> {
    harness_from(Harness::builder().allow_missing_glyphs(), options)
}

fn harness_from(
    builder: egui_kittest::HarnessBuilder<Gallery>,
    options: Options,
) -> Harness<'static, Gallery> {
    // No system dialog on the desktop, whatever the features.
    egui_pop::api::files::refuse_system_chooser();
    builder
        .with_size(egui::vec2(1100.0, 720.0))
        // egui 0.37 takes a few more passes to settle: a style or a text
        // changing everywhere at once, the scroll physics coming to rest.
        .with_max_steps(8)
        .shared_wgpu()
        .build_eframe(move |cc| {
            // Motion moves only when a test says: the same frames on
            // every run.
            egui_pop::core::motion::freeze(&cc.egui_ctx, 0.0);
            // The dialogs' buttons in one order on every platform (Windows
            // and KDE put the primary one first): the same pictures.
            ButtonOrder::pin(&cc.egui_ctx, ButtonOrder::PrimaryLast);
            veiled(Gallery::from_creation_context(cc, options).expect("the gallery builds"))
        })
}

/// The gallery with its page list veiled (`Nav::veil_list`): a shot that
/// reaches over the side bar (a file chooser, a workbench's) shows the
/// side bar's place, but not the list, so a page added to the gallery
/// leaves the other pages' shots alone. The list's own shots lift it with
/// [`unveil`].
fn veiled(gallery: Gallery) -> Gallery {
    nav(&gallery).veil_list(true);
    gallery
}

/// Shows the page list again, for a shot of the list itself.
fn unveil(h: &mut Harness<'_, Gallery>) {
    nav(h.state()).veil_list(false);
    h.run();
}

fn nav(gallery: &Gallery) -> std::sync::Arc<egui_pop_gallery::shell::Nav> {
    gallery
        .app
        .handle()
        .service(&egui_pop_gallery::shell::NAV)
        .expect("the gallery's navigation")
}

fn options(theme: &str, density: Density, page: &str) -> Options {
    Options {
        theme: theme.to_string(),
        density,
        page: page.to_string(),
        ..Options::default()
    }
}

fn title(h: &Harness<'_, Gallery>, page: &str) -> String {
    h.state()
        .app
        .handle()
        .stories()
        .into_iter()
        .find(|s| s.id.as_str() == page)
        .unwrap()
        .title
}

// The tests walking every page are a test per page (`per_page!`), each in a
// process of its own under nextest: none grows with the gallery, and a slow
// page shows by name. A page added to `PAGES` gets its tests.

/// The pages `for_each_page!` gives, for the check below.
macro_rules! generated_pages {
    ({} $($id:ident $page:literal;)*) => {
        const GENERATED_PAGES: &[&str] = &[$($page),*];
    };
}
for_each_page!(generated_pages! {});

#[test]
fn every_page_has_its_generated_tests() {
    assert_eq!(GENERATED_PAGES, PAGES, "build.rs read another page list");
}

// One page under every theme and density.
fn page_renders(page: &str) {
    for theme in POP_THEMES {
        for density in Density::ALL {
            let mut h = harness(options(theme, density, page));
            run_page(&mut h, page);
            // In the side bar and as the page's heading.
            let titles = h.query_all_by_label(&title(&h, page)).count();
            assert_eq!(titles, 2, "{theme} {density:?} {page}");
            let tokens = Tokens::of(&h.ctx);
            assert!(
                tokens.resolved().problems().is_empty(),
                "{theme} {density:?}"
            );
            assert_eq!(tokens.resolved().spec().base, *theme);
            assert!(
                h.state().app.handle().diagnostics().is_empty(),
                "{theme} {density:?}: {:?}",
                h.state().app.handle().diagnostics()
            );
            h.render().expect("render");
        }
    }
}

for_each_page!(per_page! { every_page_renders, super::page_renders });

// Not critical: each renders a page; they run whenever the gallery or a
// crate it uses changes.
fn interactive_nodes_have_a_name(page: &str) {
    let mut h = harness(options("pop-dark", Density::Comfortable, page));
    run_page(&mut h, page);
    egui_pop_test::assert_all_named(&h);
}

for_each_page!(
    per_page! { every_interactive_node_has_a_name, super::interactive_nodes_have_a_name }
);

// Every input brick (a text input, a number input, a slider, a
// descriptor's drop-down) drawn by a page has a name, and is drawn by a
// brick that records itself. Not critical, as above.
fn input_bricks_have_a_name(page: &str) {
    let mut h = harness(options("pop-dark", Density::Comfortable, page));
    run_page(&mut h, page);
    let seen = egui_pop::core::a11y::inputs(&h.ctx).len();
    let unnamed = egui_pop_test::unnamed_inputs(&h);
    assert!(unnamed.is_empty(), "{page}: {unnamed:#?}");
    // Not all of it for nothing: the inputs page draws input bricks.
    if page == "inputs" {
        assert!(seen > 0, "the gallery draws input bricks");
    }
}

for_each_page!(per_page! { every_input_brick_has_a_name, super::input_bricks_have_a_name });

#[test]
fn snapshots_per_theme() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in POP_THEMES {
        for page in ["overview", "builtins", "icons"] {
            let mut h = harness(options(theme, Density::Comfortable, page));
            h.run();
            results.add(h.try_page_shot(format!("{page}-{theme}")));
        }
    }
    let mut h = harness(options("pop-dark", Density::Compact, "builtins"));
    h.run();
    results.add(h.try_page_shot("builtins-pop-dark-compact"));
    let mut h = harness(options("pop-light", Density::Compact, "icons"));
    h.run();
    results.add(h.try_page_shot("icons-pop-light-compact"));
    for page in ["tokens", "zones", "settings", "debug"] {
        let mut h = harness(options("pop-dark", Density::Comfortable, page));
        h.run();
        results.add(h.try_page_shot(format!("{page}-pop-dark")));
    }
}

/// The bars around the pages, in a suite of their own: the pages' shots
/// are cut to the page (`shot.rs`), so a change to a bar changes these
/// pictures and no page's. One picture of the whole window says how they
/// fit together; it changes with anything.
#[test]
fn the_bars_have_their_own_snapshots() {
    let mut results = egui_kittest::SnapshotResults::new();
    for (theme, density, suffix) in [
        ("pop-dark", Density::Comfortable, "pop-dark"),
        ("pop-light", Density::Comfortable, "pop-light"),
        (
            "pop-high-contrast",
            Density::Comfortable,
            "pop-high-contrast",
        ),
        ("pop-dark", Density::Compact, "pop-dark-compact"),
    ] {
        let mut h = harness(options(theme, density, "overview"));
        h.run();
        let bars = shot::bars(&h);
        // The bars are there, each with room: the page does not reach the
        // window's edges.
        assert!(bars.top.height() >= 16.0, "{suffix}: {bars:?}");
        assert!(bars.side.width() >= 100.0, "{suffix}: {bars:?}");
        assert!(bars.status.height() >= 16.0, "{suffix}: {bars:?}");
        results.add(h.try_shot_of(format!("chrome-top-bar-{suffix}"), bars.top));
        results.add(h.try_shot_of(format!("chrome-side-bar-{suffix}"), bars.side));
        results.add(h.try_shot_of(format!("chrome-status-bar-{suffix}"), bars.status));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "overview"));
    h.run();
    results.add(h.try_window_shot("chrome-window-pop-dark"));
}

/// A page's shot holds none of the bars: its region lies inside the
/// window, clear of every edge but the right one, the same for every page
/// that leaves the shell's zones alone.
#[test]
fn a_pages_region_is_the_same_whatever_the_page() {
    let region = |page: &str| {
        let mut h = harness(options("pop-dark", Density::Comfortable, page));
        h.run();
        (shot::region(&h), h.ctx.content_rect())
    };
    let (overview, window) = region("overview");
    assert!(overview.left() > window.left() + 100.0, "{overview:?}");
    assert!(overview.top() > window.top() + 16.0, "{overview:?}");
    assert!(overview.bottom() < window.bottom() - 16.0, "{overview:?}");
    assert!(overview.right() <= window.right(), "{overview:?}");
    for page in ["builtins", "dialogs", "tree"] {
        assert_eq!(region(page).0, overview, "{page}");
    }
}

#[test]
fn switching_theme_and_page_from_the_ui_and_the_keyboard() {
    let mut h = harness(Options::default());
    h.run();
    h.get_by_label("Tokens table").click();
    h.run();
    assert_eq!(h.state().page(), StoryId::from_static("tokens"));
    // Alt+Down: the next page.
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    h.run();
    assert_eq!(h.state().page(), StoryId::from_static("builtins"));
    // The switchers pick a theme; it is installed between frames.
    let ctx = h.ctx.clone();
    h.state().app.handle().theme().pick(&ctx, "pop-light");
    h.run();
    let tokens = Tokens::of(&h.ctx);
    assert_eq!(tokens.resolved().spec().base, "pop-light");
    assert!(!h.ctx.global_style().visuals.dark_mode);
    // Its pair and the light or dark preference are in the picker.
    h.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Theme")
        .click();
    h.run();
    assert!(h.query_by_label("Pop dark (its pair)").is_some());
    h.get_by_label("Always dark").click();
    h.run();
    h.run();
    assert_eq!(
        h.state().app.handle().theme().preference(),
        egui::ThemePreference::Dark
    );
    // The pair's other theme, shown without installing again.
    assert_eq!(Tokens::of(&h.ctx).resolved().spec().base, "pop-dark");
    assert_eq!(h.state().app.handle().theme().spec().base, "pop-light");
    assert!(h.ctx.global_style().visuals.dark_mode);
}

#[test]
fn the_zones_page_shows_one_plugin_altering_anothers_blocks() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "zones"));
    h.run();
    assert!(
        h.query_by_label("The body, replaced by gallery.zones-extender.")
            .is_some()
    );
    assert!(h.query_by_label("Extended after the title").is_some());
    assert!(
        h.query_by_label("Wrapped by gallery.zones-extender:")
            .is_some()
    );
    // Ctrl+E on this page switches the extender off: the card is back.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::E);
    h.run();
    assert!(
        h.query_by_label("The body as gallery.zones draws it.")
            .is_some()
    );
    assert!(h.query_by_label("Extended after the title").is_none());
    let extender = h
        .state()
        .app
        .handle()
        .plugins()
        .into_iter()
        .find(|p| p.id.as_str() == "gallery.zones-extender")
        .unwrap();
    assert!(!extender.connected);
    // And on again from the playground.
    h.get_by_label("Extender plugin connected").click();
    h.run();
    assert!(h.query_by_label("Extended after the title").is_some());
}

#[test]
fn the_debug_page_shows_key_traces_and_a_caught_panic() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "debug"));
    h.run();
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowUp);
    h.run();
    // Alt+Up moved to the previous page; come back with Alt+Down.
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    h.run();
    assert_eq!(h.state().page(), StoryId::from_static("debug"));
    assert!(
        h.query_by_label_contains("Alt+Down: runs gallery.page.next")
            .is_some()
    );
    h.get_by_label("Make the box below panic").click();
    h.run();
    assert!(
        h.query_by_label("The fragile box stopped working")
            .is_some()
    );
    assert_eq!(egui_pop::core::fault::faults(&h.ctx).len(), 1);
}

#[test]
fn quit_after_closes_the_window() {
    let mut h = harness(Options {
        // Past the frames the harness draws as it is built.
        quit_after: Some(20),
        ..Options::default()
    });
    // The close is asked once: the frames drawn while the window closes
    // ask nothing again, and its `quit` line comes once.
    let mut closes = 0;
    for _ in 0..30 {
        h.step();
        let commands = &h.output().viewport_output[&egui::ViewportId::ROOT].commands;
        closes += commands
            .iter()
            .filter(|c| **c == egui::ViewportCommand::Close)
            .count();
    }
    assert_eq!(closes, 1);
}

#[test]
fn resize_to_asks_for_the_size_halfway() {
    let mut h = harness(Options {
        quit_after: Some(40),
        resize_to: Some([640.0, 480.0]),
        ..Options::default()
    });
    let resize = egui::ViewportCommand::InnerSize(egui::vec2(640.0, 480.0));
    let mut asked = 0;
    for _ in 0..40 {
        h.step();
        let commands = &h.output().viewport_output[&egui::ViewportId::ROOT].commands;
        asked += commands.iter().filter(|c| **c == resize).count();
        if commands.contains(&egui::ViewportCommand::Close) {
            break;
        }
    }
    assert_eq!(asked, 1, "the resize is asked for once, before closing");
}

/// Of the nodes named `label`, the highest on screen: on the menus page,
/// the open menu's item rather than the menu drawn in place below it
/// (egui orders popups in the tree as it likes, and changed it in 0.37).
fn topmost<'h>(h: &'h Harness<'_, Gallery>, label: &'h str) -> egui_kittest::Node<'h> {
    h.query_all_by_label(label)
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap_or_else(|| panic!("no node named {label}"))
}

fn context_key(h: &Harness<'_, Gallery>, key: &str) -> String {
    h.state().app.handle().context().get(key).to_string()
}

#[test]
fn menus_show_keys_ticks_and_greyed_items_and_run_commands() {
    use egui::accesskit::{Role, Toggled};
    let mut h = harness(options("pop-dark", Density::Comfortable, "menus"));
    h.run();
    // The View menu of the bar: a toggle, ticked, with its key.
    h.get_by_label("View").click();
    h.run();
    // Drawn in place on the page, and in the open menu (the higher one).
    for grid in h.query_all_by_label("Show grid") {
        assert_eq!(grid.accesskit_node().role(), Role::CheckBox);
        assert_eq!(grid.accesskit_node().toggled(), Some(Toggled::True));
    }
    assert_eq!(
        h.state()
            .app
            .handle()
            .keys_for(&egui_pop_gallery::pages::menus::CMD_GRID),
        ["Ctrl+Shift+G"]
    );
    topmost(&h, "Show grid").click();
    h.run();
    assert_eq!(context_key(&h, "galleryGrid"), "false");
    // Snapping needs the grid: greyed now, in the card's menu.
    h.get_by_label("Card with a context menu").click_secondary();
    h.run();
    let snaps: Vec<_> = h.query_all_by_label("Snap to grid").collect();
    assert!(snaps.iter().all(|n| n.accesskit_node().is_disabled()));
    assert!(
        h.query_all_by_label("Delete the card")
            .all(|n| n.accesskit_node().is_disabled())
    );
    // The key toggles it back, whatever menu is open.
    h.key_press_modifiers(
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        egui::Key::G,
    );
    h.run();
    assert_eq!(context_key(&h, "galleryGrid"), "true");
    // A submenu: its items run the command with their arguments.
    topmost(&h, "Zoom").hover();
    h.run();
    h.query_all_by_label("200%").last().unwrap().click();
    h.run();
    assert_eq!(context_key(&h, "galleryZoom"), "200");
    egui_pop_test::assert_all_named(&h);
}

#[test]
fn menu_snapshots() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "menus"));
        h.run();
        h.get_by_label("Card with a context menu").click_secondary();
        h.run();
        topmost(&h, "Zoom").hover();
        h.run();
        results.add(h.try_page_shot(format!("menus-{theme}")));
    }
}

/// Opens the card's context menu and its Zoom submenu.
fn open_card_menu(h: &mut Harness<'_, Gallery>) {
    h.run();
    h.get_by_label("Card with a context menu").click_secondary();
    h.run();
    topmost(h, "Zoom").hover();
    h.run();
}

#[test]
fn the_menus_gutter_aligns_icons_ticks_and_radio_dots() {
    use egui_pop::api::menus::{self, Mark};
    use egui_pop_gallery::pages::menus::{CARD_MENU, ZOOM_MENU};
    let mut results = egui_kittest::SnapshotResults::new();
    for (theme, density, gutter, name) in [
        ("pop-dark", Density::Comfortable, 24.0, None),
        ("pop-dark", Density::Compact, 16.0, Some("menus-compact")),
        (
            "pop-high-contrast",
            Density::Comfortable,
            24.0,
            Some("menus-high-contrast"),
        ),
    ] {
        let mut h = harness(options(theme, density, "menus"));
        open_card_menu(&mut h);
        let rows = menus::rows_drawn(&h.ctx);
        for menu in [CARD_MENU, ZOOM_MENU] {
            let rows: Vec<_> = rows.iter().filter(|r| r.menu == menu).collect();
            assert!(!rows.is_empty(), "{menu}");
            for r in &rows {
                assert_eq!(r.gutter, gutter, "{theme} {r:?}");
                assert!((r.label_x - rows[0].label_x).abs() < 0.01, "{theme} {r:?}");
            }
        }
        let mark = |label: &str| {
            rows.iter()
                .find(|r| r.label == label)
                .unwrap_or_else(|| panic!("{label} in {rows:?}"))
                .mark
        };
        assert_eq!(mark("Show grid"), Mark::Framed);
        assert_eq!(mark("Lock the card"), Mark::Framed);
        assert_eq!(mark("Snap to grid"), Mark::Check);
        assert_eq!(mark("Duplicate the card"), Mark::Icon);
        assert_eq!(mark("Delete the card"), Mark::Icon);
        assert_eq!(mark("100%"), Mark::Radio);
        assert_eq!(mark("50%"), Mark::None);
        if let Some(name) = name {
            results.add(h.try_page_shot(name));
        }
    }
}

#[test]
fn menu_icons_off_keeps_ticks_and_dots_in_the_gutter() {
    use egui_pop::api::menus::{self, Mark, MenuIcons, SETTING_ICONS};
    use egui_pop::model::commands::Origin;
    use egui_pop::model::values::{Change, Set, Value};
    let mut h = harness(options("pop-dark", Density::Comfortable, "menus"));
    h.run();
    egui_pop::core::lock(&h.state().app.handle().store())
        .set(Set::new(
            &format!("settings/{SETTING_ICONS}"),
            Change::To(Value::Choice(MenuIcons::Off.as_str().into())),
            Origin::User,
        ))
        .unwrap();
    open_card_menu(&mut h);
    let rows = menus::rows_drawn(&h.ctx);
    assert!(rows.iter().all(|r| r.icon.is_none()), "{rows:?}");
    let mark = |label: &str| rows.iter().find(|r| r.label == label).unwrap().mark;
    assert_eq!(mark("Show grid"), Mark::Check);
    assert_eq!(mark("100%"), Mark::Radio);
    h.page_shot("menus-icons-off");
}

#[test]
fn the_palette_shows_the_commands_icons_in_a_column() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "menus"));
    h.run();
    h.key_press_modifiers(
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        egui::Key::P,
    );
    h.run();
    h.query_all_by_label("Command palette")
        .find(|n| n.accesskit_node().role() == Role::TextInput)
        .expect("the palette's field")
        .type_text("card");
    h.run();
    h.run();
    let drawn = egui_pop::core::icon::registry::drawn(&h.ctx);
    let icon = |label: &str| {
        drawn
            .iter()
            .find(|d| d.surface == "palette" && d.label.ends_with(label))
            .map(|d| d.icon.clone())
    };
    assert_eq!(
        icon("Duplicate the card").as_deref(),
        Some("copy"),
        "{drawn:?}"
    );
    assert_eq!(
        icon("Lock the card").as_deref(),
        Some("unlock"),
        "{drawn:?}"
    );
    h.page_shot("palette-icons");
}

#[test]
fn toolbars_show_icons_states_and_the_tools_that_do_not_fit() {
    use egui_pop::api::toolbars::{self, ToolKind};
    use egui_pop_gallery::pages::toolbars::{BAR, BAR_NARROW, PALETTE};
    let mut results = egui_kittest::SnapshotResults::new();
    for (theme, density, name) in [
        ("pop-dark", Density::Comfortable, "toolbars-pop-dark"),
        ("pop-light", Density::Comfortable, "toolbars-pop-light"),
        ("pop-dark", Density::Compact, "toolbars-compact"),
    ] {
        let mut h = harness(options(theme, density, "toolbars"));
        h.run();
        h.run();
        let app = h.state().app.handle().clone();
        let bar = toolbars::layout(&app, &BAR).expect("drawn");
        assert_eq!(bar.overflow, 0, "{bar:?}");
        let tool = |label: &str| {
            bar.tools
                .iter()
                .find(|t| t.label == label)
                .unwrap_or_else(|| panic!("{label} in {bar:?}"))
                .clone()
        };
        assert_eq!(tool("Save the card").keys.as_deref(), Some("Ctrl+Alt+S"));
        assert!(tool("Show the grid").checked);
        assert_eq!(tool("Cut").icon.as_deref(), Some("cut"));
        assert_eq!(tool("Paste").icon.as_deref(), Some("paste"));
        assert_eq!(tool("Publish").icon, None);
        assert!(bar.tools.iter().any(|t| t.kind == ToolKind::Submenu));
        let narrow = toolbars::layout(&app, &BAR_NARROW).expect("drawn");
        assert!(narrow.overflow > 0, "{narrow:?}");
        let palette = toolbars::layout(&app, &PALETTE).expect("drawn");
        // The column has room: every tool shows, none in More tools.
        assert_eq!(palette.overflow, 0, "{palette:?}");
        let pick = palette.tools.iter().find(|t| t.label == "Pick").unwrap();
        assert!(pick.checked);
        assert_eq!(pick.icon.as_deref(), Some("picker"));
        results.add(h.try_page_shot(name));
    }
    // The tools that did not fit, opened from More tools.
    let mut h = harness(options("pop-dark", Density::Comfortable, "toolbars"));
    h.run();
    h.get_by_label("More tools: Narrow").click();
    h.run();
    h.run();
    let rows = egui_pop::api::menus::rows_drawn(&h.ctx);
    assert!(rows.iter().any(|r| r.menu == BAR_NARROW), "{rows:?}");
    results.add(h.try_page_shot("toolbars-more"));
}

#[test]
fn a_toolbar_tool_runs_its_command_and_follows_its_state() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "toolbars"));
    h.run();
    h.query_all_by_label("Erase").next().unwrap().click();
    h.run();
    h.run();
    assert_eq!(context_key(&h, "galleryTool"), "erase");
    let app = h.state().app.handle().clone();
    let palette =
        egui_pop::api::toolbars::layout(&app, &egui_pop_gallery::pages::toolbars::PALETTE).unwrap();
    let erase = palette.tools.iter().find(|t| t.label == "Erase").unwrap();
    assert!(erase.checked);
    egui_pop_test::assert_all_named(&h);
}

#[test]
fn dialogs_open_from_the_page_and_send_what_they_ran() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "dialogs"));
        h.run();
        h.get_by_label("Export settings").click();
        h.run();
        egui_pop_test::assert_all_named(&h);
        results.add(h.try_page_shot(format!("dialogs-{theme}")));
        h.key_press(egui::Key::Escape);
        h.run();
        h.get_by_label("Delete three images").click();
        h.run();
        assert!(h.get_by_label("Cancel").is_focused());
        h.get_by_label("Delete 3 images").click();
        h.run();
        h.run();
        assert_eq!(context_key(&h, "galleryDialogSent"), r#"{"what":"delete"}"#);
    }
}

#[test]
fn a_closable_dialog_closes_by_its_button_as_by_escape() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "dialogs"));
        h.run();
        h.get_by_label("Confirm, with a close button").click();
        h.run();
        egui_pop_test::assert_all_named(&h);
        assert!(h.get_by_label("Share").is_focused());
        results.add(h.try_page_shot(format!("dialogs-closable-{theme}")));
        // The dialog's, above anything else named so.
        h.query_all_by_role_and_label(egui::accesskit::Role::Button, "Close")
            .last()
            .unwrap()
            .click();
        h.run();
        assert!(h.query_by_label("Share the page?").is_none());
    }
}

#[test]
fn a_movable_dialog_has_its_header_band_and_is_dragged_by_it() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "dialogs"));
        h.run();
        h.get_by_label("Movable levels").click();
        h.run();
        egui_pop_test::assert_all_named(&h);
        // Dragged by its band, up and to the left.
        let a = h.get_by_label("Levels").rect().center();
        let b = a + egui::vec2(-240.0, -120.0);
        h.drag_at(a);
        h.run();
        for i in 1..=4 {
            h.hover_at(a + (b - a) * (i as f32 / 4.0));
            h.run();
        }
        h.drop_at(b);
        h.run();
        let moved = h.get_by_label("Levels").rect().center();
        assert!(
            moved.x < a.x - 150.0 && moved.y < a.y - 60.0,
            "{a:?} {moved:?}"
        );
        results.add(h.try_page_shot(format!("dialogs-movable-{theme}")));
        // Its close button is on the band.
        h.query_all_by_role_and_label(egui::accesskit::Role::Button, "Close")
            .last()
            .unwrap()
            .click();
        h.run();
        assert!(h.query_by_label("Levels").is_none());
        // It comes back where it was left.
        h.get_by_label("Movable levels").click();
        h.run();
        h.run();
        let back = h.get_by_label("Levels").rect().center();
        assert!((back - moved).length() < 2.0, "{back:?} {moved:?}");
    }
    // A clear backdrop: the page stays as it is behind the dialog.
    let mut h = harness(options("pop-dark", Density::Comfortable, "dialogs"));
    h.run();
    h.get_by_label("Preview, clear backdrop").click();
    h.run();
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_page_shot("dialogs-clear-pop-dark"));
}

#[test]
fn long_toasts_wrap_before_their_buttons_in_two_languages() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "toasts"));
    h.run();
    h.get_by_label("Long text").click();
    h.run();
    // Past their slide in.
    egui_pop::core::motion::freeze(&h.ctx, 1.0);
    h.run();
    egui_pop_test::assert_all_named(&h);
    h.page_shot("toasts-long-pop-dark");
}

#[test]
fn toasts_show_in_a_corner_and_their_action_runs() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "toasts"));
        h.run();
        for b in ["Warning", "Error", "Success with an action"] {
            h.get_by_label(b).click();
            h.run();
        }
        // Past their slide in.
        egui_pop::core::motion::freeze(&h.ctx, 1.0);
        h.run();
        egui_pop_test::assert_all_named(&h);
        results.add(h.try_page_shot(format!("toasts-{theme}")));
        h.get_by_label("Show").click();
        h.run();
        h.run();
        assert_eq!(
            context_key(&h, "galleryDialogSent"),
            r#"{"what":"show the export"}"#
        );
    }
}

#[test]
fn sliders_run_their_step_and_a_plugin_snaps_one() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "sliders"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        results.add(h.try_page_shot(format!("sliders-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "sliders"));
    h.run();
    h.get_by_label("Snapped to halves").click();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    for _ in 0..8 {
        h.key_press(egui::Key::Backspace);
    }
    h.get_by_role(egui::accesskit::Role::TextInput)
        .type_text("7.3");
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    let snapped = h.get_by_label("Snapped to halves");
    assert_eq!(snapped.accesskit_node().numeric_value(), Some(7.5));
    let trace = h.state().app.handle().step_traces().pop().unwrap();
    assert_eq!(trace.step.as_str(), "slider.change");
    assert_eq!(trace.args["to"], 7.5);
    assert_eq!(trace.redirected_by.len(), 1);
    assert!(
        h.query_by_label("Last change: value from 5.0 to 7.5 by typed")
            .is_some()
    );
    // The quad toggle and the picker.
    h.get_by_label("Pick the black level").click();
    h.run();
    assert!(h.query_by_label("Picker clicked 1 times").is_some());
}

/// A drag on the gallery from `from` by `by`, in eight moves.
fn drag_by(
    h: &mut Harness<'_, Gallery>,
    from: egui::Pos2,
    by: egui::Vec2,
    modifiers: egui::Modifiers,
) {
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers,
    };
    // Held through the drag, as a hand holds them.
    h.event(egui::Event::ModifiersChanged(modifiers));
    h.event(egui::Event::PointerMoved(from));
    h.step();
    h.event(button(from, true));
    h.step();
    for i in 1..=8 {
        h.event(egui::Event::PointerMoved(from + by * (i as f32 / 8.0)));
        h.step();
    }
    h.event(button(from + by, false));
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run();
}

fn value_of(h: &Harness<'_, Gallery>, label: &str) -> f64 {
    h.get_by_label(label)
        .accesskit_node()
        .numeric_value()
        .unwrap()
}

#[test]
fn the_ramps_page_in_every_pop_theme_keeps_its_numbers() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in POP_THEMES {
        let mut h = harness(options(theme, Density::Comfortable, "ramps"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        results.add(h.try_page_shot(format!("ramps-{theme}")));
    }
    // The colour never says the value alone: each control keeps its
    // number, and a drag still moves it.
    let mut h = harness(options("pop-dark", Density::Comfortable, "ramps"));
    h.run();
    assert_eq!(value_of(&h, "Temperature"), 6500.0);
    assert_eq!(value_of(&h, "Temperature on its track"), 4200.0);
    assert_eq!(value_of(&h, "Warmth"), 5000.0);
    let at = h.get_by_label("Tint").rect().center();
    drag_by(&mut h, at, egui::vec2(40.0, 0.0), egui::Modifiers::NONE);
    assert!(value_of(&h, "Tint") > 30.0, "a drag right raises it");
}

#[test]
fn faders_and_knobs_go_up_and_reset_and_narrow_sliders_keep_their_name() {
    use egui::accesskit::{Orientation, Role};
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "faders"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        results.add(h.try_page_shot(format!("faders-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "faders"));
    h.run();
    // A fader: vertical for assistive technologies, up is more.
    let black = h.get_by_label("Black");
    assert_eq!(black.accesskit_node().role(), Role::Slider);
    assert_eq!(
        black.accesskit_node().orientation(),
        Some(Orientation::Vertical)
    );
    let at = black.rect().center();
    drag_by(&mut h, at, egui::vec2(0.0, -40.0), egui::Modifiers::NONE);
    assert!(value_of(&h, "Black") > -1.0, "a drag up raises it");
    h.get_by_label("Black").focus();
    h.run();
    let before = value_of(&h, "Black");
    h.key_press(egui::Key::ArrowUp);
    h.run();
    assert!(value_of(&h, "Black") > before, "Up steps it up");
    egui_pop_test::double_click(&mut h, "Black");
    assert_eq!(value_of(&h, "Black"), 0.0, "a double click resets it");

    // A knob: a slider for assistive technologies; up from its centre,
    // finer with the profile's fine modifier (Ctrl by default), the
    // increment action, and back to its default.
    let feather = h.get_by_label("Feather");
    assert_eq!(feather.accesskit_node().role(), Role::Slider);
    assert_eq!(value_of(&h, "Feather"), 48.0);
    let dial = feather.rect().center();
    drag_by(&mut h, dial, egui::vec2(0.0, -50.0), egui::Modifiers::NONE);
    let coarse = value_of(&h, "Feather") - 48.0;
    assert!(
        coarse > 30.0,
        "50 points up of 200 is a quarter of the range: {coarse}"
    );
    let from = value_of(&h, "Feather");
    drag_by(
        &mut h,
        dial,
        egui::vec2(0.0, -50.0),
        egui::Modifiers::COMMAND,
    );
    let fine = value_of(&h, "Feather") - from;
    assert!(
        fine > 0.0 && fine < coarse / 5.0,
        "Ctrl is finer: {fine} against {coarse}"
    );
    let from = value_of(&h, "Feather");
    h.get_by_label("Feather").increment_accesskit();
    h.run();
    assert_eq!(value_of(&h, "Feather"), from + 1.0);
    egui_pop_test::double_click(&mut h, "Feather");
    assert_eq!(value_of(&h, "Feather"), 0.0, "a double click resets it");
    // Its right-click menu types a value.
    h.get_by_label("Feather").click_secondary();
    h.run();
    h.get_by_label("Type a value").click();
    h.run();
    assert!(h.query_by_label("Feather, typed value").is_some());
    h.key_press(egui::Key::Escape);
    h.run();

    // The endless knob wraps past 360°, and says it moved forward.
    assert_eq!(value_of(&h, "Rotation"), 350.0);
    for _ in 0..15 {
        h.get_by_label("Rotation").increment_accesskit();
        h.run();
    }
    assert_eq!(value_of(&h, "Rotation"), 5.0, "wrapped");

    // Narrow slots: the label goes to the tooltip, the name stays.
    for width in [240, 110, 64, 40] {
        let name = format!("Exposure at {width} pt");
        let node = h.get_by_label(&name);
        assert_eq!(node.accesskit_node().role(), Role::Slider, "{name}");
        assert!(
            (node.rect().width() - width as f32).abs() < 1.0,
            "{name} shrinks to its slot"
        );
    }

    // The standalone band: named with its count, expanded once clicked.
    // At the page's foot: scrolled into view first.
    h.get_by_label("More, 3").scroll_to_me();
    h.run();
    let band = h.get_by_label("More, 3");
    assert_eq!(band.accesskit_node().data().is_expanded(), Some(false));
    band.click();
    h.run();
    assert_eq!(
        h.get_by_label("More, 3")
            .accesskit_node()
            .data()
            .is_expanded(),
        Some(true)
    );
    assert!(h.query_by_label("Contrast, Vibrance, Clarity").is_some());
}

#[test]
fn compact_controls_scrub_choose_mark_and_reveal_from_their_slots() {
    use egui::accesskit::{Orientation, Role};
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "compact"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        results.add(h.try_page_shot(format!("compact-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "compact"));
    h.run();

    // A scrub field: a slider for assistive technologies, filling its
    // slot; a drag right raises it, the arrows step it, a double click
    // resets it.
    let radius = h.get_by_label("Radius");
    assert_eq!(radius.accesskit_node().role(), Role::Slider);
    assert!(
        (radius.rect().width() - 220.0).abs() < 1.0,
        "fills its slot"
    );
    assert_eq!(value_of(&h, "Radius"), 12.0);
    let at = radius.rect().center();
    drag_by(&mut h, at, egui::vec2(44.0, 0.0), egui::Modifiers::NONE);
    let dragged = value_of(&h, "Radius");
    assert!(
        dragged > 25.0,
        "a fifth of the width is a fifth of the range: {dragged}"
    );
    h.get_by_label("Radius").focus();
    h.run();
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert_eq!(value_of(&h, "Radius"), dragged + 1.0, "Right steps it");
    egui_pop_test::double_click(&mut h, "Radius");
    assert_eq!(value_of(&h, "Radius"), 12.0, "a double click resets it");
    // Too narrow for its label: still named.
    let narrow = h.get_by_label("Exposure, narrow");
    assert_eq!(narrow.accesskit_node().role(), Role::Slider);
    assert!((narrow.rect().width() - 72.0).abs() < 1.0);

    // Compact cells: no taller than the row; a choice steps with the
    // arrows while its list is closed.
    let name = text_input(&h, "Layer name");
    assert!(name.rect().height() <= 22.5, "{:?}", name.rect());
    assert_eq!(name.value().as_deref(), Some("Sky"));
    let mode = h.get_by_label("Blend mode");
    assert_eq!(mode.accesskit_node().role(), Role::ComboBox);
    assert_eq!(mode.value().as_deref(), Some("Multiply"));
    assert!(mode.rect().height() <= 22.5, "{:?}", mode.rect());
    h.get_by_label("Blend mode").focus();
    h.run();
    h.key_press(egui::Key::ArrowDown);
    h.run();
    assert_eq!(
        h.get_by_label("Blend mode").value().as_deref(),
        Some("Screen")
    );
    h.key_press(egui::Key::Home);
    h.run();
    assert_eq!(
        h.get_by_label("Blend mode").value().as_deref(),
        Some("Normal")
    );
    h.key_press(egui::Key::ArrowUp);
    h.run();
    assert_eq!(
        h.get_by_label("Blend mode").value().as_deref(),
        Some("Normal"),
        "stays at the first"
    );

    // The marks: each its meaning; the changed dot resets the value.
    assert!(h.query_by_label("Held by Auto exposure").is_some());
    assert!(h.query_by_label("Moved by Mask 1").is_some());
    let marks = egui_pop::core::indicator::drawn(&h.ctx);
    let kinds: Vec<_> = marks
        .iter()
        .filter(|m| m.id.starts_with("exposure."))
        .map(|m| (m.kind, m.state.as_str()))
        .collect();
    assert_eq!(
        kinds,
        [("mark", "changed"), ("mark", "held"), ("mark", "moved")]
    );
    h.get_by_label("Reset Exposure").scroll_to_me();
    h.run();
    h.get_by_label("Reset Exposure").click();
    h.run();
    assert_eq!(value_of(&h, "Exposure"), 0.0);
    assert!(
        h.query_by_label("Reset Exposure").is_none(),
        "at its default: no mark"
    );

    // Value bars: meters, the upright ones vertical.
    let left = h.get_by_label("Left level");
    assert_eq!(left.accesskit_node().role(), Role::Meter);
    assert_eq!(
        left.accesskit_node().orientation(),
        Some(Orientation::Vertical)
    );
    assert!((left.rect().height() - 72.0).abs() < 1.0);
    assert_eq!(
        h.get_by_label("Shadows").accesskit_node().role(),
        Role::Meter
    );

    // Menu rows: buttons named with their note, pressed by a click or
    // by Enter once focused.
    h.get_by_label("Show Contrast, hidden").scroll_to_me();
    h.run();
    assert_eq!(
        h.get_by_label("Show Contrast, hidden")
            .accesskit_node()
            .role(),
        Role::Button
    );
    h.get_by_label("Show Contrast, hidden").click();
    h.run();
    assert!(h.query_by_label("Shown: Contrast").is_some());
    h.get_by_label("Show Vibrance, hidden").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.query_by_label("Shown: Contrast, Vibrance").is_some());
}

#[test]
fn the_inputs_page_shows_every_decorator_and_state() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light", "pop-high-contrast"] {
        let mut h = harness(options(theme, Density::Comfortable, "inputs"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        results.add(h.try_page_shot(format!("inputs-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Compact, "inputs"));
    h.run();
    results.add(h.try_page_shot("inputs-pop-dark-compact"));
}

fn text_input<'h>(h: &'h Harness<'_, Gallery>, label: &'h str) -> egui_kittest::Node<'h> {
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, label)
}

#[test]
fn an_input_shows_its_placeholder_and_clears_by_click_and_by_keys() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "inputs"));
    h.run();
    assert_eq!(
        text_input(&h, "Search")
            .accesskit_node()
            .data()
            .placeholder(),
        Some("Search photos")
    );
    assert_eq!(text_input(&h, "Search").value().as_deref(), Some("harbour"));
    h.get_by_label("Clear Search").click();
    h.run();
    assert_eq!(text_input(&h, "Search").value().as_deref(), Some(""));
    assert!(
        h.query_by_label("Clear Search").is_none(),
        "no clear button without a value"
    );
    assert!(text_input(&h, "Search").is_focused(), "back in the field");
    // By keys: Tab from the field reaches the ✕, Space presses it.
    text_input(&h, "Search").type_text("dunes");
    h.run();
    assert_eq!(text_input(&h, "Search").value().as_deref(), Some("dunes"));
    h.key_press(egui::Key::Tab);
    h.run();
    assert!(h.get_by_label("Clear Search").is_focused());
    h.key_press(egui::Key::Space);
    h.run();
    assert_eq!(text_input(&h, "Search").value().as_deref(), Some(""));
}

#[test]
fn clearing_a_bound_input_is_one_undo_step() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "inputs"));
    h.run();
    let store = h.state().app.handle().store();
    let steps = || egui_pop::core::lock(&store).undo_steps().len();
    let before = steps();
    h.get_by_label("Clear Caption").click();
    h.run();
    assert_eq!(text_input(&h, "Caption").value().as_deref(), Some(""));
    assert_eq!(steps(), before + 1, "one step for the clear");
    egui_pop::core::lock(&store)
        .undo(&egui_pop::model::commands::Origin::User)
        .unwrap();
    h.run();
    assert_eq!(text_input(&h, "Caption").value().as_deref(), Some("Sunset"));
}

#[test]
fn field_states_reach_assistive_technologies_tooltips_and_agents() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "inputs"));
    h.run();
    let keyword = text_input(&h, "Keyword");
    assert!(keyword.accesskit_node().is_required());
    assert!(keyword.accesskit_node().data().invalid().is_some());
    let image = text_input(&h, "Image");
    assert!(image.accesskit_node().is_disabled());
    assert!(
        image
            .accesskit_node()
            .description()
            .is_some_and(|d| d.contains("Needs an open image")),
        "{:?}",
        image.accesskit_node().description()
    );
    assert!(
        text_input(&h, "Camera")
            .accesskit_node()
            .data()
            .is_read_only()
    );
    assert!(text_input(&h, "Collection").accesskit_node().is_busy());
    // The modified title offers its reset, which puts the default back.
    text_input(&h, "Title").focus();
    h.run();
    text_input(&h, "Title").type_text("!");
    h.run();
    h.get_by_label("Reset Title to default").click();
    h.run();
    assert_eq!(text_input(&h, "Title").value().as_deref(), Some("Sunset"));
    assert!(h.query_by_label("Reset Title to default").is_none());
    // The disabled reason as the tooltip.
    text_input(&h, "Image").hover();
    // Past egui's tooltip delay.
    h.run_steps(45);
    assert!(
        h.query_by_label("Unavailable: Needs an open image")
            .is_some(),
        "the reason shows on hover"
    );
    // Agents read every field's state, the sliders' too.
    let snap = h.state().app.handle().debug_snapshot();
    let fields = snap["fields"]["fields"].as_array().unwrap();
    let field = |label: &str| {
        fields
            .iter()
            .find(|f| f["label"] == label)
            .unwrap_or_else(|| panic!("{label} in {fields:?}"))
    };
    assert_eq!(field("Image")["disabled_reason"], "Needs an open image");
    assert_eq!(field("Image")["focusable"], false);
    assert_eq!(field("Album")["invalid"], "At least three characters");
    assert_eq!(field("Camera")["editable"], false);
    assert_eq!(field("Camera")["focusable"], true);
    assert_eq!(field("Denoise")["kind"], "slider");
    assert_eq!(field("Denoise")["disabled_reason"], "Only for raw files");
    assert_eq!(field("White balance")["marks"][0], "read-only");
}

#[test]
fn a_read_only_slider_takes_the_focus_and_refuses_changes() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "inputs"));
    h.run();
    h.get_by_label("White balance").focus();
    h.run();
    assert!(h.get_by_label("White balance").is_focused());
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert_eq!(
        h.get_by_label("White balance")
            .accesskit_node()
            .numeric_value(),
        Some(5600.0)
    );
    assert!(h.get_by_label("Denoise").accesskit_node().is_disabled());
}

/// Presses a key (with Shift when `back`) and lets the focus settle.
fn tab(h: &mut Harness<'_, Gallery>, key: egui::Key, back: bool) {
    if back {
        h.key_press_modifiers(egui::Modifiers::SHIFT, key);
    } else {
        h.key_press(key);
    }
    h.run();
}

fn focused_label(h: &Harness<'_, Gallery>, labels: &[&str]) -> String {
    labels
        .iter()
        .find(|l| h.query_all_by_label(l).any(|n| n.is_focused()))
        .map_or_else(|| "nothing".to_string(), |l| l.to_string())
}

#[test]
fn tab_follows_reading_order_and_groups_and_f6_moves_between_panels() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "inputs"));
    h.run();
    let all = [
        "Street",
        "City",
        "Postcode",
        "Country",
        "Tags",
        "Quality",
        "Size",
        "Open the form in a modal",
    ];
    text_input(&h, "Street").focus();
    h.run();
    let mut seen = vec![focused_label(&h, &all)];
    for _ in 0..3 {
        tab(&mut h, egui::Key::Tab, false);
        seen.push(focused_label(&h, &all));
    }
    assert_eq!(seen, ["Street", "City", "Postcode", "Country"]);
    tab(&mut h, egui::Key::Tab, true);
    assert_eq!(focused_label(&h, &all), "Postcode");
    // F6: the other panel, its first stop; the group keeps Tags and
    // Quality together.
    tab(&mut h, egui::Key::F6, false);
    let mut seen = vec![focused_label(&h, &all)];
    for _ in 0..3 {
        tab(&mut h, egui::Key::Tab, false);
        seen.push(focused_label(&h, &all));
    }
    assert_eq!(
        seen,
        ["Tags", "Quality", "Size", "Open the form in a modal"]
    );
    // Shift+F6: back to the address, where the focus was.
    tab(&mut h, egui::Key::F6, true);
    assert_eq!(focused_label(&h, &all), "Postcode");
    let order = egui_pop::core::tab::order(&h.ctx, "inputs-options");
    assert_eq!(order.len(), 4, "one stop per field and the button");
}

#[test]
fn tab_cycles_inside_a_modal() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "inputs"));
    h.run();
    // Below the decorators, past the page's first screen.
    h.get_by_label("Open the form in a modal").scroll_to_me();
    h.run();
    h.get_by_label("Open the form in a modal").click();
    h.run();
    let all = ["Book title", "Author", "OK", "Cancel"];
    text_input(&h, "Book title").focus();
    h.run();
    let mut seen = vec![focused_label(&h, &all)];
    for _ in 0..4 {
        tab(&mut h, egui::Key::Tab, false);
        seen.push(focused_label(&h, &all));
    }
    assert_eq!(seen, ["Book title", "Author", "OK", "Cancel", "Book title"]);
    tab(&mut h, egui::Key::Tab, true);
    assert_eq!(focused_label(&h, &all), "Cancel");
    // F6 does not leave a modal.
    tab(&mut h, egui::Key::F6, false);
    assert_eq!(focused_label(&h, &all), "Cancel");
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.query_by_label("Modal answered: cancelled").is_some());
}

#[test]
fn the_history_page_lists_the_steps_and_jumps_to_one() {
    use egui_pop::api::history::{self, APP};
    use egui_pop::model::commands::Origin;
    use egui_pop::model::values::{Change, Set, Value};
    use egui_pop_gallery::pages::history::{EXPOSURE, RADIUS};
    let mut h = harness(options("pop-dark", Density::Comfortable, "history"));
    h.run();
    let app = h.state().app.handle().clone();
    let before = history::line(&app, &APP).unwrap().undo.len();
    {
        let store = app.store();
        let mut s = egui_pop::core::lock(&store);
        s.set(Set::new(
            EXPOSURE,
            Change::To(Value::Float(0.3)),
            Origin::User,
        ))
        .unwrap();
        s.seal();
        s.set(Set::new(RADIUS, Change::To(Value::Int(40)), Origin::User))
            .unwrap();
        s.seal();
    }
    h.run();
    h.get_by_label("Double the radius as an agent").click();
    h.run();
    let line = history::line(&app, &APP).unwrap();
    assert_eq!(line.undo.len(), before + 3);
    assert_eq!(line.head().unwrap().origin, Origin::Agent("helper".into()));
    // Undone: the agent's step is muted under the head.
    assert!(app.undo(&Origin::User).ok());
    h.run();
    assert!(h.query_by_label("Start").is_some());
    // A snapshot pins the values, listed above the steps.
    h.get_by_label("Take a snapshot").click();
    // The new row comes under the pointer: previewed, and the window
    // settles all the same (a resting pointer asks for no repaint).
    h.run();
    assert!(history::previewing(&app).is_some());
    assert_eq!(history::snapshots(&app, &APP).len(), 1);
    assert!(h.query_by_label("Snapshot 1").is_some());
    egui_pop_test::assert_all_named(&h);
    h.page_shot("history-pop-dark");
    // The start row undoes everything.
    h.get_by_label("Start").click();
    h.run();
    let line = history::line(&app, &APP).unwrap();
    assert!(line.undo.is_empty());
    assert_eq!(line.redo.len(), before + 3);
    // A new change replaces the steps undone: behind the toggle, and a
    // click goes back to one of them.
    {
        let store = app.store();
        let mut s = egui_pop::core::lock(&store);
        s.set(Set::new(
            EXPOSURE,
            Change::To(Value::Float(-1.0)),
            Origin::User,
        ))
        .unwrap();
        s.seal();
    }
    h.run();
    assert!(history::line(&app, &APP).unwrap().redo.is_empty());
    let replaced = history::replaced(&app, &APP);
    assert_eq!(replaced.len(), before + 3);
    h.get_by_label("Show replaced steps").click();
    h.run();
    let agent = replaced.last().unwrap().step.id;
    let jump = history::jump(&app, &APP, agent, &Origin::User);
    assert!(jump.ok(), "{jump:?}");
    assert_eq!(history::line(&app, &APP).unwrap().head_id(), agent);
    // The snapshot brings the values back, as one new step.
    let snap = history::snapshots(&app, &APP)[0].id;
    assert!(history::restore(&app, &APP, snap, &Origin::User).ok());
    let store = app.store();
    assert_eq!(
        egui_pop::core::lock(&store).get(RADIUS).unwrap().value,
        Value::Int(40)
    );
}

#[test]
fn the_history_page_s_ctrl_z_follows_the_focus() {
    use egui_pop::api::history::{self, APP};
    use egui_pop::model::commands::Origin;
    use egui_pop::model::values::{Change, Set, Value};
    use egui_pop_gallery::pages::history::{EXPOSURE, SKETCH, SKETCH_SIZE};
    let mut h = harness(options("pop-dark", Density::Comfortable, "history"));
    h.run();
    let app = h.state().app.handle().clone();
    // The focus goes into the sketch.
    h.get_all_by_label("Sketch size").next().unwrap().click();
    h.run();
    assert_eq!(history::focused_scope(&app), Some(SKETCH));
    let store = app.store();
    {
        let mut s = egui_pop::core::lock(&store);
        s.set(Set::new(SKETCH_SIZE, Change::To(Value::Int(20)), Origin::User).history(&SKETCH))
            .unwrap();
        s.seal();
        s.set(Set::new(
            EXPOSURE,
            Change::To(Value::Float(0.7)),
            Origin::User,
        ))
        .unwrap();
        s.seal();
    }
    h.run();
    // The exposure is newer, the sketch has the focus: its step goes.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    {
        let s = egui_pop::core::lock(&store);
        assert_ne!(s.get(SKETCH_SIZE).unwrap().value, Value::Int(20));
        assert_eq!(s.get(EXPOSURE).unwrap().value, Value::Float(0.7));
    }
    assert_eq!(history::line(&app, &APP).unwrap().redo.len(), 0);
    // Redo goes to the sketch too.
    h.key_press_modifiers(
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        egui::Key::Z,
    );
    h.run();
    let s = egui_pop::core::lock(&store);
    assert_eq!(s.get(SKETCH_SIZE).unwrap().value, Value::Int(20));
}

#[test]
fn the_history_page_undoes_one_step_out_of_order() {
    use egui_pop::api::history::{self, APP};
    use egui_pop::model::commands::Origin;
    use egui_pop::model::values::{Change, Set, Value};
    use egui_pop_gallery::pages::history::{EXPOSURE, RADIUS};
    let mut h = harness(options("pop-dark", Density::Comfortable, "history"));
    h.run();
    let app = h.state().app.handle().clone();
    let store = app.store();
    {
        let mut s = egui_pop::core::lock(&store);
        s.set(Set::new(
            EXPOSURE,
            Change::To(Value::Float(0.5)),
            Origin::User,
        ))
        .unwrap();
        s.seal();
        s.set(Set::new(RADIUS, Change::To(Value::Int(60)), Origin::User))
            .unwrap();
        s.seal();
    }
    // The history locks the store itself: ask it once the lock above is gone.
    let line = history::line(&app, &APP).unwrap();
    let exposure = line.undo[line.undo.len() - 2].id;
    h.run();
    // The exposure step, older, is undone by a new step; the radius stays.
    assert!(history::undo_step(&app, &APP, exposure, &Origin::User).ok());
    {
        let s = egui_pop::core::lock(&store);
        assert_eq!(s.get(EXPOSURE).unwrap().value, Value::Float(0.0));
        assert_eq!(s.get(RADIUS).unwrap().value, Value::Int(60));
    }
    // Undoing it again is refused: a later step changed the exposure.
    let again = history::undo_step(&app, &APP, exposure, &Origin::User);
    assert!(!again.ok());
    // The preview of the radius step's predecessor says what differs.
    let preview = history::hover(&app, &APP, history::At::Step(exposure)).unwrap();
    assert!(preview.changes.iter().any(|c| c.what == "Exposure"));
}

#[test]
fn values_bind_in_three_modes_and_watch_follows() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "values"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        results.add(h.try_page_shot(format!("values-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "values"));
    h.run();
    h.get_by_label("Exposure").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    h.run();
    let store = h.state().app.handle().store();
    let ev = egui_pop::core::lock(&store)
        .get("gallery/values/exposure")
        .unwrap()
        .value
        .as_f64()
        .unwrap();
    assert!((ev - 0.1).abs() < 1e-9, "{ev}");
    assert!(
        h.get_by_label("Exposure (watched)")
            .accesskit_node()
            .is_disabled()
    );
}

/// The Settings app: the gallery's settings as a generated page, app-wide
/// but the size, which opts into the gallery's project scope (its origin
/// tag, its "Set for"), a
/// manifest's section, and the search across every scope.
#[test]
fn the_settings_app_shows_generated_pages_value_scopes_and_search() {
    let mut results = egui_kittest::SnapshotResults::new();
    let mut h = harness(options("pop-dark", Density::Comfortable, "settings"));
    h.run();
    h.get_by_label("Open the Settings app").click();
    h.run();
    h.run();
    let app = h.state().app.handle();
    assert!(egui_pop::api::admin::is_open(app));
    egui_pop_test::assert_all_named(&h);
    // An app-wide setting: no "Set for".
    h.get_by_role_and_label(egui::accesskit::Role::Group, "Tone");
    assert!(h.query_by_label("Where Tone is set").is_none());
    results.add(h.try_window_shot("admin-pop-dark"));
    // The library's size, on the custom page that edits it (only there),
    // drawn as the app's row.
    h.get_by_label("Greeting preview").click();
    h.run();
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::Group, "Size, modified, This project");
    h.get_by_label("Where Size is set");
    h.get_by_label("Set for");
    egui_pop_test::assert_all_named(&h);
    // The section a manifest declares.
    h.get_by_label("Greeting text").click();
    h.run();
    h.run();
    h.get_by_label("5 letters");
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_window_shot("admin-manifest-pop-dark"));
    // Records from a hook, as a table and a list.
    h.get_by_label("Greetings").click();
    h.run();
    h.run();
    assert_eq!(
        h.get_all_by_label("Esperanto").count(),
        2,
        "in the table and the list"
    );
    h.get_by_label("No hook gives these records yet.");
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_window_shot("admin-records-pop-dark"));
    // A row action that asks first: its confirmation names the row.
    h.get_all_by_label("Use").next().unwrap().click();
    h.run();
    h.run();
    h.get_by_label("Greet in English?");
    results.add(h.try_window_shot("admin-confirm-pop-dark"));
    h.get_by_label("Cancel").click();
    h.run();
    h.run();
    // A list row's detail sheet: its lines, multi-line text kept.
    h.get_by_label("Details: French").click();
    h.run();
    h.run();
    h.get_by_label("About: A Romance language.\nSpoken in Europe, Africa and America.");
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_window_shot("admin-detail-pop-dark"));
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    // The search covers every scope; the hits are editable in place.
    let hint = "Search every setting";
    h.get_by_role_and_label(egui::accesskit::Role::SearchInput, hint)
        .click();
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::SearchInput, hint)
        .type_text("size");
    h.run();
    h.run();
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_window_shot("admin-search-pop-dark"));
}

/// The Agents page (Settings › Developer › Agents), declared by the agent
/// socket's plugin: no agent paired yet, and the defaults with their
/// access.
#[test]
fn the_agents_page_shows_the_paired_agents_and_the_defaults() {
    let mut results = egui_kittest::SnapshotResults::new();
    let mut h = harness(options("pop-dark", Density::Comfortable, "settings"));
    h.run();
    h.state().app.handle().run(
        egui_pop::model::ids::CommandId::from_static("admin.open"),
        serde_json::json!({ "path": "developer/agents" }),
    );
    h.run();
    h.run();
    h.run();
    h.get_by_label("Paired agents");
    h.get_by_label(
        "No agent is paired. An agent asks to be paired when it connects, and you approve it then.",
    );
    h.get_by_label("Clients that are not paired");
    h.get_by_label("Reads everything, changes nothing.");
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_window_shot("admin-agents-pop-dark"));
}

/// Settings import: the wizard's diff step lists each change with its
/// value now and in the file, ticked, and what is left out with why.
#[test]
fn the_settings_import_shows_its_changes_before_applying_them() {
    use egui::accesskit::Role;
    use egui_pop::api::admin::{CMD_WIZARD_NEXT, CMD_WIZARD_OPEN};
    let mut results = egui_kittest::SnapshotResults::new();
    let mut h = harness(options("pop-dark", Density::Comfortable, "settings"));
    h.run();
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("gallery-import-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("settings.json");
    std::fs::write(
        &file,
        serde_json::json!({
            "kind": "settings-export",
            "version": 1,
            "settings": { "version": 3, "values": {
                "gallery.greeting": "Bonjour",
                "gallery.size": 24,
                "gallery.strong": "yes",
                "gallery.retired": 1,
            } },
            "leftOut": ["sync.token"],
        })
        .to_string(),
    )
    .unwrap();
    let app = h.state().app.handle().clone();
    app.run(
        CMD_WIZARD_OPEN,
        serde_json::json!({ "id": "settings-import", "values": { "file": file.display().to_string() } }),
    );
    h.run();
    h.run();
    app.run(CMD_WIZARD_NEXT, serde_json::json!({}));
    for _ in 0..4 {
        h.run();
    }
    h.get_by_role_and_label(Role::CheckBox, "Greeting: Hello → Bonjour");
    h.get_by_role_and_label(Role::CheckBox, "Size: 18.0 → 24.0");
    h.get_by_label("unknown: no such setting here");
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_window_shot("admin-import-diff-pop-dark"));
}

/// The wizard kit: the greeting wizard checks its words before Next, adds
/// its colour step for a bold greeting, shows a summary, and hands its
/// draft to its command, which sets the greeting.
#[test]
fn the_greeting_wizard_checks_each_step_and_applies_its_draft() {
    use egui::accesskit::Role;
    let mut results = egui_kittest::SnapshotResults::new();
    let mut h = harness(options("pop-dark", Density::Comfortable, "settings"));
    h.run();
    h.get_by_label("Open the greeting wizard").click();
    h.run();
    h.run();
    let app = h.state().app.handle().clone();
    assert!(egui_pop::api::admin::is_open(&app));
    egui_pop_test::assert_all_named(&h);
    // The words are required: Next is greyed, the reason said.
    assert!(h.get_by_label("Next").accesskit_node().is_disabled());
    h.get_all_by_label("Words: required.").next().unwrap();
    h.get_by_role_and_label(Role::TextInput, "Words").click();
    h.run();
    h.get_by_role_and_label(Role::TextInput, "Words")
        .type_text("Bonjour");
    h.run();
    h.run();
    h.get_by_label("Next").click();
    h.run();
    h.run();
    // Bold: the colour step comes.
    h.get_by_role_and_label(Role::ListItem, "Step 1 of 3, Words, done");
    h.get_by_label("Bold").click();
    h.run();
    h.run();
    h.get_by_role_and_label(Role::ListItem, "Step 3 of 4, Colour");
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_window_shot("admin-wizard-pop-dark"));
    h.get_by_label("Next").click();
    h.run();
    h.run();
    h.get_by_label("Next").click();
    h.run();
    h.run();
    // The summary, each value as shown.
    h.get_by_role_and_label(Role::Group, "Colour: The accent");
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_window_shot("admin-wizard-summary-pop-dark"));
    h.get_by_label("Use this greeting").click();
    for _ in 0..3 {
        h.run();
    }
    assert!(!egui_pop::api::admin::is_open(&app));
    let greeting = egui_pop::model::ids::SettingId::from_static("gallery.greeting");
    assert_eq!(app.setting::<String>(&greeting).as_deref(), Some("Bonjour"));
    let strong = egui_pop::model::ids::SettingId::from_static("gallery.strong");
    assert_eq!(app.setting::<bool>(&strong), Some(true));
}

#[test]
fn the_settings_window_searches_and_edits_shortcuts() {
    let mut results = egui_kittest::SnapshotResults::new();
    let mut h = harness(options("pop-dark", Density::Comfortable, "settings"));
    h.run();
    h.get_by_label("Open the settings window").click();
    h.run();
    h.run();
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_page_shot("settings-window-pop-dark"));
    h.get_by_label("Keyboard shortcuts").click();
    h.run();
    h.run();
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_page_shot("shortcuts-pop-dark"));
}

/// `Ctrl+,` opens the Settings app; the shortcuts editor is its Input ›
/// Keyboard shortcuts page.
#[test]
fn the_settings_app_holds_the_shortcuts_editor() {
    let mut results = egui_kittest::SnapshotResults::new();
    let mut h = harness(options("pop-dark", Density::Comfortable, "settings"));
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Comma);
    h.run();
    assert!(egui_pop::api::admin::is_open(h.state().app.handle()));
    h.state().app.handle().run(
        egui_pop::api::admin::CMD_OPEN,
        serde_json::json!({ "path": "input/shortcuts" }),
    );
    h.run();
    h.run();
    h.run();
    assert!(h.query_by_label("Change the keys of Edit: Undo").is_some());
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_window_shot("admin-shortcuts-pop-dark"));
}

#[test]
fn the_settings_window_shows_the_gallerys_custom_page() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "settings"));
    h.run();
    h.get_by_label("Open the settings window").click();
    h.run();
    h.run();
    // Under the gallery's section, found by a keyword (the search field
    // is labelled by the window's title; the page behind has fields too;
    // clicked first: an accessibility focus alone does not give it the
    // keyboard).
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Settings")
        .click();
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Settings")
        .type_text("specimen");
    h.run();
    h.run();
    // Long descriptions holding the word's letters scattered over their
    // words (the accent colour's, the pointer profile's) do not match.
    assert!(h.query_by_label("Reset Accent colour").is_none());
    assert!(h.query_by_label("Reset Pointer profile").is_none());
    h.get_by_label("Open the Greeting preview page").click();
    h.run();
    h.run();
    assert!(h.query_by_label("Reset Size").is_some());
    assert!(h.query_by_label("Reset Strong").is_some());
    assert!(h.query_by_label("Reset Greeting").is_none());
    egui_pop_test::assert_all_named(&h);
    let snap = h.state().app.handle().debug_snapshot();
    assert_eq!(
        snap["settings_window"]["section"],
        serde_json::json!(egui_pop_gallery::pages::settings::PREVIEW_PAGE)
    );
}

#[test]
fn the_gallerys_keymap_is_clean() {
    let h = harness(Options::default());
    egui_pop_test::assert_keymap_clean(&h.state().app);
}

#[test]
fn every_editor_inspired_theme_draws_the_overview() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in BUILT_IN_THEMES.iter().filter(|t| !POP_THEMES.contains(t)) {
        let mut h = harness(options(theme, Density::Comfortable, "overview"));
        h.run();
        let tokens = Tokens::of(&h.ctx);
        assert!(tokens.resolved().problems().is_empty(), "{theme}");
        assert_eq!(tokens.resolved().spec().base, *theme);
        results.add(h.try_page_shot(format!("overview-{theme}")));
    }
}

#[test]
fn the_viewport_page_zooms_through_commands_and_reports_signals() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "viewport"));
    settle_viewport(&mut h);
    h.get_by_label("100 %").click();
    settle_viewport(&mut h);
    assert!(h.query_by_label("100.0 %").is_some());
    h.get_by_label("Zoom in").click();
    settle_viewport(&mut h);
    assert!(h.query_by_label("200.0 %").is_some());
    assert!(h.query_by_label_contains("command once: 200.0 %").is_some());
    let snap = h.state().app.handle().debug_snapshot();
    assert_eq!(snap["viewport"]["viewports"]["gallery"]["zoom"], 2.0);
    assert!(
        h.query_by_label_contains("Display target: Srgb primaries")
            .is_some()
    );
    // Fit, split before and after: the snapshot shows both, the
    // overlays and their handles.
    h.get_by_label("Fit").click();
    h.get_by_label("Split").click();
    settle_viewport(&mut h);
    let snap = h.state().app.handle().debug_snapshot();
    assert_eq!(
        snap["viewport"]["viewports"]["gallery"]["tiles"]["complete"],
        true
    );
    h.page_shot("viewport-pop-dark");
}

/// Runs a page until it settles: the viewport page until its tiles are
/// all on screen (they arrive from worker threads, each asking for a
/// frame), the others until they stop asking for frames.
fn run_page(h: &mut Harness<'_, Gallery>, page: &str) {
    if page == "viewport" {
        settle_viewport(h);
    } else if page == "preview" {
        // Its tiles are computed when asked: a few frames' work.
        for _ in 0..8 {
            let _ = h.run_ok();
        }
    } else {
        h.run();
    }
}

/// Runs until the viewport page's tiles are all on screen, waiting on the
/// demo source's own signal (never sleeping).
fn settle_viewport(h: &mut Harness<'_, Gallery>) {
    for _ in 0..40 {
        // Tiles arriving one by one keep asking for frames: past the
        // harness's step limit, the loop goes on waiting on the source.
        let _ = h.run_ok();
        let snap = h.state().app.handle().debug_snapshot();
        if snap["gallery.viewport"]["complete"] == true {
            return;
        }
        let f =
            h.state_mut()
                .app
                .debug_call("gallery.viewport", "wait_idle", &serde_json::json!(null));
        assert!(f.ok, "{f:?}");
    }
    panic!("the viewport page's tiles never completed");
}

#[test]
fn the_frame_page_draws_the_gallerys_own_frame_and_vetoes_closing() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "frame"));
    h.run();
    // The preview's buttons and regions, then the gallery's own frame.
    assert!(h.query_by_label("Preview menu").is_some());
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("frame-pop-dark"));
    let store = h.state().app.handle().store();
    egui_pop::core::lock(&store)
        .set(egui_pop::model::values::Set::new(
            "settings/window.frame",
            egui_pop::model::values::Change::To(egui_pop::model::values::Value::Choice(
                "own".into(),
            )),
            egui_pop::model::commands::Origin::User,
        ))
        .unwrap();
    h.run();
    assert!(egui_pop::core::frame::regions(&h.ctx).is_some());
    assert!(h.query_by_label("Window menu").is_some());
    h.get_by_label("Veto closing the window (a before-hook on frame.close)")
        .click();
    h.run();
    // The title bar's close button: the page's plugin vetoes it.
    // The title bar's, then the preview's.
    let closes: Vec<_> = h.query_all_by_label("Close").collect();
    assert_eq!(closes.len(), 2);
    closes[0].click();
    h.run();
    let trace = h.state().app.handle().step_traces().pop().unwrap();
    assert_eq!(trace.step.as_str(), "frame.close");
    assert!(trace.vetoed_by.is_some());
    results.add(h.try_window_shot("frame-own-pop-dark"));
}

#[test]
fn in_full_screen_the_gallerys_own_title_bar_stays_with_its_way_out() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "frame"));
    h.run();
    let store = h.state().app.handle().store();
    egui_pop::core::lock(&store)
        .set(egui_pop::model::values::Set::new(
            "settings/window.frame",
            egui_pop::model::values::Change::To(egui_pop::model::values::Value::Choice(
                "own".into(),
            )),
            egui_pop::model::commands::Origin::User,
        ))
        .unwrap();
    h.input_mut()
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .fullscreen = Some(true);
    h.run();
    // The logo and the menus stay; close and the way out of full screen,
    // no minimize or maximize (the preview on the page keeps its own).
    assert!(h.query_by_label("Window menu").is_some());
    assert_eq!(h.query_all_by_label("Exit full screen").count(), 1);
    assert_eq!(h.query_all_by_label("Minimize").count(), 1);
    assert_eq!(h.query_all_by_label("Close").count(), 2);
    let r = egui_pop::core::frame::regions(&h.ctx).expect("published");
    assert!(r.fullscreen && r.caption.is_some() && r.grip == 0, "{r:?}");
    h.window_shot("frame-full-screen-pop-dark");
}

#[test]
fn the_gallerys_own_frame_has_a_line_dimmer_when_inactive_and_rounds_while_floating() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "frame"));
    h.run();
    let store = h.state().app.handle().store();
    egui_pop::core::lock(&store)
        .set(egui_pop::model::values::Set::new(
            "settings/window.frame",
            egui_pop::model::values::Change::To(egui_pop::model::values::Value::Choice(
                "own".into(),
            )),
            egui_pop::model::commands::Origin::User,
        ))
        .unwrap();
    let place = |h: &mut Harness<'static, Gallery>, focused: bool, maximized: bool| {
        let v = h
            .input_mut()
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default();
        v.focused = Some(focused);
        v.maximized = Some(maximized);
        v.fullscreen = Some(false);
        h.run();
    };
    let mut results = egui_kittest::SnapshotResults::new();
    // An opaque window: square, its line in border.default, dimmer while
    // another window has the focus.
    place(&mut h, true, false);
    results.add(h.try_window_shot("frame-edge-active-pop-dark"));
    place(&mut h, false, false);
    results.add(h.try_window_shot("frame-edge-inactive-pop-dark"));
    // Transparent (the page's toggle): rounded while it floats free,
    // square maximized.
    h.get_by_label_contains("Rounded window corners").click();
    h.run();
    assert!(egui_pop::core::frame::rounding(&h.ctx));
    place(&mut h, true, false);
    results.add(h.try_window_shot("frame-edge-rounded-pop-dark"));
    place(&mut h, true, true);
    results.add(h.try_window_shot("frame-edge-maximized-pop-dark"));
}

#[test]
fn the_scale_page_sets_the_interface_zoom_and_draws_at_twice_the_pixels() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "scale"));
    h.run();
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("scale-pop-dark"));
    h.get_by_label("125%").click();
    h.run();
    assert!((h.ctx.zoom_factor() - 1.25).abs() < 1e-4);
    h.run();
    let app = h.state().app.handle().clone();
    assert!(
        app.events_since(0)
            .iter()
            .any(|e| e.name == "scale.changed" && e.data["to"] == 1.25)
    );
    // The overview at a native scale of 2: the same layout, twice the
    // pixels.
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .with_pixels_per_point(2.0)
        .shared_wgpu()
        .build_eframe(|cc| {
            veiled(
                Gallery::new(
                    &cc.egui_ctx,
                    options("pop-dark", Density::Comfortable, "overview"),
                )
                .expect("the gallery builds"),
            )
        });
    h.run();
    results.add(h.try_page_shot("overview-pop-dark@2x"));
}

#[test]
fn the_image_widgets_page_selects_a_thumbnail() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "images"));
    h.run();
    h.get_by_label("Image 3").click();
    h.run();
    assert!(h.query_by_label("Selected: Image 3").is_some());
    assert!(h.query_by_label("Histogram").is_some());
    assert!(h.query_by_label("Image 2000").is_none(), "virtualised");
    h.page_shot("images-pop-dark");
}

/// The last trace of a step, by its id.
fn last_trace_of(h: &Harness<'_, Gallery>, step: &str) -> egui_pop::api::steps::StepTrace {
    h.state()
        .app
        .handle()
        .step_traces()
        .into_iter()
        .rev()
        .find(|t| t.step.as_str() == step)
        .unwrap_or_else(|| panic!("no {step} step ran"))
}

#[test]
fn the_curves_and_wheels_page_runs_their_steps_and_caps_the_gain() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "grading"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        results.add(h.try_page_shot(format!("grading-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "grading"));
    h.run();
    // R resets the focused curve: one curve.change step.
    h.get_by_label("Tone curve").click_accesskit();
    h.run();
    h.key_press(egui::Key::R);
    h.run();
    let t = last_trace_of(&h, "curve.change");
    assert_eq!(t.args["curve"], "tone");
    assert_eq!(t.args["cause"], "reset");
    assert_eq!(t.args["to"], serde_json::json!([[0.0, 0.0], [1.0, 1.0]]));
    // Shift and the arrows push the gain's puck out: the page's plugin
    // keeps its chroma under the cap.
    h.get_by_label("Gain").click_accesskit();
    h.run();
    for _ in 0..8 {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
        h.run();
    }
    let t = last_trace_of(&h, "wheel.change");
    assert_eq!(t.args["wheel"], "gain");
    assert_eq!(t.redirected_by.len(), 1);
    let chroma = t.args["to"]["chroma"].as_f64().unwrap();
    assert!(chroma <= 0.6 + 1e-6, "{chroma}");
}

#[test]
fn the_labels_page_draws_labels_over_a_bright_and_a_dark_image() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "viewport-labels"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        h.get_by_label("Bright image");
        h.get_by_label("Dark image");
        let kit = egui_pop::core::kit::Kit::of(&h.ctx);
        let fill = kit
            .viewport_label
            .style(egui_pop::core::kit::State::REST)
            .fill;
        assert!(fill.a() > 0 && fill.a() < 255, "translucent: {fill:?}");
        results.add(h.try_page_shot(format!("viewport-labels-{theme}")));
    }
}

#[test]
fn the_regions_page_places_cards_around_and_over_an_image() {
    use egui_pop_gallery::pages::regions::{NARROW, WIDE, folded, solve};
    // Wide, every card has room; narrow, the lower priorities fold.
    let wide = solve(WIDE.0, WIDE.1);
    assert!(folded(&wide).is_empty(), "{}", wide.dump());
    let narrow = solve(NARROW.0, NARROW.1);
    assert_eq!(
        folded(&narrow),
        ["1/250 s", "Before / after"],
        "{}",
        narrow.dump()
    );
    // No two placed cards overlap, and each lies within the bounds.
    for (layout, bounds) in [(&wide, WIDE.0), (&narrow, NARROW.0)] {
        let rects: Vec<_> = layout.cards.iter().filter_map(|c| c.rect).collect();
        for (i, a) in rects.iter().enumerate() {
            assert!(a.x >= 0.0 && a.y >= 0.0, "{a:?}");
            assert!(a.x + a.w <= bounds[0] && a.y + a.h <= bounds[1], "{a:?}");
            for b in &rects[i + 1..] {
                let apart =
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(apart, "{a:?} {b:?}\n{}", layout.dump());
            }
        }
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "regions"));
    h.run();
    egui_pop_test::assert_all_named(&h);
    h.get_by_label("Regions, wide");
    h.get_by_label("Regions, narrow");
    h.get_by_label("Regions, narrow, folded: 1/250 s, Before / after");
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("regions-pop-dark"));
}

#[test]
fn the_cursors_page_shows_a_brush_outline_and_the_loupe() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "cursors"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        let r = h.get_by_label("Image viewport").rect();
        // Low and left, so the loupe has room above and to the right.
        h.hover_at(r.left_bottom() + egui::vec2(r.width() * 0.3, -r.height() * 0.25));
        h.run();
        h.run();
        let snap = h.state().app.handle().debug_snapshot();
        let vp = &snap["viewport"]["viewports"]["cursors-demo"];
        assert!(
            vp["cursor_shown"]
                .as_str()
                .unwrap_or("")
                .starts_with("Outline"),
            "{vp}"
        );
        assert!(
            vp["loupe"]["shown"]["tiles"].as_u64().unwrap_or(0) > 0,
            "{vp}"
        );
        assert_eq!(vp["loupe"]["shown"]["gpu"], true, "the GPU path");
        let t = last_trace_of(&h, "cursor.resolve");
        assert_eq!(t.args["viewport"], "gallery");
        assert_eq!(t.args["query"]["tool"], "brush");
        results.add(h.try_page_shot(format!("cursors-{theme}")));
    }
}

#[test]
fn the_navigator_page_zooms_through_its_step_and_a_plugin_caps_it() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "navigator"));
    h.run();
    egui_pop_test::assert_all_named(&h);
    assert!(h.query_by_label("Navigator").is_some());
    for _ in 0..12 {
        h.get_by_label("Zoom in").click();
        h.run();
    }
    let t = last_trace_of(&h, "zoom.change");
    assert_eq!(t.args["viewport"], "gallery");
    assert_eq!(t.args["to"]["zoom"], 4.0, "capped at 400 %");
    h.get_by_label("Fit").click();
    h.run();
    assert_eq!(last_trace_of(&h, "zoom.change").args["to"]["zoom"], "fit");
    h.get_by_label("Zoom in").click();
    h.run();
    h.page_shot("navigator-pop-dark");
}

#[test]
fn the_node_graph_page_shows_fifty_nodes_and_edits_through_its_steps() {
    use egui_pop::imaging::graph::{CMD_GRAPH_EDIT, CMD_GRAPH_READ, CMD_GRAPH_VIEW};
    use egui_pop::model::commands::Origin;
    let agent = || Origin::Agent("test".into());
    let mut h = harness(options("pop-dark", Density::Comfortable, "node-graph"));
    h.run();
    egui_pop_test::assert_all_named(&h);
    assert!(h.query_by_label("Processing graph").is_some());
    assert!(h.query_by_label("Graph overview").is_some());
    let read = |h: &mut Harness<'_, Gallery>| {
        h.state_mut()
            .app
            .run(
                &CMD_GRAPH_READ,
                serde_json::json!({ "graph": "gallery" }),
                agent(),
            )
            .now()
            .expect("answered now")
            .expect("read")
    };
    let graph = read(&mut h);
    assert_eq!(graph["nodes"].as_array().map(Vec::len), Some(50));
    assert_eq!(
        graph["level"], "overview",
        "fitted, fifty nodes are an overview"
    );
    // Groups fold into stacks in the overview.
    assert!(h.query_by_label("Unfold Tone (12 nodes)").is_some());
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("node-graph-pop-dark"));

    // The page's plugin keeps the output.
    let _ = h.state_mut().app.run(
        &CMD_GRAPH_EDIT,
        serde_json::json!({ "graph": "gallery", "edit": "delete", "nodes": ["output"] }),
        agent(),
    );
    h.run();
    h.run();
    let t = last_trace_of(&h, "graph.delete");
    assert!(t.vetoed_by.is_some(), "{t:?}");
    assert_eq!(read(&mut h)["nodes"].as_array().map(Vec::len), Some(50));

    // The detail view: each node's parameters, edited inline.
    for args in [
        serde_json::json!({ "graph": "gallery", "level": "detail" }),
        serde_json::json!({ "graph": "gallery", "focus": "exposure-1" }),
    ] {
        let _ = h.state_mut().app.run(&CMD_GRAPH_VIEW, args, agent());
    }
    h.run();
    h.run();
    assert_eq!(read(&mut h)["level"], "detail");
    // Every exposure node's slider (the first in view).
    let sliders: Vec<_> = h.query_all_by_label("Exposure").collect();
    assert!(!sliders.is_empty());
    assert!(
        sliders
            .iter()
            .all(|n| n.accesskit_node().role() == egui::accesskit::Role::Slider)
    );
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_page_shot("node-graph-detail-pop-dark"));
}

/// The node graph page's view: the part of the graph shown and the zoom.
fn graph_view(h: &mut Harness<'_, Gallery>) -> ([f64; 4], f64) {
    use egui_pop::imaging::graph::CMD_GRAPH_READ;
    let g = h
        .state_mut()
        .app
        .run(
            &CMD_GRAPH_READ,
            serde_json::json!({ "graph": "gallery" }),
            egui_pop::model::commands::Origin::Agent("test".into()),
        )
        .now()
        .expect("answered now")
        .expect("read");
    let v: Vec<f64> = g["visible"]
        .as_array()
        .expect("visible")
        .iter()
        .filter_map(serde_json::Value::as_f64)
        .collect();
    ([v[0], v[1], v[2], v[3]], g["zoom"].as_f64().expect("zoom"))
}

fn graph_drag(h: &mut Harness<'_, Gallery>, from: egui::Pos2, button: egui::PointerButton) {
    let by = egui::vec2(60.0, 30.0);
    h.hover_at(from);
    h.event(egui::Event::PointerButton {
        pos: from,
        button,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    h.step();
    for i in 1..=4 {
        h.hover_at(from + by * (i as f32 / 4.0));
        h.step();
    }
    h.event(egui::Event::PointerButton {
        pos: from + by,
        button,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.run();
}

fn graph_wheel(
    h: &mut Harness<'_, Gallery>,
    at: egui::Pos2,
    unit: egui::MouseWheelUnit,
    dy: f32,
    modifiers: egui::Modifiers,
) {
    h.hover_at(at);
    h.run();
    h.event(egui::Event::MouseWheel {
        unit,
        delta: egui::vec2(0.0, dy),
        modifiers,
        phase: egui::TouchPhase::Move,
        source: if unit == egui::MouseWheelUnit::Point {
            egui::MouseWheelSource::Trackpad
        } else {
            egui::MouseWheelSource::Wheel
        },
    });
    h.run();
}

/// Each documented gesture moves the page's graph: the wheel, two
/// fingers, a pinch, Ctrl and the wheel, a middle drag and a drag with
/// Space held, from the canvas and from a node (the overview's fifty
/// nodes cover most of it).
#[test]
fn the_node_graph_page_moves_with_every_navigation_gesture() {
    use egui::{Modifiers, MouseWheelUnit, PointerButton};
    let mut h = harness(options("pop-dark", Density::Comfortable, "node-graph"));
    h.run();
    let graph = h.get_by_label("Processing graph").rect();
    let canvas = graph.left_bottom() + egui::vec2(12.0, -12.0);
    let node = h
        .query_all_by_role(egui::accesskit::Role::Group)
        .map(|n| n.rect())
        .find(|r| graph.contains_rect(*r) && r.width() < graph.width() / 2.0)
        .expect("a node on the graph")
        .center();
    let moved =
        |h: &mut Harness<'_, Gallery>, what: &str, f: &dyn Fn(&mut Harness<'_, Gallery>)| {
            let before = graph_view(h);
            f(h);
            let after = graph_view(h);
            assert_ne!(before, after, "{what} moves the view");
            after
        };
    moved(&mut h, "the wheel", &|h| {
        graph_wheel(h, canvas, MouseWheelUnit::Line, -3.0, Modifiers::NONE)
    });
    moved(&mut h, "two fingers", &|h| {
        graph_wheel(h, canvas, MouseWheelUnit::Point, -40.0, Modifiers::NONE)
    });
    let (_, zoom) = graph_view(&mut h);
    let (_, zoomed) = moved(&mut h, "Ctrl and the wheel", &|h| {
        graph_wheel(h, canvas, MouseWheelUnit::Line, 2.0, Modifiers::COMMAND)
    });
    assert!(zoomed > zoom, "Ctrl and the wheel zoom in");
    moved(&mut h, "a pinch", &|h| {
        h.hover_at(canvas);
        h.event(egui::Event::Zoom(0.8));
        h.run();
    });
    for (what, at) in [("canvas", canvas), ("node", node)] {
        moved(&mut h, &format!("a middle drag from the {what}"), &|h| {
            graph_drag(h, at, PointerButton::Middle)
        });
        moved(&mut h, &format!("a Space drag from the {what}"), &|h| {
            h.key_down(egui::Key::Space);
            h.run();
            graph_drag(h, at, PointerButton::Primary);
            h.key_up(egui::Key::Space);
            h.run();
        });
    }
}

/// The shared navigation model on the gallery's node graph page: hand
/// mode pans with a primary drag from a node, the view keys move the
/// view, F frames, and the commands reach the graph from the keymap.
#[test]
fn the_node_graph_page_follows_the_navigation_model() {
    use egui::{Key, Modifiers, PointerButton};
    let mut h = harness(options("pop-dark", Density::Comfortable, "node-graph"));
    h.run();
    let graph = h.get_by_label("Processing graph").rect();
    let canvas = graph.left_bottom() + egui::vec2(12.0, -12.0);
    let node = h
        .query_all_by_role(egui::accesskit::Role::Group)
        .map(|n| n.rect())
        .find(|r| graph.contains_rect(*r) && r.width() < graph.width() / 2.0)
        .expect("a node on the graph")
        .center();
    // Off: a primary drag from a node does not pan.
    h.hover_at(canvas);
    h.run();
    let before = graph_view(&mut h);
    h.key_press(Key::H);
    h.run();
    assert!(
        egui_pop::viewport::navigation::hand(&h.ctx),
        "H turns hand mode on"
    );
    graph_drag(&mut h, node, PointerButton::Primary);
    assert_ne!(graph_view(&mut h), before, "hand mode pans from a node");
    h.hover_at(canvas);
    h.key_press(Key::H);
    h.run();
    assert!(!egui_pop::viewport::navigation::hand(&h.ctx));
    let (_, zoom) = graph_view(&mut h);
    h.hover_at(canvas);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Plus);
    h.run();
    let (_, zoomed) = graph_view(&mut h);
    assert!(zoomed > zoom, "Ctrl+Plus zooms in");
    let before = graph_view(&mut h);
    h.key_press_modifiers(Modifiers::COMMAND, Key::ArrowRight);
    h.run();
    assert_ne!(graph_view(&mut h), before, "Ctrl+Right pans");
    let before = graph_view(&mut h);
    h.key_press(Key::Home);
    h.run();
    assert_ne!(graph_view(&mut h), before, "Home fits");
}

/// The canvas zoom control under the gallery's node graph: its buttons
/// and its menu send the navigation commands to the graph, its
/// percentage follows the graph's zoom.
#[test]
fn the_node_graph_pages_zoom_control_drives_the_graph() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "node-graph"));
    h.run();
    let (_, fitted) = graph_view(&mut h);
    h.get_by_label("Zoom in").click();
    h.run();
    let (_, zoomed) = graph_view(&mut h);
    assert!(zoomed > fitted, "Zoom in zooms in");
    h.get_by_label("Zoom level").click();
    h.run();
    for item in ["Fit", "Frame the selection", "100 %", "25 %", "50 %"] {
        assert!(
            h.query_all_by_label(item).next().is_some(),
            "the menu offers {item}"
        );
    }
    h.page_shot("node-graph-zoom-menu-pop-dark");
    // The menu's item, not the playground's button of the same name.
    let menu_item = |h: &Harness<'_, Gallery>, label: &str| {
        let level = h.get_by_label("Zoom level").rect().center();
        h.get_all_by_label(label)
            .min_by(|a, b| {
                let d = |n: &egui_kittest::Node<'_>| (n.rect().center() - level).length();
                d(a).total_cmp(&d(b))
            })
            .expect("the menu's item")
            .click();
    };
    menu_item(&h, "100 %");
    h.run();
    let (_, zoom) = graph_view(&mut h);
    assert!((zoom - 1.0).abs() < 0.01, "100 %: {zoom}");
    assert_eq!(
        h.get_by_label("Zoom level").value().as_deref(),
        Some("100 %")
    );
    h.get_by_label("Zoom level").click();
    h.run();
    menu_item(&h, "Fit");
    h.run();
    let (_, zoom) = graph_view(&mut h);
    assert!((zoom - fitted).abs() < 1e-6, "Fit: {zoom} against {fitted}");
}

#[test]
fn the_node_graph_page_routes_wires_around_the_nodes() {
    use egui_pop::imaging::graph::CMD_GRAPH_READ;
    use egui_pop::model::commands::Origin;
    let mut h = harness(options("pop-dark", Density::Comfortable, "node-graph"));
    h.run();
    h.get_by_label("Orthogonal wires").click();
    h.run();
    h.run();
    let graph = h
        .state_mut()
        .app
        .run(
            &CMD_GRAPH_READ,
            serde_json::json!({ "graph": "gallery" }),
            Origin::Agent("test".into()),
        )
        .now()
        .expect("answered now")
        .expect("read");
    assert_eq!(graph["wires"], "orthogonal");
    let routes = graph["routes"].as_array().expect("the routes");
    assert!(!routes.is_empty());
    for r in routes {
        let points = r["points"].as_array().expect("points");
        assert!(points.len() >= 2, "{r}");
        for w in points.windows(2) {
            assert!(w[0][0] == w[1][0] || w[0][1] == w[1][1], "slanted: {r}");
        }
    }
    egui_pop_test::assert_all_named(&h);
    h.page_shot("node-graph-orthogonal-pop-dark");
}

#[test]
fn the_node_graph_page_exports_the_graph_as_svg() {
    use egui_pop::imaging::graph::{CMD_GRAPH_EXPORT, CMD_GRAPH_SELECT};
    use egui_pop::model::commands::Origin;
    let mut h = harness(options("pop-dark", Density::Comfortable, "node-graph"));
    h.run();
    assert!(
        h.query_by_label("Export").is_some(),
        "the page's Export menu"
    );
    let export = |h: &mut Harness<'static, Gallery>, args: serde_json::Value| {
        h.state_mut()
            .app
            .run(&CMD_GRAPH_EXPORT, args, Origin::Agent("test".into()))
            .now()
            .expect("answered now")
            .expect("exported")["svg"]
            .as_str()
            .expect("the svg")
            .to_string()
    };
    let svg = export(&mut h, serde_json::json!({ "graph": "gallery" }));
    assert!(svg.starts_with("<svg "), "{svg}");
    assert_eq!(svg.matches("<g data-node=").count(), 50);
    assert_eq!(
        svg,
        export(&mut h, serde_json::json!({ "graph": "gallery" }))
    );
    let _ = h.state_mut().app.run(
        &CMD_GRAPH_SELECT,
        serde_json::json!({ "graph": "gallery", "nodes": ["blur-1", "sharpen-1"] }),
        Origin::Agent("test".into()),
    );
    h.run();
    let svg = export(
        &mut h,
        serde_json::json!({ "graph": "gallery", "selection": true, "level": "detail" }),
    );
    assert_eq!(svg.matches("<g data-node=").count(), 2, "{svg}");
    assert_eq!(svg.matches("data-edge=").count(), 1, "{svg}");
    assert!(svg.contains("data-param=\"radius\""), "{svg}");
}

/// How many pixels around `region` (points), outside `except`, differ
/// plainly (by more than 48 in a channel) between two renders: what an
/// eye sees change, not a rounding.
fn changed_pixels(
    a: &image::RgbaImage,
    b: &image::RgbaImage,
    region: egui::Rect,
    except: Option<egui::Rect>,
    ppp: f32,
) -> usize {
    let r = region.expand(8.0);
    let (x0, y0) = (
        (r.min.x * ppp).max(0.0) as u32,
        (r.min.y * ppp).max(0.0) as u32,
    );
    let x1 = ((r.max.x * ppp) as u32).min(a.width().min(b.width()));
    let y1 = ((r.max.y * ppp) as u32).min(a.height().min(b.height()));
    let mut n = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let at = egui::pos2(x as f32 / ppp, y as f32 / ppp);
            if except.is_some_and(|e| e.contains(at)) {
                continue;
            }
            let (p, q) = (a.get_pixel(x, y).0, b.get_pixel(x, y).0);
            if (0..3).any(|c| p[c].abs_diff(q[c]) > 48) {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn the_node_graph_page_selects_deletes_and_undoes_wires() {
    use egui_pop::imaging::graph::{CMD_GRAPH_READ, CMD_GRAPH_SELECT, CMD_GRAPH_VIEW};
    use egui_pop::model::commands::Origin;
    let agent = || Origin::Agent("test".into());
    let mut h = harness(options("pop-dark", Density::Comfortable, "node-graph"));
    h.run();
    let read = |h: &mut Harness<'_, Gallery>| {
        h.state_mut()
            .app
            .run(
                &CMD_GRAPH_READ,
                serde_json::json!({ "graph": "gallery" }),
                agent(),
            )
            .now()
            .expect("answered now")
            .expect("read")
    };
    // The ports' level, around the first row.
    for args in [
        serde_json::json!({ "graph": "gallery", "level": "ports" }),
        serde_json::json!({ "graph": "gallery", "focus": "exposure-1" }),
    ] {
        let _ = h.state_mut().app.run(&CMD_GRAPH_VIEW, args, agent());
    }
    h.run();
    h.run();
    assert_eq!(read(&mut h)["level"], "ports");
    let edges = read(&mut h)["edges"]
        .as_array()
        .map(Vec::len)
        .expect("edges");
    let name = "Load 1, output Image to Exposure 1, input Image";
    let wire = h.get_by_label(name);
    assert_eq!(
        wire.accesskit_node().role(),
        egui::accesskit::Role::Button,
        "a wire is an item"
    );
    let region = wire.rect();
    let at = region.center();
    // Columns wide enough that a wire is long enough to see and click.
    assert!(region.width() >= 120.0, "a wire of {region:?}");
    egui_pop_test::assert_all_named(&h);
    assert!(
        h.query_by_label("Click a wire to select it").is_some(),
        "the hint, until a wire is selected"
    );
    let rest = h.render().expect("render");

    // Hovered: thicker and lighter, its ports ringed, its ends named.
    h.input_mut().events.push(egui::Event::PointerMoved(at));
    h.run();
    let tip = h
        .query_by_label("Load 1 · Image to Exposure 1 · Image")
        .map(|t| t.rect().expand(12.0))
        .expect("the tooltip");
    assert_eq!(
        h.output().platform_output.cursor_icon,
        egui::CursorIcon::PointingHand,
        "a hand over a wire"
    );
    let hovered = h.render().expect("render");
    let ppp = h.ctx.pixels_per_point();
    // The wire itself, not its tooltip.
    let seen = changed_pixels(&rest, &hovered, region, Some(tip), ppp);
    // As much as a band 1.5 points wide along the whole wire.
    let wire_px = region.width() * ppp;
    assert!(
        seen as f32 >= wire_px * 1.5 * ppp,
        "a hovered wire stands out: {seen} pixels changed along {wire_px}"
    );
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("node-graph-wire-hover-pop-dark"));

    // An agent selects a wire; graph.read says so.
    let other = serde_json::json!({
        "from": { "node": "load-2", "port": "image" },
        "to": { "node": "exposure-2", "port": "image" },
    });
    let _ = h.state_mut().app.run(
        &CMD_GRAPH_SELECT,
        serde_json::json!({ "graph": "gallery", "edges": [other] }),
        agent(),
    );
    h.run();
    assert_eq!(read(&mut h)["selected_edges"], serde_json::json!([other]));
    // A click selects the hovered wire alone, Delete disconnects it: one
    // graph.disconnect step, one undo.
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.input_mut().events.push(button(true));
    h.step();
    h.input_mut().events.push(button(false));
    h.run();
    let first = serde_json::json!({
        "from": { "node": "load-1", "port": "image" },
        "to": { "node": "exposure-1", "port": "image" },
    });
    assert_eq!(read(&mut h)["selected_edges"], serde_json::json!([first]));
    // Off the wire, so the selection shows as it is.
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(at + egui::vec2(0.0, 60.0)));
    h.run();
    let selected = h.render().expect("render");
    let seen = changed_pixels(&rest, &selected, region, None, ppp);
    // As much as a band 6 points wide along the whole wire: the glow.
    assert!(
        seen as f32 >= wire_px * 6.0 * ppp,
        "a selected wire stands out: {seen} pixels changed along {wire_px}"
    );
    assert!(
        h.query_by_label("Click a wire to select it").is_none(),
        "the hint goes once a wire was selected"
    );
    results.add(h.try_page_shot("node-graph-wire-selected-pop-dark"));
    h.key_press(egui::Key::Delete);
    h.run();
    h.run();
    let t = last_trace_of(&h, "graph.disconnect");
    assert_eq!(t.args["edges"], serde_json::json!([first]), "{t:?}");
    assert_eq!(t.args["cause"], "key");
    let graph = read(&mut h);
    assert_eq!(graph["edges"].as_array().map(Vec::len), Some(edges - 1));
    assert_eq!(graph["selected_edges"], serde_json::json!([]));
    h.get_by_label("Undo").click();
    h.run();
    h.run();
    assert_eq!(
        read(&mut h)["edges"].as_array().map(Vec::len),
        Some(edges),
        "one edit, one undo"
    );
    assert!(h.query_by_label(name).is_some());
}

#[test]
fn the_graph_file_page_writes_an_edit_into_the_file() {
    use egui_pop::imaging::graph::CMD_GRAPH_EDIT;
    use egui_pop::model::commands::Origin;
    let mut h = harness(options("pop-dark", Density::Comfortable, "graph-file"));
    h.run();
    egui_pop_test::assert_all_named(&h);
    assert!(h.query_by_label("Graph file").is_some());
    assert!(
        h.query_by_label_contains("5 nodes, 5 wires, format 1, 0 edits")
            .is_some()
    );
    assert!(h.query_by_label_contains("    pos: [240, 0]\n").is_some());
    // An agent moves a node: a step, then the line in the file.
    let _ = h.state_mut().app.run(
        &CMD_GRAPH_EDIT,
        serde_json::json!({
            "graph": "file",
            "edit": "move",
            "moves": [{ "node": "blur", "to": [260.0, 20.0] }],
        }),
        Origin::Agent("test".into()),
    );
    h.run();
    h.run();
    let t = last_trace_of(&h, "graph.move");
    assert_eq!(t.args["graph"], "file");
    assert!(h.query_by_label_contains("1 edits").is_some());
    assert!(h.query_by_label_contains("    pos: [260, 20]\n").is_some());
    // The comments stay.
    assert!(
        h.query_by_label_contains("radius: 3.5 # softer than the kind's")
            .is_some()
    );
}

#[test]
fn the_workbench_page_opens_moves_and_vetoes_panels() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "workbench"));
    h.run();
    h.get_by_label("Open the demonstration panels").click();
    h.run();
    h.run();
    let app = h.state().app.handle().clone();
    let outline = egui_pop::model::ids::PanelId::from_static("gallery.outline");
    let console = egui_pop::model::ids::PanelId::from_static("gallery.console");
    assert!(app.panel_visible(&outline));
    assert!(h.query_by_label("Sections of the document.").is_some());
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_body_shot("workbench-pop-dark"));
    // The console stays in the bottom panel: refused.
    h.get_by_label("Move Console to the start side").click();
    h.run();
    assert_eq!(
        app.layout().area_of(&console),
        Some(egui_pop::model::panels::Area::Bottom)
    );
    // Moves are vetoed while the box is ticked.
    h.get_by_label("Veto moves (a before-hook on workbench.move)")
        .click();
    h.run();
    h.get_by_label("Move Outline to the end side").click();
    h.run();
    assert_eq!(
        app.layout().area_of(&outline),
        Some(egui_pop::model::panels::Area::StartSide)
    );
    h.get_by_label("Veto moves (a before-hook on workbench.move)")
        .click();
    h.run();
    h.get_by_label("Move Outline to the end side").click();
    h.run();
    assert_eq!(
        app.layout().area_of(&outline),
        Some(egui_pop::model::panels::Area::EndSide)
    );
}

#[test]
fn the_workbench_page_names_a_scratch_instances_title() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "workbench"));
    h.run();
    h.get_by_label("New Scratch").click();
    h.run();
    h.run();
    let app = h.state().app.handle().clone();
    let second = egui_pop::model::ids::PanelId::from_static("gallery.scratch#2");
    assert!(h.query_by_label("Scratch 2 (instance 2): 0").is_some());
    // The application names it: its tab and the instance drawn follow.
    app.set_instance_title(&second, Some("Shopping list".into()))
        .unwrap();
    h.run();
    h.run();
    // Its tab (and the region the tab names) read the new title.
    assert!(h.query_all_by_label("Shopping list").next().is_some());
    assert!(h.query_by_label("Shopping list (instance 2): 0").is_some());
    assert_eq!(
        app.layout().instance(&second).unwrap().title.as_deref(),
        Some("Shopping list")
    );
    // Back to the generated one.
    app.set_instance_title(&second, None).unwrap();
    h.run();
    h.run();
    assert!(h.query_all_by_label("Shopping list").next().is_none());
    assert!(h.query_by_label("Scratch 2 (instance 2): 0").is_some());
}

#[test]
fn the_layout_page_toggles_the_areas_and_opens_the_layout_menu() {
    use egui_pop::api::layout_controls::{self, MENU_LAYOUT, SideBarPosition};
    use egui_pop::model::panels::Area;
    let mut h = harness(options("pop-dark", Density::Comfortable, "layout"));
    h.run();
    let app = h.state().app.handle().clone();
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("layout-pop-dark"));
    let toggled = |h: &Harness<'_, Gallery>| {
        h.get_by_label("Toggle primary side bar")
            .accesskit_node()
            .toggled()
    };
    assert_eq!(toggled(&h), Some(egui::accesskit::Toggled::True));
    h.get_by_label("Toggle primary side bar").click();
    h.run();
    h.run();
    assert!(app.layout().folded.contains(&Area::StartSide));
    assert_eq!(toggled(&h), Some(egui::accesskit::Toggled::False));
    h.get_by_label("Toggle primary side bar").click();
    h.run();
    h.run();
    assert!(app.layout().folded.is_empty());
    h.get_by_label("Customize layout").click();
    h.run();
    assert_eq!(egui_pop::api::menus::popup_open(&app), Some(MENU_LAYOUT));
    assert!(
        h.query_by_label("Save the current arrangement as…")
            .is_some()
    );
    results.add(h.try_page_shot("layout-menu-pop-dark"));
    h.get_by_label("Primary side bar on the right").click();
    h.run();
    h.run();
    assert_eq!(
        layout_controls::side_bar_position(&app),
        SideBarPosition::Right
    );
}

#[test]
fn the_layout_controls_mirror_their_icons_with_the_primary_side_bar() {
    use egui_pop::api::layout_controls::{self, MENU_LAYOUT, SideBarPosition};
    use egui_pop::api::menus;
    use egui_pop::model::commands::Origin;
    use egui_pop::model::panels::Area;
    const PRIMARY: &str = "Toggle primary side bar";
    const PANEL: &str = "Toggle panel";
    const SECONDARY: &str = "Toggle secondary side bar";
    let mut h = harness(options("pop-dark", Density::Comfortable, "layout"));
    h.run();
    let app = h.state().app.handle().clone();
    // The icon a side bar's toggle shows: its side, filled while shown.
    let expected = |side: &str, area: Area| {
        if layout_controls::area_shown(&app, area) {
            format!("layout-{side}")
        } else {
            format!("layout-{side}-off")
        }
    };
    // The title bar's toggles, as the debug bridge's icons list them.
    let drawn = |h: &Harness<'_, Gallery>, label: &str| {
        let drawn = egui_pop::core::icon::registry::drawn(&h.ctx);
        drawn
            .iter()
            .find(|d| d.surface == "layout controls" && d.label == label)
            .map(|d| d.icon.clone())
            .unwrap_or_else(|| panic!("{label} in {drawn:?}"))
    };
    // Their order on screen, from the left.
    let order = |h: &Harness<'_, Gallery>| {
        let mut toggles =
            [PRIMARY, PANEL, SECONDARY].map(|label| (h.get_by_label(label).rect().left(), label));
        toggles.sort_by(|a, b| a.0.total_cmp(&b.0));
        toggles.map(|(_, label)| label)
    };
    // The layout menu's rows, opened by its button.
    let menu_icon = |h: &mut Harness<'_, Gallery>, label: &str| {
        if menus::popup_open(&app) != Some(MENU_LAYOUT) {
            h.get_by_label("Customize layout").click();
            h.run();
            h.run();
        }
        let rows = menus::rows_drawn(&h.ctx);
        rows.iter()
            .find(|r| r.menu == MENU_LAYOUT && r.label == label)
            .and_then(|r| r.icon.clone())
            .unwrap_or_else(|| panic!("{label} in {rows:?}"))
    };
    // By default: the primary side bar on the left.
    assert_eq!(drawn(&h, PRIMARY), expected("left", Area::StartSide));
    assert_eq!(drawn(&h, SECONDARY), expected("right", Area::EndSide));
    assert_eq!(order(&h), [PRIMARY, PANEL, SECONDARY]);
    assert_eq!(
        menu_icon(&mut h, PRIMARY),
        expected("left", Area::StartSide)
    );
    assert_eq!(
        menu_icon(&mut h, SECONDARY),
        expected("right", Area::EndSide)
    );
    menus::close_popup(&app);
    h.run();
    // On the right: the icons and the order mirror, the commands stay.
    let _ = h.state_mut().app.run(
        &layout_controls::CMD_SIDE_BAR_POSITION,
        serde_json::json!({ "position": "right" }),
        Origin::Agent("test".into()),
    );
    h.run();
    h.run();
    assert_eq!(
        layout_controls::side_bar_position(&app),
        SideBarPosition::Right
    );
    assert_eq!(drawn(&h, PRIMARY), expected("right", Area::StartSide));
    assert_eq!(drawn(&h, SECONDARY), expected("left", Area::EndSide));
    assert_eq!(order(&h), [SECONDARY, PANEL, PRIMARY]);
    assert_eq!(
        menu_icon(&mut h, PRIMARY),
        expected("right", Area::StartSide)
    );
    assert_eq!(
        menu_icon(&mut h, SECONDARY),
        expected("left", Area::EndSide)
    );
    // Folded, the primary side bar's toggle keeps its side, outlined.
    menus::close_popup(&app);
    h.run();
    h.get_by_label(PRIMARY).click();
    h.run();
    h.run();
    assert!(app.layout().folded.contains(&Area::StartSide));
    assert_eq!(drawn(&h, PRIMARY), "layout-right-off");
    assert_eq!(menu_icon(&mut h, PRIMARY), "layout-right-off");
}

#[test]
fn the_workbench_page_shows_where_a_tab_dragged_to_another_area_would_land() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "workbench"));
    h.run();
    h.get_by_label("Open the demonstration panels").click();
    h.run();
    h.run();
    let app = h.state().app.handle().clone();
    let notes = egui_pop::model::ids::PanelId::from_static("gallery.notes");
    // The tabs, not the placement table's rows.
    let tab = |h: &Harness<'_, Gallery>, name: &str| {
        h.get_by_role_and_label(egui::accesskit::Role::Tab, name)
            .rect()
    };
    let notes_tab = tab(&h, "Notes");
    // The Notes tab, from the bottom panel over the middle of the end
    // side bar's group, held there.
    let a = notes_tab.center();
    let b = app
        .area_rect(egui_pop::model::panels::Area::EndSide)
        .expect("the end side bar is drawn")
        .center();
    // Event by event, a frame each, as egui_stack follows a tab's drag.
    let pointer = |h: &mut Harness<'_, Gallery>, e: egui::Event| {
        h.input_mut().events.push(e);
        h.step();
    };
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    pointer(&mut h, egui::Event::PointerMoved(a));
    pointer(&mut h, button(a, true));
    for i in 1..=8 {
        pointer(
            &mut h,
            egui::Event::PointerMoved(a + (b - a) * (i as f32 / 8.0)),
        );
    }
    h.step();
    let hint = app.drop_hint().expect("a hint while dragging");
    assert_eq!((hint.panel.clone(), hint.area), (notes.clone(), "end_side"));
    assert_eq!(hint.index, Some(2), "after Inspector and Properties");
    assert!(hint.rect.contains(b));
    let snap = app.debug_snapshot();
    assert_eq!(
        snap["workbench"]["drop_hint"]["zone"], "center",
        "joins its tabs"
    );
    assert_eq!(snap["workbench"]["drop_hint"]["index"], 2);
    h.body_shot("workbench-drag-pop-dark");
    pointer(&mut h, button(b, false));
    h.run();
    assert!(app.drop_hint().is_none());
    assert_eq!(
        app.layout().area_of(&notes),
        Some(egui_pop::model::panels::Area::EndSide)
    );
}

#[test]
fn the_workbench_page_shows_drop_zones_and_arranges_the_bottom_area_as_a_grid() {
    use egui_pop::model::layout::Node;
    use egui_pop::model::panels::Area;
    let mut h = harness(options("pop-dark", Density::Comfortable, "workbench"));
    h.run();
    let app = h.state().app.handle().clone();
    let bottom = |app: &egui_pop::api::AppHandle| {
        let layout = app.layout();
        let (_, node) = layout
            .areas
            .iter()
            .find(|(a, _)| *a == Area::Bottom)
            .cloned()
            .unwrap();
        node
    };
    let console = egui_pop::model::ids::PanelId::from_static("gallery.console");
    let notes = egui_pop::model::ids::PanelId::from_static("gallery.notes");
    let properties = egui_pop::model::ids::PanelId::from_static("gallery.properties");
    let three = h.get_by_label("Three groups in the bottom area");
    three.scroll_to_me();
    h.run();
    h.get_by_label("Three groups in the bottom area").click();
    h.run();
    h.run();
    let order = |node: &Node| -> Vec<egui_pop::model::ids::PanelId> {
        node.panels()
            .into_iter()
            .filter(|p| [&console, &notes, &properties].contains(p))
            .cloned()
            .collect()
    };
    assert_eq!(
        order(&bottom(&app)),
        [console.clone(), notes.clone(), properties.clone()]
    );
    // The Notes tab, held over the left edge of the console's group: the
    // left half of the group is bordered and tinted. Halfway down the
    // area, clear of the top band: egui_stack lays the edge bands on the
    // body below the tab bar and a stack band under it, so the console's
    // first line sits in the top band too, nearer its edge than the left.
    let tab = |h: &Harness<'_, Gallery>, name: &str| {
        h.get_by_role_and_label(egui::accesskit::Role::Tab, name)
            .rect()
    };
    let a = tab(&h, "Notes").center();
    let body = h.get_by_label("> ready").rect();
    let area = app
        .area_rect(Area::Bottom)
        .expect("the bottom area is drawn");
    let b = egui::pos2(body.left() + 6.0, area.center().y);
    let pointer = |h: &mut Harness<'_, Gallery>, e: egui::Event| {
        h.input_mut().events.push(e);
        h.step();
    };
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    pointer(&mut h, egui::Event::PointerMoved(a));
    pointer(&mut h, button(a, true));
    for i in 1..=8 {
        pointer(
            &mut h,
            egui::Event::PointerMoved(a + (b - a) * (i as f32 / 8.0)),
        );
    }
    h.step();
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_body_shot("workbench-zone-pop-dark"));
    pointer(&mut h, button(b, false));
    h.run();
    assert_eq!(
        order(&bottom(&app)),
        [notes.clone(), console.clone(), properties.clone()]
    );
    // The groups around the console's, as a grid.
    h.get_by_label("Bottom: arrange as grid").click();
    h.run();
    h.run();
    let grid = bottom(&app);
    assert!(
        matches!(&grid, Node::Grid { .. })
            || matches!(&grid, Node::Split { b, .. } if matches!(**b, Node::Grid { .. })),
        "{grid:?}"
    );
    h.remove_cursor();
    h.run();
    results.add(h.try_body_shot("workbench-grid-pop-dark"));
    // And back in a row.
    h.get_by_label("Bottom: arrange as row").click();
    h.run();
    assert!(!format!("{:?}", bottom(&app)).contains("Grid"));
}

/// A floating panel's title opens the panel menu a docked tab opens.
#[test]
fn a_floating_palettes_title_opens_the_panel_menu() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "palettes"));
    h.run();
    h.get_by_label("Open the palettes").click();
    h.run();
    h.run();
    h.get_by_label("Navigator").click_secondary();
    h.run();
    // Dock back shows its key beside it.
    for entry in ["Detach into a window", "Move to group", "Dock back"] {
        assert!(
            h.query_by_label_contains(entry).is_some(),
            "the menu lists {entry}"
        );
    }
    h.remove_cursor();
    h.run();
    h.page_shot("palette-panel-menu-pop-dark");
}

#[test]
fn the_palettes_page_floats_a_toolbox_a_colour_palette_and_a_navigator() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "palettes"));
    h.run();
    let app = h.state().app.handle().clone();
    let toolbox = egui_pop::model::ids::PanelId::from_static("gallery.toolbox");
    let navigator = egui_pop::model::ids::PanelId::from_static("gallery.navigator");
    assert!(
        !app.panel_visible(&toolbox),
        "closed until the page opens it"
    );
    h.get_by_label("Open the palettes").click();
    h.run();
    h.run();
    assert!(app.layout().floating_of(&toolbox).is_some());
    assert!(app.layout().floating_of(&navigator).is_some());
    h.get_by_label("Brush").click();
    h.run();
    h.get_by_label("Blue").click();
    h.run();
    h.remove_cursor();
    h.run();
    egui_pop_test::assert_all_named(&h);
    assert!(h.query_by_label_contains("Tool: Brush").is_some());
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("palettes-pop-dark"));
    // The navigator, dragged over the playground's side bar: a plain
    // drag only moves, the hint says how to dock.
    let a = h.get_by_label("Navigator").rect().center();
    let b = h.get_by_label("Playground").rect().center();
    h.drag_at(a);
    h.run();
    for i in 1..=4 {
        h.hover_at(a + (b - a) * (i as f32 / 4.0));
        h.run();
    }
    let hint = app.drop_hint().expect("a hint while dragging");
    assert!(!hint.armed && hint.preview.is_none(), "{hint:?}");
    assert_eq!(
        egui_pop::api::palettes::drag_hint(&app).as_deref(),
        Some("Hold Ctrl to dock")
    );
    // In the status bar, the gallery having one.
    assert!(h.query_by_label("Hold Ctrl to dock").is_some());
    results.add(h.try_body_shot("palettes-drag-hint-pop-dark"));
    // The dock keys pressed mid-drag: dropped there, it docks.
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::COMMAND));
    h.run();
    // Before the drop, the ghost of its tab where it would land.
    let hint = app.drop_hint().expect("a hint while dragging");
    assert!(hint.armed);
    let ghost = hint.preview.expect("a ghost tab where it may dock");
    assert_eq!(ghost.area, "end_side");
    h.drop_at(b);
    h.run();
    h.run();
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run();
    assert!(app.layout().floating_of(&navigator).is_none());
    assert_eq!(
        app.layout().area_of(&navigator),
        Some(egui_pop::model::panels::Area::EndSide)
    );
}

#[test]
fn the_strips_page_feeds_an_indicator_and_folds_the_side_bar() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "strips"));
    h.run();
    assert!(h.query_by_label("No job").is_some());
    h.get_by_label("Start").click();
    h.run();
    h.get_by_label("50%").click();
    h.run();
    h.run();
    // In the status bar, and in the page's list.
    assert_eq!(h.query_all_by_label_contains("Exporting 50").count(), 2);
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_body_shot("strips-pop-dark"));
    h.get_by_label("Fold the side bar (Ctrl+B)").click();
    h.run();
    let app = h.state().app.handle().clone();
    assert!(
        app.layout()
            .folded
            .contains(&egui_pop::model::panels::Area::StartSide)
    );
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::B);
    h.run();
    assert!(app.layout().folded.is_empty());
}

#[test]
fn the_strips_page_shows_live_states_a_popover_and_a_hover_card() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "strips"));
    h.run();
    let app = h.state().app.handle().clone();
    // The page's own items show on this page only.
    assert!(h.query_by_label("No problem").is_some());
    assert!(h.query_by_label("Node: connected").is_some());
    h.get_by_label("Add an error").click();
    h.run();
    h.get_by_label("Add a warning").click();
    h.run();
    h.get_by_label("Add a warning").click();
    h.run();
    assert!(h.query_by_label("Errors: 1").is_some());
    assert!(h.query_by_label("Warnings: 2").is_some());
    // The popover, as an agent or the page's button opens it.
    h.get_by_label("Open the problems popover").click();
    h.run();
    h.run();
    assert!(h.query_by_label("Dismiss all").is_some());
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_body_shot("strips-popover-pop-dark"));
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label("Dismiss all").is_none());
    // The node's card, its link running a command.
    h.get_by_label("Show the node's card").click();
    h.run();
    h.run();
    assert!(h.query_by_label("Reconnect").is_some());
    results.add(h.try_body_shot("strips-card-pop-dark"));
    let node = egui_pop::api::strips::status(&app)
        .into_iter()
        .find(|e| e.id == "gallery.node")
        .unwrap();
    assert_eq!(node.priority, 10);
    assert!(node.card.is_some());
    assert_eq!(node.icon.as_deref(), Some("phosphor:plugs-connected"));
    // An item shown by its icon alone keeps its label as its name.
    let sync = egui_pop::api::strips::status(&app)
        .into_iter()
        .find(|e| e.id == "gallery.sync")
        .unwrap();
    assert!(sync.text.is_empty());
    assert_eq!(sync.icon.as_deref(), Some("phosphor:cloud-check"));
    assert!(h.query_by_label("Sync: up to date").is_some());
}

/// A panel whose content is not current (`pop.panel.state`), drawn by the
/// workbench's chrome: dimmed, a busy mark on its corner and on its tab
/// once the delay passed; a failure shows at once, its reason read in
/// its mark's name.
#[test]
fn a_panel_not_current_is_dimmed_with_its_mark() {
    use egui_pop::api::bus::{PanelState, PanelStateAsk, mark_id};
    use egui_pop::core::indicator;
    const PROPERTIES: &str = "gallery.properties";
    let mut h = harness(options("pop-dark", Density::Comfortable, "workbench"));
    h.run();
    h.get_by_label("Open the demonstration panels").click();
    h.run();
    let app = h.state().app.handle().clone();
    let ask = |state| app.request_panel_state(PanelStateAsk::new(PROPERTIES, state, "gallery"));
    // Properties edits the selection (`PanelKind::Control`): at rest its
    // tab carries the edits mark, the busy mark taking its slot while it
    // shows.
    let edits = indicator::find(&h.ctx, &mark_id(PROPERTIES, true)).expect("the edits mark");
    assert_eq!(edits.state, "edit");
    assert_eq!(edits.name.as_deref(), Some("Edits your work"));
    let kind = app.describe_panel(PROPERTIES).map(|d| d.kind);
    assert_eq!(kind, Some(egui_pop::model::panels::PanelKind::Control));
    let at_rest = app
        .area_rect(egui_pop::model::panels::Area::EndSide)
        .expect("the end side area")
        .expand2(egui::vec2(0.0, 8.0));
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_shot_of("panel-kind-tab-pop-dark", at_rest));
    ask(PanelState::Updating);
    h.run();
    assert!(
        indicator::find(&h.ctx, &mark_id(PROPERTIES, false)).is_none(),
        "nothing before the delay"
    );
    let delay = f64::from(Tokens::of(&h.ctx).motion.spinner_delay);
    egui_pop::core::motion::freeze(&h.ctx, delay + 0.05);
    h.run();
    let mark = indicator::find(&h.ctx, &mark_id(PROPERTIES, false)).expect("the busy mark");
    assert!(mark.shown);
    assert_eq!(mark.state, "busy");
    let tab = indicator::find(&h.ctx, &mark_id(PROPERTIES, true)).expect("the tab's mark");
    assert_eq!(tab.state, "busy");
    let area = app
        .area_rect(egui_pop::model::panels::Area::EndSide)
        .expect("the end side area")
        // The tab's mark overhangs the tab's top corner.
        .expand2(egui::vec2(0.0, 8.0));
    results.add(h.try_shot_of("panel-state-updating-pop-dark", area));
    ask(PanelState::Failed {
        reason: "the preview could not be rendered".into(),
    });
    h.run();
    let mark = indicator::find(&h.ctx, &mark_id(PROPERTIES, false)).expect("the failed mark");
    assert_eq!(mark.state, "failed");
    assert_eq!(
        mark.name.as_deref(),
        Some("Update failed: the preview could not be rendered")
    );
    results.add(h.try_shot_of("panel-state-failed-pop-dark", area));
    ask(PanelState::Ready);
    h.run();
    assert!(indicator::find(&h.ctx, &mark_id(PROPERTIES, false)).is_none());
    let tab = indicator::find(&h.ctx, &mark_id(PROPERTIES, true)).expect("the edits mark");
    assert_eq!(tab.state, "edit", "back once the state is ready");
}

/// A palette that edits (the toolbox, `PanelKind::Control`) carries the
/// edits mark after its band's title; a view palette (the navigator) none.
#[test]
fn a_palette_that_edits_shows_the_mark_in_its_band() {
    use egui_pop::api::bus::mark_id;
    use egui_pop::core::indicator;
    let mut h = harness(options("pop-dark", Density::Comfortable, "palettes"));
    h.run();
    h.get_by_label("Open the palettes").click();
    h.run();
    h.run();
    h.remove_cursor();
    h.run();
    let toolbox = indicator::find(&h.ctx, &mark_id("gallery.toolbox", true)).expect("its mark");
    assert!(toolbox.shown);
    assert_eq!(toolbox.state, "edit");
    assert!(indicator::find(&h.ctx, &mark_id("gallery.navigator", true)).is_none());
    egui_pop_test::assert_all_named(&h);
    // The band around its mark: the title before it, the buttons after.
    let [x, y, w, hgt] = toolbox.rect;
    let band = egui::Rect::from_min_max(
        egui::pos2(x - 150.0, y - 14.0),
        egui::pos2(x + w + 90.0, y + hgt + 14.0),
    );
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_shot_of("panel-kind-palette-pop-dark", band));
}

#[test]
fn the_centre_every_panel_left_says_it_takes_a_drop() {
    use egui_pop::model::panels::Area;
    let mut h = harness(options("pop-dark", Density::Comfortable, "workbench"));
    h.run();
    let app = h.state().app.handle().clone();
    // The page itself (the main zone) moved to the end side bar: the
    // centre is empty.
    app.move_panel(&egui_pop::api::workbench::PANEL_MAIN, Area::EndSide)
        .expect("moved");
    h.run();
    h.run();
    assert!(app.layout().areas.iter().all(|(a, _)| *a != Area::Center));
    assert!(h.query_by_label("Drop a panel here").is_some());
    let centre = app.area_rect(Area::Center).expect("the centre is laid out");
    shot::passed(h.try_shot_of("workbench-empty-centre-pop-dark", centre));
}

#[test]
fn the_workbench_page_detaches_a_panel_into_its_own_window() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "workbench"));
    h.run();
    h.get_by_label("Open the demonstration panels").click();
    h.run();
    h.get_by_label("Detach Notes into a window").click();
    h.run();
    h.run();
    let app = h.state().app.handle().clone();
    let notes = egui_pop::model::ids::PanelId::from_static("gallery.notes");
    assert_eq!(app.layout().auxiliary.len(), 1);
    assert_eq!(app.layout().auxiliary[0].panel, notes);
    assert!(h.query_by_label("Free notes.").is_some());
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_body_shot("workbench-detached-pop-dark"));
    // The Properties tab dragged over the window, held: the window shows
    // its drop zone; let go, it joins the window's tabs.
    let properties = egui_pop::model::ids::PanelId::from_static("gallery.properties");
    // Its tab's name says its edits mark too (it edits the selection).
    let a = h
        .get_by_role_and_label(egui::accesskit::Role::Tab, "Properties, Edits your work")
        .rect()
        .center();
    let b = h.get_by_label("Free notes.").rect().center();
    let pointer = |h: &mut Harness<'_, Gallery>, e: egui::Event| {
        h.input_mut().events.push(e);
        h.step();
    };
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    pointer(&mut h, egui::Event::PointerMoved(a));
    pointer(&mut h, button(a, true));
    for i in 1..=8 {
        pointer(
            &mut h,
            egui::Event::PointerMoved(a + (b - a) * (i as f32 / 8.0)),
        );
    }
    h.step();
    let over = app.window_drop().expect("the window shows its drop zone");
    assert_eq!(
        (over.panel.clone(), over.window.clone()),
        (properties.clone(), notes.clone())
    );
    results.add(h.try_body_shot("workbench-detached-drop-pop-dark"));
    pointer(&mut h, button(b, false));
    h.run();
    let window = app.layout().auxiliary[0].clone();
    assert_eq!(window.tabs, vec![properties.clone()]);
    // The window may cover the page's button (kittest draws it inside
    // the main one): docked back through the handle.
    app.attach_panel(&notes);
    h.run();
    assert_eq!(app.layout().auxiliary[0].panel, properties);
    app.attach_panel(&properties);
    h.run();
    assert!(app.layout().auxiliary.is_empty());
    assert!(app.panel_visible(&notes));
}

/// Runs frames until a text shows; a preview's load takes its time on a
/// worker.
fn wait_for_label(h: &mut Harness<'_, Gallery>, label: &str) {
    let start = std::time::Instant::now();
    loop {
        let _ = h.run_ok();
        if h.query_by_label(label).is_some() {
            return;
        }
        assert!(
            start.elapsed() < std::time::Duration::from_secs(30),
            "`{label}` never showed"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// Presses a key in the page's list, whatever a window covers.
fn key_in_linked_list(h: &mut Harness<'_, Gallery>, key: egui::Key) {
    h.get_by_label("Photos to preview").focus();
    h.run();
    h.key_press(key);
    h.run();
}

#[test]
fn the_linked_panels_preview_follows_docked_detached_and_reopened() {
    use egui_pop::model::commands::Origin;
    use egui_pop::model::values::{Change, Set, Value};
    use egui_pop_gallery::pages::linked::{PREVIEW, SELECTION};
    let mut h = harness(options("pop-dark", Density::Comfortable, "linked-panels"));
    h.run();
    let app = h.state().app.handle().clone();
    // Closed, it computes nothing.
    assert!(!app.panel_visible(&PREVIEW));
    h.get_by_label("Harbour at dawn").click();
    h.run();
    assert!(h.query_by_label("Selected: Harbour at dawn").is_some());
    assert!(h.query_by_label("Previews computed: 0").is_some());
    // Opened, it picks up the current selection.
    h.get_by_label("Open the preview").click();
    wait_for_label(&mut h, "Preview of Harbour at dawn");
    // Docked, it follows.
    key_in_linked_list(&mut h, egui::Key::ArrowDown);
    assert!(h.query_by_label("Selected: Market street").is_some());
    wait_for_label(&mut h, "Preview of Market street");
    // Detached, it keeps what it shows and follows from its window.
    app.detach_panel(&PREVIEW);
    h.run();
    h.run();
    assert_eq!(app.layout().auxiliary.len(), 1);
    assert_eq!(app.layout().auxiliary[0].panel, PREVIEW);
    wait_for_label(&mut h, "Preview of Market street");
    key_in_linked_list(&mut h, egui::Key::ArrowDown);
    wait_for_label(&mut h, "Preview of Old bridge");
    // Selected elsewhere (an agent writing the value): the panel and the
    // list both follow.
    let store = app.store();
    egui_pop::core::lock(&store)
        .set(
            Set::new(
                SELECTION,
                Change::To(Value::Text("Lighthouse".into())),
                Origin::User,
            )
            .untracked(),
        )
        .unwrap();
    wait_for_label(&mut h, "Preview of Lighthouse");
    assert!(h.query_by_label("Selected: Lighthouse").is_some());
    assert!(h.query_by_label("Previews computed: 4").is_some());
    // Closed again, a change computes nothing; reopened, it shows the
    // current selection, and only that was computed.
    app.attach_panel(&PREVIEW);
    h.run();
    app.set_panel_visible(&PREVIEW, false);
    h.run();
    assert!(app.layout().auxiliary.is_empty());
    assert!(!app.panel_visible(&PREVIEW));
    key_in_linked_list(&mut h, egui::Key::ArrowUp);
    key_in_linked_list(&mut h, egui::Key::ArrowUp);
    assert!(h.query_by_label("Selected: Snow on the pass").is_some());
    assert!(h.query_by_label("Previews computed: 4").is_some());
    assert!(h.query_by_label_contains("Preview of").is_none());
    app.set_panel_visible(&PREVIEW, true);
    wait_for_label(&mut h, "Preview of Snow on the pass");
    assert!(h.query_by_label("Previews computed: 5").is_some());
    assert!(h.state().app.handle().diagnostics().is_empty());
}

#[test]
fn the_arrangements_page_switches_saves_and_vetoes() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "arrangements"));
    h.run();
    let app = h.state().app.handle().clone();
    let outline = egui_pop::model::ids::PanelId::from_static("gallery.outline");
    h.get_by_label("Writing").click();
    h.run();
    h.run();
    assert!(app.panel_visible(&outline));
    assert_eq!(egui_pop::api::arrangements::current(&app), "Writing");
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_body_shot("arrangements-pop-dark"));
    h.get_by_label("Veto switching (a before-hook on arrangement.switch)")
        .click();
    h.run();
    h.get_by_label("Review").click();
    h.run();
    assert_eq!(egui_pop::api::arrangements::current(&app), "Writing");
    assert!(
        h.query_by_label_contains("vetoed by gallery.arrangements")
            .is_some()
    );
}

#[test]
fn the_context_stack_page_drills_down_switches_modes_and_comes_back() {
    use egui_pop_gallery::pages::contexts::{RATINGS, SECOND};
    let mut h = harness(options("pop-dark", Density::Comfortable, "contexts"));
    h.run();
    let app = h.state().app.handle().clone();
    assert_eq!(context_key(&h, "place"), "root");
    // The status bar starts with where the user is.
    assert!(h.query_by_label("You are in All photos").is_some());
    // Three levels down; the breadcrumb follows.
    h.get_by_label("Open the album Holidays").click();
    h.run();
    // The album's own status item.
    assert!(h.query_by_label("12 photos").is_some());
    h.get_by_label("Open photo 3").click();
    h.run();
    assert!(h.query_by_label("12 photos").is_none());
    assert_eq!(context_key(&h, "place"), "gallery.photo");
    assert_eq!(context_key(&h, "placeDepth"), "2");
    assert!(h.query_by_label("Album Holidays").is_some());
    assert!(h.query_by_label("Photo 3").is_some());
    assert!(h.query_by_label("Go to Album Holidays").is_some());
    assert!(h.query_by_label("You are in Photo 3").is_some());
    // An orientation set: its panel shows, its keys work, its chip and
    // its picks show in the status bar.
    h.get_by_label("Culling").click();
    h.run();
    assert_eq!(context_key(&h, "mode.orientation"), "gallery.culling");
    assert!(app.panel_visible(&RATINGS));
    h.key_press(egui::Key::P);
    h.run();
    assert_eq!(context_key(&h, "galleryContextKey"), "picked");
    assert!(h.query_by_label("Picks (1)").is_some());
    // A compare pushed on top: a chip with a back mark.
    h.get_by_label("Compare").click();
    h.run();
    h.run();
    assert!(app.panel_visible(&SECOND));
    assert!(h.query_by_label("Back from Compare").is_some());
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_body_shot("contexts-pop-dark"));
    // Its chip goes back, as Escape does: its panel goes, the
    // orientation stays.
    h.get_by_label("Back from Compare").click();
    h.run();
    assert!(!app.panel_visible(&SECOND));
    assert_eq!(context_key(&h, "mode.orientation"), "gallery.culling");
    h.get_by_label("Compare").click();
    h.run();
    assert!(app.panel_visible(&SECOND));
    // Escape pops it: its panel goes, the orientation stays.
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(!app.panel_visible(&SECOND));
    assert_eq!(context_key(&h, "mode.orientation"), "gallery.culling");
    // Reviewing: the same key approves.
    h.get_by_label("Review").click();
    h.run();
    assert!(!app.panel_visible(&RATINGS));
    h.key_press(egui::Key::P);
    h.run();
    assert_eq!(context_key(&h, "galleryContextKey"), "approved");
    // A locked photo: its guard refuses, nothing moves.
    h.get_by_label("Lock the photos (their guard refuses to leave)")
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run();
    assert_eq!(context_key(&h, "place"), "gallery.photo");
    assert!(
        h.query_all_by_label_contains("the photo is locked")
            .next()
            .is_some()
    );
    h.get_by_label("Lock the photos (their guard refuses to leave)")
        .click();
    h.run();
    // The root crumb jumps back up.
    h.get_by_label("All photos").click();
    h.run();
    assert_eq!(context_key(&h, "place"), "root");
    assert_eq!(context_key(&h, "mode.orientation"), "gallery.review");
    egui_pop_test::assert_all_named(&h);
}

#[test]
fn the_clipboard_page_copies_a_colour_between_palettes_and_previews_paste_special() {
    use egui::accesskit::Role;
    use egui_pop::api::dialogs::{self, DIALOGS, Dialog};
    use egui_pop::model::commands::Origin;
    let mut h = harness(options("pop-dark", Density::Comfortable, "clipboard"));
    h.run();
    let app = h.state().app.handle().clone();
    let value = |h: &Harness<'_, Gallery>, label: &str| {
        h.get_by_label(label)
            .accesskit_node()
            .value()
            .unwrap_or_default()
    };
    // Nothing focused answers: the Edit commands are greyed.
    assert_eq!(app.when_context().get("canCopy"), "false");
    // Ctrl+C on palette A copies its selected colour, a typed item.
    h.get_by_label("Palette A").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::C);
    h.run();
    assert!(
        h.query_by_label_contains("a colour (revision 1)").is_some(),
        "the page shows what the clipboard holds"
    );
    // Paste special's ways into palette B, each with its preview.
    assert!(h.query_by_label("As a colour").is_some());
    assert!(h.query_by_label("As text").is_some());
    assert!(
        h.query_all_by_label("adds #3a7bd5 as colour 2")
            .next()
            .is_some()
    );
    // Ctrl+V on palette B pastes it as a colour.
    h.get_by_label("Palette B").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run();
    assert_eq!(value(&h, "Palette B"), "#2e8b57, #3a7bd5");
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("clipboard-pop-dark"));
    // The greys take it only through a lossy transform, which a toast
    // names.
    h.get_by_label("Greys").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::V);
    h.run();
    assert_eq!(value(&h, "Greys"), "#808080, #747474");
    // (The toast's close button names it too.)
    assert!(
        h.query_all_by_label("Pasted; lost: the hue")
            .next()
            .is_some()
    );
    // Ctrl+Shift+V on palette B: the choice of every way; text chosen.
    h.get_by_label("Palette B").focus();
    h.run();
    h.key_press_modifiers(
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        egui::Key::V,
    );
    h.run();
    let d = app.service(&DIALOGS).unwrap();
    let Some((_, Dialog::Choose(c))) = d.current() else {
        panic!("paste special is open");
    };
    let text = c.options.iter().position(|o| o.label == "As text").unwrap();
    assert_eq!(c.options[text].hint, "adds #3a7bd5 as colour 3");
    d.answer(dialogs::Answer::Choose { index: text }, Origin::User)
        .unwrap();
    h.run();
    assert_eq!(value(&h, "Palette B"), "#2e8b57, #3a7bd5, #3a7bd5");
    // A text field keeps egui's own paste: the clipboard is untouched.
    let rev = egui_pop::api::clipboard::with_owner(&app, |c| c.rev()).unwrap();
    h.query_all_by_label("Note")
        .find(|n| n.accesskit_node().role() == Role::TextInput)
        .unwrap()
        .focus();
    h.run();
    h.event(egui::Event::Paste(" pasted".into()));
    h.run();
    assert_eq!(
        egui_pop::api::clipboard::with_owner(&app, |c| c.rev()),
        Some(rev)
    );
    egui_pop_test::assert_all_named(&h);
}

#[test]
fn the_links_page_opens_declared_links_and_asks_for_content_and_agents() {
    use egui::accesskit::Role;
    use egui_pop::api::dialogs::DIALOGS;
    use egui_pop::api::links::{self, How, RecordingOpener, Source};
    use egui_pop_gallery::pages::links::{AGENT_TARGET, REPORT, REPOSITORY};
    let mut h = harness(options("pop-dark", Density::Comfortable, "links"));
    h.run();
    let app = h.state().app.handle().clone();
    let rec = RecordingOpener::default();
    links::links(&app)
        .unwrap()
        .set_opener(std::sync::Arc::new(rec.clone()));
    egui_pop_test::assert_all_named(&h);
    egui_pop_test::assert_links_clean(&h.state().app);
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("links-pop-dark"));
    // A declared web link opens at once, outside.
    h.get_by_role_and_label(Role::Link, "Source code").click();
    h.run();
    let r = rec.records();
    assert_eq!(r.len(), 1);
    assert_eq!(
        (r[0].target.as_str(), r[0].how, r[0].source),
        (REPOSITORY, How::Outside, Source::Declared)
    );
    // egui's own hyperlink goes through the same policy (it is
    // announced as a label: see docs/upstream.md).
    h.get_by_label("egui's Hyperlink").click();
    h.run();
    h.run();
    assert_eq!(rec.records().len(), 2);
    // A link found in content asks first; trusting its host opens it
    // and the next one without asking.
    h.get_by_role_and_label(Role::Link, "A link found in a document")
        .click();
    h.run();
    let dialogs = app.service(&DIALOGS).unwrap();
    assert_eq!(dialogs.describe()["title"], "Open this link?");
    assert_eq!(rec.records().len(), 2);
    h.get_by_label("Trust example.org for this session").click();
    h.run();
    h.get_by_role_and_label(Role::Button, "Open").click();
    h.run();
    h.run();
    assert_eq!(rec.records().last().unwrap().target, REPORT);
    h.get_by_role_and_label(Role::Link, "A link found in a document")
        .click();
    h.run();
    assert!(dialogs.is_empty());
    assert_eq!(rec.records().len(), 4);
    // A text showing another address always asks.
    h.get_by_role_and_label(Role::Link, "https://example.org")
        .click();
    h.run();
    assert_eq!(dialogs.describe()["title"], "Open this link?");
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    assert_eq!(rec.records().len(), 4);
    // An agent's request is always confirmed, naming the agent; an agent
    // cannot answer it.
    h.get_by_label("Ask to open a page, as an agent").click();
    h.run();
    h.run();
    assert_eq!(dialogs.describe()["title"], "gallery asks to open this");
    let agent = egui_pop::model::commands::Origin::Agent("gallery".into());
    dialogs
        .answer(
            egui_pop::api::dialogs::Answer::Accept {
                values: Default::default(),
            },
            agent,
        )
        .unwrap();
    h.run();
    assert!(
        !dialogs.is_empty(),
        "an agent cannot confirm its own request"
    );
    h.get_by_role_and_label(Role::Button, "Open").click();
    h.run();
    h.run();
    let last = rec.records().last().unwrap().clone();
    assert_eq!(
        (last.target.as_str(), last.source, last.origin.as_str()),
        (AGENT_TARGET, Source::Agent, "agent:gallery")
    );
    // A program is never opened, and a blocked scheme says which.
    let n = rec.records().len();
    h.get_by_role_and_label(Role::Link, "A program").click();
    h.run();
    h.get_by_role_and_label(Role::Link, "A script").click();
    h.run();
    assert_eq!(rec.records().len(), n);
    assert!(
        h.query_all_by_label_contains("never opened from a link")
            .next()
            .is_some()
    );
    assert!(
        h.query_all_by_label_contains("`javascript:` links are blocked")
            .next()
            .is_some()
    );
}

#[test]
fn the_viewers_html_subset_keeps_blocks_and_drops_what_could_run() {
    use egui::accesskit::Role;
    use egui_pop::api::links::{self, How, RecordingOpener, Source};
    use egui_pop::views::viewer::{self, VIEWER};
    use serde_json::json;
    let mut h = viewer_harness(options("pop-dark", Density::Comfortable, "viewer"));
    h.run();
    let app = h.state().app.handle().clone();
    let rec = RecordingOpener::default();
    links::links(&app)
        .unwrap()
        .set_opener(std::sync::Arc::new(rec.clone()));
    h.get_by_role_and_label(Role::Link, "An HTML page").click();
    h.run();
    h.run();
    let v = app.service(&VIEWER).unwrap();
    let s = v.state();
    assert_eq!(s["target"], "docs:about");
    assert_eq!(s["status"], "shown");
    assert_eq!(s["kind"], "html");
    assert_eq!(s["title"], "An HTML page");
    assert!(rec.records().is_empty(), "nothing went outside");
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("viewer-html-pop-dark"));

    // The same blocks as markdown: headings with their anchors, a table,
    // a list, code.
    h.get_by_role_and_label(Role::Document, "Page");
    // A table's cell is laid out twice by egui_commonmark.
    assert!(h.query_all_by_value("Kept as it is").next().is_some());
    assert_eq!(
        s["headings"].as_array().unwrap()[1]["anchor"],
        json!("what-it-keeps")
    );

    // A script, a form and a video are gone, and the page says so.
    assert_eq!(s["dropped"], json!(["form", "script", "video"]));
    h.get_by_value("Not shown here: form, script, video. Open outside shows the page whole.");
    let text = s["text"].as_str().unwrap();
    for gone in ["alert", "onclick", "onerror", "Send", "A form", "A video"] {
        assert!(!text.contains(gone), "{gone} in {text}");
    }
    assert!(h.query_by_value("Send").is_none());

    // A `javascript:` link is its text, with no link behind it; so is an
    // `on*` handler's element, and the links left are the safe ones.
    assert_eq!(
        s["links"],
        json!([
            "guide.md",
            "https://github.com/quazardous/egui-pop",
            "https://www.youtube.com/watch?v=5TGDf7crzXI"
        ])
    );
    // upstream: egui 0.36 announces a visible link of a page as a `Label`
    // (docs/upstream.md), so links are found by their label, which a plain
    // text does not have.
    assert!(h.query_by_label("A link that would run a script").is_none());
    h.get_by_value("A link that would run a script ").click();
    h.run();
    assert!(rec.records().is_empty(), "the dropped link opens nothing");
    assert_eq!(v.state()["target"], "docs:about");

    // A web link goes through the policy, on a click, as a declared link
    // of a `docs:` page.
    h.get_by_label("egui-pop on GitHub").click();
    h.run();
    h.run();
    let r = rec.records();
    assert_eq!(r.len(), 1, "one open: {r:?}");
    assert_eq!(
        (r[0].target.as_str(), r[0].how, r[0].source),
        (
            "https://github.com/quazardous/egui-pop",
            How::Outside,
            Source::Declared
        )
    );
    // A video is a link: outside, never embedded, nothing fetched for it.
    h.get_by_label("Terminal Velocity demo: 3 AI agents, 1 window")
        .click();
    h.run();
    h.run();
    let r = rec.records();
    assert_eq!(r.len(), 2, "one more open: {r:?}");
    assert_eq!(
        (r[1].target.as_str(), r[1].how, r[1].kind),
        (
            "https://www.youtube.com/watch?v=5TGDf7crzXI",
            How::Outside,
            links::Kind::Video
        )
    );
    let images = v.state()["images"].to_string();
    assert!(!images.contains("youtube"), "{images}");
    assert!(!images.contains("ytimg"), "{images}");
    // A page's link stays inside.
    h.get_by_label("the guide").click();
    h.run();
    h.run();
    assert_eq!(v.state()["target"], "docs:guide.md");
    app.run(viewer::CMD_BACK, json!({}));
    h.run();
    assert_eq!(v.state()["target"], "docs:about");
    // Find in page reads its text.
    app.run(viewer::CMD_FIND, json!({ "query": "kept" }));
    h.run();
    assert_eq!(v.state()["find"]["matches"], 1);
    app.run(viewer::CMD_FIND, json!({ "query": "" }));
    h.run();

    // A policy that refuses a scheme keeps it out of the page: its links
    // are text.
    links::links(&app).unwrap().update_policy(|p| {
        p.schemes.remove("https");
    });
    app.run(viewer::CMD_RELOAD, json!({}));
    h.run();
    assert_eq!(v.state()["links"], json!(["guide.md"]));
    links::links(&app).unwrap().update_policy(|p| {
        p.schemes.insert("https".into());
    });

    // On a documentation host: inside, its links are content, it may not
    // run commands or read local files, and its images wait for the user.
    let page = egui_pop_gallery::pages::viewer::REMOTE_PAGE;
    links::links(&app).unwrap().update_policy(|p| {
        p.docs_hosts.insert("docs.example.org".into());
    });
    links::open(&app, links::Request::new(page));
    h.run();
    h.run();
    let s = v.state();
    assert_eq!(
        (s["target"].as_str(), s["kind"].as_str()),
        (Some(page), Some("html"))
    );
    assert_eq!(s["links"], json!(["https://example.org/more"]));
    assert_eq!(s["dropped"], json!(["file:///etc/hostname"]));
    let images = s["images"].as_array().unwrap();
    assert!(
        !images
            .iter()
            .any(|i| i["uri"].as_str().unwrap().starts_with("file:")),
        "{images:?}"
    );
    let remote = images
        .iter()
        .find(|i| i["uri"] == egui_pop_gallery::pages::viewer::REMOTE_IMAGE)
        .unwrap();
    assert_eq!(remote["state"], "blocked");
    assert_eq!(s["blocked_hosts"], json!(["images.example.org"]));
    h.get_by_role_and_label(Role::Button, "Load images from images.example.org");
    // This page holds no code block: egui_commonmark's has no name.
    egui_pop_test::assert_all_named(&h);
    // A page elsewhere stays outside.
    links::open(
        &app,
        links::Request::new("https://elsewhere.example/a.html"),
    );
    h.run();
    h.run();
    assert_eq!(v.state()["target"], page);
    let r = rec.records();
    assert_eq!(r.last().unwrap().target, "https://elsewhere.example/a.html");
    assert_eq!(r.last().unwrap().how, How::Outside);
}

#[test]
fn the_viewer_shows_docs_pages_finds_zooms_and_asks_before_remote_images() {
    use egui::accesskit::Role;
    use egui_pop::api::links::{self, How, RecordingOpener, Source};
    use egui_pop::views::viewer::{self, VIEWER};
    use serde_json::json;
    let mut h = viewer_harness(options("pop-dark", Density::Comfortable, "viewer"));
    h.run();
    let app = h.state().app.handle().clone();
    egui_pop_test::assert_links_clean(&h.state().app);
    let rec = RecordingOpener::default();
    links::links(&app)
        .unwrap()
        .set_opener(std::sync::Arc::new(rec.clone()));
    // A `docs:` link opens inside, in the viewer's panel, offline.
    h.get_by_role_and_label(Role::Link, "The help").click();
    h.run();
    h.run();
    let v = app.service(&VIEWER).unwrap();
    assert_eq!(v.state()["target"], "docs:index");
    assert_eq!(v.state()["status"], "shown");
    assert!(app.panel_visible(&viewer::PANEL));
    assert!(rec.records().is_empty(), "nothing went outside");
    egui_pop_test::assert_all_named(&h);
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("viewer-pop-dark"));
    // A link of the page: the guide, inside; back and forward walk.
    v.follow(&app, "guide.md", false);
    h.run();
    assert_eq!(v.state()["target"], "docs:guide.md");
    assert_eq!(v.state()["back"], json!(["docs:index"]));
    app.run(viewer::CMD_BACK, json!({}));
    h.run();
    assert_eq!(v.state()["target"], "docs:index");
    app.run(viewer::CMD_FORWARD, json!({}));
    h.run();
    assert_eq!(v.state()["target"], "docs:guide.md");
    // Find in page, and the next match.
    app.run(viewer::CMD_FIND, json!({ "query": "zoom" }));
    h.run();
    let find = v.state()["find"].clone();
    assert!(find["matches"].as_u64().unwrap() >= 2, "{find}");
    assert_eq!(find["at"], 1);
    app.run(viewer::CMD_FIND_NEXT, json!({}));
    h.run();
    assert_eq!(v.state()["find"]["at"], 2);
    // The page's zoom, apart from the interface's.
    app.run(viewer::CMD_ZOOM_IN, json!({}));
    h.run();
    assert!((v.zoom() - 1.1).abs() < 0.001);
    app.run(viewer::CMD_ZOOM_RESET, json!({}));
    h.run();
    assert!((v.zoom() - 1.0).abs() < 0.001);
    // A remote image waits for the user, then its host is remembered.
    assert_eq!(v.state()["blocked_hosts"], json!(["images.example.org"]));
    let agent = egui_pop::model::commands::Origin::Agent("gallery".into());
    app.run_as(
        viewer::CMD_LOAD_IMAGES,
        json!({ "host": "images.example.org" }),
        agent,
    );
    h.run();
    assert_eq!(
        v.state()["blocked_hosts"],
        json!(["images.example.org"]),
        "an agent cannot allow a host"
    );
    h.get_by_label("Load images from images.example.org")
        .click();
    h.run();
    h.run();
    assert_eq!(v.state()["blocked_hosts"], json!([]));
    assert!(v.allowed_hosts(&app).contains("images.example.org"));
    // A page that is not there: an error page with Retry, Open outside
    // and Copy link.
    v.follow(&app, "missing.md", false);
    h.run();
    assert_eq!(v.state()["status"], "failed");
    assert_eq!(v.state()["error"]["failure"], "not_found");
    h.get_by_role_and_label(Role::Button, "Retry");
    // The error page's and the toolbar's.
    assert_eq!(
        h.query_all_by_role_and_label(Role::Button, "Open outside")
            .count(),
        2
    );
    // A web link in a page goes outside, through the policy.
    app.run(viewer::CMD_BACK, json!({}));
    h.run();
    v.follow(&app, "https://github.com/quazardous/egui-pop", false);
    h.run();
    let r = rec.records();
    assert_eq!(r.len(), 1);
    assert_eq!(
        (r[0].target.as_str(), r[0].how, r[0].source),
        (
            "https://github.com/quazardous/egui-pop",
            How::Outside,
            Source::Declared
        )
    );
}

#[test]
fn the_shortcuts_editor_searches_by_key_and_removes_every_key() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "settings"));
    h.run();
    h.get_by_label("Open the settings window").click();
    h.run();
    h.get_by_label("Keyboard shortcuts").click();
    h.run();
    h.get_by_label("Search by key").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    h.run();
    assert!(h.query_by_label("Bound to Alt+Down").is_some());
    assert!(h.query_by_label("Gallery: Next page").is_some());
    assert!(h.query_by_label("Gallery: Previous page").is_none());
    h.get_by_label("Remove every key of Gallery: Next page")
        .click();
    h.run();
    h.run();
    let app = h.state().app.handle().clone();
    let next = egui_pop::model::ids::CommandId::from_static("gallery.page.next");
    assert!(app.keys_for(&next).is_empty());
    let doc = app.export_keymap(egui_pop::model::keymap::Layer::User);
    assert_eq!(doc.bindings[0].keys, "");
}

#[test]
fn the_gallery_opens_devtools_from_the_start() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "debug"));
    h.run();
    let app = h.state().app.handle().clone();
    // A showcase for developers: no setting to find first.
    assert!(egui_pop::api::devtools::enabled(&app));
    h.get_by_label("Inspect an element (Ctrl+Shift+F12)");
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F12);
    h.run();
    h.run();
    assert!(app.panel_visible(&egui_pop::api::devtools::PANEL_DEVTOOLS));
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("devtools-pop-dark"));
}

#[test]
fn the_translations_page_switches_language_and_shows_keys() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "i18n"));
    h.run();
    let app = h.state().app.handle().clone();
    h.get_by_label("Retry");
    h.get_by_label("1 image selected");
    h.get_by_label("Size: 1,234.6 MiB");
    h.get_by_label("Taken on Monday, October 12, 2026");

    h.get_by_label("Français").click();
    h.run();
    h.run();
    h.get_by_label("Réessayer");
    h.get_by_label("1 image sélectionnée");
    h.get_by_label("Taille : 1\u{202f}234,6 Mio");
    h.get_by_label("Prise le lundi 12 octobre 2026");
    let changed = app
        .events_since(0)
        .into_iter()
        .find(|e| e.name == "locale.changed")
        .expect("the change is published");
    assert_eq!(changed.data["from"], "en");
    assert_eq!(changed.data["to"], "fr");
    assert_eq!(egui_pop::i18n::plugin::of(&h.ctx).unwrap().locale(), "fr");

    h.get_by_label("Afficher les clés de traduction").click();
    for _ in 0..4 {
        h.run();
    }
    h.get_by_label("egui-pop-retry");
    h.get_by_label("gallery-i18n-show-keys").click();
    for _ in 0..4 {
        h.run();
    }
    h.get_by_label("Réessayer");

    h.get_by_label("English").click();
    h.run();
    h.run();
    h.get_by_label("Retry");
}

/// Runs frames until `done` holds: the simulated desktop answers from
/// threads.
#[track_caller]
fn run_until(h: &mut Harness<'_, Gallery>, done: impl Fn(&Harness<'_, Gallery>) -> bool) {
    for _ in 0..200 {
        let _ = h.run_ok();
        if done(h) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("timed out");
}

#[test]
fn the_platform_page_plays_the_desktop_and_each_service_answers() {
    use egui_pop::platform::crash::CRASHES;
    use egui_pop::platform::notify::NOTIFIER;
    let mut h = harness(options("pop-dark", Density::Comfortable, "platform"));
    h.run();
    egui_pop_test::assert_all_named(&h);
    // A notification on the simulated desktop, its action clicked there.
    h.get_by_label("Notify with an action").click();
    run_until(&mut h, |h| h.query_by_label("Click Show").is_some());
    let notifier = h.state().app.handle().service(&NOTIFIER).unwrap();
    // The button works once the desktop's thread showed it.
    run_until(&mut h, |h| {
        if context_key(h, "galleryNotified").is_empty() {
            if let Some(b) = h.query_by_label("Click Show") {
                b.click();
            }
            false
        } else {
            true
        }
    });
    assert_eq!(
        context_key(&h, "galleryNotified"),
        r#"{"what":"show the export"}"#
    );
    assert_eq!(notifier.history()[0].picked, ["show"]);
    // The global shortcut, pressed outside the window, and from the tray.
    h.get_by_label("Press Ctrl+Alt+G outside the window")
        .click();
    run_until(&mut h, |h| context_key(h, "galleryPings") == "1");
    h.get_by_label("Pick Ping the gallery").click();
    run_until(&mut h, |h| context_key(h, "galleryPings") == "2");
    // A crash in a past session, offered in a toast.
    h.get_by_label("Simulate a crash in a past session")
        .scroll_to_me();
    h.run();
    h.get_by_label("Simulate a crash in a past session").click();
    run_until(&mut h, |h| {
        h.query_all_by_label_contains("closed unexpectedly last time")
            .next()
            .is_some()
    });
    let crashes = h.state().app.handle().service(&CRASHES).unwrap();
    for r in crashes.reports() {
        crashes.dismiss(&r).unwrap();
    }
    // A second launch's link shows the page it names.
    h.get_by_label("Simulate a second launch with a link")
        .scroll_to_me();
    h.run();
    h.get_by_label("Simulate a second launch with a link")
        .click();
    run_until(&mut h, |h| {
        h.state()
            .app
            .handle()
            .step_traces()
            .iter()
            .any(|t| t.step.as_str() == "deeplink.open")
    });
    run_until(&mut h, |h| h.state().page().as_str() == "tokens");
}

#[test]
fn the_display_page_says_why_a_wide_gamut_falls_back() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "display"));
    h.run();
    h.get_by_label("Display P3").click();
    h.run();
    h.run();
    // The test surface is 8-bit sRGB, as eframe configures it.
    let reason = h
        .query_all_by_label_contains("the Display P3 gamut cannot be shown")
        .count();
    assert!(reason >= 1);
    let r = egui_pop::viewport::display::resolution(&h.ctx);
    assert!(!r.faithful());
    assert_eq!(
        r.drawn.color_space(),
        Some(egui_pop::viewport::display::ColorSpace::Srgb)
    );
    h.page_shot("display-pop-dark");
}

/// The files page's last choice, a file in a demo folder, written with
/// the platform's separator.
fn last_choice(folder: &str, file: &str) -> String {
    let path = std::path::Path::new(folder).join(file);
    format!("Last choice: {}", path.display())
}

/// A snapshot showing the demo folder's path: it lies in the temporary
/// folder, `/tmp` where the pictures are made (Linux), elsewhere on
/// Windows and macOS (docs/testing.md, "Known failures").
fn demo_path_snapshot(h: &mut Harness<'static, Gallery>, name: &str) {
    if cfg!(target_os = "linux") {
        h.page_shot(name);
    }
}

#[test]
fn the_files_page_chooses_with_the_in_app_picker() {
    let root = egui_pop_gallery::pages::files::demo_folder();
    let mut h = harness(options("pop-dark", Density::Comfortable, "files"));
    h.run();
    h.get_by_label("Open an image…").click();
    settle_picker(&mut h);
    assert!(h.query_by_label("harbour.png").is_some());
    assert!(h.query_by_label("notes.txt").is_none(), "filtered out");
    // The preview pane shows the highlighted entry's once it is made.
    h.page_shot("files-pop-dark");
    h.get_by_label("Filter, or type a path").type_text("light");
    settle_picker(&mut h);
    h.key_press(egui::Key::Enter);
    for _ in 0..4 {
        settle_picker(&mut h);
    }
    assert!(
        h.query_by_label(&last_choice("Photos", "lighthouse.jpg"))
            .is_some(),
        "{:?}",
        h.state().app.handle().debug_snapshot()["files"]
    );
    assert!(egui_pop::api::files::recent(h.state().app.handle()).contains(&root.join("Photos")));
}

#[test]
fn the_files_page_resizes_the_picker() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "files"));
    h.run();
    h.get_by_label("Open an image…").click();
    settle_picker(&mut h);
    // A narrower pane beside the list, by the keyboard.
    h.get_by_role_and_label(Role::Splitter, "Resize the preview")
        .focus();
    settle_picker(&mut h);
    for _ in 0..2 {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
        settle_picker(&mut h);
    }
    // A smaller dialog, by its corner handle.
    h.get_by_role_and_label(Role::Splitter, "Resize Open an image")
        .focus();
    settle_picker(&mut h);
    for _ in 0..2 {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowLeft);
        settle_picker(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowUp);
        settle_picker(&mut h);
    }
    settle_picker(&mut h);
    egui_pop_test::assert_all_named(&h);
    h.page_shot("files-resized-pop-dark");
}

#[test]
fn the_files_page_saves_with_a_question_before_replacing() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "files"));
    h.run();
    h.get_by_label("Save as…").click();
    settle_picker(&mut h);
    // The proposed name, its stem selected; New folder beside the folder.
    // The list's row, and the preview pane's title.
    assert!(h.query_all_by_label("harbour-edit.png").next().is_some());
    egui_pop_test::assert_all_named(&h);
    h.page_shot("files-save-pop-dark");
    // The name of a new folder, by its key; Escape closes only the row.
    h.key_press_modifiers(
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        egui::Key::N,
    );
    settle_picker(&mut h);
    assert!(
        h.get_by_role_and_label(Role::TextInput, "Folder name")
            .is_focused()
    );
    egui_pop_test::assert_all_named(&h);
    h.page_shot("files-new-folder-pop-dark");
    h.key_press(egui::Key::Escape);
    settle_picker(&mut h);
    assert!(h.query_by_label("Folder name").is_none());
    // The file exists in the demo folder: saving asks, Cancel first.
    h.get_by_role_and_label(Role::Button, "Save").click();
    settle_picker(&mut h);
    assert!(h.query_by_label("Replace harbour-edit.png?").is_some());
    assert!(
        h.query_all_by_role_and_label(Role::Button, "Cancel")
            .any(|b| b.is_focused())
    );
    demo_path_snapshot(&mut h, "files-replace-pop-dark");
    h.key_press(egui::Key::Escape);
    settle_picker(&mut h);
    assert!(h.query_by_label("Replace harbour-edit.png?").is_none());
    // Typing replaces the stem and keeps the extension.
    h.get_by_label("File name, or a path").type_text("dawn");
    settle_picker(&mut h);
    h.key_press(egui::Key::Enter);
    for _ in 0..4 {
        settle_picker(&mut h);
    }
    assert!(
        h.query_by_label(&last_choice("Exports", "dawn.png"))
            .is_some(),
        "{:?}",
        h.state().app.handle().debug_snapshot()["files"]
    );
}

#[test]
fn the_files_page_selects_several_and_says_what_a_folder_selected_means() {
    use egui::accesskit::Role;
    use egui::{Key, Modifiers};
    let mut h = harness(options("pop-dark", Density::Comfortable, "files"));
    h.run();
    h.get_by_label("Open several…").click();
    settle_picker(&mut h);
    // A click selects the folder; Enter goes in.
    h.get_by_role_and_label(Role::ListBoxOption, "Photos")
        .click();
    settle_picker(&mut h);
    h.key_press(Key::Enter);
    settle_picker(&mut h);
    h.get_by_role_and_label(Role::ListBoxOption, "harbour.png")
        .click();
    settle_picker(&mut h);
    h.get_by_role_and_label(Role::ListBoxOption, "notes.txt")
        .click_modifiers(Modifiers::COMMAND);
    settle_picker(&mut h);
    assert!(
        h.query_by_role_and_label(Role::Label, "Selected: 2")
            .is_some()
    );
    // The page's options, above the buttons.
    assert!(h.query_by_role_and_label(Role::ComboBox, "Then").is_some());
    assert!(
        h.query_by_role_and_label(Role::CheckBox, "Include subfolders")
            .is_some()
    );
    egui_pop_test::assert_all_named(&h);
    h.hover_at(egui::pos2(5.0, 5.0));
    settle_picker(&mut h);
    h.page_shot("files-several-pop-dark");
    h.key_press(Key::Escape);
    settle_picker(&mut h);
    h.key_press(Key::Escape);
    settle_picker(&mut h);
    // The demo folder from memory, at the same path on every system: the
    // readout under the list shows it whole.
    {
        use egui_pop_gallery::pages::files::{MEMORY_ROOT, demo_memory_folder_at};
        let files = h
            .state()
            .app
            .handle()
            .service(&egui_pop::api::files::FILES)
            .expect("the files service");
        files.set_file_system(std::sync::Arc::new(demo_memory_folder_at(
            std::path::Path::new(MEMORY_ROOT),
        )));
    }
    h.get_by_label("Choose a folder…").click();
    settle_picker(&mut h);
    h.get_by_role_and_label(Role::ListBoxOption, "Photos")
        .click();
    settle_picker(&mut h);
    // The button names the folder it takes.
    assert!(
        h.query_by_role_and_label(Role::Button, "Choose “Photos”")
            .is_some()
    );
    egui_pop_test::assert_all_named(&h);
    h.hover_at(egui::pos2(5.0, 5.0));
    settle_picker(&mut h);
    h.page_shot("files-folder-pop-dark");
}

#[test]
fn the_files_page_shows_a_grid_of_thumbnails() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "files"));
    h.run();
    h.get_by_label("Open an image…").click();
    settle_picker(&mut h);
    h.get_by_label("Thumbnails").click();
    settle_thumbnails(&mut h);
    assert!(h.query_by_label("harbour.png").is_some());
    let picker = |h: &Harness<'_, Gallery>, what: &str| {
        h.state().app.handle().debug_snapshot()["files"]["open"][0]["picker"][what].clone()
    };
    assert_eq!(picker(&h, "view"), "thumbnails");
    h.page_shot("files-grid-pop-dark");
    // In the dialog, Ctrl and + are the thumbnails', not the interface's scale.
    let (size, zoom) = (picker(&h, "thumbnail_size"), h.ctx.zoom_factor());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Plus);
    settle_thumbnails(&mut h);
    assert!(picker(&h, "thumbnail_size").as_f64() > size.as_f64());
    assert_eq!(h.ctx.zoom_factor(), zoom);
}

#[test]
fn the_files_page_sorts_the_picker_by_its_columns() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "files"));
    h.run();
    h.get_by_label("Open an image…").click();
    settle_picker(&mut h);
    h.get_by_role_and_label(Role::Button, "Size").click();
    settle_picker(&mut h);
    let picker = |h: &Harness<'_, Gallery>, what: &str| {
        h.state().app.handle().debug_snapshot()["files"]["open"][0]["picker"][what].clone()
    };
    assert_eq!(picker(&h, "sort"), "-size");
    egui_pop_test::assert_all_named(&h);
    h.page_shot("files-sorted-pop-dark");
}

#[test]
fn the_files_page_shows_the_folder_as_breadcrumbs() {
    use egui::accesskit::Role;
    let root = egui_pop_gallery::pages::files::demo_folder();
    let name = root.file_name().unwrap().to_string_lossy().into_owned();
    let mut h = harness(options("pop-dark", Density::Comfortable, "files"));
    h.run();
    h.get_by_label("Open an image…").click();
    settle_picker(&mut h);
    h.get_by_role_and_label(Role::Button, &format!("Subfolders of {name}"))
        .click();
    settle_picker(&mut h);
    assert!(h.query_by_label("Photos").is_some());
    egui_pop_test::assert_all_named(&h);
    demo_path_snapshot(&mut h, "files-breadcrumbs-pop-dark");
}

#[test]
fn the_files_page_groups_a_raw_with_its_sidecars() {
    let root = egui_pop_gallery::pages::files::demo_folder();
    let mut h = harness(options("pop-dark", Density::Comfortable, "files"));
    h.run();
    h.get_by_label("Open several…").click();
    settle_picker(&mut h);
    h.get_by_label("Filter, or type a path")
        .type_text(&root.join("Photos/2026").display().to_string());
    settle_picker(&mut h);
    h.key_press(egui::Key::Enter);
    settle_picker(&mut h);
    let picker = |h: &Harness<'_, Gallery>, what: &str| {
        h.state().app.handle().debug_snapshot()["files"]["open"][0]["picker"][what].clone()
    };
    assert_eq!(
        picker(&h, "shown"),
        serde_json::json!(["meadow.jpg", "reef.cr3"])
    );
    assert_eq!(
        picker(&h, "groups")[1]["badges"],
        serde_json::json!(["XMP", "JPEG"])
    );
    h.key_press(egui::Key::ArrowDown);
    for _ in 0..3 {
        settle_picker(&mut h);
    }
    // No provider reads the RAW: its JPEG stands in.
    let stand_in = picker(&h, "preview")["stand_in"].clone();
    assert!(
        stand_in.as_str().is_some_and(|p| p.ends_with("reef.jpg")),
        "{stand_in}"
    );
    egui_pop_test::assert_all_named(&h);
    h.page_shot("files-grouped-pop-dark");
    h.get_by_label("Thumbnails").click();
    for _ in 0..3 {
        settle_thumbnails(&mut h);
    }
    egui_pop_test::assert_all_named(&h);
    h.page_shot("files-grouped-grid-pop-dark");
}

#[test]
fn the_files_page_previews_the_highlighted_file() {
    use egui_pop::model::commands::Origin;
    let root = egui_pop_gallery::pages::files::demo_folder();
    let mut h = harness(options("pop-dark", Density::Comfortable, "files"));
    h.run();
    h.get_by_label("Open an image…").click();
    settle_picker(&mut h);
    h.get_by_label("Filter, or type a path").type_text("harb");
    settle_picker(&mut h);
    let preview =
        || h.state().app.handle().debug_snapshot()["files"]["open"][0]["picker"]["preview"].clone();
    assert_eq!(preview()["provider"], "egui_pop.images", "{}", preview());
    assert!(h.query_by_label("240 × 160").is_some(), "{}", preview());
    assert!(h.query_by_label("2026-01-15 10:04 UTC").is_some());
    h.page_shot("files-preview-pop-dark");
    // Alt+P hides the pane, and the setting remembers; again shows it.
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::P);
    settle_picker(&mut h);
    assert!(h.query_by_label("Dimensions").is_none());
    assert!(!egui_pop::api::files::preview_wanted(
        h.state().app.handle()
    ));
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::P);
    settle_picker(&mut h);
    run_until(&mut h, |h| h.query_by_label("Dimensions").is_some());
    assert!(egui_pop::api::files::preview_wanted(h.state().app.handle()));
    // An agent reads the same metadata.
    let out = h
        .state_mut()
        .app
        .run(
            &egui_pop::api::files::CMD_PREVIEW,
            serde_json::json!({ "path": root.join("Photos/lighthouse.jpg") }),
            Origin::Agent("test".into()),
        )
        .now()
        .unwrap()
        .unwrap();
    assert_eq!(out["kind"], "image", "{out}");
    assert_eq!(out["dimensions"], serde_json::json!([160, 240]));
    // A folder: its items and first images.
    let out = egui_pop::api::files::preview_metadata(
        &h.state()
            .app
            .handle()
            .service(&egui_pop::api::files::FILES)
            .unwrap(),
        &root.join("Photos"),
    )
    .unwrap();
    assert_eq!(out["kind"], "folder", "{out}");
    assert_eq!(out["folders"], 2);
    assert_eq!(out["thumbnails"], 2);
}

/// Frames until no frame asks for another at once and the picker's preview
/// is done. The preview's worker repaints on its own thread's time, and that
/// stacks on the repaints of the frames around it, so `Harness::run` and its
/// cap on the steps of one run would fail or not depending on the machine's
/// load. Being done has to be seen before a frame as well as after it: the
/// state is read from the worker, and a preview finished between the last frame
/// and that reading is done without having been drawn.
fn settle_picker(h: &mut Harness<'_, Gallery>) {
    let mut done_before = false;
    for _ in 0..500 {
        let quiet = h.try_run().is_ok();
        let done = quiet && preview_state(h) != "loading";
        if done && done_before {
            return;
        }
        done_before = done;
        if !done {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
    panic!("the picker did not settle");
}

/// Frames until the picker's grid has all it has in view, and has drawn it: as
/// for [`settle_picker`], a thumbnail finished after the last frame is seen as
/// done while its cell still shows the placeholder, so nothing left to make has
/// to be seen before a frame as well as after it.
fn settle_thumbnails(h: &mut Harness<'_, Gallery>) {
    let mut done_before = false;
    for _ in 0..500 {
        settle_picker(h);
        let previews = h.state().app.handle().debug_snapshot()["files"]["previews"].clone();
        let done = previews["queued"] == 0 && previews["running"].is_null();
        if done && done_before {
            return;
        }
        done_before = done;
        if !done {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
    panic!("the thumbnails did not settle");
}

/// The state of the open picker's preview (`none` without one).
fn preview_state(h: &Harness<'_, Gallery>) -> String {
    h.state().app.handle().debug_snapshot()["files"]["open"][0]["picker"]["preview"]["state"]
        .as_str()
        .unwrap_or("none")
        .to_string()
}

/// Drags from one node to a point of another (`at`: how far down it).
fn drag_to(h: &mut Harness<'_, Gallery>, from: &str, to: &str, at: f32) {
    let a = h.get_by_label(from).rect().center();
    let r = h.get_by_label(to).rect();
    let b = egui::pos2(r.center().x, r.top() + r.height() * at);
    h.drag_at(a);
    h.run();
    for i in 1..=4 {
        h.hover_at(a + (b - a) * (i as f32 / 4.0));
        h.run();
    }
    h.drop_at(b);
    h.run();
}

/// The last run of a step: its arguments, or why it was vetoed.
fn last_step(h: &Harness<'_, Gallery>, step: &str) -> Option<egui_pop::api::steps::StepTrace> {
    h.state()
        .app
        .handle()
        .step_traces()
        .into_iter()
        .rev()
        .find(|t| t.step.as_str() == step)
}

#[test]
fn the_tree_page_loads_lazily_follows_changes_and_vetoes_a_drop() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "tree"));
    run_until(&mut h, |h| h.query_by_label("Photos").is_some());
    // Lazy: a branch's files come from a thread once it is opened. The
    // answers are held back while the test looks for the loading row: on a
    // loaded machine the frames alone can outlast the source's delay.
    let hold = |h: &mut Harness<'_, Gallery>, hold: bool| {
        let f = h.state().app.handle().debug_call_as(
            "gallery.tree",
            "hold_loads",
            &serde_json::json!({ "hold": hold }),
            egui_pop::model::commands::Origin::User,
        );
        assert!(f.ok, "{f:?}");
    };
    hold(&mut h, true);
    egui_pop_test::double_click(&mut h, "Photos");
    h.run();
    assert!(h.query_by_label("Loading…").is_some());
    hold(&mut h, false);
    run_until(&mut h, |h| h.query_by_label("cover.jpg").is_some());
    assert!(
        h.query_by_label("IMG_2023_0001.raw").is_none(),
        "2023 is not open"
    );
    // A change made under the open branch: the selection stays.
    h.get_by_label("cover.jpg").click();
    h.run();
    h.get_by_label("Add a photo to Photos").click();
    h.run();
    assert!(h.query_by_label("new-1.jpg").is_some());
    assert!(h.query_by_label("Selected: cover.jpg").is_some());
    // A row's toggles act on that row, the selection stays.
    h.get_by_label("Hide Photos").click();
    h.run();
    h.get_by_label("Lock 2023").click();
    h.run();
    assert!(h.query_by_label("Show Photos").is_some());
    assert!(h.query_by_label("Unlock 2023").is_some());
    assert!(h.query_by_label("Selected: cover.jpg").is_some());
    // A row's context menu acts on that row, the selection stays.
    h.get_by_label("2024").click_secondary();
    h.run();
    h.get_by_label("Lock or unlock").click();
    h.run();
    h.run();
    assert!(h.query_by_label("Unlock 2024").is_some());
    assert!(h.query_by_label("Selected: cover.jpg").is_some());
    let t = last_step(&h, "tree.context").expect("ran");
    assert_eq!(t.args["key"], "2024");
    // The keyboard (the button took the focus: back to the tree): up to
    // the new photo, End, Home, type-ahead.
    h.get_by_label("cover.jpg").click();
    h.run();
    // Above cover.jpg: 2024, 2023, then the new photo first.
    for _ in 0..3 {
        h.key_press(egui::Key::ArrowUp);
        h.run();
    }
    assert!(h.query_by_label("Selected: new-1.jpg").is_some());
    h.key_press(egui::Key::End);
    h.run();
    assert!(h.query_by_label("Selected: Offline drive").is_some());
    h.key_press(egui::Key::Home);
    h.run();
    assert!(h.query_by_label("Selected: Photos").is_some());
    h.event(egui::Event::Text("ar".into()));
    h.run();
    assert!(h.query_by_label("Selected: Archive").is_some());
    // A rename starts from the name; the decoration stays.
    egui_pop_test::double_click(&mut h, "Documents");
    run_until(&mut h, |h| h.query_by_label("notes.txt · 2 KB").is_some());
    h.get_by_label("notes.txt · 2 KB").click();
    h.run();
    h.key_press(egui::Key::F2);
    h.run();
    h.key_press(egui::Key::Home);
    h.event(egui::Event::Text("my-".into()));
    h.key_press(egui::Key::Enter);
    h.run();
    h.run();
    assert!(h.query_by_label("my-notes.txt · 2 KB").is_some());
    egui_pop_test::double_click(&mut h, "Documents");
    h.run();
    // A failing branch says why.
    egui_pop_test::double_click(&mut h, "Offline drive");
    run_until(&mut h, |h| {
        h.query_by_label("Could not load: the drive is not connected")
            .is_some()
    });
    // Into a locked folder: refused at the call site.
    drag_to(&mut h, "cover.jpg", "2023", 0.5);
    let t = last_step(&h, "tree.drop").expect("ran");
    assert_eq!(t.result, Some(Err("2023 is locked".to_string())), "{t:?}");
    assert!(h.query_by_label("cover.jpg").is_some(), "still in Photos");
    // A drop into Archive, vetoed while the box is ticked.
    h.get_by_label("Veto drops into Archive (a before-hook on tree.drop)")
        .click();
    h.run();
    drag_to(&mut h, "cover.jpg", "Archive", 0.5);
    let t = last_step(&h, "tree.drop").expect("ran");
    assert!(t.vetoed_by.is_some(), "{t:?}");
    assert!(
        h.query_by_label("cover.jpg").is_some(),
        "still under Photos"
    );
    h.get_by_label("Veto drops into Archive (a before-hook on tree.drop)")
        .click();
    h.run();
    drag_to(&mut h, "cover.jpg", "Archive", 0.5);
    let t = last_step(&h, "tree.drop").expect("ran");
    assert_eq!(t.args["target"], "archive");
    assert!(t.vetoed_by.is_none(), "{t:?}");
    assert!(
        h.query_by_label("cover.jpg").is_none(),
        "into Archive, closed"
    );
    h.remove_cursor();
    h.run();
    h.page_shot("tree-pop-dark");
}

#[test]
fn the_tree_page_selects_a_photo_before_its_folder_loads() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "tree"));
    run_until(&mut h, |h| h.query_by_label("Photos").is_some());
    h.get_by_label("Select a 2024 photo").click();
    h.run();
    assert!(h.query_by_label("Selected: nothing").is_some(), "queued");
    run_until(&mut h, |h| {
        h.query_by_label("Selected: IMG_2024_0005.raw").is_some()
    });
}

#[test]
fn the_tree_page_opens_a_hundred_thousand_files() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "tree"));
    run_until(&mut h, |h| h.query_by_label("Many files").is_some());
    egui_pop_test::double_click(&mut h, "Many files");
    run_until(&mut h, |h| h.query_by_label("file-000000.dat").is_some());
    let built = h.query_all_by_label_contains("file-").count();
    assert!(built < 40, "{built} rows built");
}

#[test]
fn the_list_items_page_shows_actions_on_hover_and_aligns_properties() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "list-items"));
    run_until(&mut h, |h| h.query_by_label("Property rows").is_some());
    // The hidden entity's eye is pinned; the others' show on hover.
    assert_eq!(
        h.query_all_by_label("Show boxes").count(),
        2,
        "in the items and the tree"
    );
    assert!(h.query_by_label("Remove camera").is_none());
    let camera = h
        .query_all_by_label("camera")
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap()
        .rect();
    h.hover_at(camera.center());
    h.run();
    h.get_by_label("Hide camera").click();
    h.run();
    assert!(h.query_by_label("visibility world/camera").is_some());
    // The selected entity's properties, their values lined up.
    let path = h.get_by_label("world/points").rect();
    let points = h.get_by_label("1200").rect();
    assert_eq!(path.left(), points.left());
    // The tree's rows are list items too (its actions: the views' tests).
    assert!(h.query_by_label("Scene").is_some());
    h.remove_cursor();
    h.run();
    egui_pop_test::assert_all_named(&h);
    h.page_shot("list-items-pop-dark");
}

#[test]
fn the_table_page_sorts_through_the_store_and_vetoes_one_sort() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "table"));
    h.run();
    assert!(
        h.query_by_role_and_label(Role::Button, "IMG_00000.raw")
            .is_some()
    );
    assert!(
        h.query_by_role_and_label(Role::Button, "IMG_09999.raw")
            .is_none(),
        "virtualised"
    );
    h.get_by_label("Name").click();
    h.run();
    h.get_by_label("Name, sorted ascending").click();
    h.run();
    assert!(h.query_by_label("Name, sorted descending").is_some());
    // The sort direction is the kit's glyph after the column's title.
    h.page_shot("table-sorted-pop-dark");
    let store = h.state().app.handle().store();
    assert_eq!(
        store
            .lock()
            .unwrap()
            .get("gallery/photos/sort")
            .unwrap()
            .value,
        egui_pop::model::values::Value::Text("-name".into())
    );
    assert!(
        h.query_by_role_and_label(Role::Button, "IMG_09999.raw")
            .is_some()
    );
    // The keyboard from a clicked row.
    h.get_by_role_and_label(Role::Button, "IMG_09999.raw")
        .click();
    h.run();
    h.key_press(egui::Key::ArrowDown);
    h.run();
    let t = last_step(&h, "table.select").expect("ran");
    assert_eq!(t.args["keys"], serde_json::json!([9998]));
    // Sorting by rating, vetoed while the box is ticked.
    h.get_by_label("Veto sorting by rating (a before-hook on table.sort)")
        .click();
    h.run();
    h.get_by_label("Rating").click();
    h.run();
    assert!(last_step(&h, "table.sort").unwrap().vetoed_by.is_some());
    assert!(h.query_by_label("Name, sorted descending").is_some());
    // The list: a click, then type-ahead.
    h.get_by_label("beach").click();
    h.run();
    h.event(egui::Event::Text("s".into()));
    h.run();
    let t = last_step(&h, "list.select").expect("ran");
    assert_eq!(t.args["cursor"], serde_json::json!(23), "snow");
    h.remove_cursor();
    h.run();
    h.page_shot("table-pop-dark");
}

#[test]
fn the_table_page_selects_columns_from_their_headers() {
    use egui_pop::api::selection::{SELECTION, SelectionItem};
    let mut h = harness(options("pop-dark", Density::Comfortable, "table"));
    h.run();
    let app = h.state().app.handle().clone();
    let service = app.service(&SELECTION).expect("the selection plugin");
    // A header's menu: the sort entries, then the page's own.
    h.get_by_label("Size").click_secondary();
    h.run();
    assert!(h.query_by_label("Describe this column").is_some());
    h.get_by_label("Sort descending").click();
    h.run();
    h.run();
    assert!(h.query_by_label("Size, sorted descending").is_some());
    let t = last_step(&h, "table.sort").expect("ran");
    assert_eq!(t.args["column"], "size");
    // Columns selected from the headers: a click, Ctrl+click.
    h.get_by_label("Select columns from their headers (the sort moves to the header menu)")
        .click();
    h.run();
    h.get_by_label("Date").click();
    h.run();
    let t = last_step(&h, "table.select_columns").expect("ran");
    assert_eq!(t.args["columns"], serde_json::json!(["date"]));
    assert!(
        h.query_by_label("Size, sorted descending").is_some(),
        "a click no longer sorts"
    );
    h.get_by_label("Rating")
        .click_modifiers(egui::Modifiers::COMMAND);
    h.run();
    let rating = h.get_by_label("Rating").rect().center();
    h.hover_at(rating);
    h.run();
    assert_eq!(
        last_step(&h, "table.select_columns").unwrap().args["columns"],
        serde_json::json!(["date", "rating"])
    );
    // The application-wide selection holds them as `column:<id>`, and the
    // column under the pointer is hovered there too.
    assert_eq!(
        service.items(),
        [
            SelectionItem::from("column:date"),
            SelectionItem::from("column:rating")
        ]
    );
    h.run();
    assert_eq!(
        service.hovered(),
        Some(SelectionItem::from("column:rating"))
    );
    assert!(
        h.query_by_label_contains("Columns selected: date, rating")
            .is_some()
    );
    // A cell's column is hovered too.
    let date = h.get_by_label("Date").rect();
    h.hover_at(date.center() + egui::vec2(0.0, date.height() * 2.5));
    h.run();
    h.run();
    assert!(
        h.query_by_label_contains("under the pointer: date")
            .is_some()
    );
    h.page_shot("table-columns-pop-dark");
}

#[test]
fn the_plot_page_describes_its_plots_and_reports_the_hovered_bar() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in POP_THEMES {
        let mut h = harness(options(theme, Density::Comfortable, "plot"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        h.remove_cursor();
        h.run();
        results.add(h.try_page_shot(format!("plot-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "plot"));
    h.run();
    // Each plot is one node, named by its label, described by its series.
    let d = h
        .get_by_label("Wheel speeds")
        .accesskit_node()
        .description()
        .unwrap_or_default();
    assert!(
        d.starts_with("Left wheel (line): 201 points, x from 0 to 20"),
        "{d}"
    );
    assert!(d.ends_with("Time cursor at 6"), "{d}");
    // Across the bars plot, low enough to cross the bars: one is hovered,
    // and the `plots` collector says which.
    let r = h.get_by_label("Frames per second by scene").rect();
    let mut hovered = None;
    for i in 1..40 {
        // Halfway up: every bar is taller than half the highest.
        h.hover_at(r.left_center() + egui::vec2(r.width() * i as f32 / 40.0, 0.0));
        h.run();
        let snap = h.state().app.handle().debug_snapshot();
        let plot = &snap["plots"]["plots"]["gallery.plot.bars"];
        assert_eq!(plot["series"][0]["points"], 4, "{plot}");
        if !plot["hovered"].is_null() {
            hovered = Some(plot["hovered"].clone());
            break;
        }
    }
    let hovered = hovered.expect("a bar under the pointer");
    assert!(
        ["Run A", "Run B"].contains(&hovered["name"].as_str().unwrap_or("")),
        "{hovered}"
    );
    assert!(h.query_by_label_contains("Last hovered: Run").is_some());
}

/// The plot over time page's plots, as the `plots` collector shows them.
fn plot_state(h: &Harness<'_, Gallery>, id: &str) -> serde_json::Value {
    h.state().app.handle().debug_snapshot()["plots"]["plots"][id].clone()
}

fn strings(v: &serde_json::Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|s| s.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_plot_over_time_page_follows_its_timeline_both_ways() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in POP_THEMES {
        let mut h = harness(options(theme, Density::Comfortable, "plot-time"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        h.remove_cursor();
        h.run();
        results.add(h.try_page_shot(format!("plot-time-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "plot-time"));
    h.run();
    // The x axes count in their scales: seconds, then bars.
    let p = plot_state(&h, "gallery.plot.time");
    assert_eq!(p["scale"], "seconds", "{p}");
    let ticks = strings(&p["x_ticks"]);
    assert!(ticks.iter().any(|t| t == "0:10"), "{ticks:?}");
    assert!(ticks.iter().all(|t| t.starts_with("0:")), "{ticks:?}");
    let beats = plot_state(&h, "gallery.plot.beats");
    assert_eq!(beats["scale"], "beats", "{beats}");
    let ticks = strings(&beats["x_ticks"]);
    assert!(
        ticks.iter().any(|t| t == "1") && ticks.iter().any(|t| t == "5"),
        "{ticks:?}"
    );
    // The playhead is the cursor; the looping range is highlighted.
    assert_eq!(p["time_cursor"], 6.0, "{p}");
    assert_eq!(p["range"], serde_json::json!([9.0, 13.0]), "{p}");
    let d = h
        .get_by_label("Robot over time")
        .accesskit_node()
        .description()
        .unwrap_or_default();
    assert!(d.ends_with("Time cursor at 0:06.000"), "{d}");

    // Dragging the cursor on the plot moves the timeline's playhead.
    let frame = h.get_by_label("Robot over time").rect();
    let a = h.get_by_label("Time cursor").rect().center();
    let b = a + egui::vec2(frame.width() * 0.25, 0.0);
    h.drag_at(a);
    h.run();
    for i in 1..=4 {
        h.hover_at(a + (b - a) * (i as f32 / 4.0));
        h.run();
    }
    h.drop_at(b);
    h.run();
    let t = plot_state(&h, "gallery.plot.time")["time_cursor"]
        .as_f64()
        .unwrap_or_default();
    assert!(t > 9.0 && t < 13.0, "the cursor at {t}");
    let text = egui_pop::views::timeline::TimeScale::Seconds.format(t);
    h.get_by_label(&format!("Playhead {text}"));

    // And the timeline's playhead moves the cursor: Home on the timeline.
    h.get_by_label("Recording").click();
    h.run();
    h.key_press(egui::Key::Home);
    h.run();
    h.run();
    h.get_by_label("Playhead 0:00.000");
    assert_eq!(plot_state(&h, "gallery.plot.time")["time_cursor"], 0.0);

    // Over the plot, a tooltip lists every line's value at the pointer.
    h.hover_at(egui::pos2(
        frame.left() + frame.width() * 0.4,
        frame.top() + frame.height() * 0.6,
    ));
    h.run();
    h.run();
    let values = plot_state(&h, "gallery.plot.time")["values"].clone();
    let names: Vec<&str> = values["values"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v["name"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(names, ["Speed", "Target", "Gear"], "{values}");
    assert!(h.query_by_label_contains("Speed: ").is_some());
    assert!(h.query_by_label_contains("Gear: ").is_some());
    results.add(h.try_page_shot("plot-time-tooltip-pop-dark"));
}

#[test]
fn the_plot_over_time_page_draws_two_million_samples_decimated() {
    use egui::accesskit::Role;
    use egui_pop_gallery::pages::plot_time::{LARGE_RATE, large_speed};
    let mut h = harness(options("pop-dark", Density::Comfortable, "plot-time"));
    h.run();
    h.get_by_role_and_label(Role::CheckBox, "Two million samples")
        .click();
    h.run();
    egui_pop_test::assert_all_named(&h);
    h.remove_cursor();
    h.run();
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("plot-time-large-pop-dark"));
    // Two million and one samples, drawn as at most four a pixel column.
    let p = plot_state(&h, "gallery.plot.time");
    let speed = &p["series"][0];
    assert_eq!(speed["points"], 2_000_001, "{speed}");
    let frame = h.get_by_label("Robot over time").rect();
    let columns = (frame.width() * h.ctx.pixels_per_point()).ceil() as u64;
    let drawn = speed["drawn"].as_u64().unwrap_or(u64::MAX);
    assert!(
        drawn <= 4 * columns + 2,
        "{drawn} points drawn across {columns} columns"
    );
    // The summary still counts every sample.
    let d = h
        .get_by_label("Robot over time")
        .accesskit_node()
        .description()
        .unwrap_or_default();
    // (Counts are written in the locale's digit groups.)
    assert!(d.starts_with("Speed (line): 2,000,001 points"), "{d}");
    // The point under the pointer is one of the two million, not a
    // decimated one.
    let at = |v: &serde_json::Value, k: usize| v[k].as_f64().unwrap_or_default();
    let (min, max) = (&p["bounds"]["min"], &p["bounds"]["max"]);
    let i = 730_000_u64;
    let (x, y) = (i as f64 / LARGE_RATE, large_speed(i));
    let pos = egui::pos2(
        frame.left() + ((x - at(min, 0)) / (at(max, 0) - at(min, 0))) as f32 * frame.width(),
        frame.bottom() - ((y - at(min, 1)) / (at(max, 1) - at(min, 1))) as f32 * frame.height(),
    );
    h.hover_at(pos);
    h.run();
    h.run();
    let hovered = plot_state(&h, "gallery.plot.time")["hovered"].clone();
    assert_eq!(hovered["series"], 0, "{hovered}");
    let index = hovered["index"]
        .as_u64()
        .expect("a sample under the pointer");
    assert_eq!(
        hovered["x"].as_f64(),
        Some(index as f64 / LARGE_RATE),
        "{hovered}"
    );
    assert_eq!(hovered["y"].as_f64(), Some(large_speed(index)), "{hovered}");
    assert!(index.abs_diff(i) <= 50_000, "{hovered}");
}

#[test]
fn the_text_log_page_follows_its_timeline_and_filters() {
    use egui_kittest::kittest::NodeT as _;
    use egui_pop::views::timeline::TimeScale;
    use egui_pop_gallery::pages::text_log::line;
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in POP_THEMES {
        let mut h = harness(options(theme, Density::Comfortable, "text-log"));
        h.run();
        egui_pop_test::assert_all_named(&h);
        h.remove_cursor();
        h.run();
        results.add(h.try_page_shot(format!("text-log-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "text-log"));
    h.run();
    h.get_by_label("Playhead 0:21.000");
    // The rows at the playhead came into view; a click on another row
    // in view moves the playhead to its time. The row nearest the
    // playhead is taken, not one at the edge of the view, which the
    // view may clip.
    let row = h
        .query_all_by_label_contains(" /")
        .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .filter_map(|n| n.accesskit_node().label())
        .filter_map(|l| {
            let t = TimeScale::Seconds.parse(l.split(' ').next()?)?;
            ((t - 21.0).abs() > 0.05).then_some(((t - 21.0).abs(), l))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, l)| l)
        .expect("another row in view");
    let time = row.split(' ').next().unwrap_or_default().to_string();
    let i = (TimeScale::Seconds.parse(&time).expect("a time") * 10.0).round() as usize;
    let e = line(i, 600);
    h.get_by_role_and_label(egui::accesskit::Role::Button, &row)
        .click();
    h.run();
    h.run();
    h.get_by_label(&format!("Playhead {time}"));
    h.get_by_label(&format!("Picked: {} {}", e.level.name(), e.entity));
    // Debug lines hidden, the bodies filtered.
    h.get_by_label("Show DEBUG lines").click();
    h.run();
    h.get_by_label("Filter").click();
    h.run();
    h.get_by_label("Filter").type_text("waypoint");
    h.run();
    h.run();
    // The rows' names, not the chips' ("Show DEBUG lines") nor the
    // filter's text.
    let rows: Vec<String> = h
        .query_all_by_label_contains(" /")
        .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .filter_map(|n| n.accesskit_node().label())
        .collect();
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|r| !r.contains(" DEBUG ")), "{rows:?}");
    assert!(rows.iter().all(|r| !r.contains("heartbeat")), "{rows:?}");
    assert!(rows.iter().all(|r| r.contains("waypoint")), "{rows:?}");
    let open = h.query_all_by_label_contains("Show all 3 lines").next();
    if let Some(open) = open {
        open.click();
    }
    h.run();
    h.run();
    h.remove_cursor();
    h.run();
    results.add(h.try_page_shot("text-log-filtered-pop-dark"));
}

#[test]
fn the_text_editor_page_edits_searches_through_the_keymap_and_vetoes_the_title() {
    use egui::{Key, Modifiers};
    let mut h = harness(options("pop-dark", Density::Comfortable, "text-editor"));
    h.run();
    h.get_by_label("Notes").click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::End);
    h.event(egui::Event::Text("\n- archive".into()));
    h.run();
    assert!(h.query_by_label_contains("version 1, modified").is_some());
    // Ctrl+F is the `editor.find` command, bound on the editor surface.
    h.key_press_modifiers(Modifiers::COMMAND, Key::F);
    h.run();
    let k = h.state().app.handle().key_traces();
    let last = k.last().expect("a trace");
    assert_eq!(last.scope.as_deref(), Some("surface:editor"), "{last:?}");
    assert!(format!("{last:?}").contains("editor.find"), "{last:?}");
    h.get_by_label("Find").type_text("mill");
    h.run();
    assert!(h.query_by_label("1 of 2").is_some());
    // The title line, locked by a before-hook on edit.change.
    h.get_by_label("Lock the title line (a before-hook on edit.change)")
        .click();
    h.run();
    h.get_by_label("Notes").click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::Home);
    h.event(egui::Event::Text("X".into()));
    h.run();
    let t = last_step(&h, "edit.change").expect("ran");
    assert!(t.vetoed_by.is_some(), "{t:?}");
    assert!(
        h.query_by_label("edit.change refused: the title is locked")
            .is_some()
    );
    h.remove_cursor();
    h.run();
    h.page_shot("text-editor-pop-dark");
}

#[test]
fn the_code_editor_page_marks_completes_saves_and_holds_a_hundred_thousand_lines() {
    use egui::{Key, Modifiers};
    let mut h = harness(options("pop-dark", Density::Comfortable, "code-editor"));
    h.run();
    h.get_by_label("Run the checker").click();
    h.run();
    let snapshot = h.state().app.handle().debug_snapshot();
    assert_eq!(
        snapshot["code_diagnostics"]["gallery.main.rs"][0]["message"],
        "unused variable: `unused`"
    );
    h.get_by_label("main.rs").click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::End);
    h.key_press(Key::Enter);
    h.event(egui::Event::Text("hi".into()));
    run_until(&mut h, |h| h.query_by_label("highlights").is_some());
    h.key_press(Key::Enter);
    h.run();
    let text = h.state().app.handle().debug_snapshot()["edit_changes"]["changes"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert_eq!(text["kind"], "completion", "{text}");
    // F9 and Ctrl+S through the keymap, on the editor surface.
    h.key_press(Key::F9);
    h.key_press_modifiers(Modifiers::COMMAND, Key::S);
    h.run();
    let t = last_step(&h, "edit.save").expect("saved");
    assert_eq!(t.args["editor"], "gallery.main.rs");
    let editors = &h.state().app.handle().debug_snapshot()["edit_changes"]["editors"];
    assert_eq!(
        editors[0]["breakpoints"],
        serde_json::json!([13, 18]),
        "{editors}"
    );
    h.remove_cursor();
    h.run();
    h.page_shot("code-editor-pop-dark");
    h.get_by_label("Load 100 000 lines").click();
    h.run();
    assert!(
        h.query_by_label_contains("const C99999").is_none(),
        "virtualised"
    );
}

#[test]
fn the_indicators_page_in_every_pop_theme_and_still_under_reduced_motion() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in POP_THEMES {
        let mut h = harness(options(theme, Density::Comfortable, "indicators"));
        h.run();
        results.add(h.try_page_shot(format!("indicators-{theme}")));
    }
    let mut h = harness(Options {
        reduced_motion: true,
        ..options("pop-dark", Density::Comfortable, "indicators")
    });
    h.run();
    results.add(h.try_page_shot("indicators-reduced-pop-dark"));
    // The busy LED keeps its state, drawn still.
    let node = egui_pop::core::indicator::find(&h.ctx, "led.busy").unwrap();
    assert!(node.pulsing);
}

#[test]
fn the_indicators_page_names_its_marks_and_answers_like_buttons() {
    use egui::accesskit::{Role, Toggled};
    let mut h = harness(options("pop-dark", Density::Comfortable, "indicators"));
    h.run();
    // A passive badge joins its host's name and adds no node.
    let host = h.get_by_label("Notifications, 12");
    assert_eq!(host.accesskit_node().role(), Role::Button);
    assert!(h.query_by_label("12").is_none());
    // An interactive dot is a button: a click, then the keyboard.
    h.get_by_label("Reset exposure").click();
    h.run();
    assert!(h.query_by_label("Exposure resets: 1").is_some());
    h.get_by_label("Reset exposure").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.query_by_label("Exposure resets: 2").is_some());
    assert!(
        h.get_by_label("Reset contrast")
            .accesskit_node()
            .is_disabled()
    );
    // A toggle is a check box.
    let mask = h.get_by_label("Mask visible");
    assert_eq!(mask.accesskit_node().role(), Role::CheckBox);
    assert_eq!(mask.accesskit_node().toggled(), Some(Toggled::True));
    mask.click();
    h.run();
    assert_eq!(
        h.get_by_label("Mask visible").accesskit_node().toggled(),
        Some(Toggled::False)
    );
    // Agents read the states through the debug bridge.
    egui_pop_test::assert_indicator(&h, "led.busy", "busy");
    egui_pop_test::assert_indicator(&h, "flag.modified", "modified");
    egui_pop_test::assert_indicator(&h, "mask.visible", "off");
    let snap = h.state().app.handle().debug_snapshot();
    let ids: Vec<&str> = snap["indicators"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    for id in [
        "status.node",
        "status.record",
        "status.unread",
        "on.notifications",
    ] {
        assert!(ids.contains(&id), "{id} in {ids:?}");
    }
    let record = egui_pop::core::indicator::find(&h.ctx, "status.record").unwrap();
    assert_eq!(record.tone, egui_pop::core::kit::Tone::Record);
}

#[test]
fn the_sections_page_in_every_pop_theme() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in POP_THEMES {
        let mut h = harness(options(theme, Density::Comfortable, "sections"));
        h.run();
        results.add(h.try_page_shot(format!("sections-{theme}")));
    }
}

#[test]
fn the_folds_page_in_every_pop_theme() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in POP_THEMES {
        let mut h = harness(options(theme, Density::Comfortable, "folds"));
        h.run();
        results.add(h.try_page_shot(format!("folds-{theme}")));
    }
}

#[test]
fn the_folds_page_folds_and_opens_by_click_and_keys() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "folds"));
    h.run();
    // A fold's band is a button named by its title and count, expanded
    // or not; its actions do not fold it.
    let expanded = |h: &Harness<'_, Gallery>, label: &str| {
        h.get_by_label(label).accesskit_node().data().is_expanded()
    };
    let _ = h.get_by_role_and_label(Role::Button, "Folders, 8");
    assert_eq!(expanded(&h, "Folders, 8"), Some(true));
    assert_eq!(expanded(&h, "Imports"), Some(false));
    assert!(h.query_by_label("No import yet").is_none());
    h.get_by_label("Rescan").click();
    h.run();
    assert_eq!(expanded(&h, "Folders, 8"), Some(true));
    assert!(h.query_by_label("Rescans: 1").is_some());
    // A click opens a fold, its body shown.
    h.get_by_label("Imports").click();
    h.run();
    assert_eq!(expanded(&h, "Imports"), Some(true));
    assert!(h.query_by_label("No import yet").is_some());
    // Left folds it and Right opens it while it has the keyboard; Enter
    // and Space toggle it.
    h.get_by_label("Albums, 2").focus();
    h.run();
    h.key_press(egui::Key::ArrowLeft);
    h.run();
    assert_eq!(expanded(&h, "Albums, 2"), Some(false));
    assert!(h.query_by_label("Summer").is_none());
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert_eq!(expanded(&h, "Albums, 2"), Some(true));
    assert!(h.query_by_label("Summer").is_some());
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(expanded(&h, "Albums, 2"), Some(false));
    h.key_press(egui::Key::Space);
    h.run();
    assert_eq!(expanded(&h, "Albums, 2"), Some(true));
}

#[test]
fn the_folds_page_tree_rows_toggle_and_keep_their_state_by_id() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "folds"));
    h.run();
    // A branch's toggle is a disclosure triangle named after its row; a
    // leaf has none.
    let photos = h.get_by_role_and_label(Role::DisclosureTriangle, "Show or hide Photos");
    assert_eq!(photos.accesskit_node().data().is_expanded(), Some(true));
    let year = h.get_by_role_and_label(Role::DisclosureTriangle, "Show or hide 2024");
    assert_eq!(year.accesskit_node().data().is_expanded(), Some(false));
    assert!(h.query_by_label("Show or hide 2025").is_none());
    assert!(h.query_by_label("Show or hide Downloads").is_none());
    assert!(h.query_by_label("Holidays").is_none());
    // A click opens a branch; Left folds it with the keyboard.
    h.get_by_label("Show or hide 2024").click();
    h.run();
    assert!(h.query_by_label("Holidays").is_some());
    h.get_by_label("Show or hide 2024").focus();
    h.run();
    h.key_press(egui::Key::ArrowLeft);
    h.run();
    assert!(h.query_by_label("Holidays").is_none());
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert!(h.query_by_label("Holidays").is_some());
    // Folded, a branch stays so on the next passes, its rows gone.
    h.get_by_label("Show or hide Photos").click();
    h.run();
    h.run();
    assert_eq!(
        h.get_by_label("Show or hide Photos")
            .accesskit_node()
            .data()
            .is_expanded(),
        Some(false)
    );
    assert!(h.query_by_label("2024").is_none());
}

#[test]
fn the_folds_page_flat_tree_rows_sit_at_their_depth_and_select() {
    use egui_pop_gallery::pages::folds::FLAT;
    let mut h = harness(options("pop-dark", Density::Comfortable, "folds"));
    h.run();
    let indent = h.ctx.global_style().spacing.indent;
    let left = |h: &Harness<'_, Gallery>, name: &str| h.get_by_label(name).rect().left();
    let names: Vec<&str> = FLAT
        .iter()
        .map(|(path, _)| path.rsplit('/').next().unwrap())
        .collect();
    let top = left(&h, names[0]);
    for (name, &(_, depth)) in names.iter().zip(FLAT) {
        let shift = left(&h, name) - top;
        assert!(
            (shift - indent * depth as f32).abs() < 0.5,
            "{name} at depth {depth}: shifted {shift}"
        );
    }
    // A row is the caller's selectable label: a click selects it.
    h.get_by_label("Burst").click();
    h.run();
    assert!(
        h.query_by_label("Selected Card/DCIM/100CANON/Burst")
            .is_some()
    );
}

#[test]
fn the_sections_page_folds_opens_and_resizes_its_sections() {
    use egui::accesskit::Role;
    use egui_pop::core::sections::laid_out;
    use egui_pop_gallery::pages::sections::STACK;
    let mut h = harness(options("pop-dark", Density::Comfortable, "sections"));
    h.run();
    let open = |h: &Harness<'_, Gallery>| -> Vec<bool> {
        laid_out(&h.ctx, STACK).iter().map(|s| s.open).collect()
    };
    // Bands are buttons named by their title and count, expanded or not.
    let live = h.get_by_role_and_label(Role::Button, "Live, 3");
    assert_eq!(live.accesskit_node().data().is_expanded(), Some(true));
    let shut = h.get_by_role_and_label(Role::Button, "Shut, 12");
    assert_eq!(shut.accesskit_node().data().is_expanded(), Some(false));
    assert_eq!(open(&h), [true, true, false]);
    // A click folds a section; its rows go, its band stays.
    h.get_by_label("Idle, 0").click();
    h.run();
    assert_eq!(open(&h), [true, false, false]);
    assert!(h.query_by_label("Folded idle").is_some());
    assert!(h.query_by_label("No idle session").is_none());
    // Enter on a focused band opens it.
    h.get_by_label("Shut, 12").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(open(&h), [true, false, true]);
    assert!(h.query_by_label("Opened shut").is_some());
    assert!(h.query_by_label("Closed 1").is_some());
    // The line above Idle is a boundary between Live and Shut: dragged
    // down, Live grows and Shut, the last, shrinks, the heights by hand.
    let before = laid_out(&h.ctx, STACK);
    let (live_h, shut_h) = (
        before[0].body.unwrap().height(),
        before[2].body.unwrap().height(),
    );
    // Idle is folded, so the lines over and under it both resize Live.
    let lines = h.get_all_by_role_and_label(Role::Splitter, "Resize Live");
    assert_eq!(lines.count(), 2);
    let line = h
        .get_all_by_role_and_label(Role::Splitter, "Resize Live")
        .next()
        .unwrap()
        .rect();
    let a = line.center();
    h.drag_at(a);
    h.run();
    for i in 1..=4 {
        h.hover_at(a + egui::vec2(0.0, 10.0 * i as f32));
        h.run();
    }
    h.drop_at(a + egui::vec2(0.0, 40.0));
    h.run();
    let after = laid_out(&h.ctx, STACK);
    let (live_after, shut_after) = (
        after[0].body.unwrap().height(),
        after[2].body.unwrap().height(),
    );
    assert!(live_after > live_h + 30.0, "{live_h} -> {live_after}");
    assert!((live_after + shut_after - live_h - shut_h).abs() < 1.0);
    assert!(after[0].by_hand && !after[2].by_hand, "{after:?}");
    // Resized, the boundary with the keyboard: its ring.
    h.get_all_by_role_and_label(Role::Splitter, "Resize Live")
        .next()
        .unwrap()
        .focus();
    h.run();
    h.page_shot("sections-resized-pop-dark");
    // A double click on it gives the heights back.
    let line = h
        .get_all_by_role_and_label(Role::Splitter, "Resize Live")
        .next()
        .unwrap()
        .rect();
    egui_pop_test::double_click_at(&mut h, line.center());
    h.run();
    assert!(h.query_by_label("Heights given back").is_some());
    let reset = laid_out(&h.ctx, STACK);
    assert!(!reset[0].by_hand, "{reset:?}");
    assert!(
        (reset[0].body.unwrap().height() - reset[2].body.unwrap().height()).abs() < 1.0,
        "{reset:?}"
    );
    // The layout is remembered: a new pass keeps it.
    h.run();
    assert_eq!(open(&h), [true, false, true]);
}

/// A drag on a splitter of the sections page, in steps, ending at `by`
/// from where it began; the pointer stays down unless `drop`.
fn drag_splitter(h: &mut Harness<'_, Gallery>, name: &str, by: f32, drop: bool) {
    let a = h
        .get_by_role_and_label(egui::accesskit::Role::Splitter, name)
        .rect()
        .center();
    h.drag_at(a);
    h.run();
    move_pointer(h, a, by);
    if drop {
        h.drop_at(a + egui::vec2(0.0, by));
        h.run();
    }
}

fn move_pointer(h: &mut Harness<'_, Gallery>, a: egui::Pos2, by: f32) {
    for i in 1..=4 {
        h.hover_at(a + egui::vec2(0.0, by * i as f32 / 4.0));
        h.run();
    }
}

#[test]
fn the_sections_page_pushes_and_the_border_follows_the_pointer() {
    use egui::accesskit::Role;
    use egui_pop::core::sections::laid_out;
    use egui_pop_gallery::pages::sections::PUSHED;
    let mut h = harness(options("pop-dark", Density::Comfortable, "sections"));
    h.run();
    let heights = |h: &Harness<'_, Gallery>| -> Vec<f32> {
        laid_out(&h.ctx, PUSHED).iter().map(|s| s.height).collect()
    };
    // As the page shows it: Inbox tall by hand, Drafts at its least by
    // hand, Sent taking what is left.
    let start = laid_out(&h.ctx, PUSHED);
    assert_eq!(
        start.iter().map(|s| s.by_hand).collect::<Vec<_>>(),
        [true, true, false]
    );
    let least = start[1].height;
    let [inbox, _, sent] = heights(&h)[..] else {
        panic!("three sections")
    };
    // Down: Drafts is at its least, so Sent gives, and the border stays
    // under the pointer.
    let line = h
        .get_by_role_and_label(Role::Splitter, "Resize Inbox")
        .rect();
    let a = line.center();
    h.drag_at(a);
    h.run();
    move_pointer(&mut h, a, 30.0);
    let now = laid_out(&h.ctx, PUSHED);
    assert!((now[0].height - inbox - 30.0).abs() < 1.0, "{now:?}");
    assert!((now[2].height - sent + 30.0).abs() < 1.0, "{now:?}");
    assert!((now[1].band.top() - start[1].band.top() - 30.0).abs() < 1.0);
    // Further than the stack can give: a hard stop, every section below
    // at its least.
    h.hover_at(a + egui::vec2(0.0, 1000.0));
    h.run();
    let stop = heights(&h);
    assert!(
        (stop[1] - least).abs() < 0.1 && (stop[2] - least).abs() < 0.1,
        "{stop:?}"
    );
    // Back up in the same drag, to where it began: the border is under the
    // pointer again, nothing drifted. What the drag shrank stays shrunk:
    // the room goes to Drafts, the first open section below, as a fresh
    // drag up would put it, and Sent stays at its least.
    h.hover_at(a);
    h.run();
    let back = heights(&h);
    assert!((back[0] - inbox).abs() < 1.0, "{back:?}");
    assert!((back[1] - sent).abs() < 1.0, "{back:?}");
    assert!((back[2] - least).abs() < 0.1, "{back:?}");
    // Up: Inbox gives and the first open section below takes it all;
    // Sent does not move.
    move_pointer(&mut h, a, -60.0);
    let up = heights(&h);
    assert!((up[0] - inbox + 60.0).abs() < 1.0, "{up:?}");
    assert!((up[1] - sent - 60.0).abs() < 1.0, "{up:?}");
    assert!((up[2] - least).abs() < 0.1, "{up:?}");
    h.drop_at(a + egui::vec2(0.0, -60.0));
    h.run();
    // The drag below this boundary moves Drafts by hand, on what shows.
    drag_splitter(&mut h, "Resize Drafts", -20.0, true);
    let last = heights(&h);
    assert!((last[1] - up[1] + 20.0).abs() < 1.0, "{last:?}");
    assert!((last[2] - up[2] - 20.0).abs() < 1.0, "{last:?}");
}

/// The owner's gesture on the stack whose titles drag: Reviews's title
/// dragged down past its least, so that Builds gives too, then back up in
/// the same drag. Builds stays as small as the drag made it: the room goes
/// to Reviews, and nothing bounces.
#[test]
fn the_sections_page_leaves_what_a_title_drag_shrank_when_it_comes_back() {
    use egui_pop::core::sections::laid_out;
    use egui_pop_gallery::pages::sections::GRABBED;
    let mut h = harness(options("pop-dark", Density::Comfortable, "sections"));
    h.run();
    let heights = |h: &Harness<'_, Gallery>| -> Vec<f32> {
        laid_out(&h.ctx, GRABBED).iter().map(|s| s.height).collect()
    };
    let start = laid_out(&h.ctx, GRABBED);
    let at = start[1].band.center();
    let top = start[1].band.top();
    // Builds's least: as low as a drag down takes it.
    h.drag_at(at);
    h.run();
    move_pointer(&mut h, at, 1_000.0);
    let least = heights(&h)[2];
    h.hover_at(at);
    h.run();
    h.drop_at(at);
    h.run();
    egui_pop::core::sections::Layout::default().store(&h.ctx, GRABBED);
    h.run();
    // Down, Reviews to its least, then Builds 20 under its height.
    let reviews = start[1].height - least;
    let deep = reviews + 20.0;
    h.drag_at(at);
    h.run();
    move_pointer(&mut h, at, deep);
    let down = heights(&h);
    assert!((down[1] - least).abs() < 0.1, "{down:?}");
    assert!((down[2] - start[2].height + 20.0).abs() < 1.0, "{down:?}");
    // Back up, pass by pass, and past where it began: Builds does not grow.
    for i in 1..=10 {
        h.hover_at(at + egui::vec2(0.0, deep - (deep + 40.0) * i as f32 / 10.0));
        h.run();
        let now = heights(&h);
        assert!((now[2] - down[2]).abs() < 0.5, "step {i}: {now:?}");
        let title = laid_out(&h.ctx, GRABBED)[1].band.top();
        let wanted = top + deep - (deep + 40.0) * i as f32 / 10.0;
        assert!(
            (title - wanted).abs() < 1.0,
            "step {i}: the title left the pointer"
        );
    }
    let back = heights(&h);
    assert!((back[0] - start[0].height + 40.0).abs() < 1.0, "{back:?}");
    assert!((back[1] - start[1].height - 60.0).abs() < 1.0, "{back:?}");
    h.drop_at(at + egui::vec2(0.0, -40.0));
    h.run();
}

#[test]
fn the_sections_page_answers_the_keyboard() {
    use egui::accesskit::Role;
    use egui::{Key, Modifiers};
    use egui_pop::core::sections::laid_out;
    use egui_pop_gallery::pages::sections::PUSHED;
    let mut h = harness(options("pop-dark", Density::Comfortable, "sections"));
    h.run();
    let height = |h: &Harness<'_, Gallery>, i: usize| laid_out(&h.ctx, PUSHED)[i].height;
    // A boundary takes the focus: a splitter, its value the height above.
    let line = h.get_by_role_and_label(Role::Splitter, "Resize Inbox");
    let value = line.accesskit_node().numeric_value().unwrap() as f32;
    assert!((value - height(&h, 0)).abs() < 0.1, "{value}");
    line.focus();
    h.run();
    assert!(
        h.get_by_role_and_label(Role::Splitter, "Resize Inbox")
            .is_focused()
    );
    // Up and Down move it through the planner and keep the focus.
    let (inbox, drafts, sent) = (height(&h, 0), height(&h, 1), height(&h, 2));
    h.key_press(Key::ArrowUp);
    h.run();
    let step = inbox - height(&h, 0);
    assert!(step > 0.0, "up shrinks the section above");
    assert!(
        (height(&h, 1) - drafts - step).abs() < 0.1,
        "the one below grows"
    );
    assert!((height(&h, 2) - sent).abs() < 0.1, "the last stays");
    assert!(
        h.get_by_role_and_label(Role::Splitter, "Resize Inbox")
            .is_focused()
    );
    h.key_press(Key::ArrowDown);
    h.key_press(Key::ArrowDown);
    h.run();
    assert!((height(&h, 0) - inbox - step).abs() < 0.1);
    assert!((height(&h, 1) - drafts).abs() < 0.1);
    assert!((height(&h, 2) - sent + step).abs() < 0.1);
    // Tab goes in reading order: the band below, its boundary, the next.
    h.key_press(Key::Tab);
    h.run();
    assert!(h.get_by_label("Drafts, 5").is_focused());
    h.key_press(Key::Tab);
    h.run();
    assert!(
        h.get_by_role_and_label(Role::Splitter, "Resize Drafts")
            .is_focused()
    );
    h.key_press(Key::Tab);
    h.run();
    assert!(h.get_by_label("Sent, 6").is_focused());
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
    assert!(
        h.get_by_role_and_label(Role::Splitter, "Resize Drafts")
            .is_focused()
    );
    // Left folds a focused band, a second Left does nothing, Right opens.
    let band = h.get_by_label("Sent, 6");
    band.focus();
    h.run();
    let open = |h: &Harness<'_, Gallery>| laid_out(&h.ctx, PUSHED)[2].open;
    assert!(open(&h));
    h.key_press(Key::ArrowLeft);
    h.run();
    assert!(!open(&h));
    assert!(
        h.get_by_label("Sent, 6").is_focused(),
        "the arrow keeps the focus"
    );
    h.key_press(Key::ArrowLeft);
    h.run();
    assert!(!open(&h));
    h.key_press(Key::ArrowRight);
    h.run();
    assert!(open(&h));
    assert_eq!(
        h.get_by_label("Sent, 6")
            .accesskit_node()
            .data()
            .is_expanded(),
        Some(true)
    );
    // Enter on a boundary drops the heights set by hand, as a double click.
    h.get_by_role_and_label(Role::Splitter, "Resize Inbox")
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(
        h.query_by_label("Heights given back").is_none(),
        "another stack"
    );
    assert!(laid_out(&h.ctx, PUSHED).iter().all(|s| !s.by_hand));
    egui_pop_test::assert_all_named(&h);
}

#[test]
fn the_sections_page_grabs_titles_pulls_them_and_keeps_them_in_place() {
    use egui::accesskit::Role;
    use egui_pop::core::sections::laid_out;
    use egui_pop_gallery::pages::sections::GRABBED;
    let mut h = harness(options("pop-dark", Density::Comfortable, "sections"));
    h.run();
    let start = laid_out(&h.ctx, GRABBED);
    let empty = |h: &Harness<'_, Gallery>| -> f32 {
        laid_out(&h.ctx, GRABBED).iter().map(|s| s.empty).sum()
    };
    // A title stays a button named as ever, and the page has no unnamed node.
    let reviews = h.get_by_role_and_label(Role::Button, "Reviews, 4");
    assert_eq!(reviews.accesskit_node().data().is_expanded(), Some(true));
    // Dragged: it stays under the pointer, and the next section gives.
    let a = start[1].band.center();
    h.drag_at(a);
    h.run();
    move_pointer(&mut h, a, 30.0);
    let now = laid_out(&h.ctx, GRABBED);
    assert!((now[1].band.top() - start[1].band.top() - 30.0).abs() < 1.0);
    assert!((now[1].height - start[1].height + 30.0).abs() < 1.0);
    assert!(now[1].open, "{now:?}");
    h.drop_at(a + egui::vec2(0.0, 30.0));
    h.run();
    // Ctrl held: the sections below follow as a block, room opens under them.
    let before = laid_out(&h.ctx, GRABBED);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::COMMAND));
    h.run();
    let a = before[1].band.center();
    h.drag_at(a);
    h.run();
    move_pointer(&mut h, a, -60.0);
    let now = laid_out(&h.ctx, GRABBED);
    assert!(
        (now[0].height - before[0].height + 60.0).abs() < 1.0,
        "{now:?}"
    );
    assert!((now[1].height - before[1].height).abs() < 1.0, "{now:?}");
    assert!((now[2].height - before[2].height).abs() < 1.0, "{now:?}");
    assert!((empty(&h) - 60.0).abs() < 1.0);
    h.drop_at(a + egui::vec2(0.0, -60.0));
    h.run();
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run();
    h.page_shot("sections-pulled-pop-dark");
    // A click folds the last: its title stays, its room stays empty.
    let builds = laid_out(&h.ctx, GRABBED)[2].band;
    h.get_by_label("Builds, 3").click();
    h.run();
    let now = laid_out(&h.ctx, GRABBED);
    assert!(!now[2].open, "{now:?}");
    assert!((now[2].band.top() - builds.top()).abs() < 0.5, "{now:?}");
    assert!(empty(&h) > 100.0);
    egui_pop_test::assert_all_named(&h);
    // The playground's option: off, a click no longer keeps it.
    h.get_by_label("Builds, 3").click();
    h.run();
    h.get_by_role_and_label(Role::CheckBox, "Titles stay when folded")
        .click();
    h.run();
    egui_pop_test::assert_all_named(&h);
    assert!(laid_out(&h.ctx, GRABBED)[2].open);
}

#[test]
fn the_sections_page_scrolls_a_panel_too_short_and_no_other() {
    use egui::Key;
    use egui_pop::core::sections::laid_out;
    use egui_pop_gallery::pages::sections::{PUSHED, SHORT};
    let mut h = harness(options("pop-dark", Density::Comfortable, "sections"));
    h.run();
    let short = laid_out(&h.ctx, SHORT);
    let top = short[0].band.top();
    // Every section at its least, the stack taller than its panel.
    assert!(short.iter().all(|s| s.open && !s.by_hand), "{short:?}");
    assert!(short[2].body.unwrap().bottom() - top > 150.0, "{short:?}");
    // A stack that fits fills its panel exactly.
    let pushed = laid_out(&h.ctx, PUSHED);
    let tall = pushed[2].body.unwrap().bottom() - pushed[0].band.top();
    assert!((tall - 420.0).abs() < 1.0, "{tall}");
    // The focus going to a section out of view scrolls the stack to it.
    h.get_by_label("Outline, 4").focus();
    h.run();
    for _ in 0..2 {
        h.key_press(Key::Tab);
        h.run();
    }
    assert!(h.get_by_label("Timeline, 2").is_focused());
    let scrolled = laid_out(&h.ctx, SHORT);
    assert!(scrolled[0].band.top() < top, "{scrolled:?}");
}

/// Over `at`, a wheel's notches down (negative) or up, in one gesture so
/// that egui does not smooth it over many passes.
fn wheel_sections(h: &mut Harness<'_, Gallery>, at: egui::Pos2, notches: f32) {
    let event = |delta, phase| egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, delta),
        modifiers: egui::Modifiers::NONE,
        phase,
        source: egui::MouseWheelSource::Wheel,
    };
    h.hover_at(at);
    h.run();
    h.event(event(0.0, egui::TouchPhase::Start));
    h.event(event(notches, egui::TouchPhase::Move));
    h.run();
    h.event(event(0.0, egui::TouchPhase::End));
    h.run();
}

#[test]
fn the_sections_page_windows_a_long_section_and_a_list_keeps_its_own_scroll() {
    use egui::accesskit::Role;
    use egui_pop::core::sections::laid_out;
    use egui_pop_gallery::pages::sections::WINDOWED;
    let mut h = harness(options("pop-dark", Density::Comfortable, "sections"));
    h.run();
    let laid = laid_out(&h.ctx, WINDOWED);
    assert_eq!(laid[0].key, "log");
    let window = laid[0].window.clone().unwrap();
    assert!(window.start == 0 && window.len() < 20, "{window:?}");
    // By role and label: 5000 lines, and only those in view are there.
    h.get_by_role_and_label(Role::Button, "Log, 5000");
    assert!(h.query_by_label("Line 1").is_some());
    assert!(h.query_by_label("Line 4000").is_none());
    // Far down: another window of the same size.
    let body = laid[0].body.unwrap().center();
    let top = laid[0].band.top();
    wheel_sections(&mut h, body, -2_000.0);
    let laid = laid_out(&h.ctx, WINDOWED);
    let far = laid[0].window.clone().unwrap();
    assert!(far.start > 1_000 && far.len() < 20, "{far:?}");
    assert!(h.query_by_label("Line 1").is_none());
    assert_eq!(laid[0].band.top(), top);
    // Then past the end: it stops there and the stack does not move.
    wheel_sections(&mut h, body, -20_000.0);
    assert!(h.query_by_label("Line 5000").is_some());
    let end = laid_out(&h.ctx, WINDOWED);
    wheel_sections(&mut h, body, -8.0);
    let after = laid_out(&h.ctx, WINDOWED);
    assert_eq!(after[0].scroll, end[0].scroll);
    assert_eq!(after[0].band.top(), top);
    h.page_shot("sections-scrolled-pop-dark");

    // The list below scrolls itself, in a body with no scroll of ours.
    assert!(h.query_by_label("Folders").is_some());
    assert_eq!(after[1].window, None);
    assert!(h.query_by_label("Folder 40").is_none());
    let list = after[1].body.unwrap().center();
    wheel_sections(&mut h, list, -200.0);
    assert!(h.query_by_label("Folder 40").is_some());
    let after = laid_out(&h.ctx, WINDOWED);
    assert_eq!(after[1].band.top(), end[1].band.top(), "the stack stays");
    assert_eq!(after[1].scroll, 0.0);
}

#[test]
fn the_sections_page_stops_a_wheel_at_a_bodys_end_and_scrolls_a_stack_from_its_band() {
    use egui_pop::core::sections::laid_out;
    use egui_pop_gallery::pages::sections::SHORT;
    let mut h = harness(options("pop-dark", Density::Comfortable, "sections"));
    h.run();
    let start = laid_out(&h.ctx, SHORT);
    let top = start[0].band.top();
    // The first section's rows overflow it: they scroll, to their end, and
    // there it stops, though the stack around it could still go down.
    let body = start[0].body.unwrap().center();
    wheel_sections(&mut h, body, -40.0);
    let end = laid_out(&h.ctx, SHORT);
    assert!(end[0].scroll > 0.0, "{end:?}");
    assert_eq!(end[0].band.top(), top);
    wheel_sections(&mut h, body, -40.0);
    let past = laid_out(&h.ctx, SHORT);
    assert_eq!(past[0].scroll, end[0].scroll);
    assert_eq!(past[0].band.top(), top, "the stack does not move");
    // Over a band, the stack too tall takes the wheel, and the body stays.
    let band = past[0].band.center();
    wheel_sections(&mut h, band, -1.0);
    let moved = laid_out(&h.ctx, SHORT);
    assert!(moved[0].band.top() < top, "{moved:?}");
    assert_eq!(moved[0].scroll, end[0].scroll);
}

#[test]
fn the_progress_page_gives_values_and_ranges_and_still_frames() {
    use egui::accesskit::Role;
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "progress"));
        h.run();
        results.add(h.try_page_shot(format!("progress-{theme}")));
    }
    let mut h = harness(Options {
        reduced_motion: true,
        ..options("pop-dark", Density::Comfortable, "progress")
    });
    h.run();
    results.add(h.try_page_shot("progress-reduced-pop-dark"));
    let node = |h: &Harness<'_, Gallery>, role: Role, label: &str| {
        let n = h.get_by_role_and_label(role, label);
        let a = n.accesskit_node();
        (
            a.numeric_value(),
            a.min_numeric_value(),
            a.max_numeric_value(),
        )
    };
    let p = Role::ProgressIndicator;
    assert_eq!(
        node(&h, p, "Exporting 12 images"),
        (Some(42.0), Some(0.0), Some(100.0))
    );
    assert_eq!(
        node(&h, p, "Importing photos"),
        (Some(340.0), Some(0.0), Some(1204.0))
    );
    // Indeterminate: no value.
    assert_eq!(node(&h, p, "Scanning the library"), (None, None, None));
    assert_eq!(node(&h, p, "Waiting for the GPU"), (None, None, None));
    assert_eq!(
        node(&h, p, "Rendering, a quarter"),
        (Some(25.0), Some(0.0), Some(100.0))
    );
    assert_eq!(
        node(&h, Role::Meter, "GPU memory"),
        (Some(95.0), Some(0.0), Some(100.0))
    );
    // The delayed spinner: nothing before 300 ms.
    let spinner =
        |h: &Harness<'_, Gallery>| h.query_by_role_and_label(p, "Loading thumbnails").is_some();
    h.get_by_label("Load for 2 s").click();
    h.run();
    egui_pop::core::motion::freeze(&h.ctx, 0.25);
    h.run();
    assert!(!spinner(&h));
    egui_pop::core::motion::freeze(&h.ctx, 0.35);
    h.run();
    assert!(spinner(&h));
}

#[test]
fn a_command_the_host_answers_later_keeps_its_button_busy() {
    use egui_pop::core::motion;
    use egui_pop_gallery::pages::progress::CMD_SLOW_EXPORT;
    let mut h = harness(options("pop-dark", Density::Comfortable, "progress"));
    h.run();
    h.get_by_label("Export").click();
    h.run();
    let app = h.state().app.handle().clone();
    assert!(app.running(&CMD_SLOW_EXPORT));
    let button = h.get_by_label("Export");
    assert!(button.accesskit_node().is_disabled());
    assert!(button.accesskit_node().is_busy());
    // After the delay, a spinner in the icon's place.
    motion::freeze(&h.ctx, 0.4);
    h.run();
    h.page_shot("progress-busy-pop-dark");
    h.get_by_label("Refuse them").click();
    h.run();
    assert!(!app.running(&CMD_SLOW_EXPORT));
    assert_eq!(
        app.history().last().unwrap().result,
        Err("the export folder is read-only".to_string())
    );
    assert!(!h.get_by_label("Export").accesskit_node().is_busy());
}

fn layout_by_role(theme: &str) {
    let mut h = harness(options(theme, Density::Comfortable, "roles"));
    h.run();
    h.page_shot(format!("roles-{theme}"));
    assert!(h.query_by_label("Nothing clicked yet.").is_some());
    // Rows and grids: the wide grid keeps headers beside values, the
    // narrow one folds them over their values.
    let mut kinds: Vec<_> = h.query_all_by_label("Kind").map(|n| n.rect()).collect();
    let mut raws: Vec<_> = h
        .query_all_by_label("Raw image")
        .map(|n| n.rect())
        .collect();
    kinds.sort_by(|a, b| a.left().total_cmp(&b.left()));
    raws.sort_by(|a, b| a.left().total_cmp(&b.left()));
    assert_eq!((kinds.len(), raws.len()), (2, 2));
    assert!(raws[0].left() > kinds[0].right(), "wide: beside");
    assert!(raws[1].top() >= kinds[1].bottom(), "narrow: folded");
    // Below the rows and grids: brought into view first.
    h.get_by_label("danger").scroll_to_me();
    h.run();
    h.get_by_label("danger").click();
    h.run();
    assert!(h.query_by_label("Last clicked: danger").is_some());
}

#[test]
fn the_layout_by_role_page_shows_roles_spacing_and_tones() {
    layout_by_role("pop-dark");
}

#[test]
fn the_layout_by_role_page_in_the_light_theme() {
    layout_by_role("pop-light");
}

#[test]
fn the_notices_page_shows_the_bell_and_the_panel() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "notices"));
    h.run();
    h.page_shot("notices-pop-dark");
    // The bell, as a button; the preview leaves the notices unseen.
    assert!(
        h.query_all_by_role(Role::Button)
            .filter_map(|n| n.accesskit_node().label())
            .any(|l| l.starts_with("Notices")),
        "the bell"
    );
    // Every severity and origin, newest first; the resolved condition
    // last, with its symbol.
    for headline in [
        "The backup could not reach cloudy",
        "3 files were skipped",
        "Backup of 2,431 photos finished",
        "Catalogue re-indexed",
        "cloudy is offline",
    ] {
        h.get_by_label(headline);
    }
    assert!(h.query_by_label("Resolved").is_some());
    let y = |label: &str| h.get_by_label(label).rect().min.y;
    assert!(y("The backup could not reach cloudy") < y("Catalogue re-indexed"));
    assert!(y("Catalogue re-indexed") < y("cloudy is offline"));
}

/// The drag ghosts, from the kit: a photo's thumbnail alone, a stack
/// of several with their count, objects by their icon and name, each
/// with the verdict of the target it would hover.
#[test]
fn the_drag_ghosts_page_shows_photos_and_objects_with_their_verdicts() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "drag-ghosts"));
    h.run();
    h.get_by_label("Photos");
    h.get_by_label("Objects");
    h.page_shot("drag-ghosts-pop-dark");
}

#[test]
fn the_notes_page_shows_every_severity_wrapped_and_copyable() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "notes"));
    h.run();
    h.page_shot("notes-pop-dark");
    use egui::accesskit::Role;
    // An error and a warning are alerts, a success and information
    // statuses; each holds its symbol named by its severity.
    assert_eq!(h.query_all_by_role(Role::Alert).count(), 2);
    for word in ["Error", "Warning"] {
        assert!(
            h.query_all_by_role(Role::Alert)
                .any(|a| a.query_by_label(word).is_some()),
            "{word}"
        );
    }
    // The error's Copy button copies its whole text.
    h.query_all_by_role_and_label(Role::Button, "Copy")
        .next()
        .unwrap()
        .click();
    h.step();
    let copied = h
        .output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .unwrap();
    assert!(copied.starts_with("cloudy was not added"), "{copied}");
    assert!(copied.contains("No route to host"), "{copied}");
    h.run();
    h.get_by_label("Try again").click();
    h.run();
    assert!(h.query_by_label("Tried again 1 times.").is_some());
}

#[test]
fn skeletons_are_busy_until_the_content_loads_and_empty_states_act() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "placeholders"));
    h.run();
    h.page_shot("placeholders-pop-dark");
    let queue = h.get_by_label("Loading the queue");
    assert!(queue.accesskit_node().is_busy());
    h.get_by_label("Import images").click();
    h.run();
    h.get_by_label("Retry").click();
    h.run();
    assert!(
        h.query_by_label_contains("import 1 times, retry 1 times")
            .is_some()
    );
    h.get_by_label("Loaded").click();
    h.run();
    assert!(h.query_by_label("Loading the queue").is_none());
    assert!(h.query_by_label("IMG_0001.raw").is_some());
}

#[test]
fn late_values_keep_their_room_and_a_failed_one_retries() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "placeholders"));
    h.run();
    let cell = |h: &Harness<'_, Gallery>, name: &str| {
        let node = h.get_by_role_and_label(egui::accesskit::Role::Status, name);
        let width = node.rect().width().round();
        let a = node.accesskit_node();
        (width, a.is_busy(), a.value())
    };
    let photos = cell(&h, "Photos");
    let free = cell(&h, "Free space");
    let size = cell(&h, "Folder size");
    let backup = cell(&h, "Backup disk");
    // Pending, fresh and refreshing take the same room.
    assert_eq!(photos.0, free.0);
    assert_eq!(free.0, size.0);
    assert!(photos.1 && size.1 && !free.1);
    assert_eq!(free.2.as_deref(), Some("412.7 GB"));
    assert_eq!(backup.2.as_deref(), Some("Not mounted"));
    // Below the fold: brought into view first.
    h.get_by_label("Retry Backup disk").scroll_to_me();
    h.run();
    h.get_by_label("Retry Backup disk").click();
    h.run();
    assert!(h.query_by_label("Late values retried 1 times.").is_some());
}

#[test]
fn the_motion_page_shows_the_busy_indicator_after_its_delay_for_its_minimum() {
    use egui_pop::core::motion;
    let mut h = harness(options("pop-dark", Density::Comfortable, "motion"));
    h.run();
    let at = |h: &mut Harness<'_, Gallery>, seconds: f64| {
        motion::freeze(&h.ctx, seconds);
        h.run();
    };
    assert!(h.query_by_label_contains("a given clock").is_some());
    h.get_by_label("Work for 1 s").click();
    h.run();
    at(&mut h, 0.2);
    assert!(
        h.query_by_label_contains("Busy indicator: hidden")
            .is_some()
    );
    at(&mut h, 0.35);
    assert!(h.query_by_label_contains("Busy indicator: shown").is_some());
    // The work ended at 1 s; shown since 0.35 s, the minimum is met.
    at(&mut h, 1.2);
    assert!(
        h.query_by_label_contains("Busy indicator: hidden")
            .is_some()
    );
    // Short work never shows it.
    h.get_by_label("Work for 0.2 s").click();
    h.run();
    for t in [1.3, 1.45, 2.0] {
        at(&mut h, t);
        assert!(
            h.query_by_label_contains("(shown 1 times)").is_some(),
            "{t}"
        );
    }
}

#[test]
fn the_jobs_page_folds_a_pretend_hosts_jobs() {
    use egui_pop::api::jobs::JOBS;
    use egui_pop::model::jobs::JobState;
    let mut h = harness(options("pop-dark", Density::Comfortable, "jobs"));
    h.run();
    h.get_by_label("Start the demo jobs").click();
    h.run();
    for _ in 0..2 {
        h.get_by_label("Advance one step").click();
        h.run();
    }
    // The application estimates the scan while it cannot.
    h.get_by_label("Estimate the scan (a hook on jobs.estimate)")
        .click();
    h.run();
    h.get_by_label("Advance one step").click();
    h.run();
    let app = h.state().app.handle().clone();
    let jobs = app.service(&JOBS).unwrap();
    let fraction = |id: &str| jobs.job(id).unwrap().fraction;
    // 3 of 12 exported.
    assert_eq!(fraction("gallery-export"), Some(0.25));
    // Decode done (1), a quarter of process (3 x 0.25), of 5.
    assert!((fraction("gallery-render").unwrap() - 0.35).abs() < 1e-9);
    // The scan does not know its size yet: 90 folders of about 500.
    assert!((fraction("gallery-scan").unwrap() - 90.0 / 500.0).abs() < 1e-9);
    // The first folder 3 of 4, two more to come.
    assert_eq!(fraction("gallery-import"), Some(0.25));
    assert_eq!(jobs.job("gallery-upload").unwrap().state, JobState::Failed);
    assert!(h.query_by_label_contains("connection reset").is_some());
    // The jobs centre's buttons, named with their job.
    h.get_by_label("Cancel: Export 12 images").click_accesskit();
    h.run();
    assert_eq!(
        jobs.job("gallery-export").unwrap().state,
        JobState::Cancelled
    );
    h.get_by_label("Retry: Upload to the server")
        .click_accesskit();
    h.run();
    let upload = jobs.job("gallery-upload").unwrap();
    assert_eq!((upload.state, upload.attempts), (JobState::Running, 2));
    // Once the scan knows its total, the model's own estimate is back.
    h.get_by_label("Advance one step").click();
    h.run();
    assert_eq!(fraction("gallery-scan"), Some(0.2));
}

#[test]
fn the_jobs_centre_shows_an_applications_row_source_filtered() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "jobs"));
    h.run();
    h.get_by_label("Start the demo jobs").click();
    h.run();
    h.get_by_label("Add a row source").click_accesskit();
    h.run();
    assert_eq!(
        h.get_by_label("Filter the jobs").accesskit_node().role(),
        Role::Toolbar
    );
    assert_eq!(
        h.get_by_label("Sync with the NAS, waiting")
            .accesskit_node()
            .role(),
        Role::ListItem
    );
    // egui-pop's own jobs hidden: the source's rows alone.
    h.get_by_label("Show Jobs").click_accesskit();
    h.run();
    assert!(h.query_by_label("Export 12 images").is_none());
    h.body_shot("jobs-sources-pop-dark");
    h.get_by_label("Show Jobs").click_accesskit();
    h.run();
    // A row's action runs its command with its arguments.
    h.get_by_label("Retry: Sync with the NAS").click_accesskit();
    h.run();
    let app = h.state().app.handle().clone();
    assert!(
        app.context()
            .get("galleryDialogSent")
            .contains("wake the NAS")
    );
    // Failed only: the failed row and the failed upload once it failed.
    h.get_by_label("Show: Failed").click_accesskit();
    h.run();
    assert!(
        h.query_by_label("Thumbnails of 12 photos, failed")
            .is_some()
    );
    assert!(h.query_by_label("Sync with the NAS, waiting").is_none());
    h.get_by_label("Show: All").click_accesskit();
    h.run();
    // The source dropped: its rows and the filter bar go.
    h.get_by_label("Drop the row source").click_accesskit();
    h.run();
    assert!(h.query_by_label("Filter the jobs").is_none());
    assert!(h.query_by_label("Sync with the NAS, waiting").is_none());
}

#[test]
fn the_jobs_centre_drawn_narrow_folds_each_rows_actions_into_a_menu() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "jobs"));
    h.run();
    h.get_by_label("Start the demo jobs").click();
    h.run();
    h.get_by_label("Add a row source").click_accesskit();
    h.get_by_label("Narrow, as a side navigator")
        .click_accesskit();
    h.run();
    // Each row's actions behind its menu, still reachable by name.
    assert!(h.query_by_label("Retry: Sync with the NAS").is_none());
    h.get_by_label("Actions: Sync with the NAS")
        .click_accesskit();
    h.run();
    assert!(h.query_by_label("Retry: Sync with the NAS").is_some());
    h.key_press(egui::Key::Escape);
    h.run();
    h.body_shot("jobs-narrow-pop-dark");
}

#[test]
fn the_jobs_table_selects_a_row_and_folds_repeated_runs() {
    use egui_pop::api::jobs::{JOBS, JobRef};
    let mut h = harness(options("pop-dark", Density::Comfortable, "jobs"));
    h.run();
    h.get_by_label("Start the demo jobs").click();
    h.run();
    h.get_by_label("Add a row source").click_accesskit();
    h.get_by_label("As the Jobs panel's table")
        .click_accesskit();
    h.run();
    // The source's rows alone, all in view.
    h.get_by_label("Show Jobs").click_accesskit();
    h.run();
    // The backups done are one row with their count, the failed one apart.
    assert_eq!(h.query_all_by_label("Back up the library, done").count(), 1);
    assert!(h.query_by_label("Back up the library, failed").is_some());
    assert!(
        h.query_by_label("Show the 3 runs of Back up the library")
            .is_some()
    );
    // A click on a row's text selects it.
    // (its title's label: its progress bar is named the same)
    h.get_all_by_label("Copy to the laptop")
        .find(|n| n.accesskit_node().role() == egui::accesskit::Role::Label)
        .unwrap()
        .click();
    h.run();
    let app = h.state().app.handle().clone();
    let jobs = app.service(&JOBS).unwrap();
    assert_eq!(
        jobs.selected(),
        Some(JobRef::new("gallery.network", "laptop"))
    );
    h.body_shot("jobs-table-pop-dark");
    h.get_by_label("Narrow, as a side navigator")
        .click_accesskit();
    h.run();
    // Narrow: the actions in one menu, When and the others folded.
    assert!(h.query_by_label("Actions: Sync with the NAS").is_some());
    assert!(h.query_by_label("When, sorted descending").is_none());
    h.body_shot("jobs-table-narrow-pop-dark");
}

#[test]
fn the_jobs_centre_opens_a_jobs_log_console_in_the_page_and_the_popover() {
    use egui::accesskit::Role;
    use egui_pop::api::jobs::JOBS;
    let mut h = harness(options("pop-dark", Density::Comfortable, "jobs"));
    h.run();
    h.get_by_label("Start the demo jobs").click();
    h.run();
    for _ in 0..3 {
        h.get_by_label("Advance one step").click();
        h.run();
    }
    let app = h.state().app.handle().clone();
    let jobs = app.service(&JOBS).unwrap();
    // The chevron opens the export's console: a terminal over its log.
    h.get_by_label("Show the log of Export 12 images")
        .click_accesskit();
    h.run();
    assert!(jobs.expanded("gallery-export"));
    let console = h.get_by_label("Log of Export 12 images");
    assert_eq!(console.accesskit_node().role(), Role::Terminal);
    h.body_shot("jobs-pop-dark");
    // The status bar's item opens the same list; the console is open
    // there too, its state remembered per job.
    h.get_by_label_contains("Jobs: ").click();
    h.run();
    assert_eq!(
        h.query_all_by_label("Hide the log of Export 12 images")
            .count(),
        2
    );
    h.body_shot("jobs-popover-pop-dark");
    // Closed from the popover, closed everywhere.
    h.query_all_by_label("Hide the log of Export 12 images")
        .last()
        .unwrap()
        .click_accesskit();
    h.run();
    assert!(!jobs.expanded("gallery-export"));
    // A toast carries the export's progress and stays while it runs.
    h.get_by_label("Show the export as a toast")
        .click_accesskit();
    h.run();
    // On screen and in the live region screen readers hear.
    assert!(h.query_all_by_label("Exporting 12 images").count() >= 1);
    let toasts = app.service(&egui_pop::api::toasts::TOASTS).unwrap();
    assert_eq!(toasts.shown().len(), 1);
    assert_eq!(
        toasts.shown()[0].toast.job.as_deref(),
        Some("gallery-export")
    );
    // Its bar is the export's, named after the job, beside the centre's.
    assert!(
        h.query_all_by_role_and_label(Role::ProgressIndicator, "Export 12 images")
            .count()
            >= 2
    );
}

#[test]
fn the_terminal_page_shows_a_log_and_routes_keys_through_hooks_and_the_keymap() {
    use egui::{Key, Modifiers};
    use egui_pop::editors::terminal::steps::CMD_READ;
    use egui_pop::model::commands::Origin;
    let mut h = harness(options("pop-dark", Density::Comfortable, "terminal"));
    h.run();
    h.remove_cursor();
    h.run();
    h.page_shot("terminal-pop-dark");
    let read = |h: &mut Harness<'_, Gallery>, id: &str| {
        h.state_mut()
            .app
            .run(
                &CMD_READ,
                serde_json::json!({ "terminal": id }),
                Origin::Agent("test".into()),
            )
            .now()
            .expect("answered now")
            .expect("read")
    };
    let log = read(&mut h, "gallery.build-log");
    assert!(
        log["text"].as_str().unwrap().contains("Compiling exposure"),
        "{log}"
    );
    assert_eq!(log["writable"], false);
    // A redirect on terminal.input upper-cases the demo program's input.
    h.get_by_label("Upper-case the input (a redirect on terminal.input)")
        .click();
    h.run();
    h.get_by_label("Echo").click();
    h.run();
    h.event(egui::Event::Text("hi".into()));
    h.key_press(Key::Enter);
    h.run();
    let t = last_step(&h, "terminal.input").expect("ran");
    assert!(!t.redirected_by.is_empty(), "{t:?}");
    let echo = read(&mut h, "gallery.echo");
    assert!(
        echo["text"].as_str().unwrap().contains("you said: HI"),
        "{echo}"
    );
    // Ctrl+Shift chords stay the keymap's: terminal.clear, on the
    // terminal surface.
    h.key_press_modifiers(Modifiers::CTRL | Modifiers::SHIFT, Key::K);
    h.run();
    let k = h.state().app.handle().key_traces();
    let last = k.last().expect("a trace");
    assert_eq!(last.scope.as_deref(), Some("surface:terminal"), "{last:?}");
    assert_eq!(read(&mut h, "gallery.echo")["text"], "");
}

#[test]
fn the_library_page_culls_filters_and_compares() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "library"));
    h.run();
    assert_eq!(
        h.query_all_by_label(&library_cell(0)).count(),
        2,
        "in the grid and the filmstrip"
    );
    assert!(
        h.query_all_by_label("DSC_09999").next().is_none(),
        "virtualised"
    );
    // A click, then a rating key: the step runs for that image.
    h.query_all_by_label("DSC_00001").next().unwrap().click();
    h.run();
    h.key_press(egui::Key::Num4);
    h.run();
    let t = last_step(&h, "library.rate").expect("ran");
    assert_eq!(t.args["rating"], serde_json::json!(4));
    assert_eq!(t.args["keys"], serde_json::json!([1]));
    // A criterion typed in the search field, then a chip.
    h.get_by_role_and_label(Role::TextInput, "Search images")
        .click();
    h.run();
    h.event(egui::Event::Text("rating>=5".into()));
    h.run();
    let t = last_step(&h, "library.filter").expect("ran");
    assert_eq!(t.args["filter"]["min_rating"], serde_json::json!(5));
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.query_by_label("Rating ≥ 5").is_some());
    h.get_by_label("Remove Rating ≥ 5").click();
    h.run();
    assert_eq!(
        last_step(&h, "library.filter").unwrap().args["filter"],
        serde_json::json!({})
    );
    h.remove_cursor();
    h.run();
    h.page_shot("library-pop-dark");
    // The comparison: the first three images, one marked the best.
    h.get_by_label("Compare").click();
    h.run();
    h.query_all_by_label("Best of the comparison")
        .next()
        .unwrap()
        .click();
    h.run();
    h.remove_cursor();
    h.run();
    h.page_shot("library-compare-pop-dark");
}

/// The comparison's panes, in their order: the list items inside the
/// surface.
fn compare_panes(h: &Harness<'_, Gallery>) -> Vec<(String, egui::Rect)> {
    use egui::accesskit::Role;
    let surface = h.get_by_role_and_label(Role::List, "Compare").rect();
    let mut panes: Vec<(String, egui::Rect)> = h
        .query_all_by_role(Role::ListItem)
        .filter(|n| surface.contains_rect(n.rect()))
        .map(|n| (n.accesskit_node().label().unwrap_or_default(), n.rect()))
        .collect();
    panes.sort_by(|a, b| {
        (a.1.top(), a.1.left())
            .partial_cmp(&(b.1.top(), b.1.left()))
            .unwrap()
    });
    panes
}

fn pane_names(h: &Harness<'_, Gallery>) -> Vec<String> {
    compare_panes(h).into_iter().map(|p| p.0).collect()
}

#[test]
fn the_library_page_compares_one_to_many_images_dragged_in_and_out() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "library"));
    h.run();
    h.get_by_label("Compare").click();
    h.run();
    assert_eq!(pane_names(&h), ["DSC_00000", "DSC_00001", "DSC_00002"]);
    // One image is a loupe, filling the surface; more tile in a grid.
    let surface = h
        .get_by_role_and_label(egui::accesskit::Role::List, "Compare")
        .rect();
    for (n, cols, rows, shot) in [
        (1, 1, 1, "library-compare-1-pop-dark"),
        (2, 2, 1, "library-compare-2-pop-dark"),
        (4, 2, 2, "library-compare-4-pop-dark"),
        (6, 3, 2, "library-compare-6-pop-dark"),
    ] {
        let label = if n == 1 {
            "1 image".to_string()
        } else {
            format!("{n} images")
        };
        h.get_by_label(&label).click();
        h.run();
        let panes = compare_panes(&h);
        assert_eq!(panes.len(), n, "{label}");
        let tops: std::collections::BTreeSet<i32> =
            panes.iter().map(|p| p.1.top() as i32).collect();
        let lefts: std::collections::BTreeSet<i32> =
            panes.iter().map(|p| p.1.left() as i32).collect();
        assert_eq!((lefts.len(), tops.len()), (cols, rows), "{label}");
        if n == 1 {
            let r = panes[0].1;
            assert!(
                r.width() > surface.width() * 0.95 && r.height() > surface.height() * 0.95,
                "the loupe fills the surface: {r:?} in {surface:?}"
            );
        }
        h.remove_cursor();
        h.run();
        h.page_shot(shot);
    }
    // Four again: a click makes a pane active, the arrows move it.
    h.get_by_label("4 images").click();
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::ListItem, "DSC_00001")
        .click();
    h.run();
    assert!(h.query_by_label("compare.active: DSC_00001").is_some());
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert!(h.query_by_label("compare.active: DSC_00002").is_some());
    // Delete takes the active pane out; the page edits its list.
    h.key_press(egui::Key::Delete);
    h.run();
    assert!(h.query_by_label("compare.remove: DSC_00002").is_some());
    assert_eq!(pane_names(&h), ["DSC_00000", "DSC_00001", "DSC_00003"]);
    // Its close button too.
    h.get_by_label("Remove DSC_00000 from the comparison")
        .click_accesskit();
    h.run();
    assert_eq!(pane_names(&h), ["DSC_00001", "DSC_00003"]);
    // An image of the filmstrip dragged onto the first pane's left half
    // goes in first.
    let strip = h
        .query_all_by_label("DSC_00005")
        .map(|n| n.rect())
        .max_by(|a, b| a.top().total_cmp(&b.top()))
        .expect("in the filmstrip");
    let first = compare_panes(&h)[0].1;
    let to = egui::pos2(first.left() + first.width() * 0.2, first.center().y);
    drag_by(
        &mut h,
        strip.center(),
        to - strip.center(),
        egui::Modifiers::NONE,
    );
    h.run();
    assert!(h.query_by_label("compare.add: 1 at 0").is_some());
    assert_eq!(pane_names(&h), ["DSC_00005", "DSC_00001", "DSC_00003"]);
    // A pane carried out by its name and let go over nothing goes out.
    let handle = h.get_by_label("Move DSC_00001").rect();
    let away = egui::pos2(handle.center().x, surface.top() - 40.0);
    drag_by(
        &mut h,
        handle.center(),
        away - handle.center(),
        egui::Modifiers::NONE,
    );
    h.run();
    assert!(h.query_by_label("compare.remove: DSC_00001").is_some());
    assert_eq!(pane_names(&h), ["DSC_00005", "DSC_00003"]);
    // Carried onto the surface, after the last pane: moved.
    let handle = h.get_by_label("Move DSC_00005").rect();
    let last = compare_panes(&h)[1].1;
    let to = egui::pos2(last.right() - 10.0, last.center().y);
    drag_by(
        &mut h,
        handle.center(),
        to - handle.center(),
        egui::Modifiers::NONE,
    );
    h.run();
    assert!(h.query_by_label("compare.move: DSC_00005 to 1").is_some());
    assert_eq!(pane_names(&h), ["DSC_00003", "DSC_00005"]);
}

#[test]
fn a_kit_restyles_the_library() {
    // Data only: square cells with a bar under the selected one, square
    // pills and badges with an outline, mark toggles and the search field
    // square.
    let mut themes = egui_pop::tokens::Themes::default();
    themes
        .add_text(
            "kit-library",
            r#"
            $extends: "pop-dark"
            thumb-cell:
              indicator-side: {$type: "string", $value: "bottom"}
              rest:
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
              selected:
                fill: {$type: "color", $value: "{surface.raised}"}
                border-width: {$type: "dimension", $value: {value: 0, unit: "px"}}
                indicator-color: {$type: "color", $value: "{accent.default}"}
                indicator-size: {$type: "dimension", $value: {value: 4, unit: "px"}}
            pill:
              shape: {$type: "string", $value: "box"}
              rest:
                fill: {$type: "color", $value: "{surface.canvas}", $extensions: {org.egui-pop.alpha: 0.6}}
                border-color: {$type: "color", $value: "{border.strong}"}
                border-width: {$type: "dimension", $value: {value: 1, unit: "px"}}
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
            # Based on `pill`: its fill and outline follow; only its own
            # corners are given again.
            thumb-overlay-badge:
              rest:
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
            mark-toggle:
              rest:
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
              selected:
                border-color: {$type: "color", $value: "{accent.default}"}
            # The rating's stars in the accent, outlines thicker; a shown
            # rating's stars follow (based on `rating-star`).
            rating-star:
              rest:
                border-width: {$type: "dimension", $value: {value: 1.5, unit: "px"}}
              selected:
                fill: {$type: "color", $value: "{accent.default}"}
                border-color: {$type: "color", $value: "{accent.default}"}
            search-field:
              rest:
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
                border-color: {$type: "color", $value: "{accent.default}"}
            "#,
        )
        .expect("the test theme reads");
    let mut h = harness(options("pop-dark", Density::Comfortable, "library"));
    h.run();
    let tokens = Tokens::new(themes.resolve(&egui_pop::tokens::ThemeSpec::new("kit-library")));
    assert!(tokens.resolved().problems().is_empty());
    egui_pop::core::theme::install_tokens(&h.ctx, tokens);
    let kit = egui_pop::core::kit::Kit::of(&h.ctx);
    assert_eq!(kit.pill.shape, "box");
    assert!(kit.problems.is_empty(), "{:?}", kit.problems);
    h.query_all_by_label("DSC_00001").next().unwrap().click();
    h.run();
    h.remove_cursor();
    h.run();
    h.page_shot("library-kit");
}

/// A library page cell's accessible name: the image's name, then its
/// badges (the page badges RAW every 7th image and HDR every 23rd).
fn library_cell(i: usize) -> String {
    let mut name = format!("DSC_{i:05}");
    if i.is_multiple_of(7) {
        name.push_str(" · RAW");
    }
    if i.is_multiple_of(23) {
        name.push_str(" · HDR");
    }
    name
}

/// How many cells the library grid's first row holds: the cells level
/// with the first image's (the filmstrip lies below).
fn library_first_row(h: &Harness<'static, Gallery>) -> usize {
    let top = h
        .query_all_by_label(&library_cell(0))
        .next()
        .unwrap()
        .rect()
        .top();
    (0..64)
        .filter(|i| {
            h.query_all_by_label(&library_cell(*i))
                .next()
                .is_some_and(|n| (n.rect().top() - top).abs() < 1.0)
        })
        .count()
}

#[test]
fn the_library_grid_keeps_its_count_per_row_or_its_size_on_a_resize() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "library"));
    h.run();
    // Per row (the default): the count holds, the thumbnails grow.
    // (Half: a narrow panel holds fewer than five of the smallest.)
    h.get_by_label("Half").click();
    h.run();
    let half = library_first_row(&h);
    h.remove_cursor();
    h.run();
    h.page_shot("library-per-row-half-pop-dark");
    h.get_by_label("Full").click();
    h.run();
    assert_eq!(library_first_row(&h), half, "per row: the count is kept");
    // Fixed size: the size holds, a wider panel gains columns.
    h.get_by_label("Fixed size").click();
    h.run();
    h.get_by_label("Narrow").click();
    h.run();
    let narrow = library_first_row(&h);
    h.remove_cursor();
    h.run();
    h.page_shot("library-fixed-size-narrow-pop-dark");
    h.get_by_label("Full").click();
    h.run();
    let full = library_first_row(&h);
    assert!(
        full > narrow,
        "fixed size: a wider panel shows more columns ({narrow} then {full})"
    );
    h.remove_cursor();
    h.run();
    h.page_shot("library-fixed-size-full-pop-dark");
}

#[test]
fn a_cell_s_stars_preview_a_lower_rating_over_the_current_one() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "library"));
    h.run();
    // Four stars on the second image (a click, then 4).
    h.query_all_by_label("DSC_00001").next().unwrap().click();
    h.run();
    h.key_press(egui::Key::Num4);
    h.run();
    let cell = h.query_all_by_label("DSC_00001").next().unwrap().rect();
    let star = |h: &Harness<'static, Gallery>, name: &str| {
        h.query_all_by_label(name)
            .map(|n| n.rect())
            .find(|r| cell.contains_rect(*r))
            .unwrap_or_else(|| panic!("{name} on the cell"))
    };
    // Its fourth star clears it; its first previews one star, the three
    // others of the current rating staying as ghosts.
    let _ = star(&h, "Clear rating");
    let first = star(&h, "Set 1 of 5");
    h.hover_at(first.center());
    h.run();
    h.page_shot("library-rating-preview-pop-dark");
}

#[test]
fn the_theme_editor_page_edits_a_token_measures_it_and_undoes() {
    use egui_pop::api::theme_editor::{
        CMD_THEME_READ, CMD_THEME_SET, CMD_THEME_UNDO, THEME_EDITOR,
    };
    use egui_pop::model::commands::Origin;
    let agent = || Origin::Agent("test".into());
    let mut results = egui_kittest::SnapshotResults::new();
    for (theme, token) in [("pop-dark", "accent.default"), ("pop-light", "blue.9")] {
        let mut h = harness(options(theme, Density::Comfortable, "theme-editor"));
        h.run();
        let editor = h.state().app.handle().service(&THEME_EDITOR).unwrap();
        editor.select(token);
        h.run();
        egui_pop_test::assert_all_named(&h);
        assert!(h.query_by_label(&format!("Value of {token}")).is_some());
        assert!(h.query_by_label(&format!("Hex of {token}")).is_some());
        // The preview pane draws the gallery's sampler.
        assert!(h.query_by_label("Selected row").is_some());
        if token == "blue.9" {
            assert!(h.query_by_label("Generate blue").is_some());
        }
        results.add(h.try_page_shot(format!("theme-editor-{theme}")));
    }
    // The fonts tab.
    let mut h = harness(options("pop-dark", Density::Comfortable, "theme-editor"));
    h.run();
    h.get_by_label("Fonts").click();
    h.run();
    egui_pop_test::assert_all_named(&h);
    assert!(h.query_by_label("Apply the fonts").is_some());
    results.add(h.try_page_shot("theme-editor-fonts-pop-dark"));

    let mut h = harness(options("pop-dark", Density::Comfortable, "theme-editor"));
    h.run();
    // Accent fills as dark as the label on them: refused by the pairs.
    let on_accent = Tokens::of(&h.ctx)
        .resolved()
        .color("text.on-accent")
        .unwrap();
    let out = h
        .state_mut()
        .app
        .run(
            &CMD_THEME_SET,
            serde_json::json!({ "path": "accent.default", "value": on_accent.to_hex() }),
            agent(),
        )
        .now()
        .unwrap()
        .unwrap();
    assert_eq!(out["changed"], true);
    h.run();
    let read = |h: &mut Harness<'_, Gallery>| {
        h.state_mut()
            .app
            .run(&CMD_THEME_READ, serde_json::json!({}), agent())
            .now()
            .unwrap()
            .unwrap()
    };
    let failing = read(&mut h)["failing"].to_string();
    assert!(
        failing.contains("text.on-accent on accent.default"),
        "{failing}"
    );
    assert_eq!(
        Tokens::of(&h.ctx).color("accent.default"),
        Some(egui_pop::theme::color32(on_accent))
    );
    let _ = h
        .state_mut()
        .app
        .run(&CMD_THEME_UNDO, serde_json::json!({}), agent());
    h.run();
    assert!(read(&mut h)["failing"].as_array().unwrap().is_empty());
    assert!(h.state().app.handle().theme().spec().overrides.is_empty());
}

#[test]
fn the_tips_page_dismisses_a_tip_and_remembers_it_in_the_settings() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "tips"));
    h.run();
    egui_pop_test::assert_all_named(&h);
    assert!(h.query_by_label("Go through the pages").is_some());
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("tips-pop-dark"));
    h.get_by_label("Don't show again").click();
    h.run();
    assert!(h.query_by_label("Go through the pages").is_none());
    let store = h.state().app.handle().store();
    let dismissed = egui_pop::core::lock(&store)
        .get("settings/tips.dismissed")
        .and_then(|e| e.value.as_text().map(str::to_string));
    assert_eq!(dismissed.as_deref(), Some("gallery.next-page"));
    h.get_by_label("Show every tip again").click();
    h.run();
    h.run();
    assert!(h.query_by_label("Go through the pages").is_some());
}

#[test]
fn the_gallerys_tips_pass_the_lint_and_one_points_at_its_button() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "tips"));
    h.run();
    // The page draws the button its pointing tip names.
    egui_pop_test::assert_tips_clean(&h.state().app, &[]);
    let tips = h
        .state()
        .app
        .handle()
        .service(&egui_pop::api::tips::TIPS)
        .unwrap();
    assert_eq!(
        tips.current().map(|t| t.id).as_deref(),
        Some("gallery.import-here")
    );
    assert!(h.query_by_label("Did you know?").is_some());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(tips.current().is_none());
}

#[test]
fn help_says_about_the_gallery_and_links_to_the_repository_and_the_docs() {
    use egui_pop::api::about::{ABOUT, CMD_ABOUT, CMD_ABOUT_READ};
    use egui_pop::api::app::MENU_HELP;
    use egui_pop::model::menus::Item;
    use egui_pop_gallery::pages::about::{CMD_DOCS, CMD_GITHUB, COMMIT, version};
    let mut h = harness(options("pop-dark", Density::Comfortable, "about"));
    // The gallery's version is the egui-pop it shows, with the commit
    // when known.
    let shown = h
        .state()
        .app
        .handle()
        .service(&ABOUT)
        .unwrap()
        .info()
        .version;
    assert_eq!(shown, version());
    assert!(shown.starts_with(egui_pop::VERSION), "{shown}");
    assert!(shown.ends_with(&format!("({COMMIT})")) || COMMIT.is_empty());
    // The snapshots leave the commit out: it moves with every commit.
    h.state()
        .app
        .handle()
        .service(&ABOUT)
        .unwrap()
        .update(|info| info.version = egui_pop::VERSION.into());
    h.run();
    egui_pop_test::assert_all_named(&h);
    // The Help menu: the links, then About.
    let help: Vec<_> = h
        .state()
        .app
        .handle()
        .menu(&MENU_HELP)
        .into_iter()
        .filter_map(|i| match i.item {
            Item::Command { id, .. } => Some(id),
            _ => None,
        })
        .collect();
    for id in [&CMD_GITHUB, &CMD_DOCS, &CMD_ABOUT] {
        assert!(help.contains(id), "{id} not in Help: {help:?}");
    }
    let handle = h.state().app.handle().clone();
    let about = handle.command(&CMD_ABOUT).unwrap();
    assert_eq!(handle.command_menu_title(&about), "About egui-pop gallery");
    assert!(h.query_by_label("Source code").is_some());
    assert!(h.query_by_label("MIT OR Apache-2.0").is_some());
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("about-pop-dark"));
    // The dialog.
    h.get_by_label("Open the About dialog").click();
    for _ in 0..4 {
        let _ = h.run_ok();
    }
    assert!(egui_pop::core::overlay::modal_open(&h.ctx));
    assert!(h.query_by_label("About egui-pop gallery").is_some());
    egui_pop_test::assert_all_named(&h);
    results.add(h.try_page_shot("about-dialog-pop-dark"));
    // Agents read the same; the version info names the renderer.
    let read = h
        .state_mut()
        .app
        .run(
            &CMD_ABOUT_READ,
            serde_json::Value::Null,
            egui_pop::model::commands::Origin::User,
        )
        .now()
        .unwrap()
        .unwrap();
    assert_eq!(read["name"], "egui-pop gallery");
    assert_eq!(
        read["links"]["repository"],
        "https://github.com/quazardous/egui-pop"
    );
    assert!(
        read["renderer"]
            .as_str()
            .is_some_and(|r| r.starts_with("wgpu: "))
    );
    // Copied through the clipboard, then the button says so.
    h.query_all_by_label("Copy version info")
        .last()
        .unwrap()
        .click();
    h.run();
    assert!(h.query_by_label("Copied.").is_some());
    let copied = egui_pop::api::clipboard::with_owner(&handle, |c| {
        c.get(&egui_pop::model::clipboard::Slot::User)
    })
    .flatten()
    .expect("the version info is in the clipboard");
    assert!(copied.payload.as_str().unwrap().starts_with(&format!(
        "egui-pop gallery {}\negui-pop ",
        egui_pop::VERSION
    )));
}

#[test]
fn a_kit_redraws_the_workbench_tabs_from_the_theme_alone() {
    // A kit folder that only changes the tab component's data and shape:
    // no code, the `underline` handler egui-pop ships.
    let kit = egui_pop::tokens::kit!("../../../../examples/kits/underline-tabs");
    assert!(egui_pop::tokens::kit::check(&kit).is_empty());
    let mut themes = egui_pop::tokens::Themes::default();
    themes.add_kit(&kit);
    let mut h = harness(options("pop-dark", Density::Comfortable, "workbench"));
    h.run();
    h.get_by_label("Open the demonstration panels").click();
    h.run();
    let tokens = Tokens::new(themes.resolve(&egui_pop::tokens::ThemeSpec::new("underline-tabs")));
    egui_pop::core::theme::install_tokens(&h.ctx, tokens);
    let kit = egui_pop::core::kit::Kit::of(&h.ctx);
    assert_eq!(kit.tab.shape, "underline");
    assert!(kit.problems.is_empty(), "{:?}", kit.problems);
    h.run();
    h.run();
    h.body_shot("workbench-kit-underline");
}

#[test]
fn a_kit_restyles_the_rows_of_a_table() {
    // Data only: rounded rows with a bar on the selected one, no stripes,
    // and headers drawn as a line by the `plain` handler.
    use egui::accesskit::Role;
    let mut themes = egui_pop::tokens::Themes::default();
    themes
        .add_text(
            "kit-rows",
            r#"
            $extends: "pop-dark"
            list-row:
              indicator-side: {$type: "string", $value: "left"}
              rest:
                radius: {$type: "dimension", $value: {value: 4, unit: "px"}}
              selected:
                fill: {$type: "color", $value: "{accent.subtle}"}
                indicator-color: {$type: "color", $value: "{accent.default}"}
                indicator-size: {$type: "dimension", $value: {value: 3, unit: "px"}}
              focus:
                ring-color: {$type: "color", $value: "{border.strong}"}
            table-stripe:
              rest:
                fill: {$type: "color", $value: "{transparent}"}
            table-header-cell:
              shape: {$type: "string", $value: "plain"}
              indicator-side: {$type: "string", $value: "bottom"}
              rest:
                fill: {$type: "color", $value: "{surface.sunken}"}
                text: {$type: "color", $value: "{text.muted}"}
                border-color: {$type: "color", $value: "{accent.default}"}
                border-width: {$type: "dimension", $value: {value: 1, unit: "px"}}
            "#,
        )
        .expect("the test theme reads");
    let mut h = harness(options("pop-dark", Density::Comfortable, "table"));
    h.run();
    let tokens = Tokens::new(themes.resolve(&egui_pop::tokens::ThemeSpec::new("kit-rows")));
    egui_pop::core::theme::install_tokens(&h.ctx, tokens);
    let kit = egui_pop::core::kit::Kit::of(&h.ctx);
    assert_eq!(kit.table_header_cell.shape, "plain");
    assert!(kit.problems.is_empty(), "{:?}", kit.problems);
    h.get_by_role_and_label(Role::Button, "IMG_00002.raw")
        .click();
    h.run();
    h.remove_cursor();
    h.run();
    h.page_shot("table-kit-rows");
}

#[test]
fn a_kit_puts_the_title_at_the_start_of_the_title_bar() {
    // Data only: `title-bar.align` and the bar's colours, as tvty draws it.
    let mut themes = egui_pop::tokens::Themes::default();
    themes
        .add_text(
            "kit-title-start",
            r#"
            $extends: "pop-dark"
            title-bar:
              align: {$type: "string", $value: "start"}
              rest:
                text: {$type: "color", $value: "{text.muted}"}
                border-width: {$type: "dimension", $value: {value: 1, unit: "px"}}
            "#,
        )
        .expect("the test theme reads");
    let mut h = harness(options("pop-dark", Density::Comfortable, "frame"));
    h.run();
    let tokens = Tokens::new(themes.resolve(&egui_pop::tokens::ThemeSpec::new("kit-title-start")));
    egui_pop::core::theme::install_tokens(&h.ctx, tokens);
    let kit = egui_pop::core::kit::Kit::of(&h.ctx);
    assert_eq!(kit.title_bar.data.align, egui_pop::core::kit::Align::Start);
    h.run();
    h.run();
    h.page_shot("frame-kit-title-start");
}

#[test]
fn a_kit_gives_the_window_buttons_the_macos_flavour() {
    // A kit folder, data only: `traffic-light` circles at the start of
    // the bar, every glyph shown while the pointer is over one of them.
    let kit = egui_pop::tokens::kit!("../../../../examples/kits/flavour-macos");
    assert!(egui_pop::tokens::kit::check(&kit).is_empty());
    let mut themes = egui_pop::tokens::Themes::default();
    themes.add_kit(&kit);
    let mut h = harness(options("pop-dark", Density::Comfortable, "frame"));
    h.run();
    let tokens = Tokens::new(themes.resolve(&egui_pop::tokens::ThemeSpec::new("flavour-macos")));
    egui_pop::core::theme::install_tokens(&h.ctx, tokens);
    let kit = egui_pop::core::kit::Kit::of(&h.ctx);
    assert!(kit.problems.is_empty(), "{:?}", kit.problems);
    assert_eq!(kit.window_close.shape, "traffic-light");
    assert_eq!(
        kit.window.buttons_side,
        egui_pop::core::kit::ButtonsSide::Start
    );
    h.run();
    h.get_by_label("Minimize").hover();
    h.run();
    h.run();
    h.page_shot("frame-kit-macos");
}

#[test]
fn a_kit_restyles_a_dialogs_frame_from_the_theme_alone() {
    // Data only: the dialog's box (square, an accent border, more room)
    // and a darker backdrop; the `card` handler egui-pop ships.
    let mut themes = egui_pop::tokens::Themes::default();
    themes
        .add_text(
            "kit-dialog-square",
            r#"
            $extends: "pop-dark"
            dialog:
              padding-x: {$type: "dimension", $value: {value: 24, unit: "px"}}
              padding-y: {$type: "dimension", $value: {value: 20, unit: "px"}}
              rest:
                fill: {$type: "color", $value: "{surface.panel}"}
                border-color: {$type: "color", $value: "{accent.default}"}
                border-width: {$type: "dimension", $value: {value: 2, unit: "px"}}
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
            backdrop:
              opacity: {$type: "number", $value: 0.7}
            "#,
        )
        .expect("the test theme reads");
    let mut h = harness(options("pop-dark", Density::Comfortable, "dialogs"));
    h.run();
    let tokens =
        Tokens::new(themes.resolve(&egui_pop::tokens::ThemeSpec::new("kit-dialog-square")));
    egui_pop::core::theme::install_tokens(&h.ctx, tokens);
    let kit = egui_pop::core::kit::Kit::of(&h.ctx);
    assert!(kit.problems.is_empty(), "{:?}", kit.problems);
    assert_eq!(
        kit.dialog.style(egui_pop::core::kit::State::REST).radius,
        0.0
    );
    h.get_by_label("Export settings").click();
    h.run();
    h.run();
    h.page_shot("dialogs-kit-square");
}

#[test]
fn a_kit_restyles_the_palettes_bands_from_the_theme_alone() {
    // Data only: an accent band with a thicker line, filled while the
    // pointer is over it, and square, outlined icon buttons on it.
    let mut themes = egui_pop::tokens::Themes::default();
    themes
        .add_text(
            "kit-band-accent",
            r#"
            $extends: "pop-dark"
            header-band:
              rest:
                fill: {$type: "color", $value: "{accent.subtle}"}
                border-color: {$type: "color", $value: "{accent.default}"}
                border-width: {$type: "dimension", $value: {value: 2, unit: "px"}}
                text: {$type: "color", $value: "{text.strong}"}
              hover:
                fill: {$type: "color", $value: "{accent.default}"}
                text: {$type: "color", $value: "{text.on-accent}"}
            band-icon-button:
              rest:
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
                border-color: {$type: "color", $value: "{border.strong}"}
                border-width: {$type: "dimension", $value: {value: 1, unit: "px"}}
            "#,
        )
        .expect("the test theme reads");
    let mut h = harness(options("pop-dark", Density::Comfortable, "palettes"));
    h.run();
    let tokens = Tokens::new(themes.resolve(&egui_pop::tokens::ThemeSpec::new("kit-band-accent")));
    egui_pop::core::theme::install_tokens(&h.ctx, tokens);
    let kit = egui_pop::core::kit::Kit::of(&h.ctx);
    assert!(kit.problems.is_empty(), "{:?}", kit.problems);
    assert_eq!(kit.header_band.shape, "band");
    h.get_by_label("Open the palettes").click();
    h.run();
    h.run();
    // The pointer over the toolbox's title: its band is hovered.
    h.query_all_by_label("Toolbox").last().unwrap().hover();
    h.run();
    h.run();
    h.page_shot("palettes-kit-band");
}

#[test]
fn a_kit_restyles_menu_items_from_the_theme_alone() {
    // Data only: square items, an accent bar on the side of the item
    // under the pointer and of an open submenu.
    let mut themes = egui_pop::tokens::Themes::default();
    themes
        .add_text(
            "kit-menu-bar",
            r#"
            $extends: "pop-dark"
            menu-item:
              indicator-side: {$type: "string", $value: "left"}
              rest:
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
                indicator-color: {$type: "color", $value: "{accent.default}"}
              hover:
                fill: {$type: "color", $value: "{accent.subtle}"}
                indicator-size: {$type: "dimension", $value: {value: 3, unit: "px"}}
              selected:
                fill: {$type: "color", $value: "{accent.subtle}"}
                indicator-size: {$type: "dimension", $value: {value: 3, unit: "px"}}
            "#,
        )
        .expect("the test theme reads");
    let mut h = harness(options("pop-dark", Density::Comfortable, "menus"));
    h.run();
    let tokens = Tokens::new(themes.resolve(&egui_pop::tokens::ThemeSpec::new("kit-menu-bar")));
    egui_pop::core::theme::install_tokens(&h.ctx, tokens);
    assert!(egui_pop::core::kit::Kit::of(&h.ctx).problems.is_empty());
    h.run();
    h.get_by_label("Card with a context menu").click_secondary();
    h.run();
    topmost(&h, "Zoom").hover();
    h.run();
    h.page_shot("menus-kit-bar");
}

#[test]
fn a_kit_restyles_sliders_from_the_theme_alone() {
    // Data only: flat outlined bars, the fill the bar's whole height, a
    // thicker accent thumb, a ring outside the focused bar, its value
    // past the soft range in the danger colour, square toggles.
    let mut themes = egui_pop::tokens::Themes::default();
    themes
        .add_text(
            "kit-sliders-flat",
            r#"
            $extends: "pop-dark"
            slider:
              rest:
                fill: {$type: "color", $value: "{surface.sunken}"}
                border-color: {$type: "color", $value: "{border.default}"}
                border-width: {$type: "dimension", $value: {value: 1, unit: "px"}}
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
              focus:
                border-width: {$type: "dimension", $value: {value: 1, unit: "px"}}
                ring-color: {$type: "color", $value: "{accent.default}"}
                ring-width: {$type: "dimension", $value: {value: 1, unit: "px"}}
                ring-offset: {$type: "dimension", $value: {value: 1, unit: "px"}}
            slider-fill:
              height: {$type: "dimension", $value: {value: 100, unit: "px"}}
              rest:
                fill: {$type: "color", $value: "{accent.subtle}"}
            slider-thumb:
              width: {$type: "dimension", $value: {value: 3, unit: "px"}}
              rest:
                fill: {$type: "color", $value: "{accent.default}"}
            slider-value:
              tone:
                warning:
                  text: {$type: "color", $value: "{danger}"}
            slider-toggle:
              rest:
                fill: {$type: "color", $value: "{surface.sunken}"}
                border-color: {$type: "color", $value: "{border.default}"}
                border-width: {$type: "dimension", $value: {value: 1, unit: "px"}}
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
              selected:
                fill: {$type: "color", $value: "{accent.subtle}"}
            "#,
        )
        .expect("the test theme reads");
    let mut h = harness(options("pop-dark", Density::Comfortable, "sliders"));
    h.run();
    let tokens = Tokens::new(themes.resolve(&egui_pop::tokens::ThemeSpec::new("kit-sliders-flat")));
    egui_pop::core::theme::install_tokens(&h.ctx, tokens);
    assert!(egui_pop::core::kit::Kit::of(&h.ctx).problems.is_empty());
    h.run();
    // Exposure typed past its soft range (-3 to 4 EV), kept focused.
    h.get_by_label("Exposure").click();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    for _ in 0..8 {
        h.key_press(egui::Key::Backspace);
    }
    h.get_by_role(egui::accesskit::Role::TextInput)
        .type_text("6");
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(
        h.get_by_label("Exposure").accesskit_node().numeric_value(),
        Some(6.0)
    );
    h.remove_cursor();
    h.run();
    h.page_shot("sliders-kit-flat");
}

#[test]
fn a_kit_restyles_egui_s_small_widgets_from_the_theme_alone() {
    // Data only: square checkboxes filled with the accent when checked,
    // diamond radio marks, rows with a bar at their start, outlined
    // chips, a chevron as the combo box's arrow. egui's own widgets on
    // the same page keep following `button` only.
    let mut themes = egui_pop::tokens::Themes::default();
    themes
        .add_text(
            "kit-toggles",
            r#"
            $extends: "pop-dark"
            glyph:
              radio: {$type: "string", $value: "diamond"}
              dropdown: {$type: "string", $value: "chevron-down"}
            checkbox:
              rest:
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
                fill: {$type: "color", $value: "{surface.sunken}"}
              selected:
                fill: {$type: "color", $value: "{accent.default}"}
                border-color: {$type: "color", $value: "{accent.default}"}
                text: {$type: "color", $value: "{text.on-accent}"}
            radio:
              selected:
                fill: {$type: "color", $value: "{surface.sunken}"}
                border-color: {$type: "color", $value: "{accent.default}"}
                text: {$type: "color", $value: "{accent.default}"}
            selectable-row:
              indicator-side: {$type: "string", $value: "left"}
              selected:
                fill: {$type: "color", $value: "{accent.subtle}"}
                border-width: {$type: "dimension", $value: {value: 0, unit: "px"}}
                indicator-color: {$type: "color", $value: "{accent.default}"}
                indicator-size: {$type: "dimension", $value: {value: 3, unit: "px"}}
            toggle-chip:
              rest:
                border-width: {$type: "dimension", $value: {value: 1, unit: "px"}}
                border-color: {$type: "color", $value: "{border.default}"}
              selected:
                fill: {$type: "color", $value: "{accent.subtle}"}
                border-color: {$type: "color", $value: "{accent.default}"}
                indicator-size: {$type: "dimension", $value: {value: 0, unit: "px"}}
            combo-arrow:
              rest:
                text: {$type: "color", $value: "{accent.default}"}
            "#,
        )
        .expect("the test theme reads");
    let mut h = harness(options("pop-dark", Density::Comfortable, "builtins"));
    h.run();
    let tokens = Tokens::new(themes.resolve(&egui_pop::tokens::ThemeSpec::new("kit-toggles")));
    egui_pop::core::theme::install_tokens(&h.ctx, tokens);
    let kit = egui_pop::core::kit::Kit::of(&h.ctx);
    assert!(kit.problems.is_empty(), "{:?}", kit.problems);
    h.run();
    // The toggle chip is a named checkbox, on.
    let case = h.get_by_label("Match case");
    assert_eq!(
        case.accesskit_node().role(),
        egui::accesskit::Role::CheckBox
    );
    h.remove_cursor();
    h.run();
    h.page_shot("builtins-kit-toggles");
}

/// The segmented controls at the foot of the builtins page: a radio group
/// driven by the arrows, and a narrow one folding its last modes into
/// "More choices".
#[test]
fn the_builtins_page_shows_segmented_controls_wide_and_folded() {
    use egui::accesskit::{Role, Toggled};
    let mut h = harness(options("pop-dark", Density::Comfortable, "builtins"));
    h.run();
    h.get_by_role_and_label(Role::RadioGroup, "Browse by")
        .scroll_to_me();
    h.run();
    let albums = h
        .get_by_role_and_label(Role::RadioGroup, "Browse by")
        .get_by_role_and_label(Role::RadioButton, "Albums")
        .accesskit_node()
        .toggled();
    assert_eq!(albums, Some(Toggled::True));
    h.get_by_role_and_label(Role::RadioGroup, "Browse by")
        .get_by_role_and_label(Role::RadioButton, "Albums")
        .focus();
    h.run();
    h.key_press(egui::Key::ArrowRight);
    h.run();
    let keywords = h
        .get_by_role_and_label(Role::RadioGroup, "Browse by")
        .get_by_role_and_label(Role::RadioButton, "Keywords");
    assert!(keywords.is_focused());
    assert_eq!(keywords.accesskit_node().toggled(), Some(Toggled::True));
    let narrow = h.get_by_role_and_label(Role::RadioGroup, "Browse by, narrow");
    assert!(narrow.query_all_by_role(Role::RadioButton).count() < 5);
    assert!(
        h.query_by_label("More choices: Browse by, narrow")
            .is_some()
    );
    h.remove_cursor();
    h.run();
    // A scope's group node has no rect of its own: its options' rects,
    // with the narrow one's "More choices" button.
    let rect = ["Browse by", "Browse by, narrow"]
        .into_iter()
        .flat_map(|g| {
            h.get_by_role_and_label(Role::RadioGroup, g)
                .query_all_by_role(Role::RadioButton)
                .map(|n| n.rect())
                .collect::<Vec<_>>()
        })
        .chain([h.get_by_label("More choices: Browse by, narrow").rect()])
        .reduce(egui::Rect::union)
        .expect("options");
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_shot_of("builtins-segmented", rect.expand(4.0)));
}

#[test]
fn egui_s_widgets_in_a_scope_follow_their_kit_component() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "scoped"));
    h.run();
    h.page_shot("scoped-pop-dark");
    // Below the rows and grids: brought into view first.
    h.get_by_label("danger").scroll_to_me();
    h.run();
    h.get_by_label("danger").click();
    h.run();
    assert!(h.query_by_label("Last clicked: danger").is_some());
    h.get_by_label("200 %").click();
    h.run();
}

#[test]
fn a_kit_restyles_egui_s_own_widgets_in_a_scope_from_the_theme_alone() {
    // Data only: square accent buttons, a rounded accent combo box, a
    // filled toggle, flat fields with a thick accent outline while
    // focused, a thin rounded scroll bar shown at rest without a track
    // (docs/kit.md, tvty's). egui draws every one of them.
    let mut themes = egui_pop::tokens::Themes::default();
    themes
        .add_text(
            "kit-scoped",
            r#"
            $extends: "pop-dark"
            button:
              rest:
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
            combo-box:
              rest:
                fill: {$type: "color", $value: "{accent.subtle}"}
                border-color: {$type: "color", $value: "{accent.default}"}
                radius: {$type: "dimension", $value: {value: 12, unit: "px"}}
              hover:
                border-color: {$type: "color", $value: "{accent.hover}"}
            toggle-button:
              selected:
                fill: {$type: "color", $value: "{accent.default}"}
                text: {$type: "color", $value: "{text.on-accent}"}
            field:
              rest:
                fill: {$type: "color", $value: "{surface.panel}"}
                border-color: {$type: "color", $value: "{border.strong}"}
                radius: {$type: "dimension", $value: {value: 0, unit: "px"}}
              focus:
                border-color: {$type: "color", $value: "{accent.default}"}
                border-width: {$type: "dimension", $value: {value: 2, unit: "px"}}
            scroll-bar:
              width: {$type: "dimension", $value: {value: 6, unit: "px"}}
              margin: {$type: "dimension", $value: {value: 4, unit: "px"}}
              visibility: {$type: "string", $value: "always"}
              track-fill: {$type: "color", $value: "{transparent}"}
              rest:
                fill: {$type: "color", $value: "{border.strong}"}
                radius: {$type: "dimension", $value: {value: 999, unit: "px"}}
              hover:
                fill: {$type: "color", $value: "{text.muted}"}
              active:
                fill: {$type: "color", $value: "{text.default}"}
            "#,
        )
        .expect("the test theme reads");
    let mut h = harness(options("pop-dark", Density::Comfortable, "scoped"));
    h.run();
    let tokens = Tokens::new(themes.resolve(&egui_pop::tokens::ThemeSpec::new("kit-scoped")));
    egui_pop::core::theme::install_tokens(&h.ctx, tokens);
    let kit = egui_pop::core::kit::Kit::of(&h.ctx);
    // Only the text fields and the scroll bars outside a scope, which
    // follow `button`.
    assert_eq!(kit.problems.len(), 2, "{:?}", kit.problems);
    assert!(kit.problems[0].starts_with("field.rest:"));
    assert!(kit.problems[1].starts_with("scroll-bar:"));
    h.run();
    // The plain field with the keyboard: its focus outline.
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Plain")
        .click();
    h.run();
    h.remove_cursor();
    h.run();
    h.page_shot("scoped-kit-restyled");
}

#[test]
fn a_folded_side_area_shows_its_strip_and_a_click_unfolds_it() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "workbench"));
    h.run();
    h.get_by_label("Open the demonstration panels").click();
    h.run();
    let app = h.state().app.handle().clone();
    app.fold_area(egui_pop::model::panels::Area::StartSide, true);
    h.run();
    h.run();
    assert!(
        app.layout()
            .folded
            .contains(&egui_pop::model::panels::Area::StartSide)
    );
    h.body_shot("workbench-folded-pop-dark");
    h.get_by_label("Unfold the start side bar").click();
    h.run();
    h.run();
    assert!(app.layout().folded.is_empty());
}

#[test]
fn a_folded_strip_opens_a_flyout_and_shows_the_outlines_new_headings() {
    use egui_pop::api::workbench;
    use egui_pop::model::panels::Area;
    let mut h = harness(options("pop-dark", Density::Comfortable, "workbench"));
    h.run();
    h.get_by_label("Open the demonstration panels").click();
    h.run();
    h.get_by_label("Add a heading to the outline").click();
    h.run();
    h.get_by_label("Add a heading to the outline").click();
    h.run();
    // The page's strip controls sit above its long tables: in view.
    let app = h.state().app.handle().clone();
    let button = h.get_by_label("Start side: fold").rect();
    let centre = app.area_rect(Area::Center).unwrap();
    assert!(
        centre.contains_rect(button),
        "the button {button:?} is out of the centre {centre:?}"
    );
    h.get_by_label("Start side: fold").click();
    h.run();
    h.run();
    let steps: Vec<String> = app
        .step_traces()
        .into_iter()
        .filter(|t| t.step.as_str().starts_with("workbench."))
        .map(|t| format!("{} {} {:?} {:?}", t.step, t.args, t.vetoed_by, t.result))
        .collect();
    assert!(
        app.layout().folded.contains(&Area::StartSide),
        "not folded; the workbench's steps: {steps:#?}"
    );
    // The outline's icon carries its two new headings.
    let outline = workbench::strip(&app)
        .into_iter()
        .find(|i| i.panel.as_str() == "gallery.outline")
        .expect("the outline has an icon in the strip");
    assert_eq!(outline.icon.as_deref(), Some("file"));
    assert!(outline.marked, "{outline:?}");
    assert_eq!(outline.indicator.and_then(|s| s.count), Some(2));
    // Its flyout over the centre; the layout does not move.
    let centre = app.area_rect(Area::Center).unwrap();
    let id = egui_pop::model::ids::PanelId::new("gallery.outline").unwrap();
    assert!(app.open_flyout(&id, true).unwrap().ok());
    h.run();
    h.run();
    assert!(h.query_by_label("Sections of the document.").is_some());
    assert!(h.query_by_label("Pin Outline").is_some());
    assert_eq!(app.area_rect(Area::Center).unwrap(), centre);
    egui_pop_test::assert_all_named(&h);
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    assert!(app.flyout().is_none());
    assert!(h.query_by_label("Sections of the document.").is_none());
}

#[test]
fn a_side_area_lies_over_the_centre_with_its_shadow() {
    use egui_pop::model::layout::Placement;
    use egui_pop::model::panels::Area;
    let mut h = harness(options("pop-dark", Density::Comfortable, "workbench"));
    h.run();
    h.get_by_label("Open the demonstration panels").click();
    h.run();
    let app = h.state().app.handle().clone();
    let centre = app.area_rect(Area::Center).unwrap();
    assert!(
        app.place_area(Area::StartSide, Placement::Over)
            .unwrap()
            .ok()
    );
    for _ in 0..3 {
        h.run();
    }
    // The centre keeps the room the side bar gave up; the area lies over it.
    let wide = app.area_rect(Area::Center).unwrap();
    assert!(wide.left() < centre.left() - 100.0, "{wide:?} {centre:?}");
    assert!(app.area_rect(Area::StartSide).unwrap().intersects(wide));
    assert!(h.query_by_label("Fold the start side bar").is_some());
    h.body_shot("workbench-over-pop-dark");
}

#[test]
fn the_preview_page_opens_an_image_viewport_in_a_custom_dialog() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "preview"));
    run_page(&mut h, "preview");
    h.get_by_label("Preview the export").click();
    for _ in 0..10 {
        let _ = h.run_ok();
    }
    assert!(egui_pop::core::overlay::modal_open(&h.ctx));
    assert!(h.query_by_label("Export preview").is_some());
    assert!(h.query_by_label("Image behind the preview").is_some());
    egui_pop_test::assert_all_named(&h);
    // The body is mounted in the custom dialog, sRGB first.
    let mounts = h.state().app.handle().mounts();
    let m = mounts
        .iter()
        .find(|m| m.component == "viewport")
        .expect("the preview's viewport is mounted");
    assert_eq!(m.host, "dialog.custom");
    assert_eq!(m.fit.cell(), "if c3 c9");
    h.page_shot("preview-dialog-pop-dark");
    // Enter exports, with the view the preview was left at.
    h.key_press(egui::Key::Enter);
    let _ = h.run_ok();
    let _ = h.run_ok();
    assert!(!egui_pop::core::overlay::modal_open(&h.ctx));
    let sent = context_key(&h, "galleryPreviewSent");
    assert!(sent.contains(r#""format":"png""#), "{sent}");
    assert!(sent.contains(r#""view""#), "{sent}");
}

/// Every slot holding one value per instance (a widget, a window), with
/// how many it holds, from the debug bridge's `state` collector.
fn instance_entries(h: &Harness<'_, Gallery>) -> std::collections::BTreeMap<String, u64> {
    let snap = h.state().app.handle().debug_snapshot();
    snap["state"]["slots"]
        .as_array()
        .expect("the state collector lists slots")
        .iter()
        .filter(|s| s["scope"] == "instance")
        .map(|s| {
            (
                s["name"].as_str().unwrap().to_string(),
                s["entries"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn the_state_kept_per_instance_stays_bounded_across_tours_of_the_pages() {
    let mut h = harness(options("pop-dark", Density::Comfortable, PAGES[0]));
    // A tour: every page, a few frames each, then the next one.
    let tour = |h: &mut Harness<'_, Gallery>| {
        for _ in 0..PAGES.len() {
            for _ in 0..3 {
                h.step();
            }
            let f = h.state_mut().app.debug_call(
                "commands",
                "run",
                &serde_json::json!({ "id": "gallery.page.next" }),
            );
            assert!(f.ok, "{f:?}");
        }
    };
    tour(&mut h);
    let first = instance_entries(&h);
    assert!(!first.is_empty(), "the pages keep state per widget");
    // Two more tours, about 260 frames: the same pages keep no more.
    for _ in 0..2 {
        tour(&mut h);
        let now = instance_entries(&h);
        let grown: Vec<String> = now
            .iter()
            .filter(|(name, n)| **n > first.get(*name).copied().unwrap_or(0))
            .map(|(name, n)| format!("{name}: {} -> {n}", first.get(name).copied().unwrap_or(0)))
            .collect();
        assert!(grown.is_empty(), "state grows: {grown:?}");
    }
}

#[test]
fn the_pointer_page_switches_profile_and_lists_its_gestures() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "pointer"));
    h.run();
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_page_shot("pointer-pop-dark"));
    let app = h.state().app.handle().clone();
    assert_eq!(egui_pop::api::pointer::profile_id(&app), "document");
    h.get_by_label("darktable").click();
    h.run();
    h.run();
    assert_eq!(egui_pop::api::pointer::profile_id(&app), "darktable");
    let map = egui_pop::core::pointer::map(&h.ctx);
    assert_eq!(map.profile, "darktable");
    assert!(h.query_by_label("MiddleClick").is_some());
}

#[test]
fn the_shortcuts_editor_adds_a_gesture_done_on_its_pad() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "settings"));
    h.run();
    h.get_by_label("Open the settings window").click();
    h.run();
    h.get_by_label("Keyboard shortcuts").click();
    h.run();
    assert!(h.query_by_label("Pointer profile: document").is_none());
    assert!(h.query_by_label("Pointer profile: Document").is_some());
    h.get_by_label("Pointer gestures only").click();
    h.run();
    assert!(h.query_by_label("Gallery: Next page").is_none());
    let command = "Pointer: Image: zoom at the pointer";
    h.get_by_label(&format!("Add a gesture to {command}"))
        .click();
    h.run();
    let pad = h.get_by_label("Gesture pad").rect().center();
    h.hover_at(pad);
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, 1.0),
        modifiers: egui::Modifiers::ALT,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    h.run();
    h.get_by_label("Use Alt+Wheel").click();
    h.run();
    h.run();
    let app = h.state().app.handle().clone();
    let zoom = egui_pop::model::pointer::gesture::IMAGE_ZOOM;
    let keys = app.keys_for(&zoom);
    assert!(keys.contains(&"Alt+Wheel".to_string()), "{keys:?}");
    assert!(keys.contains(&"Ctrl+Wheel".to_string()), "{keys:?}");
    assert!(
        h.query_by_label("Pointer profile: Document (1 changed)")
            .is_some()
    );
    // The fourth key wraps the row, below the window's fold: scrolled
    // into view before the click.
    let remove = format!("Remove Alt+Wheel from {command}");
    h.get_by_label(&remove).scroll_to_me();
    h.run();
    h.get_by_label(&remove).click();
    h.run();
    h.run();
    assert!(!app.keys_for(&zoom).contains(&"Alt+Wheel".to_string()));
}

#[test]
fn the_font_pairs_page_compares_each_pair_and_measures_their_digits() {
    use egui_pop::core::fonts::{self, Weight};
    use egui_pop_gallery::pages::fonts::{CANDIDATES, all_equal, digit_advances};
    // The page shows each pair's coverage: a face without a sample's
    // letter (egui's Ubuntu Light has no Vietnamese) draws a box there.
    let mut h = harness_from(
        Harness::builder().allow_missing_glyphs(),
        options("pop-dark", Density::Comfortable, "fonts"),
    );
    h.run();
    for c in &CANDIDATES {
        assert!(h.query_by_label(c.title).is_some(), "{}", c.title);
        // Within the budget for the pair bundled.
        assert!(c.bytes() < 1_000_000, "{}: {} bytes", c.title, c.bytes());
    }
    let report = fonts::report(&h.ctx).unwrap();
    assert!(
        !report.problems.iter().any(|p| p.starts_with("specimen")),
        "{:?}",
        report.problems
    );
    let family = |name: &str| fonts::specimen(&h.ctx, name, Weight::REGULAR).unwrap();
    for c in &CANDIDATES {
        // Every monospace face: one advance for digits, `i` and `W`.
        let mono = family(c.mono);
        assert!(
            all_equal(&digit_advances(&h.ctx, mono.clone(), 13.0)),
            "{}",
            c.mono
        );
        let id = egui::FontId::new(13.0, mono);
        let (i, w) = h
            .ctx
            .fonts_mut(|f| (f.glyph_width(&id, 'i'), f.glyph_width(&id, 'W')));
        assert!((i - w).abs() < 0.01, "{}: i {i}, W {w}", c.mono);
    }
    // What the study says of the proportional faces: Noto Sans's default
    // digits are tabular, Inter's are not.
    assert!(all_equal(&digit_advances(
        &h.ctx,
        family("Noto Sans"),
        13.0
    )));
    assert!(!all_equal(&digit_advances(&h.ctx, family("Inter"), 13.0)));
    h.page_shot("fonts-pop-dark");
}

/// Zen mode entered from the View menu: its way out is in sight, and
/// Escape leaves it.
#[test]
fn zen_mode_from_the_view_menu_shows_its_way_out_and_escape_leaves_it() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "overview"));
    h.run();
    h.get_by_label("View").click();
    h.run();
    h.query_all_by_label("Zen mode").last().unwrap().click();
    h.run();
    let handle = h.state().app.handle().clone();
    assert!(handle.zen());
    assert!(h.query_by_label("View").is_none(), "the menu bar is hidden");
    // The strip shows it (the live region keeps it too, as a `Status`).
    assert!(zen_hint_on_screen(&h));
    assert!(h.query_by_label("Leave zen mode").is_some());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(!handle.zen());
    assert!(h.query_by_label("View").is_some());
    assert!(!zen_hint_on_screen(&h));
}

/// Whether zen mode's strip shows its hint: the polite live region keeps
/// the last announcement as its label, a `Status` node left out here.
fn zen_hint_on_screen(h: &Harness<'_, Gallery>) -> bool {
    h.query_all_by_label("Zen mode: Escape to leave")
        .any(|n| n.accesskit_node().role() != egui::accesskit::Role::Status)
}

/// In a text field, the first Escape leaves the field, the second zen
/// mode; Shift+F11 toggles it even while typing.
#[test]
fn escape_leaves_a_text_field_then_zen_mode() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "inputs"));
    h.run();
    text_input(&h, "Search").focus();
    h.run();
    assert!(text_input(&h, "Search").is_focused());
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F11);
    h.run();
    let handle = h.state().app.handle().clone();
    assert!(handle.zen(), "Shift+F11 while typing");
    assert!(text_input(&h, "Search").is_focused(), "the field kept it");
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(handle.zen(), "the first Escape leaves the field");
    assert!(!text_input(&h, "Search").is_focused());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(!handle.zen(), "the second leaves zen mode");
    // Shift+F11 toggles it on and off.
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F11);
    h.run();
    assert!(handle.zen());
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F11);
    h.run();
    assert!(!handle.zen());
}

/// The gallery in a window too short for its page list.
fn short_window(page: &str) -> Harness<'static, Gallery> {
    short_window_in("pop-dark", Density::Comfortable, page)
}

/// [`short_window`], in a theme and a density.
fn short_window_in(theme: &str, density: Density, page: &str) -> Harness<'static, Gallery> {
    sized_window(theme, density, page, 420.0)
}

fn sized_window(
    theme: &str,
    density: Density,
    page: &str,
    height: f32,
) -> Harness<'static, Gallery> {
    let options = options(theme, density, page);
    // The font pairs page draws a box where a face lacks a sample's letter
    // (see `the_font_pairs_page_compares_each_pair_and_measures_their_digits`).
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1100.0, height))
        .with_max_steps(8)
        .shared_wgpu()
        .build_eframe(move |cc| {
            egui_pop::core::motion::freeze(&cc.egui_ctx, 0.0);
            // The dialogs' buttons in one order on every platform (Windows
            // and KDE put the primary one first): the same pictures.
            ButtonOrder::pin(&cc.egui_ctx, ButtonOrder::PrimaryLast);
            veiled(Gallery::from_creation_context(cc, options).expect("the gallery builds"))
        });
    // The viewport page's tiles come from worker threads, each asking a
    // frame as it lands: how many frames they span depends on the
    // machine's load, so `run`'s step limit is no measure of them. The
    // page settles on its source's own signal instead.
    if page == "viewport" {
        settle_viewport(&mut h);
    } else {
        h.run();
    }
    h
}

/// A page's entry in the list: left of the page's heading of the same name.
fn list_entry(h: &Harness<'_, Gallery>, title: &str) -> egui::Rect {
    h.query_all_by_label(title)
        .map(|n| n.rect())
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .unwrap_or_else(|| panic!("no entry `{title}`"))
}

/// Whether the list shows this rectangle whole: above the status bar.
fn in_list_view(h: &Harness<'_, Gallery>, entry: egui::Rect) -> bool {
    let top = h.get_by_label("Density").rect().bottom();
    let bottom = h.get_by_label("You are in All photos").rect().top();
    entry.top() >= top && entry.bottom() <= bottom
}

/// The title of the last page of the list.
fn last_page(h: &Harness<'_, Gallery>) -> String {
    let stories = egui_pop_gallery::shell::ordered(h.state().app.handle());
    stories.last().unwrap().title.clone()
}

#[test]
fn the_page_list_draws_its_bar_at_rest_in_a_short_window() {
    let mut h = short_window("overview");
    // Between the list's text and the page: nothing else stands there.
    let left = list_entry(&h, "Tokens table").left();
    let right = h.get_by_label("Surfaces").rect().left();
    let bars: Vec<egui::Rect> = h
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(r) if r.fill.a() > 0 => Some(r.rect),
            _ => None,
        })
        .filter(|r| r.left() > left && r.right() <= right)
        .filter(|r| r.width() <= 12.0 && r.height() >= 20.0)
        .collect();
    assert!(!bars.is_empty(), "no bar with no pointer over the list");
    // It leaves the longest title alone. A title out of view has no node,
    // and a row reaches under the bar: measured from where the text starts.
    let (end, limit) = page_title_room(&h);
    assert!(limit >= end, "{limit}, {end}");
    unveil(&mut h);
    shot::passed(h.try_shot_of("pages-short-pop-dark", shot::bars(&h).side));
}

/// Where the page list's text starts and where the longest title ends, in the
/// window's coordinates, and what stands in the way at rest: the row's end, or
/// the list's bar.
fn page_title_room(h: &Harness<'_, Gallery>) -> (f32, f32) {
    let entry = list_entry(h, "Tokens table");
    let start = h
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(t) if t.galley.text() == "Tokens table" => Some(t.pos.x),
            _ => None,
        })
        .expect("the entry's text");
    let font = egui::TextStyle::Body.resolve(&h.ctx.global_style());
    let longest = egui_pop_gallery::shell::ordered(h.state().app.handle())
        .iter()
        .map(|s| {
            h.ctx.fonts_mut(|f| {
                f.layout_no_wrap(s.title.clone(), font.clone(), egui::Color32::WHITE)
                    .size()
                    .x
            })
        })
        .fold(0.0, f32::max);
    let page = h.get_by_label("Surfaces").rect().left();
    let limit = h
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(r) if r.fill.a() > 0 => Some(r.rect),
            _ => None,
        })
        .filter(|r| r.left() > start && r.right() <= page)
        .filter(|r| r.width() <= 12.0 && r.height() >= 20.0)
        .map(|r| r.left())
        .fold(entry.right(), f32::min);
    (start + longest, limit)
}

#[test]
fn no_page_title_is_clipped_in_any_theme() {
    let mut cut = Vec::new();
    let mut widest = 0.0_f32;
    for theme in BUILT_IN_THEMES {
        for density in Density::ALL {
            let h = short_window_in(theme, density, "overview");
            let (end, limit) = page_title_room(&h);
            // What the side bar's width must be for this theme and density.
            let width = egui_pop_gallery::shell::SIDE_BAR_WIDTH + end - limit;
            widest = widest.max(width);
            if end > limit {
                cut.push(format!("{theme} {density:?}: {width:.1}"));
            }
        }
    }
    println!("the side bar needs {widest:.1}");
    assert!(cut.is_empty(), "the side bar is too narrow in {cut:?}");
}

#[test]
fn the_page_list_reaches_its_last_page_by_the_wheel_in_a_short_window() {
    let mut h = short_window("overview");
    let last = last_page(&h);
    // Rows out of view are not built.
    assert!(h.query_by_label(&last).is_none(), "cut at the start");
    let over = list_entry(&h, "Tokens table").center();
    wheel_sections(&mut h, over, -200.0);
    let entry = list_entry(&h, &last);
    assert!(in_list_view(&h, entry), "{last} at {entry:?}");
    // There, it takes a click.
    h.get_by_label(&last).click();
    h.run();
    assert_eq!(h.query_all_by_label(&last).count(), 2, "and its page shows");
}

#[test]
fn the_page_list_keeps_the_page_chosen_by_keys_in_view() {
    // Alt+Up from the first page wraps round to the last.
    let mut h = short_window("overview");
    let last = last_page(&h);
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowUp);
    h.run();
    let entry = list_entry(&h, &last);
    assert!(in_list_view(&h, entry), "{last} at {entry:?}");
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    h.run();
    let first = title(&h, "overview");
    let entry = list_entry(&h, &first);
    assert!(in_list_view(&h, entry), "{first} at {entry:?}");
    // Started on a page far down the list, it shows too.
    let h = short_window("cursors");
    let cursors = title(&h, "cursors");
    let entry = list_entry(&h, &cursors);
    assert!(in_list_view(&h, entry), "{cursors} at {entry:?}");
}

/// The page shown, as drawn last.
fn page_view(h: &Harness<'_, Gallery>) -> egui_pop_gallery::shell::PageView {
    let nav = h
        .state()
        .app
        .handle()
        .service(&egui_pop_gallery::shell::NAV);
    nav.unwrap().view().expect("a page was drawn")
}

/// The vertical scroll bars of a window, as drawn last.
fn vertical_bars<S>(h: &Harness<'_, S>) -> Vec<egui::Rect> {
    h.query_all_by_role(egui::accesskit::Role::ScrollBar)
        .map(|n| n.rect())
        .filter(|r| r.height() > r.width())
        .collect()
}

/// Bars standing side by side over most of a view's height: two scrollings of
/// the same thing, as far as anyone looking can tell.
fn double_bars(bars: &[egui::Rect], view: egui::Rect) -> Vec<(egui::Rect, egui::Rect)> {
    let mut double = Vec::new();
    for (i, a) in bars.iter().enumerate() {
        for b in &bars[i + 1..] {
            let close = (a.right() - b.right()).abs() < 24.0;
            let shared = a.intersect(*b).intersect(view).height();
            if close && shared > 0.75 * view.height() {
                double.push((*a, *b));
            }
        }
    }
    double
}

#[test]
fn double_bars_are_told_from_a_list_in_a_page() {
    let nested = |inner: f32| {
        let mut h = egui_kittest::Harness::builder()
            .with_size(egui::vec2(300.0, 300.0))
            .build_ui(move |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("outer")
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("inner")
                            .max_height(inner)
                            .auto_shrink(false)
                            .show(ui, |ui| ui.allocate_space(egui::vec2(50.0, 2000.0)));
                        ui.allocate_space(egui::vec2(50.0, 2000.0));
                    });
            });
        h.run();
        let bars = vertical_bars(&h);
        assert_eq!(bars.len(), 2, "{bars:?}");
        double_bars(
            &bars,
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 300.0)),
        )
        .len()
    };
    assert_eq!(nested(290.0), 1);
    assert_eq!(nested(100.0), 0);
}

/// The lowest texts of a page in a window tall enough for all of it, the lowest
/// first: what the page ends with. Those of a list windowing its rows come and
/// go, hence a few.
fn page_ends_with(theme: &str, density: Density, page: &str) -> Vec<String> {
    let mut h = sized_window(theme, density, page, 2400.0);
    run_page(&mut h, page);
    let zone = page_view(&h).zone;
    let mut named: Vec<(f32, String)> = h
        .root()
        .children_recursive()
        .filter_map(|n| {
            let node = n.accesskit_node();
            let b = node.bounding_box()?;
            let center = egui::pos2((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0);
            zone.contains(center)
                .then_some((b.y1 as f32, node.label()?))
        })
        .filter(|(_, label)| !label.is_empty())
        .collect();
    named.sort_by(|a, b| b.0.total_cmp(&a.0));
    let unique = |label: &String| h.query_all_by_label(label).count() == 1;
    named
        .into_iter()
        .map(|(_, label)| label)
        .filter(unique)
        .take(8)
        .collect()
}

/// A page in a short window: its last content comes into view, the shell's
/// scroll or the page's own bringing it there, or the page fits; and no two
/// bars stand side by side. Says whether the shell's scroll had anything to do.
fn check_short_page(theme: &str, density: Density, page: &str) -> Result<bool, String> {
    let end = page_ends_with(theme, density, page);
    let mut h = short_window_in(theme, density, page);
    run_page(&mut h, page);
    let view = page_view(&h);
    let double = double_bars(&vertical_bars(&h), view.zone);
    if !double.is_empty() {
        return Err(format!("{page}: two bars side by side: {double:?}"));
    }
    let mut scrolls = false;
    match view.scroll {
        None => {
            if view.content.bottom() > view.zone.bottom() + 1.0 {
                return Err(format!(
                    "{page} is marked as filling the zone and runs past it: {:?} in {:?}",
                    view.content, view.zone
                ));
            }
        }
        Some(id) => {
            scrolls = view.content.height() > view.zone.height() + 1.0;
            assert!(
                egui_pop::core::ui::set_scroll_offset(&h.ctx, id, egui::Vec2::splat(100_000.0)),
                "the page's scroll"
            );
            let _ = h.run_ok();
            let at_end = page_view(&h);
            if at_end.content.bottom() > at_end.zone.bottom() + 1.0
                || at_end.content.right() > at_end.zone.right() + 1.0
            {
                return Err(format!(
                    "{page}: at the end of its scroll, {:?} still runs past {:?}",
                    at_end.content, at_end.zone
                ));
            }
        }
    }
    // From the end of the shell's scroll, a scroll inside the page brings the
    // last text the rest of the way: egui gives such a request to the innermost
    // scroll area alone.
    let mut seen_end = end.is_empty();
    for end in &end {
        let Some(node) = h.query_all_by_label(end).next() else {
            continue;
        };
        node.scroll_to_me();
        // Through its animation.
        for _ in 0..40 {
            h.step();
        }
        let Some(node) = h.query_all_by_label(end).next() else {
            continue;
        };
        let r = node.rect();
        let zone = page_view(&h).zone;
        let seen = r.intersect(zone).height().max(0.0);
        // Above the view is no matter: the page goes on below it, where this
        // text's lower neighbours have no name of their own.
        if r.bottom() > zone.bottom() + 4.0 && seen + 4.0 < r.height().min(zone.height()) {
            return Err(format!("{page}: `{end}` at {r:?} stays below {zone:?}"));
        }
        seen_end = true;
        break;
    }
    // The image grid windows its rows down to the page's end: the scroll above
    // says for it that the end comes.
    if !seen_end && page != "images" {
        return Err(format!("{page}: none of its last texts is drawn: {end:?}"));
    }
    let diagnostics = h.state().app.handle().diagnostics();
    if !diagnostics.is_empty() {
        return Err(format!("{page}: {diagnostics:?}"));
    }
    // A page that panicked shows an error card in its place: what fits the
    // window then is the card, not the page.
    let faults = egui_pop::core::fault::faults(&h.ctx);
    if !faults.is_empty() {
        return Err(format!("{page} panicked: {faults:?}"));
    }
    Ok(scrolls)
}

/// A page in a short window, under the dark and the high-contrast themes
/// (`check_short_page`).
fn page_ends_in_a_short_window(page: &str) {
    let problems: Vec<String> = ["pop-dark", "pop-high-contrast"]
        .into_iter()
        .filter_map(|theme| {
            check_short_page(theme, Density::Comfortable, page)
                .err()
                .map(|problem| format!("{theme}: {problem}"))
        })
        .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

for_each_page!(per_page! { every_page_ends_in_a_short_window, super::page_ends_in_a_short_window });

// The viewport page's tiles come from worker threads, at their own pace:
// its check above passes every time, not only when they come quickly.
// Twenty runs, five to a test: the twenty in one test ran past the test
// runner's deadline on a loaded machine.
fn the_viewport_page_ends_in_a_short_window_five_times(first: u32) {
    for run in first..first + 5 {
        assert_eq!(
            check_short_page("pop-dark", Density::Comfortable, "viewport").err(),
            None,
            "run {run}"
        );
    }
}

mod the_viewport_page_ends_in_a_short_window_twenty_times_in_a_row {
    #[test]
    fn runs_1_to_5() {
        super::the_viewport_page_ends_in_a_short_window_five_times(1);
    }

    #[test]
    fn runs_6_to_10() {
        super::the_viewport_page_ends_in_a_short_window_five_times(6);
    }

    #[test]
    fn runs_11_to_15() {
        super::the_viewport_page_ends_in_a_short_window_five_times(11);
    }

    #[test]
    fn runs_16_to_20() {
        super::the_viewport_page_ends_in_a_short_window_five_times(16);
    }
}

// Not all of it for nothing: pages longer than the short window scroll
// there, so the check above sees a scroll through to the end (58 of 74
// pages did on 2026-11-18; these three, long lists of sections, are sure to).
#[test]
fn a_short_window_scrolls_long_pages() {
    for page in ["sections", "menus", "settings"] {
        assert_eq!(
            check_short_page("pop-dark", Density::Comfortable, page),
            Ok(true),
            "{page}"
        );
    }
}

/// A page's playground in a short window: its end comes into view.
fn playground_ends_in_a_short_window(page: &str) {
    let mut h = short_window(page);
    run_page(&mut h, page);
    let nav = h
        .state()
        .app
        .handle()
        .service(&egui_pop_gallery::shell::NAV);
    let nav = nav.unwrap();
    let view = nav.playground_view().expect("a playground was drawn");
    let id = view.scroll.expect("every playground scrolls");
    assert!(
        egui_pop::core::ui::set_scroll_offset(&h.ctx, id, egui::vec2(0.0, 100_000.0)),
        "its scroll"
    );
    let _ = h.run_ok();
    let view = nav.playground_view().expect("a playground was drawn");
    assert!(
        view.content.bottom() <= view.zone.bottom() + 1.0,
        "{page}: {:?} past {:?}",
        view.content,
        view.zone
    );
}

for_each_page!(
    per_page! { every_playground_ends_in_a_short_window, super::playground_ends_in_a_short_window }
);

#[test]
fn a_page_scrolls_by_the_wheel_in_a_short_window_and_a_canvas_keeps_it() {
    use egui::scroll_area::State;
    let offset = |h: &Harness<'_, Gallery>| {
        let id = page_view(h).scroll.expect("the page's scroll");
        State::load(&h.ctx, id)
            .expect("its state")
            .clamped_offset()
            .y
    };
    // Hover asks for frames here, for a tooltip: no `Harness::run`.
    let wheel = |h: &mut Harness<'_, Gallery>, at: egui::Pos2, notches: f32| {
        let event = |delta, phase| egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, delta),
            modifiers: egui::Modifiers::NONE,
            phase,
            source: egui::MouseWheelSource::Wheel,
        };
        h.hover_at(at);
        let _ = h.run_ok();
        h.event(event(0.0, egui::TouchPhase::Start));
        h.event(event(notches, egui::TouchPhase::Move));
        let _ = h.run_ok();
        h.event(event(0.0, egui::TouchPhase::End));
        let _ = h.run_ok();
    };
    let mut h = short_window("settings");
    assert_eq!(offset(&h), 0.0);
    // At the page's left edge: no field there takes the wheel.
    let over = page_view(&h).zone.left_center() + egui::vec2(4.0, 0.0);
    wheel(&mut h, over, -200.0);
    let view = page_view(&h);
    assert!(offset(&h) > 0.0);
    assert!(
        view.content.bottom() <= view.zone.bottom() + 1.0,
        "{view:?}"
    );
    assert!(!vertical_bars(&h).is_empty());
    h.page_shot("page-short-pop-dark");
    // The wheel over a node graph pans it: its page stays.
    let mut h = short_window("node-graph");
    let over = h.get_by_label("Processing graph").rect().center();
    wheel(&mut h, over, -3.0);
    assert_eq!(offset(&h), 0.0);
}

#[test]
fn a_page_keeps_its_scroll_per_page() {
    use egui::scroll_area::State;
    let mut h = short_window("settings");
    let settings = page_view(&h).scroll.expect("the page's scroll");
    assert!(
        egui_pop::core::ui::set_scroll_offset(&h.ctx, settings, egui::vec2(0.0, 40.0)),
        "its state"
    );
    h.run();
    // The next page starts at its top, and back, the page is where it was.
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    h.run();
    let next = page_view(&h).scroll;
    assert_ne!(next, Some(settings));
    if let Some(next) = next {
        assert_eq!(
            State::load(&h.ctx, next)
                .expect("its state")
                .clamped_offset()
                .y,
            0.0
        );
    }
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowUp);
    h.run();
    assert_eq!(
        State::load(&h.ctx, settings)
            .expect("its state")
            .clamped_offset()
            .y,
        40.0
    );
}

/// What eframe keeps between runs, in memory.
#[derive(Default)]
struct KeptStorage(std::collections::HashMap<String, String>);

impl eframe::Storage for KeptStorage {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }

    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.to_string(), value);
    }

    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }

    fn flush(&mut self) {}
}

#[test]
fn the_folds_the_sections_and_the_layout_survive_a_restart() {
    use egui_pop::core::sections::{Layout, laid_out};
    use egui_pop_gallery::pages::sections::{PUSHED, SHORT};
    // Nothing is stored in a test: no run sees what another left.
    let _fresh = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .shared_wgpu()
        .build_eframe(|cc| {
            assert!(cc.storage.is_none());
            Gallery::from_creation_context(cc, Options::default()).expect("the gallery builds")
        });
    let mut h = harness(options("pop-dark", Density::Comfortable, "sections"));
    h.run();
    // Not the group of the page shown, which opens by itself at the start.
    h.query_all_by_label("Theme")
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .expect("the group's row")
        .click();
    h.run();
    assert_eq!(titled(&h, "Tokens table"), 0, "folded");
    h.get_by_label("Outline, 4").click();
    h.run();
    let short = laid_out(&h.ctx, SHORT);
    assert!(!short[1].open, "{short:?}");
    let pushed = Layout::load(&h.ctx, PUSHED).expect("the stack's layout");
    h.state()
        .app
        .handle()
        .set_panel_visible(&egui_pop::api::history_view::PANEL_HISTORY, true);
    h.run();
    let layout = h.state().app.handle().layout();
    assert_ne!(layout, Default::default());

    // What eframe does at exit, and at the next start.
    let mut kept = KeptStorage::default();
    assert!(eframe::App::persist_egui_memory(h.state()));
    h.ctx.memory(|m| eframe::set_value(&mut kept, "egui", m));
    eframe::App::save(h.state_mut(), &mut kept);
    drop(h);
    let memory: egui::Memory = eframe::get_value(&kept, "egui").expect("egui's memory, read back");
    let options = options("pop-dark", Density::Comfortable, "sections");
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .shared_wgpu()
        .build_eframe(move |cc| {
            cc.egui_ctx.memory_mut(|m| *m = memory);
            let gallery = Gallery::from_creation_context(cc, options).expect("the gallery builds");
            gallery.restore(&kept);
            gallery
        });
    h.run();
    assert_eq!(titled(&h, "Tokens table"), 0, "still folded");
    assert!(!laid_out(&h.ctx, SHORT)[1].open);
    assert_eq!(Layout::load(&h.ctx, PUSHED), Some(pushed));
    assert_eq!(h.state().app.handle().layout(), layout);
}

#[test]
fn a_rebound_shortcut_and_a_setting_survive_a_restart() {
    use egui_pop::api::devtools::inspect::CMD_INSPECT;
    let mut h = harness(options("pop-dark", Density::Comfortable, "debug"));
    h.run();
    let app = h.state().app.handle().clone();
    assert_eq!(app.keys_for(&CMD_INSPECT), ["Ctrl+Shift+F12"]);
    app.rebind(CMD_INSPECT, Some("Ctrl+Alt+F9".into()));
    egui_pop::core::lock(&app.store())
        .set(egui_pop::model::values::Set::new(
            "settings/developer.devtools",
            egui_pop::model::values::Change::To(egui_pop::model::values::Value::Bool(false)),
            egui_pop::model::commands::Origin::User,
        ))
        .unwrap();
    h.run();
    assert_eq!(app.keys_for(&CMD_INSPECT), ["Ctrl+Alt+F9"]);

    // What eframe does at exit (the browser's local storage on the
    // web), and at the next start.
    let mut kept = KeptStorage::default();
    eframe::App::save(h.state_mut(), &mut kept);
    drop(h);
    let options = options("pop-dark", Density::Comfortable, "debug");
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .shared_wgpu()
        .build_eframe(move |cc| {
            let gallery = Gallery::from_creation_context(cc, options).expect("the gallery builds");
            gallery.restore(&kept);
            gallery
        });
    h.run();
    h.run();
    let app = h.state().app.handle().clone();
    assert_eq!(app.keys_for(&CMD_INSPECT), ["Ctrl+Alt+F9"]);
    assert!(!egui_pop::api::devtools::enabled(&app));
}

#[test]
fn a_scripted_run_keeps_nothing() {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1100.0, 720.0))
        .shared_wgpu()
        .build_eframe(|cc| {
            let options = Options {
                no_persistence: true,
                ..Options::default()
            };
            Gallery::from_creation_context(cc, options).expect("the gallery builds")
        });
    h.run();
    assert!(!eframe::App::persist_egui_memory(h.state()));
    let mut kept = KeptStorage::default();
    eframe::App::save(h.state_mut(), &mut kept);
    assert!(kept.0.is_empty());
}

/// How many nodes bear a page's title: its row, and its heading when shown.
fn titled(h: &Harness<'_, Gallery>, title: &str) -> usize {
    h.query_all_by_label(title).count()
}

/// The page list's own shots, in the light and the dark theme. With the
/// list's other shots (`pages-short`, `pages-folded`, `pages-filtered`),
/// they are the only ones a page added to the gallery changes: every other
/// shot veils the list. In a window tall enough for every page, cropped to
/// the list; every page has its row there.
#[test]
fn the_page_list_lists_every_page() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        // A row per page and per group, with room to spare.
        let height = 160.0 + 26.0 * (PAGES.len() as f32 + 12.0);
        let mut h = sized_window(theme, Density::Comfortable, "overview", height);
        unveil(&mut h);
        let list = nav(h.state()).list_rect().expect("the list is drawn");
        let mut bottom = list.top();
        for page in PAGES {
            let title = title(&h, page);
            let row = h
                .query_all_by_label(&title)
                .map(|n| n.rect())
                .find(|r| list.contains(r.center()))
                .unwrap_or_else(|| panic!("{theme}: `{page}` has no row in the list"));
            bottom = bottom.max(row.bottom());
        }
        let image = h.render().expect("render");
        let ppp = h.ctx.pixels_per_point();
        let shown = egui::Rect::from_min_max(list.min, egui::pos2(list.right(), bottom))
            .expand(4.0)
            .intersect(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(image.width() as f32, image.height() as f32) / ppp,
            ));
        let px = |v: f32| (v * ppp).round() as u32;
        let cropped = image::imageops::crop_imm(
            &image,
            px(shown.left()),
            px(shown.top()),
            px(shown.width()),
            px(shown.height()),
        )
        .to_image();
        results.add(egui_kittest::try_image_snapshot(
            &cropped,
            format!("pages-{theme}"),
        ));
    }
}

#[test]
fn the_page_list_folds_its_groups_and_remembers() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "overview"));
    h.run();
    assert_eq!(titled(&h, "Icons"), 1);
    h.get_by_label("Components").click();
    h.run();
    assert_eq!(titled(&h, "Icons"), 0, "folded");
    assert_eq!(titled(&h, "Tokens table"), 1, "the others stay");
    assert_eq!(h.state().page(), StoryId::from_static("overview"));
    unveil(&mut h);
    shot::passed(h.try_shot_of("pages-folded-pop-dark", shot::bars(&h).side));
    // With the window's layout: a new window finds it folded...
    let reopened = |page: &str, data: egui::util::IdTypeMap| {
        let options = options("pop-dark", Density::Comfortable, page);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1100.0, 720.0))
            .shared_wgpu()
            .build_eframe(move |cc| {
                cc.egui_ctx.memory_mut(|m| m.data = data);
                egui_pop::core::motion::freeze(&cc.egui_ctx, 0.0);
                // The dialogs' buttons in one order on every platform (Windows
                // and KDE put the primary one first): the same pictures.
                ButtonOrder::pin(&cc.egui_ctx, ButtonOrder::PrimaryLast);
                Gallery::from_creation_context(cc, options).expect("the gallery builds")
            });
        h.run();
        h
    };
    let data = h.ctx.memory(|m| m.data.clone());
    let again = reopened("overview", data.clone());
    assert_eq!(titled(&again, "Icons"), 0);
    assert_eq!(titled(&again, "Tokens table"), 1);
    // ... unless it starts on a page of that group.
    let again = reopened("icons", data);
    assert_eq!(titled(&again, "Icons"), 2);
    assert_eq!(titled(&again, "Menus"), 1);
    // A click opens it again.
    h.get_by_label("Components").click();
    h.run();
    assert_eq!(titled(&h, "Icons"), 1);
}

#[test]
fn the_page_list_opens_the_group_of_the_page_shown() {
    let mut h = short_window("overview");
    h.get_by_label("Components").click();
    h.run();
    assert_eq!(titled(&h, "Icons"), 0);
    // By a link.
    h.state().app.handle().run(
        egui_pop_gallery::shell::CMD_PAGE,
        serde_json::json!({ "page": "icons" }),
    );
    h.run();
    assert_eq!(titled(&h, "Icons"), 2);
    assert!(in_list_view(&h, list_entry(&h, "Icons")));
    // Folded by hand on its own page, it stays so...
    h.get_by_label("Components").click();
    h.run();
    assert_eq!(titled(&h, "Icons"), 1, "only the page's heading");
    h.run();
    assert_eq!(titled(&h, "Icons"), 1);
    // ... until the page changes: Alt+Up and Alt+Down.
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
    h.run();
    assert_eq!(h.state().page(), StoryId::from_static("indicators"));
    assert!(in_list_view(&h, list_entry(&h, "Indicators")));
    h.get_by_label("Components").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowUp);
    h.run();
    assert_eq!(h.state().page(), StoryId::from_static("icons"));
    assert!(in_list_view(&h, list_entry(&h, "Icons")));
}

#[test]
fn the_page_list_works_by_the_keyboard() {
    let mut h = short_window("tokens");
    let page = |h: &Harness<'_, Gallery>| h.state().page();
    // A click opens a page and gives the list the keyboard.
    h.get_by_label("Theme overview").click();
    h.run();
    assert_eq!(page(&h), StoryId::from_static("overview"));
    // The arrows move the cursor, and the page stays; Enter opens.
    h.key_press(egui::Key::ArrowDown);
    h.run();
    assert_eq!(page(&h), StoryId::from_static("overview"));
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(page(&h), StoryId::from_static("tokens"));
    assert_eq!(titled(&h, "Tokens table"), 2);
    // Left goes to the group, then folds it; Right opens it, then goes in.
    h.key_press(egui::Key::ArrowLeft);
    h.run();
    assert_eq!(titled(&h, "Theme overview"), 1, "not folded yet");
    h.key_press(egui::Key::ArrowLeft);
    h.run();
    assert_eq!(titled(&h, "Theme overview"), 0, "folded");
    assert_eq!(titled(&h, "Tokens table"), 1, "the heading alone");
    assert_eq!(page(&h), StoryId::from_static("tokens"));
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert_eq!(titled(&h, "Tokens table"), 2, "open again");
    h.key_press(egui::Key::ArrowRight);
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(page(&h), StoryId::from_static("overview"));
    // End goes to the last row, which comes into view.
    h.key_press(egui::Key::End);
    h.run();
    let last = last_page(&h);
    assert!(in_list_view(&h, list_entry(&h, &last)), "{last}");
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(titled(&h, &last), 2);
    // Letters find a row.
    h.key_press(egui::Key::Home);
    h.run();
    h.event(egui::Event::Text("t".into()));
    h.event(egui::Event::Text("o".into()));
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(page(&h), StoryId::from_static("tokens"));
    assert!(in_list_view(&h, list_entry(&h, "Tokens table")));
}

/// The labels of the page list's rows, as the `trees` collector says.
fn listed(h: &Harness<'_, Gallery>) -> Vec<String> {
    let snap = h.state().app.handle().debug_snapshot();
    snap["trees"]["gallery.pages"]["shown"]
        .as_array()
        .expect("the page list reports its rows")
        .iter()
        .map(|r| r["label"].as_str().unwrap_or("").to_string())
        .collect()
}

#[test]
fn the_page_list_filter_finds_a_page_by_its_description() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "tokens"));
    h.run();
    // Folded, so that the filter is seen to open it and leave it folded.
    h.get_by_label("Components").click();
    h.run();
    let before = listed(&h);
    // Ctrl+F in the list goes to the field.
    h.get_by_label("Theme overview").click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    h.run();
    h.run();
    // "licence" is only in the About page's description.
    h.event(egui::Event::Text("licence".into()));
    h.run();
    h.run();
    assert_eq!(listed(&h), ["Components", "About"]);
    let snap = h.state().app.handle().debug_snapshot();
    let pages = &snap["trees"]["gallery.pages"];
    assert_eq!(pages["filter"], "licence");
    assert_eq!(pages["matches"], 1);
    let total = pages["nodes"].as_u64().unwrap();
    assert!(h.query_by_label(&format!("1 of {total}")).is_some());
    // Escape clears it, the folds as they were.
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    assert_eq!(listed(&h), before);
    // Down goes to the list, on the match; Enter opens it.
    h.event(egui::Event::Text("licence".into()));
    h.run();
    h.run();
    h.key_press(egui::Key::ArrowDown);
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(h.state().page(), StoryId::from_static("about"));
    // Words typed are underlined in the titles.
    h.get_by_role_and_label(egui::accesskit::Role::SearchInput, "Filter pages")
        .click();
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    h.event(egui::Event::Text("tool".into()));
    h.run();
    h.run();
    unveil(&mut h);
    shot::passed(h.try_shot_of("pages-filtered-pop-dark", shot::bars(&h).side));
    // Nothing found says so.
    h.event(egui::Event::Text("zzz".into()));
    h.run();
    h.run();
    assert_eq!(h.query_all_by_label("No match").count(), 2);
    // Escape clears, a second one leaves the field; `/` comes back.
    h.key_press(egui::Key::Escape);
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    h.run();
    assert!(listed(&h).len() > 2);
    h.key_press(egui::Key::Slash);
    h.event(egui::Event::Text("/".into()));
    h.run();
    h.run();
    h.event(egui::Event::Text("slid".into()));
    h.run();
    h.run();
    let snap = h.state().app.handle().debug_snapshot();
    assert_eq!(snap["trees"]["gallery.pages"]["filter"], "slid");
    // `/` typed nothing: the field holds what came after.
    assert!(
        listed(&h).contains(&"Sliders".to_string()),
        "{:?}",
        listed(&h)
    );
}

#[test]
fn the_selection_page_shares_one_selection_between_a_tree_a_list_and_a_canvas() {
    use egui_pop::api::selection::{CMD_BACK, SELECTION, SelectionItem};
    use egui_pop::model::commands::Origin;
    use egui_pop_gallery::pages::selection::ENTITIES;
    let mut h = harness(options("pop-dark", Density::Comfortable, "selection"));
    h.run();
    let app = h.state().app.handle().clone();
    let service = app.service(&SELECTION).expect("the selection plugin");
    let ids = |s: &egui_pop::api::selection::SelectionService| {
        s.items()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };
    // Each entity is in the tree and in the list; the list is the right one.
    let list_row = |h: &Harness<'_, Gallery>, name: &str| {
        let rows: Vec<_> = h.query_all_by_label(name).collect();
        assert_eq!(rows.len(), 2, "{name} in the tree and the list");
        rows.into_iter()
            .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
            .unwrap()
            .rect()
            .center()
    };
    let at = list_row(&h, "Point B");
    h.hover_at(at);
    h.run();
    assert_eq!(
        service.hovered(),
        Some(SelectionItem::from("world/points/b"))
    );
    assert!(h.query_by_label("Hovered: Point B").is_some());
    h.query_all_by_label("Point B")
        .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .click();
    h.run();
    assert_eq!(ids(&service), ["world/points/b"]);
    assert!(h.query_by_label("Selected: Point B").is_some());
    // The tree adds with Ctrl.
    h.query_all_by_label("Camera")
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .click_modifiers(egui::Modifiers::COMMAND);
    h.run();
    assert_eq!(ids(&service), ["world/points/b", "world/camera"]);
    // A plain click on a dot of the canvas selects its entity alone.
    let r = h.get_by_label("Entities on a canvas").rect();
    let (path, _, p) = ENTITIES[4];
    let dot = egui::pos2(
        r.left() + 16.0 + p[0] * (r.width() - 32.0),
        r.top() + 16.0 + p[1] * (r.height() - 32.0),
    );
    h.hover_at(dot);
    h.run();
    assert_eq!(service.hovered(), Some(SelectionItem::from(path)));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: dot,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run();
    assert_eq!(ids(&service), [path]);
    // Back to the selection before.
    let out = h
        .state_mut()
        .app
        .run(&CMD_BACK, serde_json::Value::Null, Origin::User);
    assert!(matches!(out.now(), Some(Ok(_))));
    h.run();
    assert_eq!(ids(&service), ["world/points/b", "world/camera"]);
    assert!(h.query_by_label("Selected: Point B, Camera").is_some());
}

#[test]
fn the_timeline_page_shows_a_timeline_per_scale_and_takes_its_keys() {
    use egui::accesskit::Role;
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "timeline"));
        h.run();
        results.add(h.try_page_shot(format!("timeline-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "timeline"));
    h.run();
    let value = |h: &Harness<'_, Gallery>, label: &str| {
        h.get_by_role_and_label(Role::Slider, label)
            .accesskit_node()
            .value()
    };
    assert_eq!(value(&h, "Recording").as_deref(), Some("0:12.000"));
    assert_eq!(value(&h, "Video").as_deref(), Some("00:00:50:00"));
    assert_eq!(value(&h, "Track").as_deref(), Some("34.3.000"));
    // On the track: Up goes back to the Drop, L twice asks for double speed,
    // I and O after a bar's step set a new range.
    h.get_by_role_and_label(Role::Slider, "Track").focus();
    h.run();
    for (modifiers, key) in [
        (egui::Modifiers::NONE, egui::Key::ArrowUp),
        (egui::Modifiers::NONE, egui::Key::I),
        (egui::Modifiers::SHIFT, egui::Key::ArrowRight),
        (egui::Modifiers::SHIFT, egui::Key::ArrowRight),
        (egui::Modifiers::NONE, egui::Key::O),
        (egui::Modifiers::NONE, egui::Key::L),
        (egui::Modifiers::NONE, egui::Key::L),
    ] {
        h.key_press_modifiers(modifiers, key);
        h.run();
    }
    assert_eq!(value(&h, "Track").as_deref(), Some("35.1.000"));
    let snap = h.state().app.handle().debug_snapshot();
    let track = &snap["timeline"]["timelines"]["beats"];
    assert_eq!(
        track["range"]["text"],
        serde_json::json!(["33.1.000", "35.1.000"]),
        "{track}"
    );
    assert_eq!(
        (track["play"].as_str(), track["speed"].as_f64()),
        (Some("playing"), Some(2.0))
    );
    assert_eq!(track["selected"], 3);
    results.add(h.try_page_shot("timeline-keys-pop-dark"));
}

#[test]
fn the_dj_page_sets_hot_cues_loops_and_syncs_a_deck_from_its_keys() {
    use egui::accesskit::Role;
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "dj"));
        h.run();
        results.add(h.try_page_shot(format!("dj-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "dj"));
    h.run();
    let value = |h: &Harness<'_, Gallery>, label: &str| {
        h.get_by_role_and_label(Role::Slider, label)
            .accesskit_node()
            .value()
    };
    assert_eq!(value(&h, "Deck A").as_deref(), Some("34.3.480"));
    assert_eq!(value(&h, "Deck B").as_deref(), Some("1.2.240"));
    assert_eq!(h.query_all_by_label("128.00 BPM").count(), 1);
    // On deck B: S syncs it to deck A (its tempo, and half a beat in as
    // A is); 3 sets a hot cue on the nearest beat, a bar on, 3 jumps back
    // to it; [ starts a loop of four beats there, [ again halves it;
    // Shift+4 clears the fourth cue; L plays.
    h.get_by_role_and_label(Role::Slider, "Deck B").focus();
    h.run();
    for (modifiers, key) in [
        (egui::Modifiers::NONE, egui::Key::S),
        (egui::Modifiers::NONE, egui::Key::Num3),
        (egui::Modifiers::SHIFT, egui::Key::ArrowRight),
        (egui::Modifiers::NONE, egui::Key::Num3),
        (egui::Modifiers::NONE, egui::Key::OpenBracket),
        (egui::Modifiers::NONE, egui::Key::OpenBracket),
        (egui::Modifiers::SHIFT, egui::Key::Num4),
        (egui::Modifiers::NONE, egui::Key::L),
    ] {
        h.key_press_modifiers(modifiers, key);
        h.run();
    }
    assert_eq!(h.query_all_by_label("128.00 BPM").count(), 2);
    assert_eq!(value(&h, "Deck B").as_deref(), Some("1.3.000"));
    let snap = h.state().app.handle().debug_snapshot();
    let b = &snap["timeline"]["timelines"]["deck-b"];
    let cues: Vec<_> = b["markers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| (m["label"].as_str().unwrap(), m["text"].as_str().unwrap()))
        .collect();
    assert_eq!(cues, [("1", "1.1.000"), ("3", "1.3.000")], "{b}");
    assert_eq!(b["markers"][1]["color"], "#e8c52c");
    assert_eq!(
        b["range"]["text"],
        serde_json::json!(["1.3.000", "2.1.000"]),
        "{b}"
    );
    assert_eq!(b["looping"], true);
    assert_eq!(b["play"], "playing");
    // The song stays one clip, whatever the keys did.
    assert_eq!(b["tracks"][0]["clips"].as_array().unwrap().len(), 1);
    results.add(h.try_page_shot("dj-keys-pop-dark"));
}

#[test]
fn the_dj_decks_waveform_is_dragged_nudged_and_stepped_by_the_wheel() {
    use egui::accesskit::Role;
    use egui::{Pos2, vec2};
    let mut results = egui_kittest::SnapshotResults::new();
    let mut h = harness(options("pop-dark", Density::Comfortable, "dj"));
    h.run();
    let deck_b = |h: &Harness<'_, Gallery>| {
        h.state().app.handle().debug_snapshot()["timeline"]["timelines"]["deck-b"].clone()
    };
    let seconds = |h: &Harness<'_, Gallery>| deck_b(h)["playhead"]["seconds"].as_f64().unwrap();
    let rect = h.get_by_role_and_label(Role::Slider, "Deck B").rect();
    let (x, y) = (rect.center().x, rect.bottom() - 16.0);
    // Paused, the waveform dragged 120 points to the left: the playhead
    // stays in the middle, the song moves on under it.
    let before = seconds(&h);
    let view = &deck_b(&h)["view"];
    let middle = view["start"].as_f64().unwrap() + view["duration"].as_f64().unwrap() / 2.0;
    assert!((middle - before).abs() < 1e-6, "{view}");
    h.drag_at(Pos2::new(x, y));
    h.run();
    for dx in [-60.0, -120.0] {
        h.hover_at(Pos2::new(x + dx, y));
        h.run();
    }
    h.drop_at(Pos2::new(x - 120.0, y));
    h.run();
    let dragged = seconds(&h);
    assert!(dragged > before + 0.5, "{before} -> {dragged}");
    assert_eq!(deck_b(&h)["tracks"][0]["clips"][0]["seconds"], 0.0);
    // The wheel steps it a beat at a time, onto the grid.
    h.hover_at(Pos2::new(x, y));
    h.run();
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: vec2(0.0, -2.0),
        modifiers: egui::Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    h.run();
    let text = deck_b(&h)["playhead"]["text"].as_str().unwrap().to_string();
    assert!(text.ends_with(".000"), "{text}");
    // Play (the transport's, `timeline.toggle_play`), then a drag nudges.
    h.get_by_role_and_label(Role::Button, "Play").click();
    h.run();
    h.run();
    assert_eq!(deck_b(&h)["play"], "playing");
    let playing = seconds(&h);
    h.drag_at(Pos2::new(x, y));
    h.run();
    for dx in [-40.0, -80.0] {
        h.hover_at(Pos2::new(x + dx, y));
        h.run();
    }
    h.drop_at(Pos2::new(x - 80.0, y));
    h.run();
    let nudged = seconds(&h);
    assert!(nudged > playing, "{playing} -> {nudged}");
    assert_eq!(
        (deck_b(&h)["play"].as_str(), deck_b(&h)["speed"].as_f64()),
        (Some("playing"), Some(1.0))
    );
    results.add(h.try_page_shot("dj-drag-pop-dark"));
    // Cue while playing: back to the cue point (the start), paused.
    h.query_all_by_label("Cue").nth(1).unwrap().click();
    h.run();
    assert_eq!(deck_b(&h)["play"], "paused");
}

#[test]
fn the_editor_pages_transport_runs_the_keys_commands() {
    use egui::accesskit::Role;
    let mut results = egui_kittest::SnapshotResults::new();
    let mut h = harness(options("pop-dark", Density::Comfortable, "editor"));
    h.run();
    let seq = |h: &Harness<'_, Gallery>| {
        h.state().app.handle().debug_snapshot()["timeline"]["timelines"]["sequence"].clone()
    };
    let click = |h: &mut Harness<'_, Gallery>, name: &str| {
        h.get_by_role_and_label(Role::Button, name).click();
        h.run();
        h.run();
    };
    for (button, text) in [
        ("Go to end", "00:01:00:00"),
        ("Step back", "00:00:59:24"),
        ("Go to start", "00:00:00:00"),
        ("Step forward", "00:00:00:01"),
    ] {
        click(&mut h, button);
        assert_eq!(seq(&h)["playhead"]["text"], text, "{button}");
    }
    click(&mut h, "Play backward");
    assert_eq!(seq(&h)["speed"], -1.0);
    click(&mut h, "Stop");
    assert_eq!(seq(&h)["play"], "paused");
    click(&mut h, "Play");
    assert_eq!(seq(&h)["play"], "playing");
    click(&mut h, "Pause");
    assert_eq!(seq(&h)["play"], "paused");
    click(&mut h, "Loop");
    assert_eq!(seq(&h)["looping"], true);
    // The tooltips name the keys.
    h.get_by_role_and_label(Role::Button, "Play backward")
        .hover();
    h.run_steps(45);
    assert!(h.query_by_label("Play backward (J)").is_some());
    results.add(h.try_page_shot("editor-transport-pop-dark"));
}

#[test]
fn the_editor_page_splits_at_the_playhead_and_ripple_deletes() {
    use egui::accesskit::Role;
    use egui_pop::model::commands::Origin;
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "editor"));
        h.run();
        results.add(h.try_page_shot(format!("editor-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "editor"));
    h.run();
    let seq = |h: &Harness<'_, Gallery>| {
        h.state().app.handle().debug_snapshot()["timeline"]["timelines"]["sequence"].clone()
    };
    let spans = |seq: &serde_json::Value, row: usize| -> Vec<(u64, f64, f64)> {
        seq["tracks"][row]["clips"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                (
                    c["id"].as_u64().unwrap(),
                    c["seconds"].as_f64().unwrap(),
                    c["end"].as_f64().unwrap(),
                )
            })
            .collect()
    };
    // Ctrl+K with nothing selected: every clip under the playhead (14 s)
    // splits there, V2's, V1's and A1's, in one step.
    h.get_by_role_and_label(Role::Slider, "Sequence").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    let s = seq(&h);
    assert_eq!(
        spans(&s, 2),
        [
            (2, 0.0, 14.0),
            (10, 14.0, 18.0),
            (3, 18.0, 28.0),
            (4, 28.0, 50.0)
        ],
        "{s}"
    );
    assert_eq!(s["tracks"][2]["clips"][1]["offset"], 26.0);
    assert_eq!(spans(&s, 1), [(5, 10.0, 14.0), (9, 14.0, 16.0)]);
    assert_eq!(spans(&s, 3)[1], (11, 14.0, 18.0));
    // The second half of V1's interview, removed with Shift+Delete: the
    // clips after it on V1 move back by its four seconds; A1 stays.
    h.get_by_role_and_label(
        Role::Button,
        "Clip Interview on V1, 00:00:14:00 to 00:00:18:00",
    )
    .click();
    h.run();
    h.get_by_role_and_label(Role::Slider, "Sequence").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Delete);
    h.run();
    let rippled = [(2, 0.0, 14.0), (3, 14.0, 24.0), (4, 24.0, 46.0)];
    assert_eq!(spans(&seq(&h), 2), rippled);
    assert_eq!(spans(&seq(&h), 3)[2], (7, 28.0, 50.0));
    // Ctrl+Z puts it back, in one step; Ctrl+Y does it again.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    h.run();
    assert_eq!(spans(&seq(&h), 2)[1], (10, 14.0, 18.0));
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Y);
    h.run();
    h.run();
    assert_eq!(spans(&seq(&h), 2), rippled);
    // An agent splits the score at 40 s: the new clip's id is answered.
    let out = h.state_mut().app.run(
        &egui_pop::views::timeline::CMD_SPLIT_CLIP,
        serde_json::json!({ "timeline": "sequence", "id": 8, "time": "00:00:40:00" }),
        Origin::User,
    );
    let answer = out.now().unwrap().unwrap();
    assert_eq!(answer["added"], serde_json::json!([12]));
    h.run();
    assert_eq!(spans(&seq(&h), 4), [(8, 16.0, 40.0), (12, 40.0, 56.0)]);
    // O marks the out point at the playhead; L twice asks for double speed.
    h.get_by_role_and_label(Role::Slider, "Sequence").focus();
    h.run();
    for key in [egui::Key::O, egui::Key::L, egui::Key::L] {
        h.key_press(key);
        h.run();
    }
    let s = seq(&h);
    assert_eq!(
        s["range"]["text"],
        serde_json::json!(["00:00:08:00", "00:00:14:00"]),
        "{s}"
    );
    assert_eq!(s["speed"], 2.0);
    results.add(h.try_page_shot("editor-keys-pop-dark"));
}

#[test]
fn the_tracks_page_shows_clips_that_the_keys_select_move_and_trim() {
    use egui::accesskit::Role;
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "tracks"));
        h.run();
        results.add(h.try_page_shot(format!("tracks-{theme}")));
    }
    let mut h = harness(options("pop-dark", Density::Comfortable, "tracks"));
    h.run();
    h.get_by_role_and_label(
        Role::Button,
        "Clip Wide shot on V1, 00:00:00:00 to 00:00:12:00",
    );
    // Shift+Down from nothing: the clip at the playhead (9 s) on the first
    // track holding one, the titles; again, V2's nearest, then V1's.
    h.get_by_role_and_label(Role::Slider, "Edit").focus();
    h.run();
    for (modifiers, key) in [
        (egui::Modifiers::SHIFT, egui::Key::ArrowDown),
        (egui::Modifiers::SHIFT, egui::Key::ArrowDown),
        (egui::Modifiers::SHIFT, egui::Key::ArrowDown),
        // Its end to the playhead, then the next clip, moved a frame on.
        (egui::Modifiers::NONE, egui::Key::CloseBracket),
        (egui::Modifiers::NONE, egui::Key::PageDown),
        (egui::Modifiers::COMMAND, egui::Key::ArrowRight),
    ] {
        h.key_press_modifiers(modifiers, key);
        h.run();
    }
    let snap = h.state().app.handle().debug_snapshot();
    let edit = &snap["timeline"]["timelines"]["edit"];
    let v1 = &edit["tracks"][2];
    assert_eq!(v1["name"], "V1", "{edit}");
    assert_eq!(
        v1["clips"][0]["text"],
        serde_json::json!(["00:00:00:00", "00:00:09:00"]),
        "{v1}"
    );
    assert_eq!(v1["clips"][1]["label"], "Close-up");
    assert_eq!(v1["clips"][1]["seconds"], 12.04);
    assert_eq!(edit["selected_clips"], serde_json::json!([4]));
    assert!(h.query_by_label("selected: Close-up").is_some());
    results.add(h.try_page_shot("tracks-keys-pop-dark"));
}

/// Picks a mode in the file browser's switcher, a menu beyond four modes.
fn pick_browser_mode(h: &mut Harness<'_, Gallery>, label: &str) {
    h.get_by_role_and_label(egui::accesskit::Role::ComboBox, "View mode")
        .click();
    h.run();
    h.get_all_by_label(label).last().unwrap().click();
    h.run();
}

#[test]
fn the_file_browser_page_shows_the_filmstrip_and_the_columns() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "file-browser"));
    h.run();
    pick_browser_mode(&mut h, "Filmstrip");
    h.get_by_label("harbour.png").click();
    for _ in 0..3 {
        settle_thumbnails(&mut h);
    }
    egui_pop_test::assert_all_named(&h);
    h.page_shot("file-browser-filmstrip-pop-dark");
    pick_browser_mode(&mut h, "Columns");
    // The focus kept: the next column shows its thumbnail.
    for _ in 0..3 {
        settle_thumbnails(&mut h);
    }
    egui_pop_test::assert_all_named(&h);
    h.page_shot("file-browser-columns-pop-dark");
}

#[test]
fn the_file_browser_page_shows_the_carousel_and_the_agenda() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "file-browser"));
    h.run();
    pick_browser_mode(&mut h, "Carousel");
    h.get_by_label("harbour.png").click();
    for _ in 0..3 {
        settle_thumbnails(&mut h);
    }
    egui_pop_test::assert_all_named(&h);
    assert!(h.query_by_label("lighthouse.jpg").is_some(), "a neighbour");
    h.page_shot("file-browser-carousel-pop-dark");
    pick_browser_mode(&mut h, "Agenda");
    for _ in 0..3 {
        settle_thumbnails(&mut h);
    }
    egui_pop_test::assert_all_named(&h);
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Heading, "No date")
            .is_some(),
        "the folders, without a time"
    );
    h.page_shot("file-browser-agenda-pop-dark");
}

#[test]
fn the_file_browser_page_groups_its_agenda_by_month_and_collapses_a_group() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "file-browser"));
    h.run();
    pick_browser_mode(&mut h, "Agenda");
    h.get_by_label("Month").click();
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::Heading, "No date")
        .click();
    for _ in 0..3 {
        settle_thumbnails(&mut h);
    }
    egui_pop_test::assert_all_named(&h);
    h.page_shot("file-browser-agenda-months-pop-dark");
}

#[test]
fn the_file_browser_page_lights_the_folder_a_drag_is_over_and_takes_the_drop() {
    use egui_pop::api::files::browser::DraggedPaths;
    let mut h = harness(options("pop-dark", Density::Comfortable, "file-browser"));
    h.run();
    pick_browser_mode(&mut h, "Details");
    for _ in 0..3 {
        settle_thumbnails(&mut h);
    }
    let over = h.get_by_label("2026").rect().center();
    egui::DragAndDrop::set_payload(
        &h.ctx,
        DraggedPaths(vec![std::path::PathBuf::from("/elsewhere/new.jpg")]),
    );
    h.hover_at(over);
    h.run();
    // The catalogue isolates the folder's name: matched by its parts.
    let caption = h
        .query_by_label_contains("Drop into")
        .and_then(|n| n.accesskit_node().value().or(n.accesskit_node().label()))
        .unwrap_or_default();
    assert!(caption.contains("2026"), "the caption: {caption:?}");
    egui_pop_test::assert_all_named(&h);
    h.page_shot("file-browser-drop-pop-dark");
    h.event(egui::Event::PointerButton {
        pos: over,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.run();
    assert!(
        h.query_by_label_contains("Last drop: 1 file(s) into")
            .is_some()
    );
}

#[test]
fn the_places_page_in_every_pop_theme() {
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in POP_THEMES {
        let mut h = harness(options(theme, Density::Comfortable, "places"));
        h.run();
        results.add(h.try_page_shot(format!("places-{theme}")));
    }
}

/// A chosen item that has the keyboard shows both: the selected fill,
/// and the focus outline over it, the outline standing out from the fill
/// (3:1, as WCAG asks of a focus indicator).
#[test]
fn the_places_page_shows_a_focused_chosen_item_filled_and_outlined() {
    use egui_pop::core::kit::{Kit, State};
    fn luminance(c: egui::Color32) -> f32 {
        let lin = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }
    let mut results = egui_kittest::SnapshotResults::new();
    for theme in ["pop-dark", "pop-light"] {
        let mut h = harness(options(theme, Density::Comfortable, "places"));
        h.run();
        // Studio sits below the Cameras section, past the window's foot:
        // brought into view first, so the click lands on it.
        h.get_by_label("Studio, !").scroll_to_me();
        h.run();
        // Studio, chosen by a click (the pointer stays on it), then given
        // the keyboard.
        h.get_by_label("Studio, !").click();
        h.run();
        h.get_by_label("Studio, !").focus();
        h.run();
        // The pointer on it again (the focus moved nothing): its hover
        // must not cover the choice.
        h.get_by_label("Studio, !").hover();
        h.run();
        let studio = h.get_by_label("Studio, !");
        assert!(studio.is_focused());
        assert_eq!(
            studio.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        let rect = studio.rect().expand(4.0);
        results.add(h.try_shot_of(format!("places-focused-chosen-{theme}"), rect));
        // The outline over the fill (laid on the panel's background).
        let kit = Kit::of(&h.ctx);
        let b = kit
            .selectable_row
            .style(State::SELECTED.with(State::FOCUS, true));
        assert!(b.ring_width > 0.0, "{theme}: a focus outline");
        let under = h.ctx.global_style().visuals.panel_fill;
        let fill = under.blend(b.fill);
        let ring = fill.blend(b.ring_color);
        let (a, z) = (luminance(ring), luminance(fill));
        let ratio = (a.max(z) + 0.05) / (a.min(z) + 0.05);
        assert!(
            ratio >= 3.0,
            "{theme}: the focus outline over the selected fill is {ratio:.2}:1"
        );
        // Painted so, the pointer still on the row: the theme's hover has
        // a fill of its own, which must not cover the selected one. Read
        // inside the row's end, mid-height (clear of its border, text and
        // pin).
        let hover = under.blend(kit.selectable_row.style(State::HOVER).fill);
        assert_ne!(
            hover, fill,
            "{theme}: a hover fill told from the selected one"
        );
        let row = h.get_by_label("Studio, !").rect();
        assert!(row.contains(h.ctx.input(|i| i.pointer.hover_pos()).unwrap()));
        let image = h.render().expect("render");
        let ppp = h.ctx.pixels_per_point();
        let at = |x: f32, y: f32| image.get_pixel((x * ppp) as u32, (y * ppp) as u32).0;
        let px = at(row.right() - 2.5, row.center().y);
        let near = |c: egui::Color32| {
            px.iter()
                .zip(c.to_array())
                .take(3)
                .all(|(a, b)| a.abs_diff(b) <= 6)
        };
        assert!(
            near(fill),
            "{theme}: the selected fill under the pointer, got {px:?}, fill {fill:?}, hover {hover:?}"
        );
    }
}

#[test]
fn the_places_page_pins_folds_and_gives_the_app_its_room() {
    use egui::accesskit::{Role, Toggled};
    let mut h = harness(options("pop-dark", Density::Comfortable, "places"));
    h.run();
    // Why in a word, on the item: its line is its description, its state
    // mark said with its name.
    let studio = h.get_by_label("Studio, !");
    assert_eq!(studio.accesskit_node().role(), Role::Button);
    assert_eq!(
        studio.accesskit_node().data().description(),
        Some("needs reconnecting")
    );
    // The keyboard reaches an item's pin after the item.
    h.get_by_label("Studio, !").focus();
    h.run();
    h.key_press(egui::Key::ArrowDown);
    h.run();
    assert!(
        h.get_all_by_label("Add to favourites")
            .last()
            .expect("Studio's pin")
            .is_focused()
    );
    // An empty section says what it lacks.
    assert!(h.query_by_label("No cards").is_some());
    // The chosen account's albums sit under it.
    assert!(h.query_by_label("Summer").is_some());
    h.get_by_label("Family").click();
    h.run();
    assert!(h.query_by_label("Last: chose the album Family").is_some());
    // A pin adds the account to Favourites.
    let pins = h.query_all_by_label("Add to favourites").count();
    h.get_all_by_label("Add to favourites")
        .last()
        .expect("Studio's pin")
        .click();
    h.run();
    assert!(h.query_by_label("Last: pinned Studio").is_some());
    assert_eq!(h.query_all_by_label("Add to favourites").count(), pins - 1);
    assert!(
        h.get_all_by_label("Remove from favourites")
            .all(|n| n.accesskit_node().toggled() == Some(Toggled::True))
    );
    // History's fold is the page's: Left folds it while its band has the
    // keyboard, and its past imports go.
    h.get_all_by_label("Import again")
        .next()
        .expect("an import")
        .click();
    h.run();
    assert!(
        h.query_by_label("Last: import again: 12 November, 214 photos")
            .is_some()
    );
    // The band, not the gallery's History page in its list.
    let band = |h: &Harness<'_, Gallery>| {
        h.get_all_by_label("History")
            .find(|n| n.accesskit_node().data().is_expanded().is_some())
            .expect("History's band")
            .accesskit_node()
            .data()
            .is_expanded()
    };
    h.get_all_by_label("History")
        .find(|n| n.accesskit_node().data().is_expanded().is_some())
        .expect("History's band")
        .focus();
    h.run();
    h.key_press(egui::Key::ArrowLeft);
    h.run();
    assert_eq!(band(&h), Some(false));
    assert_eq!(h.query_all_by_label("Import again").count(), 0);
    assert!(h.query_by_label("Last: folded history").is_some());
}

/// The Library column's top rows sit in an untitled section: no heading,
/// no fold band, one group named for screen readers.
#[test]
fn the_places_page_shows_an_untitled_section_without_a_heading() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "places"));
    h.run();
    assert!(
        h.query_by_role_and_label(Role::Heading, "Library")
            .is_none(),
        "no heading drawn"
    );
    let group = h.get_by_role_and_label(Role::Group, "Library");
    assert!(group.query_by_label("All photos").is_some());
    h.get_by_label("All photos").click();
    h.run();
    assert!(h.query_by_label("Last: scoped to all photos").is_some());
    assert_eq!(
        h.get_by_label("All photos").accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
}

/// A detected camera shows its photo in its icon's place: an in-memory
/// PNG behind a `bytes://` URI, decoded by the image loaders, the item
/// still named by its name and described by its line.
#[test]
fn the_places_page_shows_a_camera_by_its_photo() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "places"));
    h.run();
    // The loaders may decode on a thread: frames until the photo is in.
    let uri = "bytes://gallery/places/camera.png";
    let loaded = |h: &Harness<'_, Gallery>| {
        matches!(
            h.ctx.try_load_texture(
                uri,
                egui::TextureOptions::default(),
                egui::SizeHint::default()
            ),
            Ok(egui::load::TexturePoll::Ready { .. })
        )
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !loaded(&h) {
        assert!(
            std::time::Instant::now() < deadline,
            "the camera's photo loads"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.run();
    }
    h.run();
    let camera = h.get_by_label("EOS R6");
    assert_eq!(camera.accesskit_node().role(), Role::Button);
    assert_eq!(
        camera.accesskit_node().data().description(),
        Some("412 photos")
    );
    let rect = camera.rect().expand(4.0);
    let mut results = egui_kittest::SnapshotResults::new();
    results.add(h.try_shot_of("places-camera-photo", rect));
}

/// The Library's folders tree draws its indent guides while the pointer
/// is over the panel, the hovered row's parent's guide lit, and its
/// compacted chain underlines the folder under the pointer, clicked apart.
#[test]
fn the_places_page_shows_indent_guides_on_hover_and_a_segmented_row() {
    use egui::accesskit::Role;
    let mut h = harness(options("pop-dark", Density::Comfortable, "places"));
    h.run();
    let trip = h.get_by_label("Summer trip").rect();
    let disk = h.get_by_label("Photos disk").rect();
    let fuji = h
        .get_all_by_label("raw / fuji")
        .find(|n| n.accesskit_node().role() == Role::Link)
        .expect("the segment fuji")
        .rect();
    let tree = disk.union(fuji).expand(6.0);
    let tree = tree.with_min_x(tree.left() - 24.0);
    let mut results = egui_kittest::SnapshotResults::new();
    h.hover_at(trip.center());
    h.run();
    results.add(h.try_shot_of("places-tree-guides", tree));
    h.hover_at(fuji.center());
    h.run();
    results.add(h.try_shot_of("places-tree-segment-hover", tree));
    h.drag_at(fuji.center());
    h.run();
    h.drop_at(fuji.center());
    h.run();
    assert!(
        h.query_by_label("Last: scoped folders to disk/raw/fuji")
            .is_some()
    );
}

/// The debug page's notice, placed by the application on the kit's
/// popover surface (`ui.popover`): its own area, outside the overlay
/// stack, so Escape and a click outside leave it alone.
#[test]
fn the_debug_page_shows_a_notice_the_app_places_on_the_popover_surface() {
    let mut h = harness(options("pop-dark", Density::Comfortable, "debug"));
    h.run();
    assert!(
        h.query_by_label("A notice the app placed itself.")
            .is_none()
    );
    h.get_by_label("Show a notice placed by the app").click();
    h.run();
    assert!(
        h.query_by_label("A notice the app placed itself.")
            .is_some()
    );
    assert!(
        egui_pop::core::overlay::stack(&h.ctx).is_empty(),
        "no overlay of egui-pop's opened"
    );
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(
        h.query_by_label("A notice the app placed itself.")
            .is_some()
    );
}
