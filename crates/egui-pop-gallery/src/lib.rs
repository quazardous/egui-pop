//! The egui-pop gallery: a catalogue application with no purpose of its
//! own, built as an egui-pop plugin application. Every page is a plugin
//! contributing a story; the shell plugin lists them in the side bar,
//! draws the page in the main zone and its playground in the inspector,
//! and puts the theme switchers in the top bar.
//!
//! Pages: the theme overview, the token table, the theme editor and
//! egui's built-in widgets (plain functions reused by the snapshot tests); zones and
//! blocks (one plugin replacing, extending and wrapping another's
//! blocks); the application's history (its panel, a click jumping to a
//! step); settings applied live; translations; the clipboard (typed
//! items between widgets, paste special); links (one policy, the
//! confirmation, an agent's request); the viewer (help pages, find,
//! zoom, remote images once allowed); the platform services
//! (simulated unless `--platform`); the debug bridge; Help > About, and
//! the Help menu's links to the repository and the docs.

use std::io::Write as _;

use egui::Ui;
use egui_pop::api::{App, AppBuilder, BuildError};
use egui_pop::model::commands::Origin;
use egui_pop::model::ids::{PluginId, StoryId};
use egui_pop::model::keymap::{KeymapDoc, Layer};
use egui_pop::model::keymap_schema;
use egui_pop::model::values::{SettingsDoc, settings_schema};
use egui_pop::theme::ThemeSpec;

pub mod host;
mod options;
pub mod pages;
pub mod rerun_like;
pub mod shell;

pub use options::{DEFAULT_SIZE, Options, USAGE};

use pages::story::PagePlugin;

/// The window title, also printed in the start-up line.
pub const TITLE: &str = "egui-pop gallery";

/// The pages, as named on the command line.
pub const PAGES: [&str; 78] = [
    "overview",
    "tokens",
    "builtins",
    "scoped",
    "theme-editor",
    "fonts",
    "icons",
    "indicators",
    "notes",
    "notices",
    "sections",
    "folds",
    "motion",
    "values",
    "history",
    "sliders",
    "faders",
    "compact",
    "ramps",
    "regions",
    "inputs",
    "menus",
    "toolbars",
    "dialogs",
    "files",
    "file-browser",
    "places",
    "toasts",
    "tips",
    "about",
    "progress",
    "placeholders",
    "viewport",
    "viewport-labels",
    "navigator",
    "images",
    "grading",
    "cursors",
    "drag-ghosts",
    "node-graph",
    "graph-file",
    "display",
    "preview",
    "tree",
    "list-items",
    "table",
    "plot",
    "plot-time",
    "text-log",
    "library",
    "timeline",
    "tracks",
    "dj",
    "editor",
    "text-editor",
    "code-editor",
    "terminal",
    "zones",
    "workbench",
    "layout",
    "palettes",
    "arrangements",
    "contexts",
    "clipboard",
    "links",
    "viewer",
    "strips",
    "jobs",
    "frame",
    "scale",
    "pointer",
    "platform",
    "settings",
    "i18n",
    "debug",
    "linked-panels",
    "selection",
    "roles",
];

/// The gallery's logo in its title bar: a small disc in two tones, made
/// once into a texture.
fn logo(ctx: &egui::Context) -> egui::ImageSource<'static> {
    let id = egui::Id::unique("gallery.logo");
    let texture = match ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        Some(t) => t,
        None => {
            const SIDE: usize = 32;
            let mut image = egui::ColorImage::filled([SIDE, SIDE], egui::Color32::TRANSPARENT);
            let c = (SIDE as f32 - 1.0) / 2.0;
            for y in 0..SIDE {
                for x in 0..SIDE {
                    let d = ((x as f32 - c).powi(2) + (y as f32 - c).powi(2)).sqrt();
                    let colour = if d <= c * 0.45 {
                        egui::Color32::from_rgb(0xF5, 0xF5, 0xF5)
                    } else if d <= c {
                        egui::Color32::from_rgb(0x3D, 0x7E, 0xD8)
                    } else {
                        continue;
                    };
                    image.pixels[y * SIDE + x] = colour;
                }
            }
            let t = ctx.load_texture("gallery.logo", image, egui::TextureOptions::LINEAR);
            ctx.data_mut(|d| d.insert_temp(id, t.clone()));
            t
        }
    };
    egui::ImageSource::Texture(egui::load::SizedTexture::from_handle(&texture))
}

/// The gallery's plugins.
pub fn builder(options: &Options) -> AppBuilder {
    let mut spec = ThemeSpec::new(options.theme.clone())
        .density(options.density)
        .reduced_motion(options.reduced_motion);
    spec.accent = options.accent.clone();
    let jobs_sim = pages::jobs::Sim::default();
    let waiting = host::Waiting::default();
    let builder = App::builder()
        .host(host::GalleryHost::new(waiting.clone()))
        .name("egui-pop gallery")
        // Its id, the window's too: what names it to others, such as the
        // `Referer` of the viewer's YouTube player.
        .app_id(pages::platform::APP_ID)
        .theme(spec)
        .shell_panel_size(
            egui_pop::api::workbench::PANEL_SIDE_BAR,
            shell::SIDE_BAR_WIDTH,
        )
        // The system's file chooser is a fallback: only when asked for
        // (`--system-file-chooser`), and refused under tests anyway.
        .system_file_chooser(options.system_file_chooser)
        // Wide gamut: a detached viewer's window is built transparent
        // where its own image surface can show through (Wayland).
        .transparent_panel_windows(options.wide_gamut)
        .plugins(egui_pop::api::DefaultPlugins)
        // The desktop's thumbnails in the file picker, for what egui-pop
        // does not preview itself.
        .plugin(egui_pop::platform::thumbnails::ThumbnailsPlugin::default())
        .plugin(egui_pop::mounts::MountsPlugin)
        .plugin(
            if options.own_frame {
                egui_pop::api::frame::FramePlugin::own()
            } else {
                egui_pop::api::frame::FramePlugin::system()
            }
            .layout_controls(true)
            // Its logo before its name, drawn by the frame's own block.
            .logo(logo),
        )
        .plugin(shell::Shell {
            first: StoryId::new(options.page.as_str()).unwrap_or(StoryId::from_static("overview")),
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.overview"),
            story: StoryId::from_static("overview"),
            title: "Theme overview",
            description: "Surfaces, text, accents, status colours, spacing and the contrast checks of the current theme.",
            group: "Theme",
            weight: 0,
            show: pages::overview::show,
            playground: Some(pages::overview::playground),
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.tokens"),
            story: StoryId::from_static("tokens"),
            title: "Tokens table",
            description: "Every token of the current theme: palette, roles and components.",
            group: "Theme",
            weight: 10,
            show: pages::tokens::show,
            playground: Some(pages::tokens::playground),
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.builtins"),
            story: StoryId::from_static("builtins"),
            title: "egui built-ins",
            description: "egui's own widgets, styled from the theme's tokens with no per-widget code.",
            group: "Theme",
            weight: 20,
            show: pages::builtins::show,
            playground: Some(pages::builtins::playground),
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.scoped"),
            story: StoryId::from_static("scoped"),
            title: "egui widgets by kit",
            description: "egui's own buttons, combo boxes and text fields, drawn by egui with a kit component's states set in a scope.",
            group: "Theme",
            weight: 25,
            show: pages::scoped::show,
            playground: None,
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.roles"),
            story: StoryId::from_static("roles"),
            title: "Layout by role",
            description: "The UiPop helpers: text roles, spacing by intent, cards and buttons by tone, rows and grids on one baseline, each read from the theme.",
            group: "Layout",
            weight: 200,
            show: pages::roles::show,
            playground: None,
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.regions"),
            story: StoryId::from_static("regions"),
            title: "Slot regions",
            description: "Read-outs and tool chips in named regions around and over an image (corners, edges, centre, overlay), each with an anchor, a gap and a priority; lower-priority cards fold when room runs out.",
            group: "Layout",
            weight: 201,
            show: pages::regions::show,
            playground: None,
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.icons"),
            story: StoryId::from_static("icons"),
            title: "Icons",
            description: "Icons by role, never by codepoint: drawn from the icon font, or painted.",
            group: "Components",
            weight: 30,
            show: pages::icons::show,
            playground: Some(pages::icons::playground),
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.indicators"),
            story: StoryId::from_static("indicators"),
            title: "Indicators",
            description: "Micro-indicators: dots and LEDs, badges, activity pips, flags, swatches and icons by state, passive or interactive, inline or on a widget, drawn by the kit.",
            group: "Components",
            weight: 31,
            show: pages::indicators::show,
            playground: Some(pages::indicators::playground),
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.notes"),
            story: StoryId::from_static("notes"),
            title: "Notes",
            description: "Inline messages in sentences, in every severity: a symbol named by its severity, text that wraps and can be selected, a reason, a hint, folded details, actions and a Copy button; announced when they appear.",
            group: "Components",
            weight: 31,
            show: pages::notes::show,
            playground: None,
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.sections"),
            story: StoryId::from_static("sections"),
            title: "Collapsible sections",
            description: "Sections stacked in a panel, each a band with its disclosure mark, title and count over its own scrolling rows: folded and opened, resized at the line between two, the layout remembered.",
            group: "Components",
            weight: 32,
            show: pages::sections::show,
            playground: Some(pages::sections::playground),
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.folds"),
            story: StoryId::from_static("folds"),
            title: "Folds",
            description: "Groups that fold inside a panel under their band (a title, a count, actions at the right end), and a hand-built tree's rows with their toggles, leaves lined up: by click, Left, Right, Space and Enter, kept by id.",
            group: "Components",
            weight: 33,
            show: pages::folds::show,
            playground: Some(pages::folds::playground),
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.motion"),
            story: StoryId::from_static("motion"),
            title: "Motion",
            description: "The motion clock (frozen in tests, still under reduced motion), the motion tokens and the busy delay.",
            group: "Progress and jobs",
            weight: 131,
            show: pages::motion::show,
            playground: None,
        })
        .plugin(pages::values::ValuesPage)
        .plugin(egui_pop::api::history_view::HistoryPlugin::default())
        .plugin(pages::history::HistoryPage)
        .plugin(pages::sliders::SlidersPage)
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.faders"),
            story: StoryId::from_static("faders"),
            title: "Faders and knobs",
            description: "The slider along the other axis (a strip of faders, up is more), a rotary knob (drag up or around, Shift finer, the wheel, double click to reset) in the layouts its room gives it, sliders shrinking to narrow slots, and a standalone section band.",
            group: "Components",
            weight: 46,
            show: pages::faders::show,
            playground: None,
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.ramps"),
            story: StoryId::from_static("ramps"),
            title: "Colour ramps",
            description: "Sliders and knobs with a colour for the minimum and one for the maximum, the value drawn in the colour between them (blended in Oklab): a white balance, a saturation, an exposure and a clipping warning, the colour at the value or the whole ramp on the track.",
            group: "Components",
            weight: 48,
            show: pages::ramps::show,
            playground: None,
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.compact"),
            story: StoryId::from_static("compact"),
            title: "Compact controls",
            description: "Controls for a slot of a given size with no label beside it, as a HUD's card or a property sheet lays them out: scrub fields, a text, a number and a choice in compact cells, a value's marks (changed, held, moved), value bars across and upright, and a fold's menu rows.",
            group: "Components",
            weight: 47,
            show: pages::compact::show,
            playground: None,
        })
        .plugin(pages::inputs::InputsPage)
        .plugin(pages::menus::MenusPage)
        .plugin(pages::toolbars::ToolbarsPage)
        .plugin(pages::dialogs::DialogsPage)
        .plugin(pages::files::FilesPage)
        .plugin(pages::file_browser::FileBrowserPage)
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.places"),
            story: StoryId::from_static("places"),
            title: "Places panel",
            description: "A panel of places as an import window's sources column (sections that fold, an empty line, a line under each item, a mark in a tone, pins, the app's room under items and sections) and, beside it, a Library's sources (nested items, a dimmed offline disk, one choice per scope, albums taking a dragged photo through a row hook); driven by the keyboard.",
            group: "Components",
            weight: 54,
            show: pages::places::show,
            playground: Some(pages::places::playground),
        })
        .plugin(pages::toasts::ToastsPage)
        .plugin(egui_pop::api::theme_editor::ThemeEditorPlugin)
        .plugin(pages::theme_editor::ThemeEditorPage)
        .plugin(pages::fonts::FontsPage)
        .plugin(egui_pop::api::tips::TipsPlugin)
        .plugin(pages::tips::TipsPage)
        // `.github/ISSUE_TEMPLATE/feature.yml`: Help > Suggest an idea fills it.
        .plugin(
            egui_pop::api::about::AboutPlugin::new(pages::about::info())
                .page(shell::report_page)
                .idea_form("feature.yml")
                // Report a problem attaches the last 5 minutes of the
                // journal, redacted, and shows it first.
                .journal(egui_pop::api::about::journal::RecorderConfig::default())
                .context("settings", egui_pop::api::about::changed_settings),
        )
        .plugin(pages::about::AboutPage)
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.placeholders"),
            story: StoryId::from_static("placeholders"),
            title: "Placeholders",
            description: "Skeletons standing in for loading content (no shimmer in tests nor under reduced motion), and empty states with their actions.",
            group: "Progress and jobs",
            weight: 133,
            show: pages::placeholders::show,
            playground: None,
        })
        .plugin(pages::progress::ProgressPage {
            waiting: waiting.clone(),
        })
        .plugin(pages::viewport::ViewportPage)
        .plugin(egui_pop::imaging::ImagingPlugin)
        .plugin(pages::navigator::NavigatorPage)
        .plugin(pages::grading::GradingPage)
        .plugin(pages::cursors::CursorsPage)
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.drag-ghosts"),
            story: StoryId::from_static("drag-ghosts"),
            title: "Drag ghosts",
            description: "What a drag carries under the pointer, from the kit: a photo's thumbnail, a stack of several with their count, an object's icon and name; the target's verdict as a symbol on its corner (add, move, copy, tag, link, or refused).",
            group: "Components",
            weight: 76,
            show: pages::drag_ghosts::show,
            playground: None,
        })
        .plugin(pages::node_graph::NodeGraphPage)
        .plugin(pages::graph_file::GraphFilePage)
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.images"),
            story: StoryId::from_static("images"),
            title: "Image widgets",
            description: "Thumbnails in a virtualised grid (an image, or its average colour until it is there) and a histogram from supplied bins, with clipping markers and a drag adjusting an exposure.",
            group: "Components",
            weight: 75,
            show: pages::images::show,
            playground: Some(pages::images::playground),
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.display"),
            story: StoryId::from_static("display"),
            title: "Wide gamut and HDR",
            description: "What a window draws for when the application wants Display P3 or HDR, what each surface carries, and the PQ and HLG curves.",
            group: "Components",
            weight: 77,
            show: pages::display::show,
            playground: None,
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.viewport-labels"),
            story: StoryId::from_static("viewport-labels"),
            title: "Labels over images",
            description: "Labels over a bright and a dark image: a translucent pill the image shows through (the kit's viewport-label), and an axis gizmo in the theme's axis colours.",
            group: "Components",
            weight: 76,
            show: pages::viewport_labels::show,
            playground: None,
        })
        .plugin(pages::preview::PreviewPage)
        .plugin(egui_pop::views::ViewsPlugin)
        .plugin(pages::tree::TreePage)
        .plugin(pages::list_items::ListItemsPage)
        .plugin(pages::table::TablePage)
        .plugin(egui_pop::views::plot::PlotPlugin)
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.plot"),
            story: StoryId::from_static("plot"),
            title: "Charts",
            description: "Plots on egui_plot in the kit's colours: a time series with a time cursor, a scatter and bars, each series in its slot of the categorical palette.",
            group: "Components",
            weight: 79,
            show: pages::plot::show,
            playground: Some(pages::plot::playground),
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.plot-time"),
            story: StoryId::from_static("plot-time"),
            title: "Plot over time",
            description: "A plot over a timeline's time: an x axis in seconds, timecode or bars and beats, the playhead as a time cursor dragged both ways, the looping range shaded, a stepped line, an error band, entity colours and every line's value at the pointer.",
            group: "Components",
            weight: 80,
            show: pages::plot_time::show,
            playground: Some(pages::plot_time::playground),
        })
        .plugin(PagePlugin {
            plugin: PluginId::from_static("gallery.text-log"),
            story: StoryId::from_static("text-log"),
            title: "Text log",
            description: "A text log on the data table, after Rerun's: time, entity, level and body columns, level chips and a text filter, the tail followed, the rows at the playhead highlighted and a click moving the playhead, multi-line bodies, a hundred thousand lines.",
            group: "Components",
            weight: 81,
            show: pages::text_log::show,
            playground: Some(pages::text_log::playground),
        })
        .plugin(egui_pop::views::library::LibraryPlugin)
        .plugin(pages::library::LibraryPage)
        .plugin(egui_pop::views::timeline::TimelinePlugin)
        .plugin(pages::timeline::TimelinePage)
        .plugin(pages::tracks::TracksPage)
        .plugin(pages::dj::DjPage)
        .plugin(pages::editor::EditorPage)
        .plugin(egui_pop::editors::EditorsPlugin)
        .plugin(pages::editors::TextPage)
        .plugin(pages::editors::CodeEditorPage)
        .plugin(egui_pop::editors::TerminalPlugin)
        .plugin(egui_pop::editors::JobConsolesPlugin)
        .plugin(pages::terminal::TerminalPage)
        .plugin(pages::zones::ZonesPage)
        .plugin(pages::zones::Extender)
        .plugin(pages::workbench::WorkbenchPage)
        .plugin(pages::linked::LinkedPage)
        .plugin(egui_pop::api::selection::SelectionPlugin)
        .plugin(pages::selection::SelectionPage)
        .plugin(pages::layout::LayoutPage)
        .plugin(pages::palettes::PalettesPage)
        .plugin(pages::arrangements::ArrangementsPage::default())
        .plugin(egui_pop::api::contexts::ContextsPlugin::default().root("All photos"))
        .plugin(pages::contexts::ContextsPage::default())
        .plugin(egui_pop::api::clipboard::ClipboardPlugin)
        .plugin(pages::clipboard::ClipboardPage)
        .plugin(pages::links::LinksPage)
        .plugin(pages::viewer::plugin())
        .plugin(pages::viewer::ViewerPage)
        .plugin(egui_pop::api::strips::StripsPlugin::default())
        .plugin(pages::strips::StripsPage)
        .plugin(jobs_plugin(&jobs_sim))
        .plugin(pages::jobs::JobsPage { sim: jobs_sim })
        .plugin(pages::notices::plugin())
        .plugin(pages::notices::NoticesPage)
        // A showcase for developers: devtools and the inspect mode are
        // there from the start, not behind a setting to find first.
        .plugin(
            egui_pop::api::devtools::DevtoolsPlugin::default()
                .describe(shell::inspect_rows)
                .on_by_default(true),
        )
        .plugin(pages::frame::FramePage)
        .plugin(pages::scale::ScalePage)
        .plugin(pages::pointer::PointerPage)
        .plugin(egui_pop::api::admin::AdminPlugin)
        .plugin(pages::settings::SettingsPage)
        .plugin(
            egui_pop::i18n::I18nPlugin::new()
                .catalogues(pages::i18n::CATALOGUES)
                .language(&options.lang)
                .env("EGUI_POP_LANG"),
        )
        .plugin(egui_pop::i18n::ShowKeys)
        .plugin(pages::i18n::I18nPage)
        .plugin(pages::debug::DebugPage);
    // The video page's widgets, read and driven by agents.
    #[cfg(feature = "video")]
    let builder = builder.plugin(egui_pop::views::video::VideoPlugin);
    // The agent socket behind its setting (Settings › Developer, off by
    // default), and the Agents page: the paired agents, their access,
    // revoking a pairing.
    #[cfg(not(target_arch = "wasm32"))]
    let builder = builder.plugin(egui_pop_agent::AgentPlugin::on_setting(
        egui_pop_agent::AgentSocket::new(),
    ));
    pages::platform::add(builder, options.platform, take_instance())
}

/// The jobs plugin, its commands answered by the jobs page's pretend
/// host.
fn jobs_plugin(sim: &pages::jobs::Sim) -> egui_pop::api::jobs::JobsPlugin {
    let sim = sim.clone();
    egui_pop::api::jobs::JobsPlugin::default()
        .run_locally(move |app, request, id| sim.answer(app, request, id))
}

static INSTANCE: std::sync::Mutex<Option<egui_pop::platform::instance::Instance>> =
    std::sync::Mutex::new(None);

/// Gives the gallery the single instance `main` made (with
/// `--platform`); the next build takes it.
pub fn set_instance(instance: egui_pop::platform::instance::Instance) {
    *INSTANCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(instance);
}

fn take_instance() -> Option<egui_pop::platform::instance::Instance> {
    INSTANCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
}

/// Where the workbench's layout is kept, in eframe's storage: a file on the
/// desktop, the browser's local storage on the web.
const LAYOUT_KEY: &str = "gallery.layout";

/// Where the settings changed from their default are kept, beside the
/// layout: the gallery gives the app no persistence directory, which a
/// web page has none of.
const SETTINGS_KEY: &str = "gallery.settings";

/// Where the user's keymap layer (the shortcuts rebound) is kept.
const KEYMAP_KEY: &str = "gallery.keymap";

/// The gallery application: the egui-pop app, and the options of a
/// scripted run.
#[derive(Debug)]
pub struct Gallery {
    pub app: App,
    frames: u64,
    quit_after: Option<u64>,
    /// The close was asked: the frames the window still draws while it
    /// closes neither count nor say `quit` again.
    quitting: bool,
    resize_to: Option<[f32; 2]>,
    announce: bool,
    dump_debug: bool,
    persists: bool,
    /// Built transparent for rounded corners: cleared to transparent.
    transparent: bool,
    /// The detached panel of a scripted run (`--detach`), reported on
    /// quitting with the main window.
    detached: Option<egui_pop::model::ids::PanelId>,
    /// `--focus-detached`: the scripted focus and typing in that window.
    focus: Option<ScriptFocus>,
}

/// A scripted run's focus and keys in a detached window
/// (`--focus-detached`, `--type`): the system is asked to focus the
/// window a quarter of the way through, the run says when the window has
/// it, then types into the window's field.
#[derive(Debug)]
struct ScriptFocus {
    window: egui::ViewportId,
    /// The frame the window first said it had the focus.
    focused_at: Option<u64>,
    /// The text still to type; typed once.
    text: Option<String>,
    /// Handed to [`TypeInto`] for the window's next pass.
    pending: std::sync::Arc<std::sync::Mutex<Option<String>>>,
}

/// Types a scripted run's text into a window: the text joins the input
/// of that window's next pass, as typed keys would, so it goes through
/// egui-pop's per-window focus and key routing (docs/upstream.md, the
/// focus plugin's workaround) to the window's focused field.
struct TypeInto {
    window: egui::ViewportId,
    pending: std::sync::Arc<std::sync::Mutex<Option<String>>>,
}

impl egui::Plugin for TypeInto {
    fn debug_name(&self) -> &'static str {
        "gallery.type_into"
    }

    fn input_hook(&mut self, _ctx: &egui::Context, input: &mut egui::RawInput) {
        if input.viewport_id != self.window {
            return;
        }
        if let Some(text) = egui_pop::core::lock(&self.pending).take() {
            input.events.push(egui::Event::Text(text));
        }
    }
}

impl Gallery {
    /// The gallery from eframe's creation context: [`Gallery::new`], and
    /// the image viewport's GPU path on eframe's wgpu device.
    pub fn from_creation_context(
        cc: &eframe::CreationContext<'_>,
        options: Options,
    ) -> Result<Gallery, BuildError> {
        if let Some(rs) = cc.wgpu_render_state.as_ref() {
            egui_pop::viewport::gpu::install(&cc.egui_ctx, rs);
            #[cfg(not(target_arch = "wasm32"))]
            if options.wide_gamut {
                use egui_pop::viewport::{display, image_surface};
                let offer = image_surface::install(
                    &cc.egui_ctx,
                    rs,
                    cc,
                    image_surface::Options {
                        transparent_window: true,
                    },
                );
                if let Some(why) = offer.unavailable {
                    eprintln!("wide gamut: no image surface: {why}");
                }
                // Other windows get their own once their handles are
                // known; a detached panel's window says how it was built
                // (transparent on Wayland), the others are taken as
                // opaque (`windows.list`).
                image_surface::set_window_source(
                    &cc.egui_ctx,
                    image_surface::Options::default(),
                    egui_pop::api::runner::window,
                );
                display::want(
                    &cc.egui_ctx,
                    egui::ViewportId::ROOT,
                    pages::display::Wanted::Rec2020.target(),
                );
            }
        }
        // The window's native handle: the viewer's web view is its child on
        // X11.
        #[cfg(not(target_arch = "wasm32"))]
        egui_pop::api::frame::record_native_window(cc);
        let gallery = Gallery::new(&cc.egui_ctx, options)?;
        if let Some(storage) = cc.storage.filter(|_| gallery.persists) {
            gallery.restore(storage);
        }
        // What draws the interface, for About's version info.
        if let Some(rs) = cc.wgpu_render_state.as_ref()
            && let Some(about) = gallery.app.handle().service(&egui_pop::api::about::ABOUT)
        {
            let adapter = rs.adapter.get_info();
            let renderer = format!("wgpu: {:?}, {}", adapter.backend, adapter.name);
            about.update(|i| i.renderer = Some(renderer));
        }
        Ok(gallery)
    }

    /// Puts back the layout, the settings and the shortcuts kept by an
    /// earlier run. A document no longer readable is dropped; the
    /// workbench repairs a layout that does not fit today's panels, a
    /// setting no plugin declares waits for one.
    pub fn restore(&self, storage: &dyn eframe::Storage) {
        let app = self.app.handle();
        let kept = storage
            .get_string(LAYOUT_KEY)
            .and_then(|text| serde_json::from_str(&text).ok());
        if let Some(layout) = kept {
            app.set_layout(layout);
        }
        let settings = storage.get_string(SETTINGS_KEY).and_then(|text| {
            settings_schema()
                .load::<SettingsDoc>(&text)
                .ok()
                .map(|l| l.value)
        });
        if let Some(doc) = settings {
            let _ = egui_pop::core::lock(&app.store()).import(&doc, &Origin::User);
        }
        let keymap = storage.get_string(KEYMAP_KEY).and_then(|text| {
            keymap_schema()
                .load::<KeymapDoc>(&text)
                .ok()
                .map(|l| l.value)
        });
        if let Some(doc) = keymap {
            app.load_keymap(doc, Layer::User);
        }
    }

    /// The gallery on a context, its theme installed.
    pub fn new(ctx: &egui::Context, options: Options) -> Result<Gallery, BuildError> {
        let persists = options.persists();
        let app = builder(&options).build(ctx)?;
        // Built transparent (`--rounded-windows`, main.rs): the frame's
        // corners round while the window floats free.
        if options.rounded_windows {
            egui_pop::core::frame::set_rounding(ctx, true);
        }
        // The theme asked for is shown, whatever the system's light or
        // dark mode: the switcher's "Mode" offers to follow it.
        let service = app.handle().theme();
        service.set_preference(if service.is_dark(&options.theme) {
            egui::ThemePreference::Dark
        } else {
            egui::ThemePreference::Light
        });
        // A panel detached at start (a scripted run with real windows).
        let detached = options.detach.as_deref().map(|p| {
            let panel = egui_pop::model::ids::PanelId::new(p).map_err(|e| e.to_string())?;
            let h = app.handle();
            h.set_panel_visible(&panel, true);
            match h.detach_panel(&panel) {
                Some(out) if out.ok() => Ok(panel.to_string()),
                Some(out) => Err(format!("{out:?}")),
                None => Err(format!("no panel `{panel}`")),
            }
        });
        // The detached window's focus and keys, scripted.
        let detached_panel = match &detached {
            Some(Ok(p)) => egui_pop::model::ids::PanelId::new(p).ok(),
            _ => None,
        };
        let focus = detached_panel
            .as_ref()
            .filter(|_| options.focus_detached)
            .map(|panel| {
                let window = egui_pop::api::workbench::window_id(panel);
                let pending = std::sync::Arc::new(std::sync::Mutex::new(None));
                ctx.add_plugin(TypeInto {
                    window,
                    pending: pending.clone(),
                });
                ctx.data_mut(|d| {
                    d.insert_temp(
                        pages::workbench::notes_field_id(),
                        pages::workbench::NotesField::default(),
                    )
                });
                ScriptFocus {
                    window,
                    focused_at: None,
                    text: options.type_text.clone(),
                    pending,
                }
            });
        if options.announce {
            let spec = app.handle().theme().spec();
            announce(&serde_json::json!({
                "event": "ready",
                "app": "egui-pop-gallery",
                "version": pages::about::version(),
                "title": TITLE,
                "theme": spec.base,
                "density": spec.density.name(),
                "accent": spec.accent,
                "reduced_motion": spec.reduced_motion,
                "page": options.page,
                "quit_after": options.quit_after,
                "detached": detached.as_ref().map(|d| match d {
                    Ok(p) => serde_json::json!({ "panel": p }),
                    Err(e) => serde_json::json!({ "error": e }),
                }),
                "plugins": app.handle().plugins().iter().map(|p| p.id.to_string()).collect::<Vec<_>>(),
                "diagnostics": app.handle().diagnostics(),
            }));
        }
        Ok(Gallery {
            app,
            frames: 0,
            quit_after: options.quit_after,
            quitting: false,
            resize_to: options.resize_to,
            announce: options.announce,
            dump_debug: options.dump_debug,
            persists,
            transparent: options.rounded_windows,
            detached: detached_panel,
            focus,
        })
    }

    /// The scripted focus and typing of `--focus-detached`, each frame.
    fn script_focus(&mut self, ctx: &egui::Context, limit: u64) {
        let frames = self.frames;
        let announce_on = self.announce;
        let Some(focus) = self.focus.as_mut() else {
            return;
        };
        let ask_at = limit / 4;
        if frames < ask_at {
            return;
        }
        // The window draws while the run watches it: its focus, its
        // field, the text typed and its scale are read from its passes.
        ctx.request_repaint_of(focus.window);
        if frames == ask_at {
            // Through the bus (`pop.window.activate`, reason `command`):
            // the registry follows, and the system is asked for the focus.
            self.app
                .handle()
                .raise_viewport(focus.window, "gallery.script");
            ask_field_focus(ctx);
            if announce_on {
                announce(&serde_json::json!({ "event": "focus_asked", "frames": frames }));
            }
        }
        if focus.focused_at.is_none()
            && ctx.input_for(focus.window, |i| i.viewport().focused) == Some(true)
        {
            focus.focused_at = Some(frames);
            // Given by the system now: the field takes the keys again.
            ask_field_focus(ctx);
            if announce_on {
                let main = ctx.input_for(egui::ViewportId::ROOT, |i| i.viewport().focused);
                announce(&serde_json::json!({
                    "event": "focus",
                    "frames": frames,
                    "window": window_name(self.detached.as_ref()),
                    "focused": true,
                    "main_focused": main,
                }));
            }
        }
        // Typed a few frames after the focus came, for the field to have
        // taken the keys; without the focus, late in the run all the same
        // (the keys check then says whether they still reached the field).
        let due = match focus.focused_at {
            Some(at) => frames >= at + 10,
            None => frames >= limit * 3 / 4,
        };
        if due && let Some(text) = focus.text.take() {
            *egui_pop::core::lock(&focus.pending) = Some(text.clone());
            if announce_on {
                announce(&serde_json::json!({
                    "event": "type",
                    "frames": frames,
                    "text": text,
                    "after_focus": focus.focused_at.is_some(),
                }));
            }
        }
    }

    /// Each window of a scripted run as it is when the run ends: its
    /// focus, its scale (pixels per point, the system's and the zoom),
    /// and the detached window's field.
    fn windows_line(&self, ctx: &egui::Context) -> serde_json::Value {
        let zoom = ctx.zoom_factor();
        let window = |name: &str, id: egui::ViewportId| {
            ctx.input_for(id, |i| {
                serde_json::json!({
                    "window": name,
                    "focused": i.viewport().focused,
                    "pixels_per_point": i.pixels_per_point,
                    "native_pixels_per_point": i.viewport().native_pixels_per_point,
                    "inner_size": i.viewport().inner_rect.map(|r| [r.width(), r.height()]),
                })
            })
        };
        let mut windows = vec![window("main", egui::ViewportId::ROOT)];
        if let Some(panel) = &self.detached {
            windows.push(window(
                panel.as_str(),
                egui_pop::api::workbench::window_id(panel),
            ));
        }
        let field = ctx
            .data(|d| {
                d.get_temp::<pages::workbench::NotesField>(pages::workbench::notes_field_id())
            })
            .map(|f| f.text);
        serde_json::json!({
            "event": "windows",
            "frames": self.frames,
            "zoom_factor": zoom,
            "windows": windows,
            "field": field,
        })
    }

    /// The page shown.
    pub fn page(&self) -> StoryId {
        self.app
            .handle()
            .service(&shell::NAV)
            .map(|n| n.page())
            .unwrap_or(StoryId::from_static("overview"))
    }

    /// Draws the whole gallery in a `Ui` covering the window.
    pub fn show(&mut self, ui: &mut Ui) {
        self.app.show(ui);
    }

    /// Between frames: the app's logic, the frame count, quitting.
    pub fn logic(&mut self, ctx: &egui::Context) {
        self.app.logic(ctx);
        if self.quitting {
            return;
        }
        self.frames += 1;
        if let Some(limit) = self.quit_after {
            if let Some([w, h]) = self.resize_to
                && self.frames == limit / 2
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                if self.announce {
                    announce(
                        &serde_json::json!({ "event": "resize", "frames": self.frames, "size": [w, h] }),
                    );
                }
            }
            self.script_focus(ctx, limit);
            if self.frames >= limit {
                self.quitting = true;
                if self.announce {
                    announce(&self.windows_line(ctx));
                }
                if self.dump_debug {
                    announce(&serde_json::json!({
                        "event": "debug",
                        "snapshot": self.app.handle().debug_snapshot(),
                    }));
                }
                if self.announce {
                    let size =
                        ctx.input(|i| i.viewport().inner_rect.map(|r| [r.width(), r.height()]));
                    announce(&serde_json::json!({
                        "event": "quit",
                        "frames": self.frames,
                        "size": size,
                    }));
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                ctx.request_repaint();
            }
        }
    }
}

/// The detached field takes the keys the next time it is drawn.
fn ask_field_focus(ctx: &egui::Context) {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<pages::workbench::NotesField>(
            pages::workbench::notes_field_id(),
        )
        .focus_asked = true;
    });
}

/// A window's name in the JSON lines: its panel's id.
fn window_name(panel: Option<&egui_pop::model::ids::PanelId>) -> String {
    panel.map(|p| p.to_string()).unwrap_or_default()
}

fn announce(line: &serde_json::Value) {
    let mut out = std::io::stdout().lock();
    // A closed stdout is no reason to stop the gallery.
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

impl eframe::App for Gallery {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Gallery::logic(self, ctx);
    }

    /// The rest of what survives a restart is in egui's memory
    /// ([`eframe::App::persist_egui_memory`]): the folds of the page list, the
    /// stacked sections, the panels' sizes, how far pages are scrolled.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if !self.persists {
            return;
        }
        let app = self.app.handle();
        if let Ok(text) = serde_json::to_string(&app.layout()) {
            storage.set_string(LAYOUT_KEY, text);
        }
        let settings = egui_pop::core::lock(&app.store()).export("settings/");
        if let Ok(text) = settings_schema().save(&settings) {
            storage.set_string(SETTINGS_KEY, text);
        }
        if let Ok(text) = keymap_schema().save(&app.export_keymap(Layer::User)) {
            storage.set_string(KEYMAP_KEY, text);
        }
    }

    fn persist_egui_memory(&self) -> bool {
        self.persists
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if self.transparent {
            [0.0; 4]
        } else {
            // eframe's own default.
            egui::Color32::from_rgba_unmultiplied(12, 12, 12, 180).to_normalized_gamma_f32()
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
        // What the web smoke test waits for (tools/web-smoke.mjs).
        #[cfg(target_arch = "wasm32")]
        if self.frames == 1 {
            eframe::web_sys::console::info_1(&"egui-pop gallery started".into());
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(&mut *self)
    }
}
