//! The application: an [`AppBuilder`] takes plugins and a theme, sorts and
//! connects the plugins, and gives an [`App`] that draws the shell (menu
//! bar, zones, panels, the command palette) and dispatches keys. It runs
//! in eframe (feature `eframe`) or headless, driven by tests.

use std::cell::{RefCell, RefMut};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};

use egui::{Context, Id, Ui};
use egui_pop_core::binding::SharedStore;
use egui_pop_core::debug::{DebugBridge, Feedback, FnCollector};
use egui_pop_core::focus_mode::{self, FocusModes, Preference, SystemFocus};
use egui_pop_core::keys::KeyDispatcher;
use egui_pop_core::kit::KitSource;
use egui_pop_core::overlay;
use egui_pop_core::persist::{Persist, PersistError, Writer};
use egui_pop_core::state;
use egui_pop_core::strings;
use egui_pop_core::theme::{self, Counterpart, ThemeSpec, Themes};
use egui_pop_core::tokens::Color;
use egui_pop_core::{a11y, fault, focus, lock};

/// The theme was installed in this context.
const THEME_INSTALLED: state::Slot<bool> = state::Slot::new("api.app.theme_installed");
/// The width the top bar's blocks took after the menus, last pass.
const TOP_BAR_RESERVE: state::Slot<f32> = state::Slot::new("api.app.top_bar_reserve");
/// The width the top bar's end zone took last pass.
const TOP_BAR_END_WIDTH: state::Slot<f32> = state::Slot::new("api.app.top_bar_end_width");
use bus_contract_journal::BusJournal;
use bus_contract_timings::BusTimings;
use egui_pop_model::commands::{CommandSpec, Commands, Origin, Run};
use egui_pop_model::diagnostics::{Diagnostic, Diagnostics};
use egui_pop_model::ids::{
    CommandId, MenuId, OwnerId, PanelId, PluginId, SettingId, StepId, StoryId, ZoneId,
};
use egui_pop_model::keymap::{BindOptions, Binding, Keymap, Layer, Trace};
use egui_pop_model::menus::{Item, MenuItem, Menus, sort_items};
use egui_pop_model::order::{Node, order};
use egui_pop_model::panels::{Area, PanelSpec, Panels};
use egui_pop_model::registry::{OwnedList, Registry};
use egui_pop_model::values::{Change, Set, Store, Value, settings_schema};
use egui_pop_model::when::WhenContext;
use serde_json::{Value as Json, json};

use crate::ctx::{Ctx, CtxError};
use crate::hooks::{Alter, Hook, Lifecycle, LifecycleFn, On, PaletteEntry, SettingEntry};
use crate::host::{Dispatch, Event, Host, LocalHost, Pending, Reply, Seq, Waker, source_of};
use crate::plugin::{BuildError, Plugin, PluginError, PluginInfo};
use crate::services::{ServiceToken, Services};
use crate::steps::{HookFn, HookInfo, Outcome, StepHook, StepInfo, StepSpec, StepTrace};
use crate::stories::{Story, StoryInfo};
use crate::zones::{self, Block, DrawFn, ZoneInfo, ZoneTable, draw_chain};

/// The number of the pass a viewport began last (keyed by the viewport),
/// written by [`PassMarker`]: equal to `cumulative_pass_nr` while that
/// pass runs, behind it once the pass has ended.
const PASS_BEGUN: state::Slot<u64> = state::Slot::new("api.app.pass_begun");

/// Marks each pass's beginning, so that [`App::logic`] tells a call
/// inside a pass from one between passes.
#[derive(Debug)]
struct PassMarker;

impl egui::plugin::Plugin for PassMarker {
    fn debug_name(&self) -> &'static str {
        "egui_pop_api::pass_marker"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx();
        PASS_BEGUN
            .keyed(ctx.viewport_id())
            .set(ctx, ctx.cumulative_pass_nr());
    }
}

/// Adds [`PassMarker`] to `ctx`, once.
fn install_pass_marker(ctx: &Context) {
    if ctx.plugin_opt::<PassMarker>().is_none() {
        ctx.add_plugin(PassMarker);
    }
}

/// The viewport and the number of the pass running in `ctx`; `None`
/// between passes (eframe's ticks of a hidden window, a test calling
/// [`App::logic`] alone), or before the marker saw a pass begin.
pub(crate) fn pass_in_progress(ctx: &Context) -> Option<(egui::ViewportId, u64)> {
    let viewport = ctx.viewport_id();
    let pass = ctx.cumulative_pass_nr();
    (PASS_BEGUN.keyed(viewport).get(ctx) == Some(pass)).then_some((viewport, pass))
}

/// The user gives a command new keys, or none (`{ "command", "keys",
/// "layer" }`; `keys` a shortcut, `null`, or an array of several: a
/// pointer gesture's triggers).
pub const STEP_REBIND: StepId = StepId::from_static("keys.rebind");
/// A keymap document is loaded into a layer (`{ "layer", "bindings" }`).
pub const STEP_LOAD_KEYMAP: StepId = StepId::from_static("keys.load");

/// The main menu bar.
/// The context key holding the detached panel whose window is drawn
/// (empty in the main window): `when: "window == 'app.log'"`.
pub const CONTEXT_WINDOW: &str = "window";
/// The context key holding the kind of the focused panel
/// (`PanelId::kind`): the panel's own id, or `app.gallery` while its
/// instance `app.gallery#2` has the focus, so one clause reaches every
/// instance: `when: "focusedPanelKind == 'app.gallery'"`.
///
/// Need (action): keys that work in every instance of a panel.
pub const CONTEXT_FOCUSED_PANEL_KIND: &str = "focusedPanelKind";
/// The context key true when, under focus routing
/// ([`Routing::Focus`](crate::history::Routing::Focus)), Ctrl+Z goes
/// nowhere only because no view was focused yet while a step waits
/// somewhere ([`needs_view`](crate::history::needs_view)): Edit › Undo
/// stays live to say why.
pub const CONTEXT_UNDO_NEEDS_VIEW: &str = "undoNeedsView";
/// [`CONTEXT_UNDO_NEEDS_VIEW`]'s twin for Ctrl+Shift+Z.
pub const CONTEXT_REDO_NEEDS_VIEW: &str = "redoNeedsView";

pub const MENU_MAIN: MenuId = MenuId::from_static("app.main");
pub const MENU_FILE: MenuId = MenuId::from_static("app.menu.file");
pub const MENU_EDIT: MenuId = MenuId::from_static("app.menu.edit");
pub const MENU_VIEW: MenuId = MenuId::from_static("app.menu.view");
pub const MENU_HELP: MenuId = MenuId::from_static("app.menu.help");
/// The end of the main menu bar: its command items show there as icon
/// buttons (`menus::bar_end`), the last at the bar's end, each pressed
/// while its `checked` clause holds and left out where its command does
/// not apply. Commands go there as into any menu
/// (`CommandSpec::menu(MENU_BAR_END, group, order)`): the devtools'
/// inspect mode does.
pub const MENU_BAR_END: MenuId = MenuId::from_static("app.menu-bar.end");

/// The framework's commands.
pub use crate::palette::CMD_PALETTE;
pub const CMD_QUIT: CommandId = CommandId::from_static("app.quit");
/// Undo and redo: the keys, menu items and `when` checks are
/// egui-pop's, what an undo does is the history owner's
/// ([`Host::history`], ADR 0014), each run going through the
/// [`STEP_UNDO`] and [`STEP_REDO`] steps.
pub const CMD_UNDO: CommandId = CommandId::from_static("edit.undo");
pub const CMD_REDO: CommandId = CommandId::from_static("edit.redo");
/// The steps of an undo and a redo (ADR 0011): a before-hook may veto
/// one (a gesture in progress) or redirect it (another `scope`), a
/// run-hook does it instead of the owner, an after-hook follows. Their
/// arguments: `label` (what it takes back, as the menu said), `origin`
/// and `scope` (the history focus picked). Their result:
/// `{"undone": label, "scope", "steps", "rev", "head"}` (`"redone"`), the
/// label `null` when there was nothing. Besides the step's own signal,
/// the journal says `edit.undone` / `edit.redone` with the label, or
/// `edit.undo_failed` / `edit.redo_failed` with the error or the veto;
/// and `history.changed` or `history.refused`.
pub const STEP_UNDO: StepId = StepId::from_static("edit.undo");
pub const STEP_REDO: StepId = StepId::from_static("edit.redo");

/// Commands whose run calls the host itself: undo, redo and the agents'
/// `history.*` call `Host::history`, the context stack's commands
/// `Host::contexts`, the clipboard's `Host::clipboard`, which a dispatch
/// holds. They go through the host's dispatch all the same (a guard
/// there sees them), and their handler runs once it returns
/// (`Dispatch::deferred`).
const IN_INTERFACE: &[CommandId] = &[
    CMD_UNDO,
    CMD_REDO,
    crate::history_view::CMD_LIST,
    crate::history_view::CMD_READ,
    crate::history_view::CMD_UNDO,
    crate::history_view::CMD_REDO,
    crate::history_view::CMD_JUMP,
    crate::history_view::CMD_SNAPSHOT,
    crate::history_view::CMD_RESTORE,
    crate::history_view::CMD_DROP_SNAPSHOT,
    crate::history_view::CMD_UNDO_STEP,
    crate::contexts::CMD_BACK,
    crate::contexts::CMD_UP,
    crate::contexts::CMD_ENTER,
    crate::contexts::CMD_READ,
    crate::contexts::CMD_REQUEST,
    crate::contexts::CMD_GO,
    crate::contexts::CMD_SET_MODE,
    crate::contexts::CMD_HOLD,
    crate::contexts::CMD_RELEASE,
    crate::clipboard::CMD_CUT,
    crate::clipboard::CMD_COPY,
    crate::clipboard::CMD_PASTE,
    crate::clipboard::CMD_PASTE_SPECIAL,
    crate::clipboard::CMD_CLIP_COPY,
    crate::clipboard::CMD_CLIP_PASTE,
    crate::clipboard::CMD_OFFERS,
    crate::clipboard::CMD_READ,
    crate::clipboard::CMD_WRITE,
];
pub const CMD_SAVE: CommandId = CommandId::from_static("app.save");

/// What an overlay is, as [`AppHandle::overlay_rects`] reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OverlayKind {
    /// The dialog shown (`dialogs`).
    Dialog,
    /// Another modal overlay (the settings window, the palette).
    Modal,
    Popover,
    /// A menu egui-pop opened as an overlay (`menus::popup_at`).
    Menu,
    /// The toast stack.
    Toasts,
    /// The workbench's drop hint, while a tab is dragged over another
    /// area (named `drop:<panel>:<area>`).
    DropHint,
    /// One of egui's popups: an open menu of the menu bar, a context
    /// menu, a combo box.
    Popup,
}

/// An overlay on screen: what it is, a name for it (`dialog:3`, the
/// overlay's label, `toasts`), where it was drawn last, in points.
#[derive(Clone, Debug, PartialEq)]
pub struct OverlayRect {
    pub kind: OverlayKind,
    pub id: String,
    pub rect: egui::Rect,
}

/// The theme, as a service: read it, ask for another (installed between
/// frames), and choose between its light and dark variants when it has
/// a counterpart (the [`SETTING_THEME_PREFERENCE`] setting).
pub struct ThemeService {
    spec: Mutex<ThemeSpec>,
    themes: Themes,
    kits: Vec<egui_pop_core::tokens::kit::KitInfo>,
    store: SharedStore,
    /// Whether each theme met is a dark one, by name.
    dark: Mutex<BTreeMap<String, bool>>,
    /// The context the application draws in: asked to repaint when the
    /// theme changes.
    ctx: Mutex<Context>,
}

impl fmt::Debug for ThemeService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ThemeService")
            .field("spec", &self.spec)
            .field("kits", &self.kits)
            .finish_non_exhaustive()
    }
}

impl ThemeService {
    pub fn spec(&self) -> ThemeSpec {
        lock(&self.spec).clone()
    }

    /// Asks for a theme; installed before the next frame, which it asks
    /// for (an idle window does not wait for input to show it).
    pub fn set(&self, spec: ThemeSpec) {
        self.update(|s| *s = spec);
    }

    /// Changes the theme in place; installed before the next frame,
    /// which it asks for when the spec changed.
    pub fn update(&self, f: impl FnOnce(&mut ThemeSpec)) {
        let changed = {
            let mut spec = lock(&self.spec);
            let before = spec.clone();
            f(&mut spec);
            *spec != before
        };
        if changed {
            lock(&self.ctx).request_repaint();
        }
    }

    /// Follows the context the application draws in.
    fn follow(&self, ctx: &Context) {
        let mut mine = lock(&self.ctx);
        if *mine != *ctx {
            *mine = ctx.clone();
        }
    }

    pub fn themes(&self) -> &Themes {
        &self.themes
    }

    /// The kits added (`AppBuilder::kit`, then the user's kits), each a
    /// theme of [`ThemeService::themes`] under its name, a kit holding
    /// both variants listed once per variant: what a theme picker lists.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn kits(&self) -> &[egui_pop_core::tokens::kit::KitInfo] {
        &self.kits
    }

    /// The light or dark mode asked for (the [`SETTING_THEME_PREFERENCE`]
    /// setting): the system's by default. It chooses between the theme
    /// and its counterpart; a theme alone keeps its own mode.
    pub fn preference(&self) -> egui::ThemePreference {
        lock(&self.store)
            .get(&format!("settings/{SETTING_THEME_PREFERENCE}"))
            .and_then(|e| e.value.as_choice().and_then(parse_preference))
            .unwrap_or(egui::ThemePreference::System)
    }

    /// Asks for a light or dark mode, or the system's (written to the
    /// setting); applied before the next frame.
    pub fn set_preference(&self, preference: egui::ThemePreference) {
        let set = Set::new(
            &format!("settings/{SETTING_THEME_PREFERENCE}"),
            Change::To(Value::Choice(preference_name(preference).into())),
            Origin::User,
        )
        .by(&OwnerId::FRAMEWORK)
        .untracked();
        if let Err(e) = lock(&self.store).set(set) {
            log::warn!(target: "egui_pop", "theme preference: {e}");
        }
    }

    fn accent_key() -> String {
        format!("settings/{SETTING_ACCENT_COLOR}")
    }

    /// The [`SETTING_ACCENT_COLOR`] setting's text as stored (`""`: the
    /// theme's own accent).
    fn accent_setting(&self) -> String {
        lock(&self.store)
            .get(&Self::accent_key())
            .and_then(|e| e.value.as_text().map(str::to_string))
            .unwrap_or_default()
    }

    /// Writes the setting's colour into the spec: a seed accent, or the
    /// theme's own when it is empty and the accent was a seed. Text that
    /// is not a colour is reported and changes nothing.
    fn apply_accent_setting(&self, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            self.update(|spec| {
                if spec.accent_seed().is_some() {
                    spec.accent = None;
                }
            });
            return;
        }
        match Color::from_hex(text) {
            Some(seed) => self.update(|spec| *spec = spec.clone().accent_color(seed)),
            None => log::warn!(
                target: "egui_pop",
                "{SETTING_ACCENT_COLOR}: `{text}` is not a #rrggbb colour, the accent is kept"
            ),
        }
    }

    /// The accent's seed colour, when the accent is generated from one
    /// ([`ThemeSpec::accent_color`]): the [`SETTING_ACCENT_COLOR`]
    /// setting, or the spec's own.
    pub fn accent_color(&self) -> Option<Color> {
        self.spec().accent_seed()
    }

    /// Generates the accent from a colour, for the theme and its
    /// counterpart (each its own ramp, light or dark), or goes back to
    /// the theme's own accent (`None`). Written to the
    /// [`SETTING_ACCENT_COLOR`] setting and the spec; installed before
    /// the next frame.
    pub fn set_accent_color(&self, seed: Option<Color>) {
        let text = seed.map_or(String::new(), |c| Color { a: 1.0, ..c }.to_hex());
        let set = Set::new(
            &Self::accent_key(),
            Change::To(Value::Text(text.clone())),
            Origin::User,
        )
        .by(&OwnerId::FRAMEWORK)
        .untracked();
        if let Err(e) = lock(&self.store).set(set) {
            log::warn!(target: "egui_pop", "accent colour: {e}");
        }
        match seed {
            Some(seed) => self.update(|spec| *spec = spec.clone().accent_color(seed)),
            None => self.apply_accent_setting(""),
        }
    }

    /// The theme's counterpart, its other variant, if it has one.
    pub fn counterpart(&self) -> Option<String> {
        self.themes.counterpart(&self.spec())
    }

    /// Whether a theme is a dark one (its panels are dark).
    pub fn is_dark(&self, name: &str) -> bool {
        if let Some(d) = lock(&self.dark).get(name) {
            return *d;
        }
        let d = self.themes.resolve(&ThemeSpec::new(name).alone()).is_dark();
        lock(&self.dark).insert(name.to_string(), d);
        d
    }

    fn mode_of(&self, name: &str) -> egui::Theme {
        if self.is_dark(name) {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        }
    }

    /// The theme shown with the preference: the spec's base, or its
    /// counterpart when the preference (or the system's mode, with
    /// `System`) asks for the other mode.
    pub fn shown(&self, ctx: &Context) -> String {
        let spec = self.spec();
        let Some(other) = self.themes.counterpart(&spec) else {
            return spec.base;
        };
        let base_mode = self.mode_of(&spec.base);
        if self.mode_of(&other) == base_mode {
            return spec.base;
        }
        let wanted = match self.preference() {
            egui::ThemePreference::Dark => egui::Theme::Dark,
            egui::ThemePreference::Light => egui::Theme::Light,
            egui::ThemePreference::System => ctx.system_theme().unwrap_or(base_mode),
        };
        if wanted == base_mode {
            spec.base
        } else {
            other
        }
    }

    /// Picks a theme, as a theme picker does: it is shown. Its
    /// counterpart comes from the token files; when the preference would
    /// show the counterpart, the preference becomes the picked theme's
    /// mode.
    pub fn pick(&self, ctx: &Context, name: &str) {
        self.update(|spec| {
            spec.base = name.to_string();
            spec.counterpart = Counterpart::Auto;
        });
        if self.shown(ctx) != name {
            self.set_preference(self.mode_of(name).into());
        }
    }

    /// Switches between the theme and its counterpart: the preference
    /// becomes the mode of the one not shown. The mode now shown, or why
    /// nothing changed (a theme alone).
    pub fn toggle(&self, ctx: &Context) -> Result<egui::Theme, String> {
        let spec = self.spec();
        let other = self
            .themes
            .counterpart(&spec)
            .filter(|o| self.mode_of(o) != self.mode_of(&spec.base))
            .ok_or_else(|| format!("`{}` has no light or dark counterpart", spec.base))?;
        let shown = self.shown(ctx);
        let next = if shown == spec.base { other } else { spec.base };
        let mode = self.mode_of(&next);
        self.set_preference(mode.into());
        Ok(mode)
    }
}

/// A preference's name in the setting: `system`, `light`, `dark`.
pub fn preference_name(p: egui::ThemePreference) -> &'static str {
    match p {
        egui::ThemePreference::System => "system",
        egui::ThemePreference::Light => "light",
        egui::ThemePreference::Dark => "dark",
    }
}

/// A preference from its name in the setting.
pub fn parse_preference(name: &str) -> Option<egui::ThemePreference> {
    match name {
        "system" => Some(egui::ThemePreference::System),
        "light" => Some(egui::ThemePreference::Light),
        "dark" => Some(egui::ThemePreference::Dark),
        _ => None,
    }
}

/// The setting choosing between a theme's light and dark variants:
/// `system`, `light`, `dark`.
pub const SETTING_THEME_PREFERENCE: SettingId =
    SettingId::from_static("appearance.theme_preference");

/// The setting generating the accent from a colour (`#rrggbb`), for
/// the theme and its counterpart; empty for the theme's own accent.
pub const SETTING_ACCENT_COLOR: SettingId = SettingId::from_static("appearance.accent_color");

/// The command switching between the theme's light and dark variants.
pub const CMD_THEME_TOGGLE: CommandId = CommandId::from_static("view.theme.toggle_light_dark");

/// The theme service's token.
pub const THEME: ServiceToken<ThemeService> = ServiceToken::new("app.theme");

/// The focus mode (click or hover, the system's way and the user's
/// choice), as a service.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub const FOCUS_MODE: ServiceToken<FocusModes> = ServiceToken::new("app.focus_mode");

/// The setting choosing the focus mode: `system`, `click`, `hover`.
pub const SETTING_FOCUS: SettingId = SettingId::from_static("appearance.focus");

/// The section the framework's settings are shown in.
const FRAMEWORK_SECTION: &str = "Appearance";

/// What a command handler receives.
#[derive(Debug)]
pub struct Call<'a> {
    pub args: &'a Json,
    pub origin: &'a Origin,
    pub app: &'a AppHandle,
}

impl Call<'_> {
    /// A failure told in full ([`CommandError`]: a headline in the
    /// user's words, a reason, a hint, details), as the handler's error:
    /// `return Err(call.fail(CommandError::new("cloudy was not added")
    /// .reason(..)))`. The result stays a `String` (its `Display`); a
    /// run reported at a place ([`AppHandle::run_reported`]) shows the
    /// whole of it.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    ///
    /// [`CommandError`]: egui_pop_model::commands::CommandError
    pub fn fail(&self, err: impl Into<egui_pop_model::commands::CommandError>) -> String {
        let err = err.into();
        let text = err.to_string();
        if let Some((command, _)) = self.app.running_command() {
            self.app.keep_failure(command, err);
        }
        text
    }
}

/// A command handler.
pub type CommandFn = Rc<dyn Fn(&Call<'_>) -> Result<Json, String>>;

/// Why code acting for `acting` may not run a command as `origin`: only
/// the user's own actions run as the user, and an agent's stay an
/// agent's (the `agent` flag is checked for them).
fn escalation(acting: &Origin, origin: &Origin) -> Option<String> {
    match (acting, origin) {
        (Origin::User, _) => None,
        (a, o) if a == o => None,
        (Origin::Agent(_), Origin::Agent(_)) => None,
        (a, Origin::User) => Some(format!(
            "a command running for {} may not run another as the user; ask the user (a dialog)",
            source_of(a)
        )),
        (Origin::Agent(_), o) => Some(format!(
            "a command running for {} may not run another as {}",
            source_of(acting),
            source_of(o)
        )),
        _ => None,
    }
}

/// While alive, the code running acts for an origin
/// (`AppHandle::acting_origin`).
struct ActingFor<'a>(&'a AppHandle);

impl<'a> ActingFor<'a> {
    fn new(app: &'a AppHandle, origin: &Origin) -> Self {
        app.0.acting.borrow_mut().push(origin.clone());
        Self(app)
    }
}

impl Drop for ActingFor<'_> {
    fn drop(&mut self) {
        self.0.0.acting.borrow_mut().pop();
    }
}

/// The registries plugins fill through `Ctx`.
pub(crate) struct Registries {
    /// Declarations, each with its in-process handler if it has one.
    pub commands: Commands<Option<CommandFn>>,
    /// Shared with the `pop.pointer.profile` listener, which loads the
    /// profile's bindings into it.
    pub keymap: Rc<RefCell<Keymap>>,
    pub menus: Menus,
    pub panels: Panels,
    pub hooks: OwnedList<Hook>,
    pub lifecycle: OwnedList<(On, LifecycleFn)>,
    pub settings: Registry<SettingId, String>,
    /// Icons set on commands another plugin may own
    /// (`Ctx::command_icon`), applied in contribution order.
    pub command_icons: OwnedList<CommandIcon>,
    /// Commands the application offers to agents whatever they declare
    /// (`AppBuilder::offer_command_to_agents`).
    pub offered: BTreeSet<CommandId>,
}

/// An icon set on a command whoever declared it (`Ctx::command_icon`):
/// it replaces the command's `icon` and `icon_on`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CommandIcon {
    pub command: CommandId,
    pub icon: String,
    pub icon_on: Option<String>,
}

impl Registries {
    fn new() -> Self {
        Self {
            commands: Commands::new(),
            keymap: Rc::new(RefCell::new(Keymap::new())),
            menus: Menus::new(),
            panels: Panels::new(),
            hooks: OwnedList::new(),
            lifecycle: OwnedList::new(),
            settings: Registry::new(),
            command_icons: OwnedList::new(),
            offered: BTreeSet::new(),
        }
    }

    /// Removes what an owner registered; the commands removed.
    fn remove_owner(&mut self, owner: &OwnerId) -> Vec<CommandId> {
        let commands = self.commands.remove_owner(owner);
        self.keymap.borrow_mut().remove_owner(owner);
        self.menus.remove_owner(owner);
        self.panels.remove_owner(owner);
        self.hooks.remove_owner(owner);
        self.lifecycle.remove_owner(owner);
        self.settings.remove_owner(owner);
        self.command_icons.remove_owner(owner);
        commands
    }
}

/// Who owns the workspace's layer of keys (`AppHandle::load_keymap`,
/// `AppHandle::rebind_in`).
const WORKSPACE_KEYS: OwnerId = OwnerId::from_static("workspace");

/// The owner of the keys a layer loads or changes: the user's or the
/// workspace's; `None` for the others.
fn layer_owner(layer: Layer) -> Option<OwnerId> {
    match layer {
        Layer::User => Some(OwnerId::USER),
        Layer::Workspace => Some(WORKSPACE_KEYS),
        Layer::Suggestion | Layer::Default => None,
    }
}

/// How the host names where a binding comes from.
type KeySourceNames = Rc<dyn Fn(&Binding) -> Option<String>>;

/// Declarations derived from the registries, after the alter hooks.
#[derive(Clone, Debug, Default)]
pub(crate) struct Derived {
    pub menus: BTreeMap<MenuId, Vec<MenuItem>>,
    pub palette: Vec<PaletteEntry>,
    pub settings: Vec<SettingEntry>,
    /// Each owner's section title, before the hooks (a plugin's title).
    pub sections: BTreeMap<OwnerId, String>,
    pub commands: Vec<(CommandSpec, OwnerId)>,
    /// The commands whose icon a plugin other than their owner set
    /// (`Ctx::command_icon`), with that plugin: the last one wins.
    pub icons_set_by: BTreeMap<CommandId, OwnerId>,
    /// Every declared panel with its owner, in declaration order.
    pub panels: Vec<(egui_pop_model::panels::PanelSpec, OwnerId)>,
    /// Each command's live key bindings, as shown.
    pub keys: BTreeMap<CommandId, Vec<String>>,
    /// Each command's live bindings, with the layer each comes from.
    pub sources: BTreeMap<CommandId, Vec<Binding>>,
    /// Bindings losing to another on the same keys: loser, winner.
    pub conflicts: Vec<(Binding, Binding)>,
    /// The live bindings of the system scope (global shortcuts).
    pub system: Vec<Binding>,
    /// The bindings kept dormant: their command went with a plugin.
    pub dormant: Vec<DormantKey>,
    /// Each layer's bindings, as saved (what `export_keymap` gives).
    pub layers: BTreeMap<Layer, egui_pop_model::keymap::KeymapDoc>,
    /// Commands whose keys the user changed.
    pub rebound: BTreeSet<CommandId>,
    /// Commands whose keys were changed for the workspace.
    pub rebound_workspace: BTreeSet<CommandId>,
}

/// A key binding kept dormant (ADR 0028): its command went with a plugin
/// now disconnected. It stays in its layer, saved, takes no key, and is
/// live again when the plugin reconnects.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[non_exhaustive]
pub struct DormantKey {
    /// The binding: its keys, the command it runs, its layer and owner.
    pub binding: Binding,
    /// The disconnected plugin its command went with.
    pub plugin: PluginId,
    /// The plugin's title, as a shortcuts editor names it.
    pub plugin_title: String,
}

/// What a block or a handler asks of the application, done before the
/// next frame.
// A declaration carries a whole `CommandSpec`; requests are few and short
// lived, so it is not boxed (boxing would change the public variant).
#[allow(
    clippy::large_enum_variant,
    reason = "a declaration carries a whole CommandSpec; requests are few and short lived, and boxing would change the public variant"
)]
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    Run {
        command: CommandId,
        args: Json,
        origin: Origin,
    },
    /// A command run in a given context (a menu opened there).
    RunIn {
        command: CommandId,
        args: Json,
        origin: Origin,
        context: WhenContext,
    },
    Enable(PluginId, bool),
    /// Gives a command keys of its own in a layer, the user's or the
    /// workspace's (none: no key).
    Rebind {
        command: CommandId,
        keys: Option<String>,
        layer: Layer,
    },
    /// Gives a command several keys at once (a pointer gesture keeping
    /// its other triggers).
    RebindAll {
        command: CommandId,
        keys: Vec<String>,
        layer: Layer,
    },
    /// Takes back what a layer (the user's or the workspace's) changed
    /// of a command's keys.
    ResetKeys {
        command: CommandId,
        layer: Layer,
    },
    /// Declares a command after build (`AppHandle::declare`).
    Declare {
        owner: OwnerId,
        spec: CommandSpec,
    },
    /// Removes a command declared after build.
    Undeclare(CommandId),
    /// Loads a keymap document into a layer.
    LoadKeymap {
        doc: egui_pop_model::keymap::KeymapDoc,
        layer: Layer,
    },
    /// A workbench change asked for while the areas were drawn.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    Workbench(crate::workbench::Change),
}

struct PanelView {
    owner: OwnerId,
    draw: Option<PanelDraw>,
}

/// How a panel is drawn: plainly, or told which instance it draws.
pub(crate) enum PanelDraw {
    Plain(DrawFn),
    Instance(crate::workbench::instances::InstanceDrawFn),
}

struct StoryEntry {
    story: Story,
}

/// An event waiting for the host: source, cause, name, data.
type Held = (String, Option<Seq>, String, Json);

pub(crate) struct Shared {
    ctx: RefCell<Context>,
    store: SharedStore,
    services: RefCell<Services>,
    zones: RefCell<ZoneTable>,
    panels: RefCell<BTreeMap<PanelId, PanelView>>,
    stories: RefCell<Registry<StoryId, StoryEntry>>,
    requests: RefCell<Vec<Request>>,
    /// The origins of the commands running now, innermost last: what a
    /// command a handler starts inherits (`AppHandle::run`).
    acting: RefCell<Vec<Origin>>,
    context: RefCell<WhenContext>,
    workbench: RefCell<crate::workbench::Workbench>,
    /// Indicators fed by the journal, and the last event fed.
    indicators: RefCell<OwnedList<(crate::strips::Indicator, crate::strips::IndicatorState)>>,
    indicators_seen: std::cell::Cell<Seq>,
    /// The areas are being drawn: workbench changes wait for the frame's
    /// end.
    drawing_areas: std::cell::Cell<bool>,
    /// The centre drawn without margins.
    edge_to_edge: std::cell::Cell<bool>,
    /// The areas drawn without a frame (`AppBuilder::frameless`).
    frameless: RefCell<Vec<Area>>,
    /// The side areas whose folded strip is bare (`AppBuilder::bare_strips`).
    bare_strips: RefCell<Vec<Area>>,
    /// The system's text scaling (`AppBuilder::system_text_scale`).
    system_text_scale: std::cell::Cell<crate::text::SystemTextScale>,
    /// Whether the system always shows its scroll bars
    /// (`AppBuilder::system_always_shows_scroll_bars`).
    system_scroll_bars: std::cell::Cell<bool>,
    /// The system's lines a wheel's notch (`AppBuilder::system_wheel_lines`).
    system_wheel_lines: std::cell::Cell<u32>,
    /// Where the toasts show by default (`AppBuilder::toast_corner`).
    toast_corner: std::cell::Cell<crate::toasts::Corner>,
    /// The group handles the application allows
    /// (`AppBuilder::group_handles`).
    pub(crate) group_handles: std::cell::Cell<crate::workbench::GroupHandles>,
    /// The docks' controls (`AppBuilder::dock_controls`).
    pub(crate) dock_controls: std::cell::Cell<crate::workbench::DockControls>,
    /// The texts naming an arrangement (`AppBuilder::arrangement_strings`).
    arrangement_strings: std::cell::Cell<crate::arrangements::ArrangementStrings>,
    /// The layout's changes egui_stack said on the bus
    /// (`stack.layout.changed`) and the shell has not read yet.
    pub(crate) stack_changes: RefCell<Vec<egui_stack::bus::LayoutChange>>,
    /// The main menu drawn as a bar under the title.
    menu_bar: std::cell::Cell<bool>,
    /// The application allows the system's file chooser
    /// (`AppBuilder::system_file_chooser`).
    system_file_chooser: std::cell::Cell<bool>,
    /// Detached panels' windows are built transparent where the platform
    /// gives a surface below them (`AppBuilder::transparent_panel_windows`).
    transparent_panel_windows: std::cell::Cell<bool>,
    /// Whether the decorated windows are built transparent for rounded
    /// corners (`AppBuilder::rounded_windows`).
    rounded_windows: std::cell::Cell<bool>,
    /// The window the user worked in last (focused, clicked or typed
    /// in): a dialog opens over it.
    /// The shell panels' starting sizes (`AppBuilder::shell_panel_size`).
    shell_sizes: RefCell<Vec<(PanelId, f32)>>,
    /// The shell panels' least and largest sizes
    /// (`AppBuilder::shell_panel_min_size`, `shell_panel_max_size`).
    shell_bounds: RefCell<Vec<(PanelId, crate::workbench::ShellBounds)>>,
    /// The centre's least width (`AppBuilder::centre_min_size`).
    centre_min: std::cell::Cell<Option<crate::workbench::ShellSize>>,
    /// The panels' commands and their shared texts, installed on each
    /// context drawing the application.
    pub(crate) panel_commands: RefCell<strings::PanelCommands>,
    /// The application's name (`AppBuilder::name`).
    name: RefCell<String>,
    /// The application's id (`AppBuilder::app_id`).
    app_id: RefCell<String>,
    diagnostics: RefCell<Diagnostics>,
    derived: RefCell<Derived>,
    plugins: RefCell<Vec<PluginInfo>>,
    history: RefCell<Vec<Run>>,
    bridge: RefCell<DebugBridge>,
    traces: RefCell<Vec<Trace>>,
    pending_keys: RefCell<Option<String>>,
    /// The host; out of its cell while it dispatches.
    host: RefCell<Option<Box<dyn Host>>>,
    /// The host's history groups (`Host::groups`) while it dispatches.
    dispatch_groups: RefCell<Option<Rc<dyn crate::host::Groups>>>,
    /// The commands of plugins disconnected, by the plugin that took
    /// them away: a run of one is refused naming it, a toast's action
    /// naming one is greyed (ADR 0028).
    gone_commands: RefCell<BTreeMap<CommandId, PluginId>>,
    /// Events published while the host was dispatching.
    held: RefCell<Vec<Held>>,
    /// The journal kept for a host that keeps none.
    journal: RefCell<crate::host::Journal>,
    /// egui-pop's journal is the bus's (`crate::bus::HOST_JOURNAL`): the
    /// bus offers the journal capability and the host keeps no journal
    /// of its own (the default host keeps none then).
    journal_on_bus: std::cell::Cell<bool>,
    /// Commands whose result is to come, by id: how many.
    running: RefCell<BTreeMap<CommandId, usize>>,
    /// When each running command's oldest run started (motion clock).
    running_since: RefCell<BTreeMap<CommandId, f64>>,
    /// Collectors added by plugins.
    collectors: RefCell<Vec<(OwnerId, String)>>,
    /// A shortcuts editor waits for keys: the dispatcher stands aside.
    capturing: std::cell::Cell<bool>,
    /// The main window's paint guard ([`crate::paint_guard`]).
    pub(crate) paint_guard: RefCell<crate::paint_guard::Guard>,
    /// The shortcuts editor offers to change keys for the workspace.
    workspace_keys: std::cell::Cell<bool>,
    /// How the host names where a binding comes from.
    key_source_names: RefCell<Option<KeySourceNames>>,
    /// Declared steps (ADR 0011), their hooks, their last runs.
    steps: RefCell<Registry<StepId, StepSpec>>,
    step_hooks: RefCell<OwnedList<StepHook>>,
    step_traces: RefCell<std::collections::VecDeque<StepTrace>>,
    /// List providers, by list name, and what each gave last.
    lists: RefCell<OwnedList<crate::menus::Provider>>,
    list_traces: RefCell<BTreeMap<String, crate::menus::ListTrace>>,
    /// The menu open as a popup (`menus::popup_at`).
    popup: RefCell<Option<crate::menus::Popup>>,
    /// Documents written a short while after their last change, when a
    /// persistence directory was given.
    writer: RefCell<Option<Writer>>,
    /// State a module keeps on the application side, by type: what is
    /// neither `Send` nor a service (custom dialogs' bodies, the mount
    /// registry).
    locals: RefCell<BTreeMap<std::any::TypeId, Rc<dyn std::any::Any>>>,
    /// The context stack's projection is writing its keys.
    stack_writing: std::cell::Cell<bool>,
    /// The commands running now, innermost last, with their owners.
    running_commands: RefCell<Vec<(CommandId, Option<OwnerId>)>>,
    /// The application windows (`AppHandle::open_window`).
    pub(crate) windows: RefCell<crate::windows::Windows>,
    /// The bus: the hook kernel of the requests' listeners and the window
    /// registry (ADR 0029).
    pub(crate) bus: crate::bus::Bus,
    /// The keymap as last rebuilt, for the windows dispatching their keys
    /// in their own pass.
    keymap: RefCell<Rc<Keymap>>,
}

/// Marks a command as running while it lives (what reports name, as
/// the context stack's hand writes).
struct RunningCommand(AppHandle);

impl RunningCommand {
    fn new(app: &AppHandle, command: &CommandId, owner: Option<&OwnerId>) -> Self {
        app.0
            .running_commands
            .borrow_mut()
            .push((command.clone(), owner.cloned()));
        RunningCommand(app.clone())
    }
}

impl Drop for RunningCommand {
    fn drop(&mut self) {
        self.0.0.running_commands.borrow_mut().pop();
    }
}

/// The application at run time, cheap to clone: blocks, panels, stories
/// and command handlers reach services, the store and the command runner
/// through it.
#[derive(Clone)]
pub struct AppHandle(pub(crate) Rc<Shared>);

impl fmt::Debug for AppHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppHandle").finish_non_exhaustive()
    }
}

/// A handle that does not keep the application alive (for collectors).
#[derive(Clone)]
pub(crate) struct WeakApp(Weak<Shared>);

impl WeakApp {
    pub(crate) fn get(&self) -> Result<AppHandle, String> {
        self.0
            .upgrade()
            .map(AppHandle)
            .ok_or_else(|| "the application is gone".to_string())
    }
}

impl AppHandle {
    pub(crate) fn downgrade(&self) -> WeakApp {
        WeakApp(self.weak())
    }

    fn new(
        ctx: &Context,
        host: Box<dyn Host>,
        default_host: bool,
        bus: Option<Arc<dyn crate::bus::bus_contract::Bus>>,
    ) -> Self {
        let store = host.store();
        let keeps_journal = !default_host && host.last_seq().is_some();
        let handle = AppHandle(Rc::new(Shared {
            ctx: RefCell::new(ctx.clone()),
            store,
            services: RefCell::new(Services::default()),
            zones: RefCell::new(ZoneTable::default()),
            panels: RefCell::new(BTreeMap::new()),
            stories: RefCell::new(Registry::new()),
            requests: RefCell::new(Vec::new()),
            acting: RefCell::new(Vec::new()),
            context: RefCell::new(WhenContext::new()),
            workbench: RefCell::new(crate::workbench::Workbench::default()),
            indicators: RefCell::new(OwnedList::new()),
            indicators_seen: std::cell::Cell::new(0),
            drawing_areas: std::cell::Cell::new(false),
            edge_to_edge: std::cell::Cell::new(false),
            frameless: RefCell::new(Vec::new()),
            bare_strips: RefCell::new(Vec::new()),
            system_text_scale: std::cell::Cell::default(),
            system_scroll_bars: std::cell::Cell::default(),
            system_wheel_lines: std::cell::Cell::new(crate::pointer::SYSTEM_WHEEL_LINES),
            toast_corner: std::cell::Cell::default(),
            group_handles: std::cell::Cell::new(crate::workbench::DEFAULT_GROUP_HANDLES),
            dock_controls: std::cell::Cell::default(),
            arrangement_strings: std::cell::Cell::default(),
            stack_changes: RefCell::new(Vec::new()),
            menu_bar: std::cell::Cell::new(true),
            system_file_chooser: std::cell::Cell::new(false),
            transparent_panel_windows: std::cell::Cell::new(false),
            rounded_windows: std::cell::Cell::new(false),
            shell_sizes: RefCell::default(),
            shell_bounds: RefCell::default(),
            centre_min: std::cell::Cell::new(None),
            panel_commands: RefCell::default(),
            name: RefCell::default(),
            app_id: RefCell::default(),
            diagnostics: RefCell::new(Diagnostics::new()),
            derived: RefCell::new(Derived::default()),
            plugins: RefCell::new(Vec::new()),
            history: RefCell::new(Vec::new()),
            bridge: RefCell::new(DebugBridge::with_core_collectors()),
            traces: RefCell::new(Vec::new()),
            pending_keys: RefCell::new(None),
            host: RefCell::new(Some(host)),
            dispatch_groups: RefCell::new(None),
            gone_commands: RefCell::new(BTreeMap::new()),
            held: RefCell::new(Vec::new()),
            journal: RefCell::new(crate::host::Journal::default()),
            journal_on_bus: std::cell::Cell::new(false),
            running: RefCell::new(BTreeMap::new()),
            running_since: RefCell::new(BTreeMap::new()),
            collectors: RefCell::new(Vec::new()),
            capturing: std::cell::Cell::new(false),
            paint_guard: RefCell::default(),
            workspace_keys: std::cell::Cell::new(false),
            key_source_names: RefCell::new(None),
            steps: RefCell::new(Registry::new()),
            step_hooks: RefCell::new(OwnedList::new()),
            step_traces: RefCell::new(std::collections::VecDeque::new()),
            lists: RefCell::new(OwnedList::new()),
            list_traces: RefCell::new(BTreeMap::new()),
            popup: RefCell::new(None),
            writer: RefCell::new(None),
            locals: RefCell::new(BTreeMap::new()),
            stack_writing: std::cell::Cell::new(false),
            running_commands: RefCell::new(Vec::new()),
            windows: RefCell::default(),
            bus: crate::bus::Bus::new(bus),
            keymap: RefCell::default(),
        }));
        // One journal per process: the bus's, when it offers one and the
        // host keeps none of its own.
        let kernel = &handle.0.bus.kernel;
        if kernel.journal().is_some() && !keeps_journal {
            match crate::bus::bus_contract::declare_all(&**kernel, &[crate::bus::HOST_JOURNAL])
                .into_iter()
                .next()
            {
                None => handle.0.journal_on_bus.set(true),
                Some(refused) => {
                    log::error!(target: "egui_pop", "{refused}: egui-pop keeps its own journal");
                }
            }
        }
        // The host says its jobs on `pop.job.event`.
        if let Some(h) = handle.0.host.borrow_mut().as_mut() {
            h.set_job_publisher(handle.0.bus.jobs.clone());
        }
        // Every setting changed is said once on the bus.
        crate::bus::settings::hear(&mut lock(&handle.0.store), &handle.0.bus.settings_heard);
        handle
    }

    /// The state of type `T` kept on the application side, made on first
    /// use: one value per type and per application, shared by its windows
    /// and gone with it. A plugin or a host keeps its own state there
    /// under a type of its own (a private type keeps others out).
    pub fn local<T: Default + 'static>(&self) -> Rc<T> {
        let id = std::any::TypeId::of::<T>();
        let any = self
            .0
            .locals
            .borrow_mut()
            .entry(id)
            .or_insert_with(|| Rc::new(T::default()) as Rc<dyn std::any::Any>)
            .clone();
        any.downcast::<T>()
            .unwrap_or_else(|_| unreachable!("kept under its own type"))
    }

    /// Records a diagnostic found at run time (ADR 0003).
    pub(crate) fn report_diagnostic(&self, d: Diagnostic) {
        self.0.diagnostics.borrow_mut().push(d);
    }

    fn weak(&self) -> Weak<Shared> {
        Rc::downgrade(&self.0)
    }

    /// The debug bridge's collectors, their descriptions and actions.
    pub fn debug_describe(&self) -> Json {
        self.0.bridge.borrow().describe()
    }

    /// Every capability an agent may name, as one list of
    /// [`PROTOCOL`](egui_pop_core::debug::PROTOCOL) 1:
    /// `{ "protocol", "capabilities": [..] }`. The collectors' actions
    /// (`kind: "action"`, see `DebugBridge::capabilities`), then every
    /// command (`kind: "command"`, `name` its id, called through
    /// `commands.run` with `{ "id", "args" }`): `description`,
    /// `mutates` (not read-only), `agent`, `args` (a JSON Schema, or
    /// `null`), `example` (its free description of the arguments when
    /// not a schema), `result` (`null`) and `call`. `bridge.describe`
    /// answers it to an agent.
    pub fn debug_capabilities(&self) -> Json {
        use egui_pop_core::debug::{PROTOCOL, is_schema};
        let mut caps = self.0.bridge.borrow().capabilities();
        for (s, _) in self.commands() {
            let (args, example) = if is_schema(&s.args) {
                (s.args.clone(), Json::Null)
            } else {
                (Json::Null, s.args.clone())
            };
            caps.push(json!({
                "kind": "command",
                "name": s.id,
                "title": s.title,
                "description": s.description,
                "mutates": !s.read_only,
                "agent": s.agent,
                "destructive": s.destructive,
                // The calls destructive by their arguments, when the
                // command is not destructive whole.
                "destructive_if": s.destructive_if,
                "private": s.private,
                "args": args,
                "example": example,
                "result": Json::Null,
                "call": { "collector": "commands", "action": "run", "id": s.id },
            }));
        }
        // The windows an agent may name (`window` on `call` and
        // `snapshot`), the main one first.
        let windows: Vec<Json> = self
            .windows()
            .into_iter()
            .map(|w| json!({ "id": w.id, "title": w.title, "main": w.main, "active": w.active }))
            .collect();
        json!({ "protocol": PROTOCOL, "capabilities": caps, "windows": windows })
    }

    /// A bridge call, outside any step. `bridge.describe` lists the
    /// bridge itself, so it is answered here, the bridge not borrowed.
    fn bridge_call_as(
        &self,
        collector: &str,
        action: &str,
        args: &Json,
        origin: &Origin,
    ) -> Feedback {
        if collector == BRIDGE && action == "describe" {
            let refused = self
                .0
                .bridge
                .borrow()
                .refusal(collector, action, args, origin);
            if refused.is_none() {
                let f = Feedback {
                    ok: true,
                    collector: collector.into(),
                    action: action.into(),
                    mutates: false,
                    message: format!("`{collector}.{action}` read"),
                    data: self.debug_capabilities(),
                };
                self.0.bridge.borrow_mut().record(f.clone());
                return f;
            }
        }
        self.0
            .bridge
            .borrow_mut()
            .call_as(&self.egui(), collector, action, args, origin)
    }

    /// The number of requests queued for the next frame (commands to
    /// run, plugins to connect...).
    pub(crate) fn queued_requests(&self) -> usize {
        self.0.requests.borrow().len()
    }

    /// The debug bridge's mode now ([`AppBuilder::debug_bridge`]): what
    /// it lets anyone but the user do. A transport out of the process
    /// (`egui-pop-agent`) reads it to refuse snapshots when it is `Off`.
    pub fn debug_bridge_mode(&self) -> egui_pop_core::debug::BridgeMode {
        self.0.bridge.borrow().mode()
    }

    /// Every collector's snapshot.
    pub fn debug_snapshot(&self) -> Json {
        self.0.bridge.borrow().snapshot(&self.egui())
    }

    /// The window group an agent's call names (an application window's
    /// id, `main` for the main window), or the active window's without
    /// one (ADR 0025).
    pub fn window_group_named(&self, window: Option<&str>) -> Result<egui::ViewportId, String> {
        match window {
            None => Ok(self.window_group(self.active_window())),
            Some(w) => {
                let id = crate::windows::WindowId::new(w);
                let viewport = if w == crate::windows::WindowId::MAIN {
                    Some(egui::ViewportId::ROOT)
                } else {
                    self.window_viewport(&id)
                };
                viewport
                    .map(|v| self.window_group(v))
                    .ok_or_else(|| format!("no open window `{w}`"))
            }
        }
    }

    /// Why `args` may not run `command`: they do not match its JSON
    /// Schema (`CommandSpec::schema`), as `refused by
    /// `pop.command.args`: ...`. `None` when they match, when its
    /// arguments are only described, or for a command that is not there.
    /// Every run is checked so before its handler; this asks before (the
    /// bridge's `commands.run`, to answer an agent at once).
    pub fn command_args_refusal(&self, command: &CommandId, args: &Json) -> Option<String> {
        let commands = self.commands();
        let (spec, _) = commands.iter().find(|(s, _)| &s.id == command)?;
        crate::bus::args_refusal(spec, args)
            .map(|r| format!("refused by `{}`: {r}", crate::bus::ARGS_VALIDATOR))
    }

    /// Whether this bridge call destroys or discards what cannot easily
    /// be had back: an action declared so, `commands.run` of a
    /// destructive command (`CommandSpec::destructive`) or of a call its
    /// arguments make destructive (`CommandSpec::destructive_if`). The agent
    /// socket asks the user before it runs such a call for an agent.
    pub fn debug_destructive(&self, collector: &str, action: &str, args: &Json) -> bool {
        self.0.bridge.borrow().destructive(collector, action, args)
    }

    /// Whether this bridge call changes the application (its collector
    /// says so for these arguments); `true` for an action the bridge
    /// does not know, as a call treats it. The agent socket's grants
    /// hold a read-only agent to the calls that do not.
    pub fn debug_mutates(&self, collector: &str, action: &str, args: &Json) -> bool {
        self.0
            .bridge
            .borrow()
            .mutates(collector, action, args)
            .unwrap_or(true)
    }

    /// Why `origin` may not make this bridge call (its mode, the
    /// action's `agent` flag), `None` when it may or when there is no
    /// such action. The call itself is refused the same way; this asks
    /// before (the agent socket, before asking the user to confirm).
    pub fn debug_refusal(
        &self,
        collector: &str,
        action: &str,
        args: &Json,
        origin: &Origin,
    ) -> Option<String> {
        self.0
            .bridge
            .borrow()
            .refusal(collector, action, args, origin)
    }

    /// Every collector's snapshot, seen from a window (an application
    /// window's id; the active window without one): the dialog shown
    /// there, the context its commands run in.
    pub fn debug_snapshot_in(&self, window: Option<&str>) -> Result<Json, String> {
        let group = self.window_group_named(window)?;
        let _group = crate::windows::enter_group(Some(group));
        Ok(self.debug_snapshot())
    }

    /// Calls a collector's action for `origin` in a window (an
    /// application window's id; the active window without one): a
    /// command runs in that window's context (`appWindow`, `modalOpen`),
    /// and what it opens (a dialog, a toast, the palette) shows there;
    /// `dialogs.answer` answers the dialog shown there.
    pub fn debug_call_in(
        &self,
        window: Option<&str>,
        collector: &str,
        action: &str,
        args: &Json,
        origin: Origin,
    ) -> Feedback {
        let group = match self.window_group_named(window) {
            Ok(g) => g,
            Err(e) => {
                return Feedback {
                    ok: false,
                    collector: collector.into(),
                    action: action.into(),
                    mutates: false,
                    message: e,
                    data: Json::Null,
                };
            }
        };
        let _group = crate::windows::enter_group(Some(group));
        self.debug_call_as(collector, action, args, origin)
    }

    /// Calls a collector's action as the agent
    /// (`Origin::Agent("debug-bridge")`); always returns a feedback
    /// block. An action not offered to agents is refused, and every
    /// call goes through the [`STEP_DEBUG_CALL`] step (see
    /// [`AppHandle::debug_call_as`]). `commands.run` is queued here (the
    /// App runs it before the next frame); `App::debug_call` runs it at
    /// once.
    pub fn debug_call(&self, collector: &str, action: &str, args: &Json) -> Feedback {
        self.debug_call_as(collector, action, args, egui_pop_core::debug::agent())
    }

    /// Calls a collector's action for `origin`: the agent's calls go
    /// through [`AppHandle::debug_call`], the user's (the devtools
    /// panel, a debug page) come here with `Origin::User`. Only the user
    /// may call an action not offered to agents: for anyone else it is
    /// refused, in the bridge's log and on the journal
    /// (`debug.call.refused`, from the caller). Every other call runs
    /// through the [`STEP_DEBUG_CALL`] step, which a plugin may veto
    /// (`debug.call.vetoed` on the journal).
    pub fn debug_call_as(
        &self,
        collector: &str,
        action: &str,
        args: &Json,
        origin: Origin,
    ) -> Feedback {
        let (spec, refusal, mutates) = {
            let b = self.0.bridge.borrow();
            (
                b.action(collector, action),
                b.refusal(collector, action, args, &origin),
                b.mutates(collector, action, args).unwrap_or(true),
            )
        };
        if spec.is_none() {
            // No such action: the bridge's answer lists what exists.
            return self.0.bridge.borrow_mut().call_as(
                &self.egui(),
                collector,
                action,
                args,
                &origin,
            );
        }
        let source = source_of(&origin);
        // A private command's arguments are private data: its call's
        // events and trace are marked so, as the command's own are, and
        // readers that do not read private data get them redacted
        // (`host::redact_private`).
        let private = self.call_is_private(collector, action, args);
        if let Some(reason) = refusal {
            let feedback =
                self.0
                    .bridge
                    .borrow_mut()
                    .call_as(&self.egui(), collector, action, args, &origin);
            let mut refused =
                json!({ "collector": collector, "action": action, "args": args, "reason": reason });
            if private {
                refused[crate::steps::PRIVATE] = Json::Bool(true);
            }
            self.publish(&source, None, "debug.call.refused", refused);
            return feedback;
        }
        let mut ran: Option<Feedback> = None;
        let mut asked =
            json!({ "collector": collector, "action": action, "args": args, "origin": source });
        if private {
            asked[crate::steps::PRIVATE] = Json::Bool(true);
        }
        // A call that only reads is not published nor traced when it runs
        // (an agent polling would fill both); its veto and its failure
        // are.
        let out = self.step_with(&STEP_DEBUG_CALL, asked, !mutates, |app, a| {
            let f = app.bridge_call_as(
                a["collector"].as_str().unwrap_or_default(),
                a["action"].as_str().unwrap_or_default(),
                &a["args"],
                // The caller stays who it is, whatever a redirection says.
                &origin,
            );
            // Only the message: the data may be large (the journal's own
            // events, for `journal.since`).
            let result = if f.ok {
                Ok(json!({ "message": f.message }))
            } else {
                Err(f.message.clone())
            };
            ran = Some(f);
            result
        });
        let feedback = |ok: bool, message: String, data: Json| Feedback {
            ok,
            collector: collector.into(),
            action: action.into(),
            mutates,
            message,
            data,
        };
        let feedback = match out {
            Outcome::Done(result) => match ran {
                Some(f) => return f,
                // A plugin's run-hook did it instead.
                None => match result {
                    Ok(data) => feedback(
                        true,
                        format!("`{collector}.{action}` done by a plugin"),
                        data,
                    ),
                    Err(e) => feedback(
                        false,
                        format!("`{collector}.{action}` failed: {e}"),
                        Json::Null,
                    ),
                },
            },
            Outcome::Vetoed { by, reason } => feedback(
                false,
                format!("`{collector}.{action}` vetoed by {by}: {reason}"),
                Json::Null,
            ),
        };
        self.0.bridge.borrow_mut().record(feedback.clone());
        feedback
    }

    /// Whether a bridge call carries a private command's arguments:
    /// `commands.run` of a command declared private, or of one no longer
    /// declared (as the `commands` collector's history counts it).
    fn call_is_private(&self, collector: &str, action: &str, args: &Json) -> bool {
        if (collector, action) != ("commands", "run") {
            return false;
        }
        args.get("id")
            .and_then(Json::as_str)
            .and_then(|id| CommandId::new(id).ok())
            .is_none_or(|id| self.command(&id).is_none_or(|s| s.private))
    }

    /// The feedback blocks of the last bridge calls.
    pub fn debug_log(&self) -> Vec<Feedback> {
        self.0.bridge.borrow().log().cloned().collect()
    }

    /// The last key resolutions, oldest first.
    pub fn key_traces(&self) -> Vec<Trace> {
        self.0.traces.borrow().clone()
    }

    /// The chords of a shortcut in progress.
    pub fn pending_keys(&self) -> Option<String> {
        self.0.pending_keys.borrow().clone()
    }

    /// The egui context the application draws in.
    pub fn egui(&self) -> Context {
        self.0.ctx.borrow().clone()
    }

    /// Records commands derived from a panel (see
    /// `strings::PanelCommand`), installed on the current context now and
    /// on each context the application is drawn in.
    pub(crate) fn add_panel_commands(
        &self,
        entries: impl IntoIterator<Item = (String, strings::PanelCommand)>,
    ) {
        let mut all = self.0.panel_commands.borrow_mut();
        Arc::make_mut(&mut all).extend(entries);
        strings::set_panel_commands(&self.egui(), all.clone());
    }

    /// The texts naming an arrangement of the panels, the application's
    /// (`AppBuilder::arrangement_strings`) or egui-pop's.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn arrangement_strings(&self) -> crate::arrangements::ArrangementStrings {
        self.0.arrangement_strings.get()
    }

    /// The application's name (`AppBuilder::name`); empty when none was
    /// given.
    pub fn name(&self) -> String {
        self.0.name.borrow().clone()
    }

    /// The application's id (`AppBuilder::app_id`), reverse-DNS
    /// (`org.example.App`); empty when none was given.
    pub fn app_id(&self) -> String {
        self.0.app_id.borrow().clone()
    }

    /// The value store.
    pub fn store(&self) -> SharedStore {
        self.0.store.clone()
    }

    /// The value at `path` in the store, as `T` (`None`: not declared,
    /// or not a `T`): `app.value::<f64>("swatch/hue")`.
    pub fn value<T: egui_pop_core::binding::Bindable>(&self, path: &str) -> Option<T> {
        egui_pop_core::binding::read(&self.0.store, path)
    }

    /// A setting's value, as `T` (`None`: not declared, or not a `T`):
    /// `app.setting::<bool>(&SHOW_CODE)`, read at `settings/<id>`.
    pub fn setting<T: egui_pop_core::binding::Bindable>(&self, id: &SettingId) -> Option<T> {
        self.value(&id.path())
    }

    /// The persistence directory (`AppBuilder::persist`), if one was
    /// given.
    pub fn persist(&self) -> Option<Persist> {
        self.0.writer.borrow().as_ref().map(|w| w.persist().clone())
    }

    /// Writes a document under the persistence directory about a second
    /// after its last change (the debounced writer of
    /// `egui_pop_core::persist`): offering the same text again does
    /// nothing, a new one moves the deadline. `false` without a
    /// directory. Pending documents are written at the deadline, by
    /// [`AppHandle::flush_documents`] and by `App::save`.
    pub fn save_later(&self, name: &str, text: String) -> bool {
        let ctx = self.egui();
        let now = egui_pop_core::motion::now(&ctx);
        let mut w = self.0.writer.borrow_mut();
        let Some(w) = w.as_mut() else {
            return false;
        };
        if w.offer(name, text, now) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                egui_pop_core::persist::DEBOUNCE,
            ));
        }
        true
    }

    /// Records that a document's text is on disk (just loaded):
    /// [`AppHandle::save_later`] writes it again only once it changes.
    pub fn saved_already(&self, name: &str, text: &str) {
        if let Some(w) = self.0.writer.borrow_mut().as_mut() {
            w.written(name, text);
        }
    }

    /// Writes every document waiting in the debounced writer now; what
    /// was written and how it went.
    pub fn flush_documents(&self) -> Vec<(String, Result<(), PersistError>)> {
        self.0
            .writer
            .borrow_mut()
            .as_mut()
            .map(Writer::flush)
            .unwrap_or_default()
    }

    /// The documents waiting in the debounced writer.
    pub fn pending_documents(&self) -> Vec<String> {
        self.0
            .writer
            .borrow()
            .as_ref()
            .map(|w| w.pending().into_iter().map(str::to_string).collect())
            .unwrap_or_default()
    }

    /// Appends an event to the host's journal (held until the host is
    /// free when published from a command it is running).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn publish(&self, source: &str, cause: Option<Seq>, name: &str, data: Json) {
        match self.0.host.borrow_mut().as_mut() {
            Some(h) => {
                self.publish_to(h.as_mut(), source, cause, name, data);
            }
            None => self
                .0
                .held
                .borrow_mut()
                .push((source.into(), cause, name.into(), data)),
        }
    }

    /// Publishes on the host's journal, or on egui-pop's when the host
    /// keeps none.
    fn publish_to(
        &self,
        h: &mut dyn Host,
        source: &str,
        cause: Option<Seq>,
        name: &str,
        data: Json,
    ) -> Seq {
        if let Some(journal) = self.bus_journal() {
            match crate::bus::journal::publish(journal, source, cause, name, data) {
                Ok(seq) => return seq,
                Err(refused) => {
                    log::error!(target: "egui_pop", "`{name}` not journaled: {refused}");
                    return journal.last_seq();
                }
            }
        }
        // The data goes to whichever keeps it: a host keeping no journal
        // gets it back unused, so it is cloned only for the fallback.
        match h.publish(source, cause, name, data.clone()) {
            Some(seq) => seq,
            None => self
                .0
                .journal
                .borrow_mut()
                .publish(source, cause, name, data),
        }
    }

    /// The journal's events after `seq` (empty while the host is
    /// dispatching), read through the host.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn events_since(&self, seq: Seq) -> Vec<Event> {
        if let Some(journal) = self.bus_journal() {
            return journal
                .since(seq, usize::MAX)
                .entries
                .iter()
                .map(crate::bus::journal::event_of)
                .collect();
        }
        self.0
            .host
            .borrow()
            .as_ref()
            .map(|h| {
                h.since(seq)
                    .unwrap_or_else(|| self.0.journal.borrow().since(seq))
            })
            .unwrap_or_default()
    }

    /// The bus's journal, when it is egui-pop's (`crate::bus::HOST_JOURNAL`).
    fn bus_journal(&self) -> Option<&dyn crate::bus::bus_contract_journal::Journal> {
        if self.0.journal_on_bus.get() {
            self.0.bus.kernel.journal()
        } else {
            None
        }
    }

    /// Reads the host (`None` while it dispatches a command).
    fn with_host<R>(&self, f: impl FnOnce(&dyn Host) -> R) -> Option<R> {
        self.0.host.borrow().as_deref().map(f)
    }

    /// The host's history groups while it dispatches a command.
    pub(crate) fn dispatch_groups(&self) -> Option<Rc<dyn crate::host::Groups>> {
        self.0.dispatch_groups.borrow().clone()
    }

    /// Changes the host (`None` while it dispatches a command).
    pub(crate) fn with_host_mut<R>(
        &self,
        f: impl FnOnce(&mut (dyn Host + 'static)) -> R,
    ) -> Option<R> {
        let mut host = self.0.host.borrow_mut();
        host.as_mut().map(|h| f(h.as_mut()))
    }

    /// Whether Ctrl+Z would undo something now, in the history focus
    /// picks (`crate::history::target`; `false` while the host dispatches
    /// a command).
    pub fn can_undo(&self) -> bool {
        crate::history::can_undo(self)
    }

    /// Whether Ctrl+Shift+Z would redo something now.
    pub fn can_redo(&self) -> bool {
        crate::history::can_redo(self)
    }

    /// What an undo would take back ("exposure change").
    pub fn undo_label(&self) -> Option<String> {
        crate::history::undo_label(self)
    }

    /// What a redo would do again.
    pub fn redo_label(&self) -> Option<String> {
        crate::history::redo_label(self)
    }

    /// A command's title as menus show it now, in the interface's
    /// language: the application's live title when it gives one on
    /// `pop.command.label` ([`command_text`](Self::command_text)); else
    /// the declared title, undo and redo naming what they would do
    /// ("Undo exposure change").
    pub fn command_title(&self, spec: &CommandSpec) -> String {
        if let Some(t) = self.command_text(&spec.id).title {
            return t;
        }
        let ctx = self.egui();
        let title = strings::command_title(&ctx, spec.id.as_str(), &spec.title);
        let label = if spec.id == CMD_UNDO {
            self.undo_label()
        } else if spec.id == CMD_REDO {
            self.redo_label()
        } else {
            None
        };
        match label.filter(|l| !l.is_empty()) {
            Some(l) => strings::tr_args(
                &ctx,
                &crate::strings::COMMAND_WITH_CHANGE,
                &[("title", &title), ("change", &l)],
            ),
            None => title,
        }
    }

    /// A command's tooltip as menus show it now: the application's live
    /// tooltip when it gives one on `pop.command.label`
    /// ([`command_text`](Self::command_text)), else the declared
    /// description, translated (empty stays empty).
    pub fn command_tooltip(&self, spec: &CommandSpec) -> String {
        match self.command_text(&spec.id).tooltip {
            Some(t) => t,
            None => strings::command_description(&self.egui(), spec.id.as_str(), &spec.description),
        }
    }

    /// A command's title as a menu, a toolbar or the tray shows it: its
    /// [`command_title`](Self::command_title) without the trailing hint of
    /// its arguments, which the palette keeps
    /// ([`strings::without_argument_hint`]).
    pub fn command_menu_title(&self, spec: &CommandSpec) -> String {
        strings::without_argument_hint(&self.command_title(spec)).to_string()
    }

    /// A settings section's title as shown: the owner's plugin title
    /// translated (`plugin-<id>.title`), or the section as a hook named
    /// it.
    pub(crate) fn section_title(&self, ctx: &Context, owner: &OwnerId, section: &str) -> String {
        let derived = self.0.derived.borrow();
        match derived.sections.get(owner) {
            Some(title) if title == section => strings::plugin_title(ctx, owner.as_str(), section),
            _ => section.to_string(),
        }
    }

    /// A panel's title as shown (its id when it is not declared).
    /// A panel's declared kind: a view when it is not declared.
    pub(crate) fn panel_kind(&self, id: &PanelId) -> egui_pop_model::panels::PanelKind {
        self.workbench_mut()
            .spec(id)
            .map(|s| s.kind)
            .unwrap_or_default()
    }

    pub(crate) fn panel_title(&self, ctx: &Context, id: &PanelId) -> String {
        // An instance not renamed: its kind's title (translated) and its
        // number.
        if id.is_instance() {
            let renamed = self
                .workbench_mut()
                .layout
                .instance(id)
                .and_then(|i| i.title.clone());
            if let Some(t) = renamed {
                return t;
            }
            if self.workbench_mut().spec(id).is_some() {
                let kind = self.panel_title(ctx, &id.kind());
                return format!("{kind} {}", id.instance_number());
            }
        }
        let title = self.workbench_mut().spec(id).map(|s| s.title.clone());
        match title {
            Some(t) => strings::panel_title(ctx, id.as_str(), &t),
            None => id.to_string(),
        }
    }

    /// Undoes through the [`STEP_UNDO`] step, in the history focus
    /// picks (`crate::history::undo`): its hooks, then (unless a run-hook
    /// replaces it) the owner's undo; the journal says how it went. What
    /// `edit.undo` runs.
    pub fn undo(&self, origin: &Origin) -> Outcome {
        crate::history::undo(self, origin)
    }

    /// Redoes through the [`STEP_REDO`] step.
    pub fn redo(&self, origin: &Origin) -> Outcome {
        crate::history::redo(self, origin)
    }

    /// Every overlay on screen, bottom first, with where it was drawn
    /// last: dialogs, modals, popovers and menus of the overlay stack,
    /// the toast stack, then egui's popups. What an application keeps
    /// its own hit-testing and pictures right with, without egui-pop's
    /// internal ids. They are the window's being drawn (the main window
    /// outside a pass): each window has its own overlays.
    pub fn overlay_rects(&self) -> Vec<OverlayRect> {
        let ctx = self.egui();
        let dialog = self
            .service(&crate::dialogs::DIALOGS)
            .and_then(|d| d.current_in(self.window_group(ctx.viewport_id())))
            .map(|(id, _)| id);
        let mut known: Vec<Id> = Vec::new();
        let mut out: Vec<OverlayRect> = overlay::rects(&ctx)
            .into_iter()
            .map(|(spec, rect)| {
                known.push(spec.id);
                let (kind, id) = match dialog {
                    Some(n) if spec.id == crate::dialogs::overlay_id(n) => {
                        (OverlayKind::Dialog, format!("dialog:{n}"))
                    }
                    _ => (
                        match spec.kind {
                            overlay::Kind::Modal => OverlayKind::Modal,
                            overlay::Kind::Popover => OverlayKind::Popover,
                            overlay::Kind::Menu => OverlayKind::Menu,
                        },
                        spec.label.clone(),
                    ),
                };
                OverlayRect { kind, id, rect }
            })
            .collect();
        // A drop hint not armed is not drawn.
        if let Some(hint) = self.drop_hint().filter(|h| h.armed) {
            out.push(OverlayRect {
                kind: OverlayKind::DropHint,
                id: hint.name(),
                rect: hint.rect,
            });
        }
        let toasts = crate::toasts::area_id();
        known.push(toasts);
        // The toasts are drawn in the active window only.
        if self.active_window() == ctx.viewport_id()
            && self
                .service(&crate::toasts::TOASTS)
                .is_some_and(|t| !t.shown().is_empty())
            && let Some(rect) = ctx.memory(|m| m.area_rect(toasts))
        {
            out.push(OverlayRect {
                kind: OverlayKind::Toasts,
                id: "toasts".into(),
                rect,
            });
        }
        let mut popups: Vec<(Id, egui::Rect)> = ctx.memory(|m| {
            m.areas()
                .visible_layer_ids()
                .into_iter()
                .filter(|l| l.order == egui::Order::Foreground && !known.contains(&l.id))
                .filter_map(|l| m.area_rect(l.id).map(|r| (l.id, r)))
                .collect()
        });
        popups.sort_by_key(|a| a.0.value());
        let menu = self.popup().map(|p| p.menu);
        out.extend(popups.into_iter().map(|(id, rect)| match &menu {
            Some(m) if id == crate::menus::popup_id() => OverlayRect {
                kind: OverlayKind::Menu,
                id: m.to_string(),
                rect,
            },
            _ => OverlayRect {
                kind: OverlayKind::Popup,
                id: format!("popup:{}", id.short_debug_format()),
                rect,
            },
        }));
        out
    }

    /// The journal's last sequence number, as the host says.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn last_event(&self) -> Seq {
        if let Some(journal) = self.bus_journal() {
            return journal.last_seq();
        }
        self.0.host.borrow().as_ref().map_or(0, |h| {
            h.last_seq()
                .unwrap_or_else(|| self.0.journal.borrow().last())
        })
    }

    pub(crate) fn add_collector(&self, owner: &OwnerId, c: FnCollector) -> Result<(), CtxError> {
        let name = egui_pop_core::debug::Collector::name(&c).to_string();
        self.0
            .bridge
            .borrow_mut()
            .register(c)
            .map_err(CtxError::Collector)?;
        self.0.collectors.borrow_mut().push((owner.clone(), name));
        Ok(())
    }

    /// Runs a step (ADR 0011): its before-hooks (veto, redirect), its
    /// run-hook or `default`, its after-hooks; publishes the step on the
    /// journal and keeps a trace. Hooks run without any registry
    /// borrowed: they may run other steps or ask for commands.
    pub fn step(
        &self,
        step: &StepId,
        args: Json,
        default: impl FnOnce(&AppHandle, &Json) -> Result<Json, String>,
    ) -> Outcome {
        self.step_with(step, args, false, default)
    }

    /// As [`AppHandle::step`]; `quiet`, a run that succeeds is neither
    /// published nor traced (a veto or a failure is).
    pub(crate) fn step_with(
        &self,
        step: &StepId,
        args: Json,
        quiet: bool,
        default: impl FnOnce(&AppHandle, &Json) -> Result<Json, String>,
    ) -> Outcome {
        let hooks: Vec<(OwnerId, HookFn)> = self
            .0
            .step_hooks
            .borrow()
            .iter()
            .filter(|s| s.item.step == *step)
            .map(|s| (s.owner.clone(), s.item.f.clone()))
            .collect();
        let declared = self.0.steps.borrow().contains(step);
        let (outcome, trace) = crate::steps::run(self, step, args, hooks, declared, quiet, default);
        if quiet && outcome.ok() {
            return outcome;
        }
        let mut traces = self.0.step_traces.borrow_mut();
        traces.push_back(trace);
        while traces.len() > crate::steps::TRACES {
            traces.pop_front();
        }
        outcome
    }

    /// The declared steps, with their hooks (owner, kind), in
    /// declaration order.
    pub fn steps(&self) -> Vec<StepInfo> {
        let hooks = self.0.step_hooks.borrow();
        self.0
            .steps
            .borrow()
            .in_order()
            .into_iter()
            .map(|(id, slot)| StepInfo {
                spec: slot.item.clone(),
                owner: slot.owner.clone(),
                hooks: hooks
                    .iter()
                    .filter(|h| h.item.step == *id)
                    .map(|h| HookInfo {
                        owner: h.owner.clone(),
                        kind: h.item.f.kind(),
                    })
                    .collect(),
            })
            .collect()
    }

    /// The last runs of steps, oldest first.
    pub fn step_traces(&self) -> Vec<StepTrace> {
        self.0.step_traces.borrow().iter().cloned().collect()
    }

    pub(crate) fn declare_step(&self, owner: &OwnerId, spec: StepSpec) -> Result<(), CtxError> {
        let id = spec.id.clone();
        self.0
            .steps
            .borrow_mut()
            .insert(owner, id, spec)
            .map_err(|t| CtxError::Step {
                id: t.id.to_string(),
                by: t.by,
            })
    }

    pub(crate) fn add_step_hook(&self, owner: &OwnerId, step: StepId, f: HookFn) {
        self.0
            .step_hooks
            .borrow_mut()
            .push(owner, StepHook { step, f });
    }

    pub(crate) fn add_list_provider(&self, owner: &OwnerId, provider: crate::menus::Provider) {
        self.0.lists.borrow_mut().push(owner, provider);
    }

    /// The entries of a list (`MenuItem::list`), asked of its provider (the
    /// last registered for the name) in a context; empty without one.
    /// Menus ask when they open; what it gave is kept for the `lists`
    /// collector.
    pub fn list_items(&self, name: &str, cx: &WhenContext) -> Vec<crate::menus::ListItem> {
        let provider = self
            .0
            .lists
            .borrow()
            .iter()
            .filter(|s| s.item.name == name)
            .last()
            .map(|s| (s.owner.clone(), s.item.f.clone()));
        let Some((owner, f)) = provider else {
            return Vec::new();
        };
        let items = f(self, cx);
        self.0.list_traces.borrow_mut().insert(
            name.to_string(),
            crate::menus::ListTrace {
                name: name.to_string(),
                owner,
                items: items.clone(),
            },
        );
        items
    }

    /// The list providers (name, owner) and what each gave last.
    pub fn lists(&self) -> Json {
        let traces = self.0.list_traces.borrow();
        json!(
            self.0
                .lists
                .borrow()
                .iter()
                .map(|s| json!({
                    "name": s.item.name,
                    "owner": s.owner,
                    "last": traces.get(&s.item.name).map(|t| &t.items),
                }))
                .collect::<Vec<_>>()
        )
    }

    pub(crate) fn popup(&self) -> Option<crate::menus::Popup> {
        self.0.popup.borrow().clone()
    }

    pub(crate) fn set_popup(&self, popup: Option<crate::menus::Popup>) {
        *self.0.popup.borrow_mut() = popup;
    }

    /// Whether a run of this command waits for its result.
    pub fn running(&self, id: &CommandId) -> bool {
        self.0.running.borrow().get(id).is_some_and(|n| *n > 0)
    }

    /// When the command's waiting runs started, by the motion clock
    /// (`egui_pop_core::motion::now`): what a busy indicator's delay
    /// counts from. `None` when no run waits.
    pub fn running_since(&self, id: &CommandId) -> Option<f64> {
        self.0.running_since.borrow().get(id).copied()
    }

    /// Whether the host is in its cell (not lent to a dispatch).
    pub(crate) fn host_free(&self) -> bool {
        self.0.host.try_borrow().is_ok_and(|h| h.is_some())
    }

    pub(crate) fn publish_now(
        &self,
        source: &str,
        cause: Option<Seq>,
        name: &str,
        data: Json,
    ) -> Seq {
        let mut host = self.0.host.borrow_mut();
        let h = host.as_mut().expect("the host is free outside a dispatch");
        for (s, c, n, d) in self.0.held.borrow_mut().drain(..) {
            self.publish_to(h.as_mut(), &s, c, &n, d);
        }
        self.publish_to(h.as_mut(), source, cause, name, data)
    }

    /// A service, typed.
    pub fn service<T: Send + Sync + 'static>(&self, token: &ServiceToken<T>) -> Option<Arc<T>> {
        self.0.services.borrow().get(token)
    }

    /// The theme service.
    pub fn theme(&self) -> Arc<ThemeService> {
        self.service(&THEME)
            .expect("the framework provides the theme")
    }

    /// Asks for a command, run before the next frame for whoever the
    /// code asking acts for ([`AppHandle::acting_origin`]): the user, or
    /// the origin of the command whose handler asks. A command an agent
    /// started runs the commands it starts as that agent.
    pub fn run(&self, command: CommandId, args: Json) {
        self.run_as(command, args, self.acting_origin());
    }

    /// Asks for a command with an origin. While a command runs for
    /// anyone but the user, its handler may not claim the user's origin,
    /// and one running for an agent may not claim any other than an
    /// agent's: such a request is refused, on the journal
    /// (`command.refused`, from the origin acting) and in the log. To act
    /// for the user, ask the user (a dialog: the user's answer runs its
    /// command as the user).
    pub fn run_as(&self, command: CommandId, args: Json, origin: Origin) {
        let acting = self.acting_origin();
        if let Some(reason) = escalation(&acting, &origin) {
            log::warn!(target: "egui_pop", "command `{command}`: {reason}");
            self.publish(
                &source_of(&acting),
                None,
                "command.refused",
                json!({ "command": command, "origin": source_of(&origin), "reason": reason }),
            );
            return;
        }
        // Asked from an application window (its content, a command run
        // there): it runs in that window's context.
        let group = crate::windows::current_group().map(|g| self.window_group(g));
        if group.is_some_and(|g| g != egui::ViewportId::ROOT) {
            let context = self.when_context();
            self.push_request(Request::RunIn {
                command,
                args,
                origin,
                context,
            });
            return;
        }
        self.push_request(Request::Run {
            command,
            args,
            origin,
        });
    }

    /// Who the code running now acts for: the origin of the innermost
    /// command whose handler (or host dispatch) is running, else the
    /// user. A command's handler gets it as `Call::origin` too.
    pub fn acting_origin(&self) -> Origin {
        self.0
            .acting
            .borrow()
            .last()
            .cloned()
            .unwrap_or(Origin::User)
    }

    /// Asks for a plugin to be connected or disconnected before the next
    /// frame.
    pub fn set_plugin_enabled(&self, plugin: PluginId, enabled: bool) {
        self.push_request(Request::Enable(plugin, enabled));
    }

    pub(crate) fn push_request(&self, r: Request) {
        self.0.requests.borrow_mut().push(r);
        self.egui().request_repaint();
    }

    /// Asks for a command from the user, run before the main window's
    /// next pass in a given context (a window's keys).
    pub(crate) fn run_in_context(&self, command: CommandId, args: Json, context: WhenContext) {
        self.push_request(Request::RunIn {
            command,
            args,
            origin: Origin::User,
            context,
        });
        self.egui().request_repaint_of(egui::ViewportId::ROOT);
    }

    /// Whether requests wait for the main window's next pass.
    pub(crate) fn has_requests(&self) -> bool {
        !self.0.requests.borrow().is_empty()
    }

    /// The keymap as last rebuilt.
    pub(crate) fn shared_keymap(&self) -> Rc<Keymap> {
        self.0.keymap.borrow().clone()
    }

    /// A shortcuts editor waits for keys.
    pub(crate) fn capturing_keys(&self) -> bool {
        self.0.capturing.get()
    }

    /// Sets an application-wide context key (depth 0), for `when`
    /// clauses. The context stack's own keys (`place`, `placeDepth`,
    /// `modePushed`, `mode.*`) are its projection's: a plugin setting one
    /// by hand is reported (`contexts::hand_writes`, a diagnostic) while
    /// the stack is connected.
    pub fn set_context(&self, key: &str, value: &str) {
        if !self.0.stack_writing.get() && crate::contexts::is_stack_key(key) {
            crate::contexts::written_by_hand(self, key, value);
        }
        self.0.context.borrow_mut().set(key, value);
    }

    /// Sets a context key as the context stack's projection.
    pub(crate) fn set_stack_context(&self, key: &str, value: &str) {
        self.0.stack_writing.set(true);
        self.0.context.borrow_mut().set(key, value);
        self.0.stack_writing.set(false);
    }

    /// The command running now (the innermost), with its owner.
    pub(crate) fn running_command(&self) -> Option<(CommandId, Option<OwnerId>)> {
        self.0.running_commands.borrow().last().cloned()
    }

    /// Records a warning among the diagnostics (logged).
    pub(crate) fn warn(
        &self,
        code: &'static str,
        owner: Option<&OwnerId>,
        subject: &str,
        message: String,
    ) {
        self.0
            .diagnostics
            .borrow_mut()
            .warn(code, owner, subject, message);
    }

    /// The application-wide context keys.
    pub fn context(&self) -> WhenContext {
        self.0.context.borrow().clone()
    }

    /// The context keys at this moment: application-wide, then the focus
    /// chain's, the overlays'. They are the window's being drawn: in a
    /// detached panel's window, its focus chain and its overlays, and
    /// `window` holds the panel's id (empty in the main window);
    /// `appWindow` names the application window (ADR 0025);
    /// `focusedPanel` is the window group's own: the workbench's focused
    /// panel in the main window and its detached panels, an application
    /// window's last focused panel in it (empty when none);
    /// `focusedPanelKind`, that panel's kind (`PanelId::kind`: the
    /// panel's own id, or `app.gallery` for its instance `app.gallery#2`);
    /// `modalOpen` says whether a modal is open in the window's group
    /// (an application window's own, or the main window's with its
    /// detached panels: a modal in one application window does not make
    /// `!modalOpen` refuse in another). Asked for another window group
    /// than the one being drawn (a command a window's content asked for,
    /// an agent's call naming a window), `appWindow`, `window` and
    /// `modalOpen` are that group's; the focus chain's keys stay the
    /// window being drawn's;
    /// `overlayOpen`, whether egui-pop's overlay stack holds anything or
    /// an egui popup (a menu, a combo box's list) is open.
    pub fn when_context(&self) -> WhenContext {
        let mut base = self.context();
        let ctx = &self.egui();
        let flag = |on: bool| if on { "true" } else { "false" };
        let overlay_open = !overlay::stack(ctx).is_empty() || egui::Popup::is_any_open(ctx);
        base.set("overlayOpen", flag(overlay_open));
        let here = ctx.viewport_id();
        let group = self.current_window_group_or(here);
        // The window the keys are for: the one drawn, or the one of the
        // group asked for.
        let view = if group == self.window_group(here) {
            here
        } else {
            self.shown_in(group)
        };
        base.set("modalOpen", flag(overlay::modal_open_in(ctx, group)));
        base.set("canUndo", flag(self.can_undo()));
        base.set("canRedo", flag(self.can_redo()));
        base.set(
            CONTEXT_UNDO_NEEDS_VIEW,
            flag(crate::history::needs_view(self, false)),
        );
        base.set(
            CONTEXT_REDO_NEEDS_VIEW,
            flag(crate::history::needs_view(self, true)),
        );
        // Each window's own: the workbench's for the main window's group
        // (its detached panels' windows share it), an application window's
        // own for it ("" while none of its panels was focused), so a
        // panel's keys never fire from another window.
        // `focusedPanelKind` beside it: the kind of an instance
        // (`app.gallery` for `app.gallery#2`), so a kind's keys reach
        // every instance.
        let focused = if self.window_group(view) != egui::ViewportId::ROOT {
            Some(self.window_focused_panel(view))
        } else {
            self.try_workbench().map(|wb| wb.focused.clone())
        };
        if let Some(panel) = focused {
            base.set("focusedPanel", panel.as_ref().map_or("", PanelId::as_str));
            let kind = panel.as_ref().map(PanelId::kind);
            base.set(
                CONTEXT_FOCUSED_PANEL_KIND,
                kind.as_ref().map_or("", PanelId::as_str),
            );
        }
        if let Some(panel) = self.window_panel(view) {
            base.set(CONTEXT_WINDOW, panel.as_str());
        }
        let app_window = match self.window_at(view) {
            Some(id) => id,
            // A detached panel's window belongs to the main window.
            None => self.windows_ref().root.id.clone(),
        };
        base.set(crate::windows::CONTEXT_APP_WINDOW, app_window.as_str());
        for (key, on) in crate::clipboard::keys(self).into_iter().flatten() {
            base.set(key, flag(on));
        }
        for (key, on) in crate::layout_controls::keys(self) {
            base.set(key, flag(on));
        }
        base.set(
            "canvasActive",
            flag(egui_pop_core::canvas::active(ctx).is_some()),
        );
        focus::when_context(ctx, &base)
    }

    /// A window's name for agents: `main`, or its detached panel's id.
    pub fn window_name(&self, window: egui::ViewportId) -> String {
        if let Some(p) = self.window_panel(window) {
            return p.to_string();
        }
        if window != egui::ViewportId::ROOT
            && let Some(id) = self.window_at(window)
        {
            return id.to_string();
        }
        "main".to_string()
    }

    /// What the `windows` collector shows: the active window, each
    /// window's overlays, where the palette and the popup menu are.
    pub fn describe_windows(&self) -> Json {
        let ctx = self.egui();
        let modal = overlay::modal_windows(&ctx);
        let mut windows = vec![egui::ViewportId::ROOT];
        if let Ok(wb) = self.0.workbench.try_borrow() {
            windows.extend(
                wb.layout
                    .auxiliary
                    .iter()
                    .map(|a| crate::workbench::window_id(&a.panel)),
            );
        }
        windows.extend(self.windows().iter().skip(1).map(|w| w.viewport));
        let stacks = overlay::stacks(&ctx);
        // Each window group has its own palette: the active one's first.
        let palettes: Vec<String> = self
            .service(&crate::palette::PALETTE)
            .map(|p| {
                let active = self.window_group(self.active_window());
                let mut groups = p.open_groups();
                groups.sort_by_key(|g| *g != active);
                groups
                    .into_iter()
                    .filter_map(|g| p.window_in(g))
                    .map(|w| self.window_name(self.still_open(w)))
                    .collect()
            })
            .unwrap_or_default();
        let palette = palettes.first().cloned();
        json!({
            "active": self.window_name(self.active_window()),
            "windows": windows.iter().map(|v| json!({
                "window": self.window_name(*v),
                "overlays": stacks
                    .iter()
                    .find(|(w, _)| w == v)
                    .map(|(_, specs)| specs.iter().map(|o| o.label.clone()).collect::<Vec<_>>())
                    .unwrap_or_default(),
                "modal": modal.contains(v),
            })).collect::<Vec<_>>(),
            "palette": palette,
            "palettes": palettes,
            "popup_menu": crate::menus::popup_window(self).map(|w| self.window_name(w)),
            "app_windows": crate::windows::describe(self),
        })
    }

    /// The panel a window shows: the detached panel of a detached
    /// panel's window (`workbench::window_id`); `None` for the main
    /// window, or a window that is no longer open.
    pub fn window_panel(&self, window: egui::ViewportId) -> Option<PanelId> {
        if window == egui::ViewportId::ROOT {
            return None;
        }
        let wb = self.0.workbench.try_borrow().ok()?;
        wb.layout
            .auxiliary
            .iter()
            .find(|a| crate::workbench::window_id(&a.panel) == window)
            .map(|a| a.panel.clone())
    }

    /// The window the user worked in last (focused, clicked or typed
    /// in), still open: the main window (`ViewportId::ROOT`), a detached
    /// panel's or an application window's. A dialog opens over it. The
    /// registry holds it (`pop.window.activate`, [`AppHandle::active_window_id`]).
    pub fn active_window(&self) -> egui::ViewportId {
        let (id, kind) = self.active_window_record();
        self.still_open(
            crate::window_invariants::viewport_of(kind, &id).unwrap_or(egui::ViewportId::ROOT),
        )
    }

    /// A window if it is still open, else the main window.
    pub(crate) fn still_open(&self, window: egui::ViewportId) -> egui::ViewportId {
        if self.window_panel(window).is_some() || crate::windows::is_app_window(self, window) {
            window
        } else {
            egui::ViewportId::ROOT
        }
    }

    /// The diagnostics collected (registration, zones, hooks), then the
    /// store's (writes from plugins that are not a path's writers).
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut all = self.0.diagnostics.borrow().all().to_vec();
        all.extend_from_slice(lock(&self.0.store).diagnostics().all());
        all
    }

    /// The menus declared, by id.
    pub fn menu_ids(&self) -> Vec<MenuId> {
        self.0.derived.borrow().menus.keys().cloned().collect()
    }

    /// A menu's items after the hooks.
    pub fn menu(&self, menu: &MenuId) -> Vec<MenuItem> {
        self.0
            .derived
            .borrow()
            .menus
            .get(menu)
            .cloned()
            .unwrap_or_default()
    }

    /// The palette's entries after the hooks.
    pub fn palette(&self) -> Vec<PaletteEntry> {
        self.0.derived.borrow().palette.clone()
    }

    /// What the command palette lists for `query`, best first: the
    /// entries that apply now, matched on their label in the interface's
    /// language (`Category: Title`), the recent ones winning ties, as
    /// the palette ranks them (`palette::rank_with`).
    pub fn palette_search(&self, query: &str) -> Vec<crate::palette::Ranked> {
        crate::palette::search(self, query)
    }

    /// The settings form's entries after the hooks.
    pub fn settings(&self) -> Vec<SettingEntry> {
        self.0.derived.borrow().settings.clone()
    }

    /// The plugin a command went with, when it was declared by a plugin
    /// now disconnected (ADR 0028): what a toast's greyed action and a
    /// refused run name.
    pub fn command_gone_with(&self, id: &CommandId) -> Option<PluginId> {
        self.0.gone_commands.borrow().get(id).cloned()
    }

    /// The key bindings kept dormant (ADR 0028): those of the user, the
    /// workspace or another plugin whose command went with a plugin now
    /// disconnected, each with that plugin. They take no key (it goes to
    /// the next binding of it) and are live again when the plugin
    /// reconnects; a shortcuts editor lists them apart.
    pub fn dormant_keys(&self) -> Vec<DormantKey> {
        self.0.derived.borrow().dormant.clone()
    }

    /// A command's declaration.
    pub fn command(&self, id: &CommandId) -> Option<CommandSpec> {
        self.0
            .derived
            .borrow()
            .commands
            .iter()
            .find(|(s, _)| s.id == *id)
            .map(|(s, _)| s.clone())
    }

    /// The plugin that set a command's icon over its declaration
    /// (`Ctx::command_icon`), if one did.
    pub fn icon_set_by(&self, id: &CommandId) -> Option<OwnerId> {
        self.0.derived.borrow().icons_set_by.get(id).cloned()
    }

    /// Asks for a command's keys to be the user's own (`None`: no key),
    /// saved in the user's keymap; applied before the next frame.
    pub fn rebind(&self, command: CommandId, keys: Option<String>) {
        self.rebind_in(Layer::User, command, keys);
    }

    /// Asks for a command's keys in `layer`: the user's (saved in the
    /// user's keymap) or the workspace's (kept by the application, which
    /// reads it back with [`AppHandle::export_keymap`]); applied before
    /// the next frame, through the `keys.rebind` step. Another layer is
    /// refused there.
    pub fn rebind_in(&self, layer: Layer, command: CommandId, keys: Option<String>) {
        self.push_request(Request::Rebind {
            command,
            keys,
            layer,
        });
    }

    /// Asks for a command's keys in `layer`, several at once (a pointer
    /// gesture's triggers: `Wheel`, `Ctrl+Scroll`, `Pinch`; none: no
    /// key), through the `keys.rebind` step (`keys` an array).
    pub fn rebind_gestures(&self, layer: Layer, command: CommandId, keys: &[&str]) {
        self.push_request(Request::RebindAll {
            command,
            keys: keys.iter().map(|k| (*k).to_string()).collect(),
            layer,
        });
    }

    /// Asks for a command's default keys back.
    pub fn reset_keys(&self, command: CommandId) {
        self.reset_keys_in(Layer::User, command);
    }

    /// Takes back what `layer` (the user's or the workspace's) changed
    /// of a command's keys, before the next frame.
    pub fn reset_keys_in(&self, layer: Layer, command: CommandId) {
        self.push_request(Request::ResetKeys { command, layer });
    }

    /// Whether `layer` (the user's or the workspace's) changed a
    /// command's keys.
    pub fn rebound_in(&self, layer: Layer, id: &CommandId) -> bool {
        let d = self.0.derived.borrow();
        match layer {
            Layer::User => d.rebound.contains(id),
            Layer::Workspace => d.rebound_workspace.contains(id),
            _ => false,
        }
    }

    /// A command's live bindings, each with the layer it comes from.
    pub fn key_sources(&self, id: &CommandId) -> Vec<Binding> {
        self.0
            .derived
            .borrow()
            .sources
            .get(id)
            .cloned()
            .unwrap_or_default()
    }

    /// Whether the shortcuts editor offers to change keys for the
    /// workspace as well as for the user (off by default: an application
    /// with workspaces turns it on, and keeps the workspace's layer).
    pub fn offer_workspace_keys(&self, on: bool) {
        self.0.workspace_keys.set(on);
    }

    /// Whether the shortcuts editor offers the workspace's keys.
    pub fn workspace_keys_offered(&self) -> bool {
        self.0.workspace_keys.get()
    }

    /// How the shortcuts editor names where a binding comes from: `f`
    /// gives a name, in the interface's language, or `None` for the
    /// default one ([`AppHandle::key_source_name`]).
    pub fn name_key_sources(&self, f: impl Fn(&Binding) -> Option<String> + 'static) {
        *self.0.key_source_names.borrow_mut() = Some(Rc::new(f));
    }

    /// Where a binding comes from, as the shortcuts editor says it after
    /// its keys: the host's name for it, else `workspace` or `user`;
    /// nothing for the application's defaults.
    pub fn key_source_name(&self, ctx: &Context, binding: &Binding) -> Option<String> {
        let named = self.0.key_source_names.borrow().clone();
        if let Some(name) = named.and_then(|f| f(binding)) {
            return Some(name);
        }
        let key = match binding.layer {
            Layer::Suggestion | Layer::Default => return None,
            Layer::Workspace => &crate::strings::SHORTCUTS_FROM_WORKSPACE,
            Layer::User => &crate::strings::SHORTCUTS_FROM_USER,
        };
        Some(strings::tr(ctx, key))
    }

    /// While on, key presses reach the interface instead of the key
    /// dispatcher (a shortcuts editor capturing new keys).
    pub fn capture_keys(&self, on: bool) {
        self.0.capturing.set(on);
    }

    /// Whether a shortcuts editor captures the keys ([`Self::capture_keys`]).
    pub fn keys_captured(&self) -> bool {
        self.0.capturing.get()
    }

    /// [`AppHandle::key_conflicts`] by scope (`global`, `surface:<name>`).
    pub fn key_conflicts_by_scope(&self) -> BTreeMap<String, Vec<(Binding, Binding)>> {
        let mut out: BTreeMap<String, Vec<(Binding, Binding)>> = BTreeMap::new();
        for (lose, win) in self.key_conflicts() {
            out.entry(lose.options.scope.to_string())
                .or_default()
                .push((lose, win));
        }
        out
    }

    /// Declares a command after build, owned by `owner` (a host's own
    /// registry changing at run time), with the rules and traces of
    /// `Ctx::declare`: its keys, menus and palette entry follow before the
    /// next frame, with no plugin reconnected. A refusal is logged and
    /// published (`command.declare_failed`).
    pub fn declare(&self, owner: &OwnerId, spec: CommandSpec) {
        self.push_request(Request::Declare {
            owner: owner.clone(),
            spec,
        });
    }

    /// Removes a command declared after build, with its keys and menu
    /// items, before the next frame.
    pub fn undeclare(&self, id: &CommandId) {
        self.push_request(Request::Undeclare(id.clone()));
    }

    /// A layer's bindings, whoever declared them, as a keymap document
    /// (scopes, `when` clauses, every key): a profile to save.
    pub fn export_keymap(&self, layer: Layer) -> egui_pop_model::keymap::KeymapDoc {
        self.0
            .derived
            .borrow()
            .layers
            .get(&layer)
            .cloned()
            .unwrap_or_default()
    }

    /// Loads a keymap document into the user's (or the workspace's)
    /// layer, replacing what was loaded there, before the next frame
    /// (the `keys.load` step). Returns what it will change against the
    /// layer as it stands; conflicts are published once applied
    /// (`keys.conflict`). `App::load_keymap` does it at once.
    pub fn load_keymap(
        &self,
        doc: egui_pop_model::keymap::KeymapDoc,
        layer: Layer,
    ) -> egui_pop_model::keymap::KeymapDiff {
        let diff = egui_pop_model::keymap::KeymapDiff::between(&self.export_keymap(layer), &doc);
        self.push_request(Request::LoadKeymap { doc, layer });
        diff
    }

    /// Bindings losing to another on the same keys (loser, winner): what
    /// a shortcuts editor shows as conflicts.
    pub fn key_conflicts(&self) -> Vec<(Binding, Binding)> {
        self.0.derived.borrow().conflicts.clone()
    }

    /// Whether the user changed a command's keys.
    pub fn rebound(&self, id: &CommandId) -> bool {
        self.0.derived.borrow().rebound.contains(id)
    }

    /// Whether a command applies in a context (its `when` clause holds).
    pub fn applies(&self, id: &CommandId, cx: &WhenContext) -> bool {
        self.0
            .derived
            .borrow()
            .commands
            .iter()
            .find(|(s, _)| s.id == *id)
            .is_some_and(|(s, _)| {
                s.when.is_empty()
                    || egui_pop_model::when::When::parse(&s.when).is_ok_and(|w| w.eval(cx))
            })
    }

    /// A command's live key bindings, as shown (`Ctrl+K Ctrl+S`).
    pub fn keys_for(&self, id: &CommandId) -> Vec<String> {
        self.0
            .derived
            .borrow()
            .keys
            .get(id)
            .cloned()
            .unwrap_or_default()
    }

    /// The live key bindings of the system scope (`BindOptions::system()`):
    /// what a plugin registers with the desktop as global shortcuts,
    /// current after each rebuild (`On::Rebuilt`).
    pub fn system_bindings(&self) -> Vec<Binding> {
        self.0.derived.borrow().system.clone()
    }

    /// Every command (spec and owner).
    pub fn commands(&self) -> Vec<(CommandSpec, OwnerId)> {
        self.0.derived.borrow().commands.clone()
    }

    /// The last command runs, oldest first.
    pub fn history(&self) -> Vec<Run> {
        self.0.history.borrow().clone()
    }

    /// The plugins, in connection order.
    pub fn plugins(&self) -> Vec<PluginInfo> {
        self.0.plugins.borrow().clone()
    }

    /// The zones with their resolved blocks.
    pub fn zones(&self) -> Vec<ZoneInfo> {
        self.0.zones.borrow().infos()
    }

    /// The services: id, owner, type.
    pub fn services(&self) -> Vec<(String, OwnerId, &'static str)> {
        self.0
            .services
            .borrow()
            .list()
            .into_iter()
            .map(|(i, o, t)| (i.to_string(), o, t))
            .collect()
    }

    pub(crate) fn zones_mut(&self) -> RefMut<'_, ZoneTable> {
        self.0.zones.borrow_mut()
    }

    pub(crate) fn services_mut(&self) -> RefMut<'_, Services> {
        self.0.services.borrow_mut()
    }

    pub(crate) fn add_panel_view(&self, owner: &OwnerId, id: PanelId, draw: PanelDraw) {
        self.0.panels.borrow_mut().insert(
            id,
            PanelView {
                owner: owner.clone(),
                draw: Some(draw),
            },
        );
    }

    pub(crate) fn add_story(&self, owner: &OwnerId, story: Story) -> Result<(), CtxError> {
        let id = story.id.clone();
        self.0
            .stories
            .borrow_mut()
            .insert(owner, id, StoryEntry { story })
            .map_err(|t| CtxError::Story {
                id: t.id.to_string(),
                by: t.by,
            })
    }

    /// Whether a zone has blocks to draw.
    pub fn zone_has_blocks(&self, zone: &ZoneId) -> bool {
        self.0
            .zones
            .borrow()
            .resolved
            .get(zone)
            .is_some_and(|b| !b.is_empty())
    }

    /// Draws a zone's blocks, each in a fault boundary. A zone nobody
    /// declared draws nothing (and was reported when zones were
    /// resolved).
    pub fn show_zone(&self, ui: &mut Ui, zone: &ZoneId) {
        let plan: Vec<(usize, Vec<usize>, String, OwnerId)> =
            match self.0.zones.borrow().resolved.get(zone) {
                Some(blocks) => blocks
                    .iter()
                    .map(|r| (r.draw, r.wraps.clone(), r.id.to_string(), r.owner.clone()))
                    .collect(),
                None => return,
            };
        for (draw, wraps, id, owner) in plan {
            let taken = {
                let mut z = self.0.zones.borrow_mut();
                let base = z.contributions.get_mut(draw).and_then(|c| c.block.take());
                let ws: Vec<(usize, Option<Block>)> = wraps
                    .iter()
                    .map(|&w| (w, z.contributions.get_mut(w).and_then(|c| c.block.take())))
                    .collect();
                (base, ws)
            };
            let (Some(mut base), ws) = taken else {
                continue;
            };
            let mut wrap_blocks: Vec<(usize, Block)> = ws
                .into_iter()
                .filter_map(|(i, b)| b.map(|b| (i, b)))
                .collect();
            ui.push_id(("egui_pop_block", &id), |ui| {
                fault::boundary(ui, "block", &id, |ui| {
                    let draw_fn: &mut DrawFn = match &mut base {
                        Block::Add { draw, .. }
                        | Block::Replace { draw, .. }
                        | Block::Extend { draw, .. } => draw,
                        Block::Wrap { .. } => return,
                    };
                    let mut wrap_fns: Vec<zones::WrapFn> = Vec::new();
                    // Move the wrappers out of their blocks for the call,
                    // then put them back.
                    for (_, b) in &mut wrap_blocks {
                        if let Block::Wrap { wrap, .. } = b {
                            wrap_fns.push(std::mem::replace(wrap, Box::new(|_, _, _| {})));
                        }
                    }
                    draw_chain(ui, self, draw_fn, &mut wrap_fns);
                    // What the inspect mode names the block by.
                    egui_pop_core::inspect::region(
                        ui,
                        "block",
                        &id,
                        Some(zone.as_str()),
                        owner.as_str(),
                    );
                    let mut back = wrap_fns.into_iter();
                    for (_, b) in &mut wrap_blocks {
                        if let Block::Wrap { wrap, .. } = b
                            && let Some(f) = back.next()
                        {
                            *wrap = f;
                        }
                    }
                });
            });
            let mut z = self.0.zones.borrow_mut();
            if let Some(c) = z.contributions.get_mut(draw) {
                c.block = Some(base);
            }
            for (i, b) in wrap_blocks {
                if let Some(c) = z.contributions.get_mut(i) {
                    c.block = Some(b);
                }
            }
        }
    }

    /// The stories, by group then weight.
    pub fn stories(&self) -> Vec<StoryInfo> {
        let mut v: Vec<StoryInfo> = self
            .0
            .stories
            .borrow()
            .iter()
            .map(|(_, s)| StoryInfo {
                id: s.item.story.id.clone(),
                title: s.item.story.title.clone(),
                description: s.item.story.description.clone(),
                group: s.item.story.group.clone(),
                weight: s.item.story.weight,
                has_playground: s.item.story.playground.is_some(),
                owner: s.owner.clone(),
            })
            .collect();
        v.sort_by(|a, b| (&a.group, a.weight, &a.title).cmp(&(&b.group, b.weight, &b.title)));
        v
    }

    fn with_story(&self, id: &StoryId, playground: bool, ui: &mut Ui) -> bool {
        let taken = {
            let mut s = self.0.stories.borrow_mut();
            s.get_mut(id).and_then(|e| {
                if playground {
                    e.story.playground.take()
                } else {
                    Some(std::mem::replace(&mut e.story.show, Box::new(|_, _| {})))
                }
            })
        };
        let Some(mut f) = taken else {
            return false;
        };
        let title = id.to_string();
        ui.push_id(("egui_pop_story", id.as_str(), playground), |ui| {
            fault::boundary(ui, "story", &title, |ui| f(ui, self));
        });
        if let Some(e) = self.0.stories.borrow_mut().get_mut(id) {
            if playground {
                e.story.playground = Some(f);
            } else {
                e.story.show = f;
            }
        }
        true
    }

    /// Draws a story; `false` when there is no such story.
    pub fn show_story(&self, ui: &mut Ui, id: &StoryId) -> bool {
        self.with_story(id, false, ui)
    }

    /// Draws a story's playground; `false` when it has none.
    pub fn show_playground(&self, ui: &mut Ui, id: &StoryId) -> bool {
        self.with_story(id, true, ui)
    }

    /// Draws a panel's content, in its focus scope and fault boundary.
    pub(crate) fn show_panel(&self, ui: &mut Ui, id: &PanelId) {
        let title = self.panel_title(ui.ctx(), id);
        let title = title.as_str();
        // An instance (`<kind>#<n>`) is drawn by its kind's function.
        let key = if id.is_instance() && !self.0.panels.borrow().contains_key(id) {
            id.kind()
        } else {
            id.clone()
        };
        let taken = self
            .0
            .panels
            .borrow_mut()
            .get_mut(&key)
            .and_then(|p| Some((p.draw.take()?, p.owner.clone())));
        let Some((mut draw, owner)) = taken else {
            return;
        };
        let instance = crate::workbench::instances::Instance::of(id, title);
        let scope = scope_name(id.as_str());
        let region = ui.max_rect().intersect(ui.clip_rect());
        ui.push_id(("egui_pop_panel", id.as_str()), |ui| {
            focus::scope(ui, &scope, &[], |ui| {
                let taking = self.takes_the_focus(ui.ctx(), id, &scope);
                self.panel_stop(ui, id, title, taking);
                let failed = |fault: &fault::Fault| {
                    log::error!(
                        target: "egui_pop",
                        "panel `{id}` (of `{owner}`) panicked while drawing: {}; \
                         its region shows the fault, the rest of the window is drawn",
                        fault.message
                    );
                    self.publish(
                        "egui_pop",
                        None,
                        "panel.fault",
                        json!({ "panel": id.as_str(), "owner": owner.as_str(), "message": fault.message }),
                    );
                };
                // Its edit areas are inert while what it shows is not
                // current (`pop.panel.state` stale, updating or failed).
                let inert = self.panel_state(id.as_str()) != crate::bus::PanelState::Ready;
                // The window of the layout holding it, for the drawing scope.
                let window = self
                    .try_workbench()
                    .and_then(|w| w.layout.window_of(id).map(|a| a.panel.clone()));
                egui_pop_core::areas::scope(ui, id.as_str(), inert, |ui| {
                    // What runs while it draws knows it (`bus::drawing_panel`).
                    let _drawing =
                        crate::bus::drawing::Drawing::enter(self, id, window, ui.ctx().viewport_id());
                    fault::boundary_reporting(
                        ui,
                        "panel",
                        title,
                        |ui| match &mut draw {
                            PanelDraw::Plain(f) => f(ui, self),
                            PanelDraw::Instance(f) => f(ui, self, &instance),
                        },
                        failed,
                    );
                });
                // Its state (`pop.panel.state`), drawn by the chrome over what
                // the panel drew.
                crate::bus::panel_state::paint_content(
                    &self.0.bus.panel_states,
                    ui,
                    id.as_str(),
                    region,
                );
                // What the inspect mode names the panel by.
                egui_pop_core::inspect::region(ui, "panel", id.as_str(), None, owner.as_str());
                if taking {
                    settle_panel_focus(ui);
                }
            });
        });
        if let Some(p) = self.0.panels.borrow_mut().get_mut(&key) {
            p.draw = Some(draw);
        }
    }

    /// Whether a panel about to be drawn is to take the widget focus now.
    fn takes_the_focus(&self, ctx: &Context, id: &PanelId, scope: &str) -> bool {
        if !self.workbench_mut().take_focus_request(id) {
            return false;
        }
        ctx.request_repaint();
        // Its own window comes forward, if another has the system's focus.
        if ctx.input(|i| i.viewport().focused) == Some(false) {
            self.raise_viewport(ctx.viewport_id(), "egui_pop.workbench");
        }
        // Egui would take the focus straight off a widget under a modal.
        if overlay::modal_open(ctx) {
            return false;
        }
        let inside =
            focus::focused(ctx).is_some() && focus::chain(ctx).iter().any(|r| r.name == scope);
        !inside
    }

    /// The panel's own stop: it holds the focus a panel takes (unless the
    /// panel prefers a widget), and Tab goes on from it into the panel's
    /// widgets. It shows nothing and is not a Tab stop otherwise.
    fn panel_stop(&self, ui: &mut Ui, id: &PanelId, title: &str, taking: bool) {
        let stop = Id::unique(("egui_pop.panel_stop", id.as_str()));
        if taking {
            ui.memory_mut(|m| m.request_focus(stop));
        }
        if taking || ui.memory(|m| m.has_focus(stop)) {
            let r = ui.interact(ui.max_rect(), stop, egui::Sense::focusable_noninteractive());
            a11y::name(&r, egui::Role::Pane, title);
        }
    }

    /// Keeps `focused` up with where the focus went, and starts a pass for a
    /// panel waiting for the widget focus.
    fn follow_focus(&self, ctx: &Context) {
        if ctx.viewport_id() == egui::ViewportId::ROOT {
            self.workbench_mut().age_focus_request();
        }
        if let Some(moved) = focus::take_moved(ctx)
            && self.workbench_mut().follow_focus(moved)
        {
            self.publish_focused();
        }
    }

    fn publish_focused(&self) {
        let panel = self.focused_panel();
        self.publish(
            "egui_pop",
            None,
            "workbench.focused",
            json!({ "panel": panel }),
        );
    }

    pub(crate) fn workbench_mut(&self) -> RefMut<'_, crate::workbench::Workbench> {
        self.0.workbench.borrow_mut()
    }

    /// The workbench, unless something holds it now.
    pub(crate) fn try_workbench(&self) -> Option<RefMut<'_, crate::workbench::Workbench>> {
        self.0.workbench.try_borrow_mut().ok()
    }

    /// Whether the centre is drawn edge to edge.
    pub fn edge_to_edge(&self) -> bool {
        self.0.edge_to_edge.get()
    }

    /// Whether an area is drawn without a frame
    /// ([`AppBuilder::frameless`]): no margin around it, its panels'
    /// bodies without margin, border or rounded corners.
    pub fn frameless(&self, area: Area) -> bool {
        self.0.frameless.borrow().contains(&area)
    }

    /// Whether a side area's folded strip is bare
    /// ([`AppBuilder::bare_strips`]): its grip alone, no icon per panel.
    pub fn bare_strip(&self, area: Area) -> bool {
        self.0.bare_strips.borrow().contains(&area)
    }

    /// The shell panels' least and largest sizes the application set.
    pub(crate) fn shell_bounds(&self) -> Vec<(PanelId, crate::workbench::ShellBounds)> {
        self.0.shell_bounds.borrow().clone()
    }

    /// Sets a shell panel's least size across its area while the
    /// application runs, as [`AppBuilder::shell_panel_min_size`] does at
    /// build time: a size its content needs, measured with the fonts and
    /// the text size of the moment (a header's row of buttons), set each
    /// frame or when it changes. The area widens to it on the next pass,
    /// in the main window or in the application window that holds the
    /// panel; the user's drag stops there. `None` puts back the panel's own
    /// least (`PanelSpec::min_size`, or egui-pop's).
    ///
    /// ```
    /// use egui_pop_api::App;
    /// use egui_pop_api::workbench::PANEL_SIDE_BAR;
    ///
    /// let app = App::builder().build(&egui::Context::default()).unwrap();
    /// let handle = app.handle();
    /// handle.set_shell_panel_min_size(PANEL_SIDE_BAR, Some(341.0.into()));
    /// assert_eq!(handle.shell_panel_min_size(&PANEL_SIDE_BAR), Some(341.0.into()));
    /// handle.set_shell_panel_min_size(PANEL_SIDE_BAR, None);
    /// assert_eq!(handle.shell_panel_min_size(&PANEL_SIDE_BAR), None);
    /// ```
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn set_shell_panel_min_size(
        &self,
        panel: PanelId,
        size: Option<crate::workbench::ShellSize>,
    ) {
        if self.shell_panel_min_size(&panel) == size {
            return;
        }
        self.with_bounds(panel, |b| b.min = size);
    }

    /// Sets a shell panel's largest size across its area while the
    /// application runs, as [`AppBuilder::shell_panel_max_size`] does at
    /// build time; `None`: no largest size.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn set_shell_panel_max_size(
        &self,
        panel: PanelId,
        size: Option<crate::workbench::ShellSize>,
    ) {
        if self.shell_panel_max_size(&panel) == size {
            return;
        }
        self.with_bounds(panel, |b| b.max = size);
    }

    /// A shell panel's least size the application set, at build time or
    /// since; `None` when it set none.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn shell_panel_min_size(&self, panel: &PanelId) -> Option<crate::workbench::ShellSize> {
        let bounds = self.0.shell_bounds.borrow();
        bounds
            .iter()
            .find(|(p, _)| p == panel)
            .and_then(|(_, b)| b.min)
    }

    /// A shell panel's largest size the application set, at build time
    /// or since; `None` when it set none.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn shell_panel_max_size(&self, panel: &PanelId) -> Option<crate::workbench::ShellSize> {
        let bounds = self.0.shell_bounds.borrow();
        bounds
            .iter()
            .find(|(p, _)| p == panel)
            .and_then(|(_, b)| b.max)
    }

    fn with_bounds(&self, panel: PanelId, f: impl FnOnce(&mut crate::workbench::ShellBounds)) {
        {
            let mut bounds = self.0.shell_bounds.borrow_mut();
            let at = match bounds.iter().position(|(p, _)| *p == panel) {
                Some(at) => at,
                None => {
                    bounds.push((panel, Default::default()));
                    bounds.len() - 1
                }
            };
            f(&mut bounds[at].1);
        }
        self.egui().request_repaint();
    }

    /// The centre's least width the application set
    /// ([`AppBuilder::centre_min_size`]).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn centre_min_size(&self) -> Option<crate::workbench::ShellSize> {
        self.0.centre_min.get()
    }

    /// The system's text scaling the text size was seeded from
    /// (`AppBuilder::system_text_scale`; 1 when none was given).
    pub fn system_text_scale(&self) -> crate::text::SystemTextScale {
        self.0.system_text_scale.get()
    }

    /// Whether the system always shows its scroll bars
    /// (`AppBuilder::system_always_shows_scroll_bars`).
    pub fn system_always_shows_scroll_bars(&self) -> bool {
        self.0.system_scroll_bars.get()
    }

    /// The system's lines a wheel's notch (`AppBuilder::system_wheel_lines`; 3 when
    /// none was given).
    pub fn system_wheel_lines(&self) -> u32 {
        self.0.system_wheel_lines.get()
    }

    /// Whether the main menu is drawn as a bar under the title
    /// (`AppBuilder::menu_bar`).
    pub fn menu_bar(&self) -> bool {
        self.0.menu_bar.get()
    }

    /// Whether the application allows the system's file chooser
    /// (`AppBuilder::system_file_chooser`): off by default.
    pub fn system_file_chooser(&self) -> bool {
        self.0.system_file_chooser.get()
    }

    /// Whether detached panels' windows are built transparent where the
    /// platform gives a surface below them
    /// (`AppBuilder::transparent_panel_windows`): off by default.
    pub fn transparent_panel_windows(&self) -> bool {
        self.0.transparent_panel_windows.get()
    }

    /// Whether the windows the application decorates are built
    /// transparent for rounded corners (`AppBuilder::rounded_windows`).
    pub fn rounded_windows(&self) -> bool {
        self.0.rounded_windows.get()
    }

    pub(crate) fn set_drawing_areas(&self, on: bool) {
        self.0.drawing_areas.set(on);
    }

    /// Whether the workbench's areas are being drawn (their layout must
    /// not change under them).
    pub(crate) fn drawing_areas(&self) -> bool {
        self.0.drawing_areas.get()
    }

    /// Whether a panel is shown (docked or detached, not closed).
    pub fn panel_visible(&self, id: &PanelId) -> bool {
        self.workbench_mut().shows(id)
    }

    /// Shows or closes a panel (the `workbench.show` and `workbench.hide`
    /// steps; a palette opens through `palette.open`).
    pub fn set_panel_visible(&self, id: &PanelId, visible: bool) {
        let palette = self.workbench_mut().spec(id).is_some_and(|s| s.palette);
        let change = if visible && palette {
            // A palette opens through its own step, floating.
            crate::workbench::Change::OpenPalette(id.clone())
        } else if visible {
            crate::workbench::Change::Show(id.clone())
        } else {
            crate::workbench::Change::Hide(id.clone())
        };
        self.change_workbench(change);
    }

    /// The workbench's layout as it stands: areas, tabs and splits,
    /// detached panels, closed panels.
    pub fn layout(&self) -> egui_pop_model::layout::Layout {
        self.workbench_mut().layout()
    }

    /// The layout as saved: [`AppHandle::layout`] and the places kept for
    /// panels no longer declared, which go back there when declared again
    /// (ADR 0028).
    pub fn saved_layout(&self) -> egui_pop_model::layout::SavedLayout {
        let mut wb = self.workbench_mut();
        egui_pop_model::layout::SavedLayout {
            layout: wb.layout(),
            dormant: wb.dormant.clone(),
        }
    }

    /// Puts in a layout (loaded, or an arrangement), repaired against
    /// today's panels and screens; says what the repair changed.
    pub fn set_layout(&self, layout: egui_pop_model::layout::Layout) -> Vec<String> {
        let before = self.workbench_mut().layout.auxiliary.clone();
        let names = self.layout_screens();
        let screens: Vec<&str> = names.iter().map(String::as_str).collect();
        let instances = crate::workbench::instances::open_ids(self);
        let notes = self.workbench_mut().set_layout(layout, &screens);
        self.sync_panel_windows(&before);
        crate::workbench::instances::say(self, &instances);
        self.note_layout("layout.set");
        notes
    }

    /// The declared panels.
    pub fn panels(&self) -> Vec<egui_pop_model::panels::PanelSpec> {
        self.workbench_mut().specs.clone()
    }

    /// Every declared panel with the plugin that declared it (its
    /// [`OwnerId`]), in declaration order: the application's panels and
    /// those of the plugins it connected, egui-pop's among them (the
    /// jobs centre, `egui_pop.jobs`; the devtools). A host that checks
    /// layouts or templates against its own panels accepts these too, so
    /// a template may place a plugin's panel. Unlike [`Self::panels`], a
    /// zone shown as a panel is listed even while it has no blocks.
    pub fn declared_panels(&self) -> Vec<(egui_pop_model::panels::PanelSpec, OwnerId)> {
        self.0.derived.borrow().panels.clone()
    }

    /// The drop hint on screen, while a tab is dragged (where it would
    /// land, in its area or another) or a palette over an area it docks
    /// in.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn drop_hint(&self) -> Option<crate::workbench::DropHint> {
        self.workbench_mut().hint.clone()
    }

    /// The detached window under a dragged tab, where letting it go
    /// moves it (as a tab), found in the last pass: `None` while no tab
    /// is dragged over one.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn window_drop(&self) -> Option<crate::workbench::WindowDrop> {
        self.workbench_mut().window_drop.clone()
    }

    /// The detached windows outlined in the last pass: a tab is dragged out
    /// of the main window, where the system hides window positions
    /// (Wayland), and these windows may take it, though none can tell the
    /// pointer is over it until it is let go.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn window_outlines(&self) -> Vec<PanelId> {
        self.workbench_mut().window_outlines().to_vec()
    }

    /// The panel the keys obey, the context key `focusedPanel`: the last that
    /// held the widget focus, had the pointer pressed in it or was given the
    /// keyboard (`crate::workbench`'s "The focused panel").
    pub fn focused_panel(&self) -> Option<PanelId> {
        self.workbench_mut().focused.clone()
    }

    /// Changes the workbench through its step (ADR 0011): `None` when
    /// asked while the areas are drawn (it is done at the frame's end).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn change_workbench(&self, change: crate::workbench::Change) -> Option<Outcome> {
        self.change_workbench_from(change, None)
    }

    /// [`AppHandle::change_workbench`], asked from a window (`origin`) and
    /// sent to the window the application chose (`home`), both in the
    /// step's arguments: a panel opening goes there (rule A,
    /// [`crate::workbench::window_areas`]). Without them, the window the
    /// change is asked in.
    pub(crate) fn change_workbench_from(
        &self,
        change: crate::workbench::Change,
        from: Option<crate::workbench::window_areas::OpenFrom>,
    ) -> Option<Outcome> {
        if self.0.drawing_areas.get() {
            self.push_request(Request::Workbench(change));
            return None;
        }
        let (step, mut args) = change.step();
        if let Some(from) = from {
            if let Some(origin) = from.origin {
                args["origin"] = Json::String(origin);
            }
            if let Some(home) = from.home {
                args["home"] = Json::String(home);
            }
            if let Some(area) = from.area {
                args["home_area"] = Json::String(crate::workbench::area_name(area).into());
            }
        }
        let id = step.clone();
        let focused = self.focused_panel();
        let instances = crate::workbench::instances::open_ids(self);
        let out = self.step(&step, args, move |app, args| {
            let c = crate::workbench::Change::from_args(&id, args)?;
            // Zen mode on one panel (`panel`, as a plugin may have
            // redirected it): a draw override, the layout untouched.
            if let crate::workbench::Change::Zen(on) = c {
                let panel = match args.get("panel").and_then(Json::as_str) {
                    Some(p) => Some(PanelId::new(p).map_err(|e| e.to_string())?),
                    None => None,
                };
                return app.workbench_mut().apply_zen(on, panel);
            }
            // A detached panel's window opened, docked back or closed is
            // its request on the bus, whose workbench listener changes the
            // layout; any other window the change made or ended is asked
            // once it is done.
            let before = app.workbench_mut().layout.auxiliary.clone();
            // Which panels may float, as the user's setting says now.
            let scope = crate::workbench::float_scope(app);
            app.workbench_mut().float_scope = scope;
            // Where it was asked from, and the windows shown now: where a
            // panel opening may go.
            let from = crate::workbench::window_areas::OpenFrom::of(app, args);
            let shown = app.shown_window_ids();
            {
                let mut wb = app.workbench_mut();
                wb.open_from = Some(from);
                wb.open_windows = shown;
            }
            let done = match crate::bus::panels::ask(app, &c) {
                Some(done) => done,
                None => app.workbench_mut().apply(&c),
            };
            app.workbench_mut().open_from = None;
            app.sync_panel_windows(&before);
            done
        });
        if self.focused_panel() != focused {
            self.publish_focused();
        }
        crate::workbench::instances::say(self, &instances);
        // Said on the bus once its gesture ended (`pop.layout.changed`).
        if matches!(out, Outcome::Done(Ok(_))) {
            self.note_layout(step.as_str());
        }
        // A palette's change, once done, is news.
        if let (Some(event), Outcome::Done(Ok(result))) = (change.event(), &out) {
            self.publish("egui_pop", None, event, result.clone());
        }
        if matches!(change, crate::workbench::Change::Zen(_)) {
            self.follow_zen();
        }
        self.egui().request_repaint();
        Some(out)
    }

    /// Starts zen mode (only the centre is shown) or ends it
    /// (`workbench.zen`).
    pub fn set_zen(&self, on: bool) -> Option<Outcome> {
        self.change_workbench(crate::workbench::Change::Zen(on))
    }

    /// Starts zen mode on one panel (`workbench.zen` with `panel`): the
    /// panel alone, full size, in the window holding it, a detached
    /// window's included; the layout is left as it is, so leaving zen
    /// mode ([`Self::set_zen`] with `false`) draws it unchanged. A panel
    /// that is not open is refused. `None` when asked while the areas
    /// are drawn: it runs at the frame's end.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn set_zen_panel(&self, panel: &PanelId) -> Option<Outcome> {
        let args = json!({ "zen": true, "panel": panel });
        if self.0.drawing_areas.get() {
            self.push_request(Request::Run {
                command: crate::workbench::CMD_ZEN,
                args: json!({ "panel": panel }),
                origin: Origin::User,
            });
            return None;
        }
        let step = crate::workbench::STEP_ZEN;
        let id = step.clone();
        let out = self.step(&step, args, move |app, args| {
            let c = crate::workbench::Change::from_args(&id, args)?;
            let crate::workbench::Change::Zen(on) = c else {
                return Err("not a zen mode change".into());
            };
            let panel = match args.get("panel").and_then(Json::as_str) {
                Some(p) => Some(PanelId::new(p).map_err(|e| e.to_string())?),
                None => None,
            };
            app.workbench_mut().apply_zen(on, panel)
        });
        self.follow_zen();
        self.egui().request_repaint();
        Some(out)
    }

    /// Whether zen mode is on.
    pub fn zen(&self) -> bool {
        self.workbench_mut().zen
    }

    /// The panel zen mode shows alone, while it shows one (none: off, or
    /// the centre whole).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn zen_panel(&self) -> Option<PanelId> {
        let wb = self.workbench_mut();
        wb.zen_panel.clone().filter(|_| wb.zen)
    }

    /// Whether `panel` is the one panel docked in the centre.
    pub(crate) fn centre_holds_only(&self, panel: &PanelId) -> bool {
        let wb = self.workbench_mut();
        let centre = wb.panels_in(Area::Center);
        centre.len() == 1 && centre[0] == *panel
    }

    /// Whether zen mode changes what the main window draws (on, and not
    /// on a detached window's panel).
    pub(crate) fn main_zen(&self) -> bool {
        self.workbench_mut().main_zen()
    }

    /// The panel zen mode would show now, without one named: the focused
    /// panel when it is a view or mixed one, else the application's
    /// choice (`pop.zen.panel`), else the centre's active tab; each one
    /// open. `None`: the centre whole.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn zen_target(&self) -> Option<PanelId> {
        use egui_pop_model::panels::PanelKind;
        let shows = |p: &PanelId| self.workbench_mut().layout.shows(p);
        if let Some(p) = self.focused_panel().filter(|p| {
            shows(p) && matches!(self.panel_kind(p), PanelKind::View | PanelKind::Mixed)
        }) {
            return Some(p);
        }
        if let Some(p) = self
            .zen_choice()
            .and_then(|p| PanelId::new(&p).ok())
            .filter(|p| shows(p))
        {
            return Some(p);
        }
        let wb = self.workbench_mut();
        wb.layout
            .active_in(egui_pop_model::panels::Area::Center)
            .first()
            .map(|p| (*p).clone())
    }

    /// Keeps the `workbenchZen` context key in line with zen mode.
    pub(crate) fn follow_zen(&self) {
        let on = self.zen();
        self.set_context("workbenchZen", if on { "true" } else { "false" });
    }

    /// Where an area was drawn in the last pass (none while it is not
    /// shown, folded included).
    pub fn area_rect(&self, area: Area) -> Option<egui::Rect> {
        self.workbench_mut().rects.get(&area).copied()
    }

    /// Lays out the row, column or grid holding a panel's group again
    /// (`workbench.arrange`; refused for a group alone in its area).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn arrange(&self, panel: &PanelId, how: crate::workbench::Arrangement) -> Option<Outcome> {
        self.change_workbench(crate::workbench::Change::Arrange(panel.clone(), how))
    }

    /// Folds an area to its strip, or unfolds it (`workbench.fold`).
    pub fn fold_area(&self, area: Area, folded: bool) -> Option<Outcome> {
        self.change_workbench(crate::workbench::Change::Fold(area, folded))
    }

    /// Folds an application window's area to its strip, or unfolds it
    /// (`workbench.fold` with `window`): a side area keeps a strip with
    /// its panels' icons, each opening its panel as a flyout; the bottom
    /// goes out of sight. Refused for a window without areas and for the
    /// centre; `window` the main window's id folds the main window's.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn fold_window_area(&self, window: &str, area: Area, folded: bool) -> Option<Outcome> {
        let change = if window == crate::windows::WindowId::MAIN {
            crate::workbench::Change::Fold(area, folded)
        } else {
            crate::workbench::Change::FoldWindow(window.to_string(), area, folded)
        };
        self.change_workbench(change)
    }

    /// Opens a folded side area's panel alone over the centre, as a
    /// click on its strip icon does, or closes it (`workbench.flyout`;
    /// refused for a panel not in a folded side area).
    pub fn open_flyout(&self, panel: &PanelId, open: bool) -> Option<Outcome> {
        self.change_workbench(crate::workbench::Change::Flyout(panel.clone(), open))
    }

    /// The panel shown as a flyout, and where it was drawn in the last
    /// pass (none before it is drawn).
    pub fn flyout(&self) -> Option<(PanelId, Option<egui::Rect>)> {
        let wb = self.workbench_mut();
        wb.flyout.clone().map(|p| (p, wb.flyout_rect))
    }

    /// Lays a side area beside the centre or over it (`workbench.place`;
    /// refused for the centre and the bottom area).
    pub fn place_area(
        &self,
        area: Area,
        placement: egui_pop_model::layout::Placement,
    ) -> Option<Outcome> {
        self.change_workbench(crate::workbench::Change::Place(area, placement))
    }

    /// Where a side area lies now (beside the centre, or over it).
    pub fn area_placement(&self, area: Area) -> egui_pop_model::layout::Placement {
        self.workbench_mut().layout.placement(area)
    }

    /// The indicators and their states, lightest first.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn indicators(&self) -> Vec<(crate::strips::Indicator, crate::strips::IndicatorState)> {
        let mut v: Vec<_> = self
            .0
            .indicators
            .borrow()
            .iter()
            .map(|s| s.item.clone())
            .collect();
        v.sort_by_key(|(i, _)| i.weight);
        v
    }

    pub(crate) fn add_indicator(&self, owner: &OwnerId, ind: crate::strips::Indicator) {
        let state = ind.initial.clone();
        self.0.indicators.borrow_mut().push(owner, (ind, state));
    }

    /// Feeds the journal's new events to the indicators.
    pub(crate) fn feed_indicators(&self) {
        let seen = self.0.indicators_seen.get();
        let last = self.last_event();
        if last <= seen {
            return;
        }
        let events = self.events_since(seen);
        let mut list = self.0.indicators.borrow_mut();
        let mut items: Vec<_> = list.iter_mut().map(|s| &mut s.item).collect();
        for e in &events {
            for (ind, state) in items.iter_mut().map(|x| (&x.0, &mut x.1)) {
                if e.name.starts_with(&ind.prefix) {
                    (ind.reduce)(state, e);
                    state.seq = e.seq;
                }
            }
        }
        self.0.indicators_seen.set(last);
    }

    /// Moves a panel to an area (`workbench.move`); refused when its
    /// rules keep it out.
    pub fn move_panel(&self, panel: &PanelId, area: Area) -> Option<Outcome> {
        self.change_workbench(crate::workbench::Change::Move(panel.clone(), area))
    }

    /// Moves a panel into the detached window holding `window` (a panel
    /// of it), as a tab (`workbench.join_window`).
    pub fn move_to_window(&self, panel: &PanelId, window: &PanelId) -> Option<Outcome> {
        self.change_workbench(crate::workbench::Change::JoinWindow(
            panel.clone(),
            window.clone(),
        ))
    }

    /// Moves a panel to a window of its own (`workbench.detach`).
    pub fn detach_panel(&self, panel: &PanelId) -> Option<Outcome> {
        self.change_workbench(crate::workbench::Change::Detach(panel.clone()))
    }

    /// Docks a detached panel back in its area (`workbench.attach`).
    pub fn attach_panel(&self, panel: &PanelId) -> Option<Outcome> {
        self.change_workbench(crate::workbench::Change::Attach(panel.clone()))
    }

    /// Shows a panel and gives it the keyboard (`workbench.focus`): it is the
    /// focused panel at once, and in the next pass the panel itself holds the
    /// focus (its own stop, from which Tab enters its widgets), or the widget
    /// it named with `focus::prefer` (`crate::workbench`'s "The focused
    /// panel").
    pub fn focus_panel(&self, panel: &PanelId) -> Option<Outcome> {
        self.change_workbench(crate::workbench::Change::Focus(panel.clone()))
    }

    /// A change the workbench refused: on the journal, and in a toast when
    /// toasts are there.
    pub(crate) fn workbench_refused(&self, what: &str, why: &str) {
        self.publish(
            "egui_pop",
            None,
            "workbench.refused",
            json!({ "change": what, "reason": why }),
        );
        if let Some(t) = self.service(&crate::toasts::TOASTS) {
            t.notify(crate::toasts::Toast::warning(why));
        }
    }
}

/// A step's outcome as a command's result.
fn outcome_result(outcome: Outcome) -> Result<Json, String> {
    match outcome {
        Outcome::Done(r) => r,
        Outcome::Vetoed { by, reason } => Err(format!("stopped by `{by}`: {reason}")),
    }
}

/// A zen mode command's result: the step's, or the change asked for when
/// it runs after the areas are drawn.
fn zen_result(outcome: Option<Outcome>, on: bool) -> Result<Json, String> {
    match outcome {
        Some(o) => outcome_result(o),
        None => Ok(json!({ "zen": on })),
    }
}

/// After a panel asked for the focus and drew its content: the widget it
/// prefers (`focus::prefer`) takes it, else the panel's own stop keeps it.
/// Never its first focusable widget: a slider focused that way would take
/// the wheel meant to scroll the panel; Tab goes on from the stop.
fn settle_panel_focus(ui: &mut Ui) {
    if let Some(preferred) = focus::preferred(ui.ctx()) {
        ui.memory_mut(|m| m.request_focus(preferred));
    }
}

/// Whether a focus target (a surface's name, a panel's id, or a panel
/// kind's) names the focus surface `surface`: the surface itself, the
/// panel's surface (its id as a scope name), or, for a kind, the surface
/// of each of its instances (`app.gallery` names `app.gallery#2`'s,
/// `app.gallery_2`). A target naming an instance (`app.gallery#2`) names
/// that instance only.
pub(crate) fn names_surface(target: &str, surface: &str) -> bool {
    if target == surface {
        return true;
    }
    let own = scope_name(target);
    if own == surface {
        return true;
    }
    !target.contains('#')
        && surface
            .strip_prefix(own.as_str())
            .and_then(|rest| rest.strip_prefix('_'))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// A focus scope name from an id: letters, digits, `_` and `.` only.
pub(crate) fn scope_name(id: &str) -> String {
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

struct Slot {
    plugin: Box<dyn Plugin>,
    id: PluginId,
    owner: OwnerId,
    connected: bool,
    reason: Option<String>,
}

/// Builds an application.
pub struct AppBuilder {
    plugins: Vec<Box<dyn Plugin>>,
    /// The ids of the plugins a group added: one added on its own with
    /// the same id takes its place.
    grouped: Vec<PluginId>,
    theme: ThemeSpec,
    themes: Themes,
    persist: Option<Persist>,
    store: Option<SharedStore>,
    host: Option<Box<dyn Host>>,
    /// The bus the application supplies (`AppBuilder::bus`).
    bus: Option<Arc<dyn crate::bus::bus_contract::Bus>>,
    system_focus: Option<SystemFocus>,
    /// The application opens windows of its own (`AppBuilder::multi_window`).
    multi_window: bool,
    system_text_scale: crate::text::SystemTextScale,
    system_scroll_bars: bool,
    system_wheel_lines: u32,
    edge_to_edge: bool,
    frameless: Vec<Area>,
    bare_strips: Vec<Area>,
    layout: Option<egui_pop_model::layout::Layout>,
    menu_bar: bool,
    system_file_chooser: bool,
    transparent_panel_windows: bool,
    rounded_windows: Option<bool>,
    shell_sizes: Vec<(PanelId, f32)>,
    shell_bounds: Vec<(PanelId, crate::workbench::ShellBounds)>,
    centre_min: Option<crate::workbench::ShellSize>,
    folded: Vec<Area>,
    over: Vec<Area>,
    wrap: Option<WrapUi>,
    on_exit: Vec<ExitFn>,
    name: Option<String>,
    app_id: Option<String>,
    panel_alignment: crate::workbench::PanelAlignment,
    toast_corner: crate::toasts::Corner,
    group_handles: crate::workbench::GroupHandles,
    dock_controls: crate::workbench::DockControls,
    arrangement_strings: crate::arrangements::ArrangementStrings,
    pointer_profile: String,
    dock_drag: Option<egui_pop_model::pointer::DockDrag>,
    kits: Vec<KitSource>,
    user_kits: bool,
    cache: Option<egui_pop_core::tokens::cache::Cache>,
    writer_check: Option<egui_pop_model::values::WriterCheck>,
    offered: Vec<String>,
    offered_commands: Vec<CommandId>,
    bridge_mode: Option<egui_pop_core::debug::BridgeMode>,
}

/// Draws around the whole application (`AppBuilder::wrap`): gets the
/// `Ui`, the handle, and the application's drawing to call where it
/// likes.
pub type WrapUi = Box<dyn FnMut(&mut Ui, &AppHandle, &mut dyn FnMut(&mut Ui))>;
/// Runs when the application closes (`AppBuilder::on_exit`), before the
/// `app.exit` step.
pub type ExitFn = Box<dyn FnMut(&AppHandle)>;

/// The application closes: its default writes what is still waiting
/// (the settings, the keymap, the layout and the documents plugins
/// offered, when a directory was given). A plugin replaces it to save
/// elsewhere, or follows it; a veto writes nothing more. Saving does not
/// wait for the exit: what changes is written about a second later
/// (`AppHandle::save_later`).
pub const STEP_EXIT: StepId = StepId::from_static("app.exit");
/// A debug collector's action is called (`{ "collector", "action",
/// "args", "origin" }`, the origin as the journal's sources write it:
/// `agent:debug-bridge`, `user`): by an agent through the bridge
/// (`AppHandle::debug_call`) or by the user (`AppHandle::debug_call_as`,
/// the devtools panel). A before-hook may veto it, for every caller (a
/// kiosk build); the caller is not redirected. A call that only reads (a
/// read-only command's `commands.run` included) is published and traced
/// only when vetoed or failed. A call the bridge's mode or the action's
/// `agent` flag refuses never reaches the step: it is refused first
/// (`debug.call.refused`).
pub const STEP_DEBUG_CALL: StepId = StepId::from_static("debug.call");

/// The bridge's own collector: `bridge.describe`, `bridge.wait`.
pub const BRIDGE: &str = "bridge";
/// The workbench's layout is loaded (`{ "document" }`, from
/// `Host::layout_document`): at the start, and on `App::load_layout`. A
/// before-hook may redirect the document or veto; a run-hook loads it
/// from elsewhere (and calls `AppHandle::set_layout`).
pub const STEP_LAYOUT_LOAD: StepId = StepId::from_static("layout.load");
/// The workbench's layout is saved (`{ "document" }`): by `App::save`
/// (so at exit) and `App::save_layout`. A before-hook may redirect or
/// veto; a run-hook saves it elsewhere (`AppHandle::layout`).
pub const STEP_LAYOUT_SAVE: StepId = StepId::from_static("layout.save");

impl fmt::Debug for AppBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppBuilder")
            .field(
                "plugins",
                &self.plugins.iter().map(|p| p.id()).collect::<Vec<_>>(),
            )
            .field("theme", &self.theme)
            .finish()
    }
}

impl Default for AppBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl AppBuilder {
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
            grouped: Vec::new(),
            theme: ThemeSpec::default(),
            themes: Themes::default(),
            persist: None,
            store: None,
            writer_check: None,
            offered: Vec::new(),
            offered_commands: Vec::new(),
            bridge_mode: None,
            host: None,
            bus: None,
            system_focus: None,
            multi_window: false,
            system_text_scale: crate::text::SystemTextScale::default(),
            system_scroll_bars: false,
            system_wheel_lines: crate::pointer::SYSTEM_WHEEL_LINES,
            edge_to_edge: false,
            frameless: Vec::new(),
            bare_strips: Vec::new(),
            layout: None,
            menu_bar: true,
            system_file_chooser: false,
            transparent_panel_windows: false,
            rounded_windows: None,
            shell_sizes: Vec::new(),
            shell_bounds: Vec::new(),
            centre_min: None,
            folded: Vec::new(),
            over: Vec::new(),
            wrap: None,
            on_exit: Vec::new(),
            name: None,
            app_id: None,
            panel_alignment: crate::workbench::PanelAlignment::Center,
            toast_corner: crate::toasts::Corner::default(),
            group_handles: crate::workbench::DEFAULT_GROUP_HANDLES,
            dock_controls: crate::workbench::DockControls::default(),
            arrangement_strings: crate::arrangements::ArrangementStrings::default(),
            pointer_profile: egui_pop_model::pointer::DEFAULT_PROFILE.into(),
            dock_drag: None,
            kits: Vec::new(),
            user_kits: false,
            cache: None,
        }
    }

    /// The bottom panel's alignment by default (the
    /// `workbench.panel_alignment` setting's default; `Center`, under
    /// the editors between the side bars as VS Code has it, unless
    /// given).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn panel_alignment(mut self, alignment: crate::workbench::PanelAlignment) -> Self {
        self.panel_alignment = alignment;
        self
    }

    /// Where the toasts show by default (the `appearance.toast_corner`
    /// setting's default; the bottom-right corner unless given).
    pub fn toast_corner(mut self, corner: crate::toasts::Corner) -> Self {
        self.toast_corner = corner;
        self
    }

    /// The handles that may move a whole tab group, and a floating
    /// window's move handle (`MOVE_WINDOW`): the user turns off any of
    /// them in the settings, never on one left out here. By default
    /// [`DEFAULT_GROUP_HANDLES`](crate::workbench::DEFAULT_GROUP_HANDLES),
    /// every handle.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn group_handles(mut self, allowed: crate::workbench::GroupHandles) -> Self {
        self.group_handles = allowed;
        self
    }

    /// The controls the workbench's docks show beyond their tabs: an
    /// "Eject group" button on the tab bars, the groups' menus, what
    /// drags a floating window
    /// ([`DockControls`](crate::workbench::DockControls)). By default
    /// egui_stack's: no eject button, the group menus on, a floating
    /// window moved by its bar.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn dock_controls(mut self, controls: crate::workbench::DockControls) -> Self {
        self.dock_controls = controls;
        self
    }

    /// The application's own texts naming an arrangement of the panels
    /// ([`ArrangementStrings`](crate::arrangements::ArrangementStrings)):
    /// the layout menu's "Save the current arrangement as…", the save
    /// dialog's title and button, the name it suggests. Whole strings
    /// under the application's keys, translated by its catalogues; by
    /// default egui-pop's.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn arrangement_strings(mut self, words: crate::arrangements::ArrangementStrings) -> Self {
        self.arrangement_strings = words;
        self
    }

    /// The pointer profile by default (the `input.pointer_profile`
    /// setting's default: `document` unless given; `darktable`,
    /// `photoshop`, `lightroom`, `blender`, `trackpad`; the retired
    /// `adobe` gives `lightroom`). An id no profile has is reported and
    /// the default kept.
    pub fn pointer_profile(mut self, id: &str) -> Self {
        self.pointer_profile = id.into();
        self
    }

    /// What a plain drag of a floating palette does by default (the
    /// `input.dock_drag` setting's default; the pointer profile's unless
    /// given, which is [`DockDrag::ModifierDocks`] but for Photoshop's):
    /// a Visual Studio-like application picks
    /// [`DockDrag::ModifierFloats`], a touch-first one [`DockDrag::Dwell`].
    /// The user changes it in the settings.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    ///
    /// [`DockDrag::ModifierDocks`]: egui_pop_model::pointer::DockDrag::ModifierDocks
    /// [`DockDrag::ModifierFloats`]: egui_pop_model::pointer::DockDrag::ModifierFloats
    /// [`DockDrag::Dwell`]: egui_pop_model::pointer::DockDrag::Dwell
    pub fn dock_drag(mut self, mode: egui_pop_model::pointer::DockDrag) -> Self {
        self.dock_drag = Some(mode);
        self
    }

    /// The application's name ("Helios"), apart from its window's title
    /// ("photo.raw — Helios"): a detached panel's window says it
    /// (`{ $application }`), and the frame shows it when `FramePlugin`
    /// has no name of its own. `run_native` takes its `app_name` when
    /// none is given.
    pub fn name(mut self, name: &str) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The application's id, reverse-DNS (`org.example.App`): the one its
    /// desktop file, its store listing and its window (eframe's
    /// `ViewportBuilder::with_app_id`) carry. What identifies the
    /// application to others reads it (`AppHandle::app_id`): the viewer's
    /// YouTube player sends it. `run_native` takes the window's when none
    /// is given.
    pub fn app_id(mut self, id: &str) -> Self {
        self.app_id = Some(id.into());
        self
    }

    /// Draws the main area edge to edge: no margin around the centre's
    /// panels (an image viewer, a canvas). Their bodies keep their own
    /// frame; [`AppBuilder::frameless`] takes that away too.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn main_edge_to_edge(mut self, on: bool) -> Self {
        self.edge_to_edge = on;
        self
    }

    /// Areas drawn without a frame: no margin around the area, and its
    /// panels' bodies without margin, border or rounded corners, so that
    /// they run to the window's edges and are set apart by the splitter's
    /// line only (a viewer whose views draw to their edges). A panel then
    /// gives itself the margin it wants. Any area: the side areas, the
    /// bottom one, the centre (which `main_edge_to_edge` leaves framed
    /// inside).
    ///
    /// ```
    /// use egui_pop_api::App;
    /// use egui_pop_model::panels::Area;
    ///
    /// let app = App::builder()
    ///     .frameless(&[Area::StartSide, Area::Bottom])
    ///     .build(&egui::Context::default())
    ///     .unwrap();
    /// assert!(app.handle().frameless(Area::Bottom));
    /// assert!(!app.handle().frameless(Area::EndSide));
    /// ```
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn frameless(mut self, areas: &[Area]) -> Self {
        self.frameless = areas.to_vec();
        self
    }

    /// Side areas whose folded strip stays bare: its grip glyph alone,
    /// `area-strip.width` wide, without an icon (or a title's first
    /// letter) per panel; a click on it unfolds the area, and no panel
    /// opens as a flyout from it. For an application whose folded area is
    /// a plain handle. The centre and the bottom area have no strip and
    /// are ignored.
    ///
    /// ```
    /// use egui_pop_api::App;
    /// use egui_pop_model::panels::Area;
    ///
    /// let app = App::builder()
    ///     .bare_strips(&[Area::StartSide])
    ///     .build(&egui::Context::default())
    ///     .unwrap();
    /// assert!(app.handle().bare_strip(Area::StartSide));
    /// assert!(!app.handle().bare_strip(Area::EndSide));
    /// ```
    pub fn bare_strips(mut self, areas: &[Area]) -> Self {
        self.bare_strips = areas
            .iter()
            .copied()
            .filter(|a| matches!(a, Area::StartSide | Area::EndSide))
            .collect();
        self
    }

    /// The layout the application starts with when none was saved, and
    /// the one the `Default` arrangement resets to: its panels in their
    /// areas, its closed panels (`Layout::hidden`), its folded and lying
    /// areas. Not given, every panel starts in its default area. The
    /// shell's zone panels (`workbench::PANEL_SIDE_BAR`, `PANEL_MAIN`,
    /// `PANEL_INSPECTOR`) show as soon as their zones have blocks, a
    /// default plugin's included: listing them in `hidden` leaves them
    /// out. A panel the layout does
    /// not place goes to its default area; one it places where its rules
    /// forbid, or that no plugin declares, is repaired as a saved layout
    /// is (the repair is logged). `folded` and `over`, given too, add
    /// their areas.
    ///
    /// ```
    /// use egui_pop_api::App;
    /// use egui_pop_api::workbench::{PANEL_INSPECTOR, PANEL_SIDE_BAR};
    /// use egui_pop_model::layout::Layout;
    ///
    /// let app = App::builder()
    ///     .layout(Layout {
    ///         hidden: vec![PANEL_SIDE_BAR, PANEL_INSPECTOR],
    ///         ..Layout::default()
    ///     })
    ///     .build(&egui::Context::default())
    ///     .unwrap();
    /// assert!(!app.handle().panel_visible(&PANEL_SIDE_BAR));
    /// ```
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn layout(mut self, layout: egui_pop_model::layout::Layout) -> Self {
        self.layout = Some(layout);
        self
    }

    /// Draws the main menu as a bar under the title (the default), or
    /// not at all: its commands stay in the palette, under their keys and
    /// in any menu the application opens itself (`menus::popup_at`). The
    /// top bar's zone is then drawn only when it has blocks.
    pub fn menu_bar(mut self, on: bool) -> Self {
        self.menu_bar = on;
        self
    }

    /// Allows the system's file chooser (`files`, feature `native-dialogs`):
    /// a fallback, off by default, for an application that cannot do with
    /// egui-pop's in-app picker. On, the files plugin uses the system's
    /// chooser when the feature is compiled in, a portal answers and the
    /// person's `files.native` setting is on; never under tests
    /// (`files::system_chooser_refused`). Off, or without the feature, the
    /// in-app picker always answers.
    pub fn system_file_chooser(mut self, on: bool) -> Self {
        self.system_file_chooser = on;
        self
    }

    /// Builds detached panels' windows transparent where the platform
    /// gives a surface below a window (Wayland, where the image viewport's
    /// image surface is a subsurface), so that surface shows through; off
    /// by default. Elsewhere, and off, they stay opaque. Either way each
    /// window says how it was built and why
    /// (`egui_pop_core::window_surface::transparency`, `windows.list`). The
    /// panel's content fills the window: eframe clears an immediate
    /// window to transparent, so a panel that leaves part of it unpainted
    /// shows the desktop there.
    pub fn transparent_panel_windows(mut self, on: bool) -> Self {
        self.transparent_panel_windows = on;
        self
    }

    /// Whether the windows the application decorates (its own frame:
    /// the main window, detached panels' and application windows) get
    /// rounded corners while they float free (the kit's `window.radius`;
    /// square when maximized, in full screen or against a screen's
    /// edge). A rounded corner needs a transparent window, so they are
    /// built transparent: by default on Wayland only; `true` allows X11
    /// too (a compositing window manager is needed there), `false` keeps
    /// them square and opaque. Windows and macOS round their windows
    /// themselves (`window.corners`), the web has no window: never there.
    pub fn rounded_windows(mut self, on: bool) -> Self {
        self.rounded_windows = Some(on);
        self
    }

    /// The size a shell panel starts at (`workbench::PANEL_SIDE_BAR`,
    /// `PANEL_INSPECTOR`: their width), instead of egui-pop's; its
    /// smallest size follows when it is larger. The user's resizing and a
    /// saved layout still win.
    pub fn shell_panel_size(mut self, panel: PanelId, size: f32) -> Self {
        self.shell_sizes.retain(|(p, _)| *p != panel);
        self.shell_sizes.push((panel, size));
        self
    }

    /// The least size of a panel across its area (`workbench::PANEL_SIDE_BAR`,
    /// `PANEL_INSPECTOR`: their width), in points or as a share of the
    /// window ([`ShellSize`](crate::workbench::ShellSize)), instead of
    /// egui-pop's (120 points for the side bar, 160 for the inspector) or
    /// the panel's own `PanelSpec::min_size`. Dragging stops there, in
    /// the main window and in an application window's side areas alike. A
    /// least size measured from the panel's content, while running:
    /// [`AppHandle::set_shell_panel_min_size`].
    ///
    /// ```
    /// use egui_pop_api::App;
    /// use egui_pop_api::workbench::{PANEL_SIDE_BAR, ShellSize};
    ///
    /// let app = App::builder()
    ///     .shell_panel_min_size(PANEL_SIDE_BAR, 230.0)
    ///     .shell_panel_max_size(PANEL_SIDE_BAR, ShellSize::Share(0.6))
    ///     .build(&egui::Context::default())
    ///     .unwrap();
    /// # let _ = app;
    /// ```
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn shell_panel_min_size(
        mut self,
        panel: PanelId,
        size: impl Into<crate::workbench::ShellSize>,
    ) -> Self {
        self.bounds_of(panel).min = Some(size.into());
        self
    }

    /// The largest size of a panel across its area, in points or as a
    /// share of the window; none by default. Dragging stops there; a
    /// least size larger wins.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn shell_panel_max_size(
        mut self,
        panel: PanelId,
        size: impl Into<crate::workbench::ShellSize>,
    ) -> Self {
        self.bounds_of(panel).max = Some(size.into());
        self
    }

    /// The centre's least width, in points or as a share of the window:
    /// the side areas give way to it, each down to its own least width
    /// (a window too narrow for all of them squeezes the centre). None by
    /// default.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn centre_min_size(mut self, size: impl Into<crate::workbench::ShellSize>) -> Self {
        self.centre_min = Some(size.into());
        self
    }

    fn bounds_of(&mut self, panel: PanelId) -> &mut crate::workbench::ShellBounds {
        let at = match self.shell_bounds.iter().position(|(p, _)| *p == panel) {
            Some(at) => at,
            None => {
                self.shell_bounds.push((panel, Default::default()));
                self.shell_bounds.len() - 1
            }
        };
        &mut self.shell_bounds[at].1
    }

    /// Areas folded to their strip when the application starts with no
    /// saved layout (a saved one, the user's choice, wins).
    pub fn folded(mut self, areas: &[Area]) -> Self {
        self.folded = areas.to_vec();
        self
    }

    /// Side areas lying over the centre when the application starts with
    /// no saved layout (`workbench.place`; a saved one wins): their
    /// folded strip keeps the room, the centre its width. The centre and
    /// the bottom area always lie beside.
    pub fn over(mut self, areas: &[Area]) -> Self {
        self.over = areas
            .iter()
            .copied()
            .filter(|a| matches!(a, Area::StartSide | Area::EndSide))
            .collect();
        self
    }

    /// Draws around the whole application every frame (a custom frame,
    /// a backdrop): `f` gets the `Ui`, the handle and the application's
    /// drawing, to call where it likes.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn wrap(
        mut self,
        f: impl FnMut(&mut Ui, &AppHandle, &mut dyn FnMut(&mut Ui)) + 'static,
    ) -> Self {
        self.wrap = Some(Box::new(f));
        self
    }

    /// Runs `f` when the application closes, before the `app.exit` step
    /// (which saves).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn on_exit(mut self, f: impl FnMut(&AppHandle) + 'static) -> Self {
        self.on_exit.push(Box::new(f));
        self
    }

    /// Adds a plugin; one a group added with the same id gives it its
    /// place.
    pub fn plugin(self, plugin: impl Plugin) -> Self {
        self.boxed(Box::new(plugin))
    }

    /// Adds a group of plugins (`DefaultPlugins`, `MinimalPlugins`),
    /// less those whose id is already added.
    pub fn plugins(mut self, group: impl crate::PluginGroup) -> Self {
        for p in group.plugins() {
            let id = p.id();
            if self.plugins.iter().any(|q| q.id() == id) {
                continue;
            }
            self.grouped.push(id);
            self.plugins.push(p);
        }
        self
    }

    /// Adds a boxed plugin; one a group added with the same id gives it
    /// its place.
    pub fn boxed(mut self, plugin: Box<dyn Plugin>) -> Self {
        let id = plugin.id();
        if let Some(i) = self.grouped.iter().position(|g| *g == id) {
            self.grouped.remove(i);
            self.plugins.retain(|p| p.id() != id);
        }
        self.plugins.push(plugin);
        self
    }

    /// The theme at start-up.
    pub fn theme(mut self, spec: ThemeSpec) -> Self {
        self.theme = spec;
        self
    }

    /// The themes to pick from (the built-in ones by default).
    pub fn themes(mut self, themes: Themes) -> Self {
        self.themes = themes;
        self
    }

    /// Adds a kit (`docs/kit-packages.md`): its theme joins the themes to
    /// pick from, under the kit's name, and its faces and handlers are
    /// registered when the application is built. A folder read at run
    /// time, a `kit!` or a kit crate's `kit()`:
    ///
    /// ```
    /// use egui_pop_api::App;
    /// use egui_pop_core::kit::Kit;
    /// use egui_pop_core::theme::ThemeSpec;
    /// use egui_pop_core::tokens::kit::KitData;
    ///
    /// let kit = KitData::from_text(
    ///     "underline",
    ///     r#"
    ///     tab:
    ///       shape: {$type: "string", $value: "underline"}
    ///     "#,
    /// );
    /// let ctx = egui::Context::default();
    /// let app = App::builder()
    ///     .kit(kit)
    ///     .theme(ThemeSpec::new("underline"))
    ///     .build(&ctx)
    ///     .unwrap();
    /// assert_eq!(Kit::of(&ctx).tab.shape, "underline");
    /// assert_eq!(app.handle().theme().kits()[0].name, "underline");
    /// ```
    ///
    /// What is wrong with a kit is logged and in the diagnostics
    /// (`kit-problem`); the kit is added anyway, with fallbacks.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn kit(mut self, kit: impl Into<KitSource>) -> Self {
        self.kits.push(kit.into());
        self
    }

    /// Adds the user's kits too: the data-only kit folders under
    /// `<persist directory>/kits` (`egui_pop_tokens::kit::discover`), read
    /// when the application is built, after the application's own (a
    /// user kit of the same name replaces it), their YAML through the
    /// cache (`AppBuilder::cache`). Without a persistence directory there
    /// are none.
    pub fn user_kits(mut self, on: bool) -> Self {
        self.user_kits = on;
        self
    }

    /// Where the files read at run time (the user's kits) are kept
    /// compiled (`egui_pop_tokens::cache`): `Cache::for_app(id)` for the
    /// platform's cache directory under the application's id,
    /// `Cache::at(dir)` elsewhere, `Cache::off()` for none. Not given,
    /// it is the process's default (`cache::set_default`), off until the
    /// application sets one.
    pub fn cache(mut self, cache: egui_pop_core::tokens::cache::Cache) -> Self {
        self.cache = Some(cache);
        self
    }

    /// Where settings and the user's keymap are saved.
    pub fn persist(mut self, dir: impl Into<std::path::PathBuf>) -> Self {
        self.persist = Some(Persist::new(dir));
        self
    }

    /// Saves the settings, the layout and the window's place in the
    /// user's configuration folder, in a folder named `app`
    /// ([`crate::dirs::config_dir`]: `~/.config/<app>` on Linux), or in
    /// the temporary folder when the environment names no configuration
    /// folder. `persist_in_config(env!("CARGO_PKG_NAME"))` names it after
    /// the crate.
    pub fn persist_in_config(self, app: &str) -> Self {
        let dir = crate::dirs::config_dir(app).unwrap_or_else(|| {
            // The web has no temporary folder (`temp_dir` panics there).
            let temp = if cfg!(target_arch = "wasm32") {
                std::path::PathBuf::new()
            } else {
                std::env::temp_dir()
            };
            temp.join(app)
        });
        self.persist(dir)
    }

    /// The application's kernel: runs the commands, keeps the journal
    /// and the store (`LocalHost` by default, see `host`).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn host(mut self, host: impl Host + 'static) -> Self {
        self.host = Some(Box::new(host));
        self
    }

    /// The bus egui-pop publishes on and listens to (ADR 0030): the
    /// application's, shared with its other libraries if it chooses one
    /// bus, or one of several. egui-pop declares its points on it
    /// ([`crate::bus::CONTRACT`]) and registers its listeners; it never
    /// constructs a bus when one is given. Without it, the default: an
    /// `bus_kernel::Kernel` of its own.
    ///
    /// One egui-pop application per bus: its listeners hold that
    /// application's window registry, and a second application on the
    /// same bus finds its points declared (logged as an error).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn bus(mut self, bus: Arc<dyn crate::bus::bus_contract::Bus>) -> Self {
        self.bus = Some(bus);
        self
    }

    /// Shares an existing store instead of a new one (with the default
    /// host; a host given to `host` brings its own).
    pub fn store(mut self, store: SharedStore) -> Self {
        self.store = Some(store);
        self
    }

    /// What a write from a plugin that is not one of a path's writers
    /// gets: refused (the default) or applied with a warning, to migrate
    /// plugins written before the check
    /// (`egui_pop_model::values::WriterCheck`). Either way it is in the
    /// diagnostics.
    pub fn writer_check(mut self, check: egui_pop_model::values::WriterCheck) -> Self {
        self.writer_check = Some(check);
        self
    }

    /// Offers a debug collector's action to agents (`dialogs.answer`):
    /// the bridge's agent (`AppHandle::debug_call`) may then call it,
    /// whatever the action declares. An action that writes is for the
    /// user only by default; offer one only to agents the application
    /// trusts with it (a test harness, its own automation). A name that
    /// matches no action once the plugins are connected is reported
    /// (`agent-offer-unknown`).
    pub fn offer_to_agents(mut self, action: &str) -> Self {
        self.offered.push(action.into());
        self
    }

    /// What the debug bridge lets anyone but the user do: `On` (the
    /// default: every action and command offered to agents), `ReadOnly`
    /// (only calls that change nothing: actions with `mutates: false` and
    /// `commands.run` of a command declared `read_only`), or `Off` (no
    /// call). The user's calls (the devtools panel, `debug_call_as` with
    /// `Origin::User`) are never refused by it; snapshots stay readable
    /// by code in the process.
    pub fn debug_bridge(mut self, mode: egui_pop_core::debug::BridgeMode) -> Self {
        self.bridge_mode = Some(mode);
        self
    }

    /// The debug bridge's mode the application chose
    /// ([`AppBuilder::debug_bridge`]), `None` when it chose none (the
    /// bridge is then `On`). A transport the application turns on
    /// (`egui-pop-agent`) reads it to default to `ReadOnly`.
    pub fn chosen_debug_bridge(&self) -> Option<egui_pop_core::debug::BridgeMode> {
        self.bridge_mode
    }

    /// Offers a command to agents whatever it declares
    /// (`CommandSpec::no_agent`): `terminal.send`, for an agent the
    /// application trusts to type into its terminals. The agent then runs
    /// it through the bridge (`commands.run`) and the commands a handler
    /// starts for it, as the user would. A command kept from agents
    /// usually reaches the system or acts for the person: offer one only
    /// knowing what it does. A command that is not declared once the
    /// plugins are connected is reported (`agent-offer-unknown`).
    pub fn offer_command_to_agents(mut self, command: CommandId) -> Self {
        self.offered_commands.push(command);
        self
    }

    /// The application opens windows of its own
    /// ([`AppHandle::open_window`]): `run_native` then sets wgpu's present
    /// mode for several windows (`windows::present_mode`: `AutoNoVsync`
    /// on Wayland, where a FIFO present can stall every window), unless
    /// the options chose a mode other than eframe's default.
    pub fn multi_window(mut self, on: bool) -> Self {
        self.multi_window = on;
        self
    }

    /// The window manager's focus mode (`focus_mode::read_system()`
    /// reads it). Not given, it is read by `run_native` and taken as
    /// click elsewhere (tests stay the same on every desktop).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn system_focus(mut self, system: SystemFocus) -> Self {
        self.system_focus = Some(system);
        self
    }

    /// The system's text scaling (`egui_pop_platform::text_scale::read`
    /// reads it in-process): the default of the text size setting, rounded
    /// to a step, until the user chooses one. Not given, the default is
    /// 100 %; egui-pop reads nothing itself.
    pub fn system_text_scale(mut self, system: crate::text::SystemTextScale) -> Self {
        self.system_text_scale = system;
        self
    }

    /// Whether the system was asked always to show its scroll bars: `true`
    /// makes the `auto` of the `appearance.scroll_bars` setting show full
    /// bars. One way only, so there is no value for a system that hides them:
    /// that is most systems' default, and nobody chose it. Not given, `false`;
    /// egui-pop reads nothing itself.
    pub fn system_always_shows_scroll_bars(mut self, always: bool) -> Self {
        self.system_scroll_bars = always;
        self
    }

    /// The lines a notch of the wheel moves on the system
    /// (`egui_pop_platform::wheel_lines::read` reads it): the default of the
    /// `input.wheel_speed` setting, 3 lines being 1, until the user chooses one.
    /// Not given, 3; egui-pop reads nothing itself.
    pub fn system_wheel_lines(mut self, lines: u32) -> Self {
        self.system_wheel_lines = lines;
        self
    }

    /// Sorts the plugins, connects them, installs the theme and resolves
    /// the declarations, on a context.
    pub fn build(self, ctx: &Context) -> Result<App, BuildError> {
        if let Some(bus) = &self.bus {
            let declared = bus.points();
            if let Some(taken) = crate::bus::CONTRACT
                .iter()
                .find(|d| declared.iter().any(|p| p.id == d.id && p.declared))
            {
                return Err(BuildError::Bus(
                    crate::bus::bus_contract::Refused::AlreadyDeclared {
                        point: taken.id.as_str(),
                    },
                ));
            }
        }
        let nodes: Vec<Node> = self
            .plugins
            .iter()
            .map(|p| Node {
                id: p.id(),
                requires: p.requires(),
                priority: p.priority(),
            })
            .collect();
        let sorted = order(&nodes)?;
        let mut plugins: Vec<Option<Box<dyn Plugin>>> =
            self.plugins.into_iter().map(Some).collect();
        let slots: Vec<Slot> = sorted
            .into_iter()
            .map(|i| {
                let plugin = plugins[i].take().expect("each plugin once");
                let id = plugin.id();
                Slot {
                    owner: OwnerId::from(&id),
                    id,
                    plugin,
                    connected: false,
                    reason: None,
                }
            })
            .collect();
        let default_host = self.host.is_none();
        let host = self.host.unwrap_or_else(|| {
            Box::new(LocalHost::new(
                self.store
                    .unwrap_or_else(|| Arc::new(Mutex::new(Store::new()))),
            ))
        });
        let handle = AppHandle::new(ctx, host, default_host, self.bus);
        if let Some(check) = self.writer_check {
            lock(&handle.store()).set_writer_check(check);
        }
        let modes = FocusModes::new(self.system_focus.unwrap_or_default());
        let mut app = App {
            handle,
            plugins: slots,
            reg: Registries::new(),
            keys: WindowKeys::default(),
            panel_keys: BTreeMap::new(),
            dirty: true,
            started: false,
            theme: Rc::default(),
            persist: self.persist,
            kits: Vec::new(),
            in_flight: Vec::new(),
            waking: None,
            wrap: self.wrap,
            on_exit: self.on_exit,
            autosave: AutoSave::default(),
            rebuilds: 0,
            pointer: Rc::default(),
            keymap_changed: Rc::default(),
            logic_pass: None,
        };
        install_pass_marker(ctx);
        *app.handle.0.writer.borrow_mut() = app
            .persist
            .clone()
            .map(|p| Writer::new(p, egui_pop_core::persist::DEBOUNCE));
        app.handle.0.edge_to_edge.set(self.edge_to_edge);
        *app.handle.0.frameless.borrow_mut() = self.frameless;
        *app.handle.0.bare_strips.borrow_mut() = self.bare_strips;
        app.handle.0.system_text_scale.set(self.system_text_scale);
        app.handle.0.system_scroll_bars.set(self.system_scroll_bars);
        app.handle.0.system_wheel_lines.set(self.system_wheel_lines);
        app.handle.0.toast_corner.set(self.toast_corner);
        app.handle.0.group_handles.set(self.group_handles);
        app.handle.0.dock_controls.set(self.dock_controls);
        app.handle
            .0
            .arrangement_strings
            .set(self.arrangement_strings);
        app.handle.0.menu_bar.set(self.menu_bar);
        app.handle
            .0
            .system_file_chooser
            .set(self.system_file_chooser);
        app.handle
            .0
            .transparent_panel_windows
            .set(self.transparent_panel_windows);
        let rounded =
            crate::window::rounded_windows(self.rounded_windows, crate::window::windowing());
        app.handle.0.rounded_windows.set(rounded);
        egui_pop_core::frame::set_rounding(ctx, rounded);
        *app.handle.0.shell_sizes.borrow_mut() = self.shell_sizes;
        *app.handle.0.shell_bounds.borrow_mut() = self.shell_bounds;
        app.handle.0.centre_min.set(self.centre_min);
        {
            let mut wb = app.handle.workbench_mut();
            let given = self.layout.is_some();
            let mut start = self.layout.unwrap_or_default();
            for a in self.folded {
                if !start.folded.contains(&a) {
                    start.folded.push(a);
                }
            }
            for a in self.over {
                if !start.over.contains(&a) {
                    start.over.push(a);
                }
            }
            if given {
                // What the `Default` arrangement resets to.
                wb.templates.push((
                    OwnerId::FRAMEWORK,
                    crate::arrangements::DEFAULT.to_string(),
                    start.clone(),
                ));
            }
            wb.layout = start;
        }
        *app.handle.0.name.borrow_mut() = self.name.unwrap_or_default();
        *app.handle.0.app_id.borrow_mut() = self.app_id.unwrap_or_default();
        strings::set_application(ctx, &app.handle.name());
        let mut themes = self.themes;
        let mut kits = self.kits;
        if self.user_kits
            && let Some(p) = &app.persist
        {
            let dir = p.dir().join(egui_pop_core::tokens::kit::USER_KITS_DIR);
            let cache = self
                .cache
                .unwrap_or_else(egui_pop_core::tokens::cache::default);
            kits.extend(
                egui_pop_core::tokens::kit::discover_with(&dir, &cache)
                    .into_iter()
                    .map(KitSource::new),
            );
        }
        // A kit of the same name as an earlier one replaces it.
        let mut seen = std::collections::BTreeSet::new();
        kits.reverse();
        kits.retain(|k| seen.insert(k.name().to_string()));
        kits.reverse();
        {
            let mut d = app.handle.0.diagnostics.borrow_mut();
            for kit in &kits {
                themes.add_kit(&kit.data);
                for p in kit.problems() {
                    d.warn("kit-problem", None, kit.name(), p);
                }
            }
        }
        let infos = kits.iter().flat_map(|k| k.data.infos()).collect();
        app.kits = kits;
        app.reg.offered = self.offered_commands.iter().cloned().collect();
        app.framework(
            self.theme,
            themes,
            infos,
            modes,
            self.panel_alignment,
            (&self.pointer_profile, self.dock_drag),
        )
        .expect("the framework's registrations are valid");
        app.install_collectors();
        app.handle
            .0
            .bridge
            .borrow_mut()
            .set_mode(self.bridge_mode.unwrap_or_default());
        for a in &self.offered {
            app.handle.0.bridge.borrow_mut().offer_to_agents(a);
        }
        for i in 0..app.plugins.len() {
            if let Err(error) = app.connect_slot(i) {
                let plugin = app.plugins[i].id.clone();
                return Err(BuildError::Connect { plugin, error });
            }
        }
        for c in &self.offered_commands {
            if app.reg.commands.spec(c).is_none() {
                app.handle.0.diagnostics.borrow_mut().warn(
                    "agent-offer-unknown",
                    None,
                    c.to_string(),
                    "`AppBuilder::offer_command_to_agents` names no declared command; nothing is offered",
                );
            }
        }
        for a in &self.offered {
            let known = a
                .split_once('.')
                .and_then(|(c, n)| app.handle.0.bridge.borrow().action(c, n))
                .is_some();
            if !known {
                app.handle.0.diagnostics.borrow_mut().warn(
                    "agent-offer-unknown",
                    None,
                    a.clone(),
                    "`AppBuilder::offer_to_agents` names no debug collector's action (`collector.action`); nothing is offered",
                );
            }
        }
        app.load_documents();
        app.rebuild();
        app.autosave_baseline();
        app.listen_settings();
        app.listen_layout();
        crate::workbench::listen_stack(&app.handle);
        app.install_theme();
        app.emit(&Lifecycle::Started);
        app.started = true;
        Ok(app)
    }

    /// Builds and runs the application in a native window. With the
    /// `create-native` feature (default), eframe runs on an event loop
    /// egui-pop owns ([`crate::runner`]): the screens are known before the
    /// main window is placed, and every window's handles once painted.
    #[cfg(all(feature = "eframe", not(target_arch = "wasm32")))]
    pub fn run_native(mut self, title: &str, mut options: eframe::NativeOptions) -> eframe::Result {
        self.system_focus
            .get_or_insert_with(egui_pop_core::focus_mode::read_system);
        self.name.get_or_insert_with(|| title.to_string());
        if self.app_id.is_none() {
            self.app_id.clone_from(&options.viewport.app_id);
        }
        // The window's place from the last run, bounded here; with the
        // `create-native` feature, repaired against the screens the event
        // loop reads before the window exists (`runner`).
        if let Some(p) = &self.persist {
            crate::window::restore(p.dir(), &mut options);
        }
        if self.multi_window {
            crate::windows::present_mode(&mut options);
        }
        crate::window::transparent_for_corners(&mut options, self.rounded_windows);
        let keymap_shortcuts = self.clipboard_shortcuts(&mut options);
        crate::runner::run(
            title,
            options,
            Box::new(move |cc| {
                crate::frame::record_native_window(cc);
                let app = self
                    .build(&cc.egui_ctx)
                    .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
                crate::clipboard::set_keymap_shortcuts(app.handle(), keymap_shortcuts);
                Ok(Box::new(app))
            }),
        )
    }

    /// As [`AppBuilder::run_native`], the built application handed to
    /// `make`, which gives eframe the `eframe::App` to run: one of the
    /// application's own around egui-pop's (it calls `App::logic`,
    /// `App::show_wrapped` and `App::exit` from its own). `make` may fail
    /// (its kernel does not start, a file is missing): the error is
    /// logged, published on the journal as `app.make_failed` and returned
    /// as eframe's `Error::AppCreation`.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    #[cfg(all(feature = "eframe", not(target_arch = "wasm32")))]
    pub fn run_native_with(
        mut self,
        title: &str,
        mut options: eframe::NativeOptions,
        make: impl FnOnce(App, &eframe::CreationContext<'_>) -> Result<Box<dyn eframe::App>, MakeError>
        + 'static,
    ) -> eframe::Result {
        self.system_focus
            .get_or_insert_with(egui_pop_core::focus_mode::read_system);
        self.name.get_or_insert_with(|| title.to_string());
        if self.app_id.is_none() {
            self.app_id.clone_from(&options.viewport.app_id);
        }
        if let Some(p) = &self.persist {
            crate::window::restore(p.dir(), &mut options);
        }
        if self.multi_window {
            crate::windows::present_mode(&mut options);
        }
        crate::window::transparent_for_corners(&mut options, self.rounded_windows);
        let keymap_shortcuts = self.clipboard_shortcuts(&mut options);
        crate::runner::run(
            title,
            options,
            Box::new(move |cc| {
                crate::frame::record_native_window(cc);
                let app = self
                    .build(&cc.egui_ctx)
                    .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
                crate::clipboard::set_keymap_shortcuts(app.handle(), keymap_shortcuts);
                let handle = app.handle().clone();
                make(app, cc).inspect_err(|e| report_make_error(&handle, e.as_ref()))
            }),
        )
    }
}

impl AppBuilder {
    /// Whether the keymap runs the copy, cut and paste chords: eframe's
    /// clipboard shortcuts turned off when a plugin reading the system
    /// clipboard is added ([`crate::clipboard::SYSTEM_PLUGIN`]); kept
    /// off when the application's options already have them off.
    /// Otherwise egui-winit keeps making events of the chords, which
    /// text fields read themselves.
    #[cfg(all(feature = "eframe", not(target_arch = "wasm32")))]
    fn clipboard_shortcuts(&self, options: &mut eframe::NativeOptions) -> bool {
        if self
            .plugins
            .iter()
            .any(|p| p.id() == crate::clipboard::SYSTEM_PLUGIN)
        {
            options.clipboard_shortcuts = false;
        }
        !options.clipboard_shortcuts
    }
}

/// Why `make` (of `AppBuilder::run_native_with`) gave no application.
pub type MakeError = Box<dyn std::error::Error + Send + Sync>;

/// Says why `make` failed: in the log and on the journal
/// (`app.make_failed`, with the error).
#[cfg(any(test, all(feature = "eframe", not(target_arch = "wasm32"))))]
pub(crate) fn report_make_error(app: &AppHandle, e: &(dyn std::error::Error + Send + Sync)) {
    log::error!(target: "egui_pop", "the application could not be made: {e}");
    app.publish(
        "egui_pop",
        None,
        "app.make_failed",
        json!({ "error": e.to_string() }),
    );
}

/// Loads the pointer profile the setting asks for into the keymap's
/// default layer; after a change (not the first load), asks about the
/// user's changes. The keymap is rebuilt with the next requests.
fn load_pointer_profile(
    app: &AppHandle,
    keymap: &RefCell<Keymap>,
    sync: &RefCell<crate::pointer::Sync>,
    changed: &std::cell::Cell<bool>,
) {
    let id = crate::pointer::profile_id(app);
    let first = {
        let mut sync = sync.borrow_mut();
        if sync.loaded.as_deref() == Some(id.as_str()) {
            return;
        }
        let first = sync.loaded.is_none();
        sync.loaded = Some(id.clone());
        first
    };
    let loaded = crate::pointer::load_profile(&mut keymap.borrow_mut(), &id);
    match loaded {
        Some(profile) => {
            changed.set(true);
            if !first {
                crate::pointer::ask_about_overrides(app, profile);
            }
        }
        None => app.0.diagnostics.borrow_mut().warn(
            "unknown-pointer-profile",
            None,
            &id,
            format!(
                "`{id}` is not a pointer profile: `{}` stays in force",
                egui_pop_model::pointer::DEFAULT_PROFILE
            ),
        ),
    }
}

/// The settings the theme follows (`pop.theme.install`).
const THEME_SETTINGS: [SettingId; 6] = [
    SETTING_ACCENT_COLOR,
    SETTING_THEME_PREFERENCE,
    crate::text::SETTING_TEXT_SIZE,
    crate::text::SETTING_FONT_UI,
    crate::text::SETTING_FONT_MONO,
    crate::scroll_bars::SETTING_SCROLL_BARS,
];

/// The theme installed and the settings it follows, shared by the
/// application and its `pop.theme.install` listener.
#[derive(Default)]
struct ThemeFollow {
    /// The settings were read once.
    read: bool,
    /// The spec last installed.
    installed: Option<ThemeSpec>,
    /// The accent colour setting as last read (it changes the spec's
    /// accent when it changes).
    accent_setting: Option<String>,
    /// The text settings as last read.
    text_seen: crate::text::Seen,
    /// What the scroll bars' setting asked for when last read.
    scroll_bars_seen: Option<theme::ScrollBars>,
    /// The light or dark preference applied since the last install.
    preference: Option<egui::ThemePreference>,
}

impl ThemeFollow {
    /// Writes the settings into the theme service's spec. Read for the
    /// first time, a setting at its default leaves the application's spec
    /// alone.
    fn read_settings(&mut self, app: &AppHandle) {
        self.read = true;
        let service = app.theme();
        let accent = service.accent_setting();
        if self.accent_setting.as_ref() != Some(&accent) {
            if self.accent_setting.is_some() || !accent.trim().is_empty() {
                service.apply_accent_setting(&accent);
            }
            self.accent_setting = Some(accent);
        }
        let mut wanted = service.spec();
        let text = crate::text::apply(app, &mut self.text_seen, &mut wanted);
        let bars = crate::scroll_bars::apply(app, &mut self.scroll_bars_seen, &mut wanted);
        if text || bars {
            service.set(wanted);
        }
    }

    /// Installs the theme service's spec when it is not the one installed
    /// (or `force`), its light or dark preference with it.
    fn install(&mut self, app: &AppHandle, force: bool) {
        let service = app.theme();
        let mut spec = service.spec();
        if !force && self.installed.as_ref() == Some(&spec) {
            return;
        }
        if self.installed.is_some() {
            // A spec set since (a theme chosen, the application's own):
            // the settings the person chose go over it again, as read for
            // the first time.
            self.accent_setting = None;
            self.text_seen = crate::text::Seen::default();
            self.scroll_bars_seen = None;
            self.read_settings(app);
            spec = service.spec();
        }
        let ctx = app.egui();
        theme::install_with(&ctx, service.themes(), &spec);
        THEME_INSTALLED.set(&ctx, true);
        self.installed = Some(spec);
        // The install forces the theme's own mode.
        self.preference = None;
        let paired = theme::is_paired(&ctx);
        app.set_context("themePaired", if paired { "true" } else { "false" });
        self.follow_preference(app);
    }

    /// Applies the light or dark preference the setting asks for.
    fn follow_preference(&mut self, app: &AppHandle) {
        let preference = app.theme().preference();
        if self.preference != Some(preference) {
            theme::set_preference(&app.egui(), preference);
            self.preference = Some(preference);
        }
    }
}

/// A window's key dispatcher, and the count of active-window changes it
/// last saw ([`crate::bus::KEYS`]).
#[derive(Debug, Default)]
pub(crate) struct WindowKeys {
    dispatcher: KeyDispatcher,
    seen: u64,
}

impl WindowKeys {
    /// The dispatcher, its shortcut in progress dropped when the active
    /// window changed since it last keyed.
    pub(crate) fn dispatcher(&mut self, app: &AppHandle) -> &mut KeyDispatcher {
        let epoch = app.0.bus.keys_epoch.get();
        if epoch != self.seen {
            self.seen = epoch;
            self.dispatcher.cancel_pending();
        }
        &mut self.dispatcher
    }
}

/// A built application.
pub struct App {
    handle: AppHandle,
    plugins: Vec<Slot>,
    reg: Registries,
    /// The main window's key dispatcher.
    keys: WindowKeys,
    /// Each detached panel's window's own key dispatcher, by viewport:
    /// a chord begun in one window is never finished in another.
    panel_keys: BTreeMap<egui::ViewportId, WindowKeys>,
    dirty: bool,
    started: bool,
    /// The theme installed and the settings it follows, shared with its
    /// listener on `pop.settings.changed` ([`crate::bus::THEME_INSTALL`]).
    theme: Rc<RefCell<ThemeFollow>>,
    persist: Option<Persist>,
    /// The kits added: their faces and handlers are registered in each
    /// context the theme is installed in.
    kits: Vec<KitSource>,
    /// Results to come.
    in_flight: Vec<InFlight>,
    /// The context the host's waker wakes.
    waking: Option<Context>,
    wrap: Option<WrapUi>,
    on_exit: Vec<ExitFn>,
    /// What the debounced saving last saw and wrote.
    autosave: AutoSave,
    /// Rebuilds so far (the keymap may have changed).
    rebuilds: u64,
    /// The pointer profile loaded and the map published, shared with the
    /// `pop.pointer.profile` listener.
    pointer: Rc<RefCell<crate::pointer::Sync>>,
    /// The `pop.pointer.profile` listener changed the keymap: rebuilt with
    /// the application's next requests.
    keymap_changed: Rc<std::cell::Cell<bool>>,
    /// The pass the logic last ran in (`App::logic`).
    logic_pass: Option<(egui::ViewportId, u64)>,
}

/// What went with an owner (`App::remove_owner`).
struct Removed {
    commands: Vec<CommandId>,
    panels: usize,
    /// Components and host offers it declared, and the mounts that went
    /// with it (ADR 0013).
    mounts: crate::mounts::RemovedMounts,
    undo: Vec<egui_pop_model::values::DroppedSteps>,
}

/// The document the notices are saved in, under the persistence
/// directory.
pub(crate) const NOTICES_DOC: &str = "notices";

/// What the debounced saving of the settings and the keymap last saw
/// (the layout is saved on `pop.layout.changed`).
#[derive(Debug, Default)]
struct AutoSave {
    /// The store's sequence number last offered.
    store_seq: std::cell::Cell<Option<u64>>,
    /// The rebuild count when the keymap was last offered.
    rebuilds: std::cell::Cell<Option<u64>>,
    /// The notice store's revision last offered.
    notices_rev: std::cell::Cell<Option<u64>>,
}

/// Saves the layout to the document the host names now, through the
/// `layout.save` step; `None` when the host keeps the layout. Done, the
/// layout as it stands is the one said (`pop.layout.changed`).
fn save_layout(handle: &AppHandle, persist: Option<Persist>) -> Option<Outcome> {
    let document = handle.with_host(|h| h.layout_document()).flatten()?;
    let out = handle.step(
        &STEP_LAYOUT_SAVE,
        json!({ "document": document }),
        move |app, args| {
            let document = args["document"].as_str().ok_or("`document` is missing")?;
            let Some(p) = persist else {
                return Ok(json!({ "document": document, "saved": false }));
            };
            p.save(
                document,
                &egui_pop_model::layout::schema(),
                &app.saved_layout(),
            )
            .map_err(|e| e.to_string())?;
            Ok(json!({ "document": document, "saved": true }))
        },
    );
    if out.ok() {
        handle.layout_said_now();
    }
    Some(out)
}

/// A run waiting for its result.
struct InFlight {
    command: CommandId,
    args: Json,
    origin: Origin,
    seq: Seq,
    pending: Pending,
}

impl fmt::Debug for App {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("App")
            .field(
                "plugins",
                &self
                    .plugins
                    .iter()
                    .map(|p| (&p.id, p.connected))
                    .collect::<Vec<_>>(),
            )
            .finish_non_exhaustive()
    }
}

impl App {
    /// Starts building an application.
    pub fn builder() -> AppBuilder {
        AppBuilder::new()
    }

    /// The application handle.
    pub fn handle(&self) -> &AppHandle {
        &self.handle
    }

    /// How many things each registry holds: what removal tests compare.
    pub fn census(&self) -> BTreeMap<&'static str, usize> {
        let h = &self.handle.0;
        let store = lock(&h.store);
        BTreeMap::from([
            ("commands", self.reg.commands.len()),
            ("bindings", self.reg.keymap.borrow().all().count()),
            ("menu items", self.reg.menus.len()),
            ("panels", self.reg.panels.all().len()),
            ("panel views", h.panels.borrow().len()),
            ("hooks", self.reg.hooks.len()),
            ("lifecycle handlers", self.reg.lifecycle.len()),
            ("settings", self.reg.settings.len()),
            ("zones", h.zones.borrow().zones.len()),
            ("blocks", h.zones.borrow().contributions.len()),
            ("services", h.services.borrow().list().len()),
            ("stories", h.stories.borrow().len()),
            ("steps", h.steps.borrow().len()),
            ("step hooks", h.step_hooks.borrow().len()),
            ("list providers", h.lists.borrow().len()),
            ("indicators", h.indicators.borrow().len()),
            ("store paths", store.list("").len()),
            ("store listeners", store.listeners().len()),
        ])
    }

    /// The key dispatcher (its traces, a shortcut in progress).
    pub fn dispatcher(&self) -> &KeyDispatcher {
        &self.keys.dispatcher
    }

    /// The keymap.
    pub fn keymap(&self) -> std::cell::Ref<'_, Keymap> {
        self.reg.keymap.borrow()
    }

    /// The framework's own registrations (the pointer profile and the palette
    /// drag mode by default, as the builder has them).
    fn framework(
        &mut self,
        theme: ThemeSpec,
        themes: Themes,
        kits: Vec<egui_pop_core::tokens::kit::KitInfo>,
        modes: FocusModes,
        panel_alignment: crate::workbench::PanelAlignment,
        (pointer_profile, dock_drag): (&str, Option<egui_pop_model::pointer::DockDrag>),
    ) -> Result<(), CtxError> {
        let owner = OwnerId::FRAMEWORK;
        let handle = self.handle.clone();
        let connected: Vec<PluginId> = Vec::new();
        let mut ctx = Ctx {
            owner: owner.clone(),
            plugin: PluginId::from_static("framework"),
            rank: 0,
            reg: &mut self.reg,
            app: &handle,
            connected: &connected,
        };
        ctx.step(
            StepSpec::new(
                crate::menus::STEP_OPEN,
                "A menu opens as a popup or a context menu; a veto keeps it closed, a redirect changes its arguments.",
            )
            .args(json!({ "menu": "app.menu.edit", "args": { "path": "node/exposure" }, "how": "context" })),
        )?;
        for (zone, title) in zones::SHELL.iter().zip([
            "Title",
            "Top bar",
            "Activity bar",
            "Side bar",
            "Main",
            "Inspector",
            "Status bar",
            "Overlays",
        ]) {
            ctx.zone(zone.clone(), title)?;
        }
        ctx.zone(zones::TOP_BAR_END, "Top bar end")?;
        ctx.zone(zones::WINDOW_OVERLAYS, "Window overlays")?;
        for (spec, zone, scope) in [
            (
                PanelSpec::new(
                    crate::workbench::PANEL_SIDE_BAR,
                    "Side bar",
                    Area::StartSide,
                )
                .min_size(120.0)
                .default_size(170.0),
                zones::SIDE_BAR,
                "sideBar",
            ),
            (
                PanelSpec::new(crate::workbench::PANEL_MAIN, "Main", Area::Center),
                zones::MAIN,
                "main",
            ),
            (
                PanelSpec::new(
                    crate::workbench::PANEL_INSPECTOR,
                    "Inspector",
                    Area::EndSide,
                )
                .min_size(160.0)
                .default_size(240.0),
                zones::INSPECTOR,
                "inspector",
            ),
        ] {
            let size = handle
                .0
                .shell_sizes
                .borrow()
                .iter()
                .find(|(p, _)| *p == spec.id)
                .map(|(_, s)| *s);
            let spec = match size {
                Some(s) => {
                    let min = spec.min_size.min(s);
                    spec.min_size(min).default_size(s)
                }
                None => spec,
            };
            ctx.zone_panel(spec, zone, scope)?;
        }
        for spec in crate::workbench::steps() {
            ctx.step(spec)?;
        }
        // Zen mode: Shift+F11 toggles it (Sublime Text's distraction
        // free mode; VS Code's Ctrl+K Z would make Ctrl+K a prefix
        // everywhere, and it deletes to the line's end in a text field).
        // Escape leaves it, unless an overlay or a pushed mode wants it.
        ctx.command(
            CommandSpec::new(crate::workbench::CMD_ZEN, "Zen mode", "View")
                .description("Shows one panel alone, full size, in its window: `panel`, else the focused panel when it is a view, else the application's choice, else the centre's active tab. No title, menu or status bar, no other panel. Escape leaves it, and the layout is as it was.")
                .key("Shift+F11")
                .checked("workbenchZen")
                .menu(MENU_VIEW, "9_window", 2)
                .args(json!({ "panel": "app.viewer" })),
            |call| {
                let named = match call.args.get("panel").and_then(Json::as_str) {
                    Some(p) => Some(PanelId::new(p).map_err(|e| e.to_string())?),
                    None => None,
                };
                // A toggle; a panel named while another is zenned moves
                // zen mode to it.
                let current = call.app.zen_panel();
                if call.app.zen() && (named.is_none() || named == current) {
                    return zen_result(call.app.set_zen(false), false);
                }
                match named.or_else(|| call.app.zen_target()) {
                    // The centre's only panel: the centre whole shows it
                    // alone already, drawn where it was, so the widget
                    // holding the keyboard keeps it.
                    Some(p) if call.app.centre_holds_only(&p) => {
                        zen_result(call.app.set_zen(true), true)
                    }
                    Some(p) => zen_result(call.app.set_zen_panel(&p), true),
                    None => zen_result(call.app.set_zen(true), true),
                }
            },
        )?
        .command(
            CommandSpec::new(crate::workbench::CMD_LEAVE_ZEN, "Leave zen mode", "View")
                .description("Shows the whole workbench again.")
                .when("workbenchZen"),
            |call| zen_result(call.app.set_zen(false), false),
        )?;
        ctx.keybinding(
            "Escape",
            crate::workbench::CMD_LEAVE_ZEN,
            "workbenchZen && !modePushed && !overlayOpen && !textInputFocus",
            Layer::Default,
        )?;
        // The navigation commands of every canvas (the node graph, the
        // image viewport, plots; docs/design/navigation.md): they go to
        // the canvas under the pointer or with the keyboard. Their keys
        // are the pointer profile's (`Profile::view_keys`), loaded with
        // its gestures.
        let views: [(&str, &str, &str); 10] = [
            (
                "view.fit",
                "Fit the view",
                "Frames all the content of the canvas in use.",
            ),
            (
                "view.frame_selection",
                "Frame the selection",
                "Frames the selection of the canvas in use (all its content when nothing is selected).",
            ),
            (
                "view.zoom_in",
                "Zoom in",
                "Zooms the canvas in use in, around its centre.",
            ),
            (
                "view.zoom_out",
                "Zoom out",
                "Zooms the canvas in use out, around its centre.",
            ),
            (
                "view.zoom_100",
                "Zoom to 100 %",
                "Shows the canvas in use at 100 % (one unit, or one pixel, to a point).",
            ),
            (
                "view.pan_left",
                "Pan left",
                "Moves the view of the canvas in use left.",
            ),
            (
                "view.pan_right",
                "Pan right",
                "Moves the view of the canvas in use right.",
            ),
            (
                "view.pan_up",
                "Pan up",
                "Moves the view of the canvas in use up.",
            ),
            (
                "view.pan_down",
                "Pan down",
                "Moves the view of the canvas in use down.",
            ),
            (
                "view.hand",
                "Hand mode",
                "Toggles hand mode: a primary drag pans the canvases (for a pen, a touch screen or a mouse without a middle button). Space held does the same for a moment.",
            ),
        ];
        for (id, title, description) in views {
            let spec = CommandSpec::new(CommandId::from_static(id), title, "View")
                .description(description)
                .when(egui_pop_model::pointer::VIEW_KEYS_WHEN);
            ctx.command(spec, move |call| {
                if egui_pop_core::canvas::request(&call.app.egui(), id) {
                    Ok(json!({ "queued": id }))
                } else {
                    Err("no canvas has been shown".into())
                }
            })?;
        }
        // F6, as VS Code, GTK and the ARIA splitter pattern have it.
        ctx.command(
            CommandSpec::new(crate::workbench::CMD_NEXT_REGION, "Go to the next region", "View")
                .description("Moves the keyboard to the next part of the window: the activity bar, a side or bottom area, the centre, a palette, the flyout, the status bar.")
                .when("!modalOpen")
                .key("F6"),
            |call| crate::workbench::go_to_region(call.app, call.origin, false),
        )?
        .command(
            CommandSpec::new(crate::workbench::CMD_PREVIOUS_REGION, "Go to the previous region", "View")
                .description("Moves the keyboard to the previous part of the window.")
                .when("!modalOpen")
                .key("Shift+F6"),
            |call| crate::workbench::go_to_region(call.app, call.origin, true),
        )?
        // Ctrl+Page Down and Up, as VS Code and browsers have them.
        .command(
            CommandSpec::new(crate::workbench::CMD_NEXT_TAB, "Go to the next tab", "View")
                .description("Shows and focuses the next tab of the focused panel's group.")
                .when("!modalOpen")
                .key("Ctrl+PageDown"),
            |call| crate::workbench::go_to_tab(call.app, false),
        )?
        .command(
            CommandSpec::new(crate::workbench::CMD_PREVIOUS_TAB, "Go to the previous tab", "View")
                .description("Shows and focuses the previous tab of the focused panel's group.")
                .when("!modalOpen")
                .key("Ctrl+PageUp"),
            |call| crate::workbench::go_to_tab(call.app, true),
        )?
        // The row, column or grid around the focused panel's group, laid
        // out again (`workbench.arrange`); `panel` names another group.
        .command(
            CommandSpec::new(crate::workbench::CMD_ARRANGE_GRID, "Arrange as grid", "View")
                .description("Lays out the focused panel's group and the groups beside it in rows and columns.")
                .when("!modalOpen")
                .args(json!({ "panel": "app.inspector", "columns": 2 })),
            |call| crate::workbench::arrange_command(call.app, call.args, "grid"),
        )?
        .command(
            CommandSpec::new(crate::workbench::CMD_ARRANGE_ROW, "Arrange as row", "View")
                .description("Lays out the focused panel's group and the groups beside it side by side.")
                .when("!modalOpen")
                .args(json!({ "panel": "app.inspector" })),
            |call| crate::workbench::arrange_command(call.app, call.args, "row"),
        )?
        .command(
            CommandSpec::new(crate::workbench::CMD_ARRANGE_COLUMN, "Arrange as column", "View")
                .description("Lays out the focused panel's group and the groups beside it one above the other.")
                .when("!modalOpen")
                .args(json!({ "panel": "app.inspector" })),
            |call| crate::workbench::arrange_command(call.app, call.args, "column"),
        )?
        .command(
            CommandSpec::new(crate::workbench::CMD_MOVE_TO_WINDOW, "Move to window", "View")
                .description("Moves the focused panel, or `panel`, into the detached window holding `window`, as a tab.")
                .when("!modalOpen")
                .args(json!({ "panel": "app.outline", "window": "app.inspector" })),
            |call| crate::workbench::move_to_window_command(call.app, call.args),
        )?;
        crate::palettes::declare(&mut ctx)?;
        crate::workbench::panel_menu::declare(&mut ctx)?;
        for (i, (menu, label)) in [
            (MENU_FILE, "File"),
            (MENU_EDIT, "Edit"),
            (MENU_VIEW, "View"),
            (MENU_HELP, "Help"),
        ]
        .into_iter()
        .enumerate()
        {
            ctx.submenu(MENU_MAIN, &format!("{i}"), 0, menu, label)?;
        }
        ctx.service(
            &THEME,
            ThemeService {
                spec: Mutex::new(theme),
                themes,
                kits,
                store: handle.store(),
                dark: Mutex::new(BTreeMap::new()),
                ctx: Mutex::new(handle.egui()),
            },
        )?;
        ctx.setting(
            SETTING_THEME_PREFERENCE,
            egui_pop_model::values::Descriptor::choice(
                "Light or dark",
                &["system", "light", "dark"],
                "system",
            )
            .description(
                "Which variant of a theme with a light and a dark one is shown: the system's, or always the light or the dark one. A theme without a counterpart keeps its own.",
            ),
        )?;
        ctx.setting(
            SETTING_ACCENT_COLOR,
            egui_pop_model::values::Descriptor::text("Accent colour", "").description(
                "A colour (#rrggbb) the accent is generated from, light and dark: twelve steps whose text and contrast read in the theme. Empty keeps the theme's own accent.",
            ),
        )?;
        ctx.command(
            CommandSpec::new(CMD_THEME_TOGGLE, "Toggle light and dark theme", "View")
                .icon("theme")
                .description("Shows the other variant of the theme, light or dark, when it has one.")
                .when("themePaired")
                .menu(MENU_VIEW, "6_theme", 9),
            |call| {
                let mode = call.app.theme().toggle(&call.app.egui())?;
                Ok(json!({ "theme": call.app.theme().shown(&call.app.egui()), "dark": mode == egui::Theme::Dark }))
            },
        )?;
        let mut focus = egui_pop_model::values::Descriptor::choice(
            "Keyboard focus",
            &Preference::CHOICES,
            Preference::System.as_str(),
        );
        focus.description = format!(
            "Whether moving the mouse over a panel or a field gives it the keyboard \
             (hover), or only a click does (click). {}.",
            modes.system_said()
        );
        ctx.setting(SETTING_FOCUS, focus)?;
        crate::zoom::register(&mut ctx)?;
        crate::text::register(&mut ctx, handle.system_text_scale())?;
        crate::scroll_bars::register(&mut ctx)?;
        crate::toasts::register(&mut ctx, handle.0.toast_corner.get())?;
        crate::sliders::register(&mut ctx)?;
        crate::pointer::register(
            &mut ctx,
            pointer_profile,
            handle.system_wheel_lines(),
            dock_drag,
        )?;
        ctx.setting(
            crate::workbench::SETTING_PANEL_ALIGNMENT,
            egui_pop_model::values::Descriptor::choice(
                "Panel alignment",
                &crate::workbench::PanelAlignment::CHOICES,
                panel_alignment.as_str(),
            )
            .description(
                "How the bottom panel lines up with the side bars: the whole width (justify), between them (center), under the start one (start) or under the end one (end).",
            ),
        )?;
        crate::workbench::register_group_settings(&mut ctx, handle.0.group_handles.get())?;
        ctx.setting(
            crate::menus::SETTING_ICONS,
            egui_pop_model::values::Descriptor::choice(
                "Menu icons",
                &crate::menus::MenuIcons::CHOICES,
                crate::menus::MenuIcons::default().as_str(),
            )
            .description(
                "Whether menus show the commands' icons in a column on their left (on), none (off), or follow the desktop (platform: off on GNOME, as KDE Plasma says, on elsewhere).",
            ),
        )?;
        crate::layout_controls::declare(&mut ctx)?;
        crate::bus::declare(&mut ctx)?;
        ctx.service(&FOCUS_MODE, modes)?;
        ctx.step(
            crate::steps::StepSpec::new(
                STEP_DEBUG_CALL,
                "A debug collector's action is called (`collector`, `action`, `args`), by an agent or the user (`origin`).",
            )
            .args(json!({ "collector": "store", "action": "get", "args": { "path": "settings/x" }, "origin": "agent:debug-bridge" })),
        )?;
        ctx.step(
            crate::steps::StepSpec::new(
                STEP_EXIT,
                "The application closes; the default saves the settings, keymap and layout.",
            )
            .args(json!({})),
        )?;
        ctx.step(
            crate::steps::StepSpec::new(
                STEP_LAYOUT_LOAD,
                "The workbench's layout is loaded from a document (`document`, as the host names it).",
            )
            .args(json!({ "document": crate::host::LAYOUT_DOCUMENT })),
        )?
        .step(
            crate::steps::StepSpec::new(
                STEP_LAYOUT_SAVE,
                "The workbench's layout is saved to a document (`document`, as the host names it).",
            )
            .args(json!({ "document": crate::host::LAYOUT_DOCUMENT })),
        )?;
        ctx.step(
            crate::steps::StepSpec::new(
                STEP_REBIND,
                "The user gives a command new keys (`command`, `keys`; null: no key).",
            )
            .args(json!({ "command": "app.quit", "keys": "Ctrl+Q" })),
        )?
        .step(
            crate::steps::StepSpec::new(
                STEP_LOAD_KEYMAP,
                "A keymap document is loaded into the user's or the workspace's layer.",
            )
            .args(json!({ "layer": "user", "bindings": 3 })),
        )?;
        ctx.step(
            StepSpec::new(
                STEP_UNDO,
                "Undoes the last change in the history focus picks: the history owner's undo by default.",
            )
            .args(json!({ "label": "exposure change", "origin": "user", "scope": "app" })),
        )?;
        ctx.step(
            StepSpec::new(
                STEP_REDO,
                "Redoes the last undone change: the history owner's redo by default.",
            )
            .args(json!({ "label": "exposure change", "origin": "user", "scope": "app" })),
        )?;
        ctx.step(
            StepSpec::new(
                crate::history::STEP_TARGET,
                "Picks the history Ctrl+Z and Ctrl+Shift+Z go to (`scope`, `redo`, `rule`: focus, last_focused, none (focus routing, no view focused yet: `scope` null) or newest); a before-hook names another scope, or null for none. Run quietly whenever the target is read.",
            )
            .args(json!({ "scope": "app", "redo": false, "rule": "newest" })),
        )?;
        ctx.step(
            StepSpec::new(
                crate::history::STEP_JUMP,
                "Brings a history to one of its steps (`to`, 0: the start) by undos or redos, all or nothing.",
            )
            .args(json!({ "scope": "app", "to": 3, "origin": "user" })),
        )?;
        ctx.step(
            StepSpec::new(
                crate::history::STEP_RESTORE,
                "Brings a history back to one of its snapshots (`snapshot`), as a new step.",
            )
            .args(json!({ "scope": "app", "snapshot": 1, "origin": "user" })),
        )?;
        ctx.step(
            StepSpec::new(
                crate::history::STEP_UNDO_STEP,
                "Undoes one step of a history (`step`) out of order, when its owner allows it.",
            )
            .args(json!({ "scope": "app", "step": 3, "origin": "user" })),
        )?;
        ctx.on(crate::hooks::On::Pass, |app, _| crate::history::pass(app));
        ctx.command(
            CommandSpec::new(CMD_UNDO, "Undo", "Edit")
                .icon("undo")
                .description("Undo the last change.")
                .key_with("Ctrl+Z", BindOptions::global().through_modal())
                .when("!textInputFocus && (canUndo || undoNeedsView)")
                .menu(MENU_EDIT, "0_undo", 0),
            |call| outcome_result(call.app.undo(call.origin)),
        )?;
        ctx.command(
            CommandSpec::new(CMD_REDO, "Redo", "Edit")
                .icon("redo")
                .description("Redo the last undone change.")
                .key_with("Ctrl+Shift+Z", BindOptions::global().through_modal())
                .key_with("Ctrl+Y", BindOptions::global().through_modal())
                .when("!textInputFocus && (canRedo || redoNeedsView)")
                .menu(MENU_EDIT, "0_undo", 1),
            |call| outcome_result(call.app.redo(call.origin)),
        )?;
        ctx.command(
            CommandSpec::new(CMD_QUIT, "Quit", "File")
                .description("Close the application.")
                .key("Ctrl+Q")
                .menu(MENU_FILE, "9_quit", 0)
                .no_agent(),
            |call| {
                call.app.quit();
                Ok(Json::Null)
            },
        )?;
        let store = self.handle.store();
        egui_pop_model::values::register_with(&mut self.reg.commands, &owner, store, |h| {
            let f: CommandFn = Rc::new(move |call: &Call<'_>| h(call.args, call.origin));
            Some(f)
        })
        .ok();
        Ok(())
    }

    /// The api's collectors: commands, keys, zones, plugins, services,
    /// diagnostics, the store.
    fn install_collectors(&mut self) {
        let h = &self.handle;
        let up = |w: &Weak<Shared>| {
            w.upgrade()
                .map(AppHandle)
                .ok_or_else(|| "the application is gone".to_string())
        };
        let mut b = h.0.bridge.borrow_mut();
        let (w1, w2, w3, w4) = (h.weak(), h.weak(), h.weak(), h.weak());
        b.register(
            FnCollector::new("commands", "Every command: id, title, keys, where it applies, its icon and \"on\" icon by name (with the names that do not resolve), owner; the last runs.")
                .snapshot(move |_| {
                    let Ok(app) = up(&w1) else { return Json::Null };
                    let cx = app.when_context();
                    let palette = app.palette();
                    json!({
                        "commands": app.commands().iter().map(|(s, owner)| json!({
                            "id": s.id,
                            "title": s.title,
                            "category": s.category,
                            "description": s.description,
                            "when": s.when,
                            "keys": palette.iter().find(|e| e.command == s.id).map(|e| e.keys.clone()).unwrap_or_default(),
                            "agent": s.agent,
                            "read_only": s.read_only,
                            "destructive": s.destructive,
                            "destructive_if": s.destructive_if,
                            "private": s.private,
                            "args": s.args,
                            "running": app.running(&s.id),
                            "owner": owner,
                            "icon": s.icon,
                            "icon_on": s.icon_on,
                            "unknown_icons": unknown_icons(s),
                            "icon_set_by": app.icon_set_by(&s.id),
                        })).collect::<Vec<_>>(),
                        "context": cx.iter().map(|(k, v, d)| json!({"key": k, "value": v, "depth": d})).collect::<Vec<_>>(),
                        // Each run says whether its command is private
                        // (one no longer declared counts as private), so
                        // a reader is given it redacted
                        // (`host::redact_private`).
                        "history": app.history().iter().map(|r| {
                            let mut run = json!(r);
                            if app.command(&r.id).is_none_or(|s| s.private) {
                                run["private"] = Json::Bool(true);
                            }
                            run
                        }).collect::<Vec<_>>(),
                    })
                })
                .action_as("run", "Runs a command (`id`, `args`) as its caller: anyone but the user only a command offered to agents.", true, move |_, args, origin| {
                    let app = up(&w2)?;
                    let id = args.get("id").and_then(Json::as_str).ok_or("`id` is missing")?;
                    let id = CommandId::new(id).map_err(|e| e.to_string())?;
                    let known = app.commands().iter().find(|(s, _)| s.id == id).map(|(s, _)| s.agent);
                    match known {
                        None => return Err(format!("`{id}` is not offered to agents")),
                        Some(false) if *origin != Origin::User => {
                            return Err(format!("`{id}` is not offered to agents"));
                        }
                        Some(_) => {}
                    }
                    let run_args = args.get("args").cloned().unwrap_or(Json::Null);
                    // Arguments its schema refuses are refused now, on
                    // the journal as the run itself would be, rather than
                    // queued to fail later.
                    if let Some(msg) = app.command_args_refusal(&id, &run_args) {
                        app.publish(
                            &source_of(origin),
                            None,
                            "command.refused",
                            json!({
                                "command": id,
                                "origin": source_of(origin),
                                "reason": msg,
                                "by": crate::bus::ARGS_VALIDATOR,
                                "failed": false,
                            }),
                        );
                        return Err(msg);
                    }
                    app.run_as(id, run_args, origin.clone());
                    Ok(json!({ "queued": true }))
                })
                // The command's own `agent` flag is checked.
                .agent(true)
                // Running a read-only command changes nothing.
                .mutates_when(move |args| {
                    let Ok(app) = up(&w3) else { return true };
                    let Some(id) = args.get("id").and_then(Json::as_str) else { return true };
                    !app.commands().iter().any(|(s, _)| s.id.as_str() == id && s.read_only)
                })
                // Destructive when its command is, whole or by these
                // arguments (`CommandSpec::destructive_if`): an agent's run waits
                // for the user's confirmation. A command kept from agents
                // is refused to them without asking.
                .destructive_when(move |args| {
                    let Ok(app) = up(&w4) else { return false };
                    let Some(id) = args.get("id").and_then(Json::as_str) else { return false };
                    // A run its schema refuses is refused at once, not
                    // asked about.
                    let run_args = args.get("args").cloned().unwrap_or(Json::Null);
                    app.commands().iter().any(|(s, _)| {
                        s.id.as_str() == id
                            && s.is_destructive(&run_args)
                            && s.agent
                            && crate::bus::args_refusal(s, &run_args).is_none()
                    })
                })
                .args(json!({ "id": "app.palette", "args": null })),
        )
        .expect("distinct names");
        let (w1, w2) = (h.weak(), h.weak());
        b.register(
            FnCollector::new(
                "icons",
                "The icon vocabulary (egui-pop's names, the Phosphor set's `phosphor:<name>` when built in, the registered ones with their owner and paint), every icon a command, panel or frame declares and whether it resolves, the unknown names with who asked for them, and the icons drawn by name in the last pass (tree rows, inputs, crumbs).",
            )
            .snapshot(move |ctx| {
                use egui_pop_core::icon::registry;
                let Ok(app) = up(&w1) else { return Json::Null };
                let declared = declared_icons(&app);
                let mut unknown: Vec<Json> = registry::unknown()
                    .into_iter()
                    .map(|u| json!(u))
                    .collect();
                for d in declared.iter().filter(|d| !d.resolves) {
                    unknown.push(json!({
                        "name": d.name,
                        "surfaces": [format!("{} {}", d.surface, d.subject)],
                        "owner": d.owner,
                        "hint": registry::hint(&d.name),
                    }));
                }
                json!({
                    "builtin": registry::builtin_names().collect::<Vec<_>>(),
                    "phosphor": {
                        "available": registry::phosphor_available(),
                        "prefix": registry::PHOSPHOR_PREFIX,
                        "count": registry::phosphor_names().len(),
                    },
                    "registered": egui_pop_core::icon_set::registered().iter().map(|r| json!({
                        "name": r.name,
                        "owner": r.owner,
                        "paint": match r.paint {
                            egui_pop_core::icon_set::Paint::Mono => "single-colour",
                            egui_pop_core::icon_set::Paint::Colour => "full-colour",
                        },
                    })).collect::<Vec<_>>(),
                    "declared": declared,
                    "unknown": unknown,
                    "drawn": registry::drawn(ctx),
                })
            })
            .action(
                "search",
                "The names of the vocabulary containing `query` (at most `limit`, 50 by default), Phosphor's included.",
                false,
                move |_, args| {
                    let _ = up(&w2)?;
                    let query = args.get("query").and_then(Json::as_str).ok_or("`query` is missing")?;
                    let limit = args.get("limit").and_then(Json::as_u64).unwrap_or(50) as usize;
                    Ok(json!(egui_pop_core::icon::registry::search(query, limit)))
                },
            )
            .args(json!({ "query": "grid", "limit": 20 })),
        )
        .expect("distinct names");
        let (w1, w2) = (h.weak(), h.weak());
        b.register(
            FnCollector::new(
                "journal",
                "The host's event journal (sequence, source, cause, name, data): the last 64, or since a sequence number.",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w1) else { return Json::Null };
                let last = app.last_event();
                json!({ "last": last, "events": app.events_since(last.saturating_sub(64)) })
            })
            .action("since", "The events after `seq`.", false, move |_, args| {
                let app = up(&w2)?;
                let seq = args.get("seq").and_then(Json::as_u64).unwrap_or(0);
                Ok(json!(app.events_since(seq)))
            })
            .args(json!({ "seq": 0 })),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                BRIDGE,
                "The bridge itself, for agents: every capability as one list (`describe`), and a wait on the journal or for the application to settle (`wait`).",
            )
            .action(
                "describe",
                "Every capability: the collectors' actions and the commands, with their JSON Schemas when given (`AppHandle::debug_capabilities`).",
                false,
                |_, _| Err("answered by the application (`AppHandle::debug_capabilities`)".into()),
            )
            .agent(true)
            .args(Json::Null)
            .result_schema(json!({
                "type": "object",
                "required": ["protocol", "capabilities"],
                "properties": {
                    "protocol": { "type": "integer" },
                    "capabilities": { "type": "array", "items": { "type": "object" } }
                }
            }))
            .action(
                "wait",
                "Whether a journal event after `since` matches (`event`, `cause`), the application is settled (`settled: true`), or the first of several (`any`); in-process it answers at once, a transport holds it until met or `deadline_ms`.",
                false,
                move |_, args| up(&w)?.wait_answer(args),
            )
            .agent(true)
            .args(json!({ "event": "command.done", "since": 0 }))
            .schema(crate::wait::args_schema())
            .result_schema(crate::wait::result_schema()),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "keys",
                "The keymap's last resolutions, each binding considered and why it won or lost; `dormant` lists the bindings whose command went with a disconnected plugin.",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                json!({ "pending": app.pending_keys(), "traces": app.key_traces(), "dormant": app.dormant_keys() })
            }),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "zones",
                "Every zone and its resolved blocks: owner, weight, what replaced or wrapped them.",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                json!(app.zones())
            }),
        )
        .expect("distinct names");
        let (w1, w2) = (h.weak(), h.weak());
        b.register(
            FnCollector::new("plugins", "The plugins in connection order, connected or why not; the services.")
                .snapshot(move |_| {
                    let Ok(app) = up(&w1) else { return Json::Null };
                    json!({
                        "plugins": app.plugins(),
                        "services": app.services().iter().map(|(i, o, t)| json!({"id": i, "owner": o, "type": t})).collect::<Vec<_>>(),
                    })
                })
                .action("set_enabled", "Connects or disconnects a plugin (`id`, `enabled`), before the next frame.", true, move |_, args| {
                    let app = up(&w2)?;
                    let id = args.get("id").and_then(Json::as_str).ok_or("`id` is missing")?;
                    let id = PluginId::new(id).map_err(|e| e.to_string())?;
                    if !app.plugins().iter().any(|p| p.id == id) {
                        return Err(format!("no plugin `{id}`"));
                    }
                    let enabled = args.get("enabled").and_then(Json::as_bool).ok_or("`enabled` is missing")?;
                    app.set_plugin_enabled(id, enabled);
                    Ok(json!({ "queued": true }))
                })
                .args(json!({ "id": "plugin.id", "enabled": false })),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "diagnostics",
                "What registration ignored or changed, and what happens instead.",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                json!(app.diagnostics())
            }),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "steps",
                "Every declared step with its hooks (before, replace, after), and the last runs: who redirected, vetoed, ran and followed.",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                json!({ "steps": app.steps(), "runs": app.step_traces() })
            }),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "bus",
                "The bus (ADR 0029): every point on it, egui-pop's and the application's (`by`), with its kind, deadline and budget, whether it is journaled or relayable, and its listeners in the order they run (owner, after, before, priority, deadline, threaded, local, missing targets, runs, failures), the ordering constraints naming a listener not there, the order as text, the window registry (`windows.list`), and the window invariants broken now and said. The capabilities the bus offers (`capabilities`: defer, timings, journal, relay) and, with a journal, its last number (`journal_seq`). When the bus offers timings: each point's passes (`timing`: count, p50, p95, max in µs, passes over budget) and each listener's runs, and `slowest`: every listener timed, the slowest first by p95.",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                let kernel = app.bus();
                let infos = kernel.points();
                let ids: Vec<&str> = infos.iter().map(|p| p.id).collect();
                let timings: Vec<crate::bus::bus_contract_timings::PointTimings> =
                    kernel.timings().map(|t| t.points()).unwrap_or_default();
                let points: Vec<Json> = infos
                    .iter()
                    .map(|p| {
                        let timed = timings.iter().find(|t| t.point == p.id);
                        let listeners: Vec<Json> = p
                            .listeners
                            .iter()
                            .map(|l| {
                                let timing = timed
                                    .and_then(|t| t.listeners.iter().find(|x| x.id == l.id))
                                    .map(|x| crate::bus::budget::stats(&x.stats));
                                json!({
                                    "id": l.id,
                                    "owner": l.owner,
                                    "after": l.after,
                                    "before": l.before,
                                    "priority": l.priority,
                                    "deadline_ms": l.deadline.as_millis(),
                                    "threaded": l.threaded,
                                    "local": l.local,
                                    "missing": l.missing,
                                    "runs": l.runs,
                                    "failures": l.failures,
                                    "last_failure": l.last_failure,
                                    "timing": timing,
                                })
                            })
                            .collect();
                        let by = if crate::bus::CONTRACT.iter().any(|d| d.id == p.id) {
                            "egui_pop"
                        } else {
                            "application"
                        };
                        let timing = timed.map(|t| {
                            let mut j = crate::bus::budget::stats(&t.passes);
                            j["over_budget"] = json!(t.over_budget);
                            j
                        });
                        json!({
                            "point": p.id,
                            "kind": p.kind.as_str(),
                            "by": by,
                            "declared": p.declared,
                            "description": p.description,
                            "deadline_ms": p.deadline.as_millis(),
                            "budget_us": p.budget.map(crate::bus::budget::us),
                            "journaled": crate::bus::bus_contract_journal::is_journaled(&p.facets),
                            "relayable": crate::bus::bus_contract_crossing::codec(&p.facets).is_some(),
                            "timing": timing,
                            "listeners": listeners,
                        })
                    })
                    .collect();
                let offers = |c| crate::bus::bus_contract::offers(&*kernel, c);
                json!({
                    "capabilities": {
                        "defer": offers(&crate::bus::bus_contract_defer::CONTRACT),
                        "timings": offers(&crate::bus::bus_contract_timings::CONTRACT),
                        "journal": offers(&crate::bus::bus_contract_journal::CONTRACT),
                        "relay": offers(&crate::bus::bus_contract_crossing::CONTRACT),
                    },
                    "journal_seq": kernel.journal().map(|j| j.last_seq()),
                    "points": points,
                    "slowest": crate::bus::budget::slowest(&timings),
                    "missing_targets": crate::bus::missing_targets(&*kernel, &ids),
                    "order": app.bus_order_of(&ids),
                    "windows": app.windows_list(),
                    "invariants": { "broken_now": app.invariants_broken_now(), "said": app.broken_invariants() },
                })
            }),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "lists",
                "The menus' list providers (name, owner) and the entries each gave when its menu last opened.",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                app.lists()
            }),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "menu_bar",
                "Each menu drawn as a bar (the shell's `app.main`): the menus in the bar, those moved into its \"…\" menu, whether it collapsed into one entry, and each menu's access key.",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                json!(crate::menus::bar_layouts(&app))
            }),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "toolbars",
                "Each toolbar drawn last (`toolbars::Toolbar`), by menu id: its orientation and labels, every tool in order (a command with its arguments, a submenu or a separator; its title, icon name, key, whether it is enabled and why not, checked, busy) and which went into its \"More tools\" menu.",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                json!(crate::toolbars::layouts(&app))
            }),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "text_scale",
                "The text size: the factor in use, the setting's default (the system's step), whether the user chose it, and the system's text scaling (factor, step, where it was read).",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                crate::text::describe(&app)
            }),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "history",
                "The histories (ADR 0014): each scope, whether it is active, where Edit > Undo and Redo go and what they would do (the runs are in the `steps` collector).",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                crate::history::snapshot(&app)
            }),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "overlay_rects",
                "Every overlay on screen with where it was drawn last (points): dialogs, modals, popovers, menus, the toasts, egui's popups.",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                json!(
                    app.overlay_rects()
                        .iter()
                        .map(|o| json!({
                            "kind": o.kind,
                            "id": o.id,
                            "rect": [o.rect.min.x, o.rect.min.y, o.rect.max.x, o.rect.max.y],
                        }))
                        .collect::<Vec<_>>()
                )
            }),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "windows",
                "The application's windows (`main`, or a detached panel's id): the active one (where dialogs, the palette and menus open, and toasts show), each window's open overlays (bottom first) and whether a modal blocks the others, and the windows the palette and the popup menu are shown in.",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                app.describe_windows()
            }),
        )
        .expect("distinct names");
        let w = h.weak();
        b.register(
            FnCollector::new(
                "workbench",
                "The workbench: the layout (areas, folded, closed and detached panels, flyout widths), where each area was drawn (points), the focused panel, the side areas' strip icons (`strips`: each panel's title, icon, key, whether it shows, and its indicator with `marked` when the icon shows it), the flyout open (its panel and rect), the tab being dragged and the drop hint (its rect, name, refusal, zone and index among the tabs it joins).",
            )
            .snapshot(move |_| {
                let Ok(app) = up(&w) else { return Json::Null };
                let layout = app.layout();
                let strips = crate::workbench::strip(&app);
                let wb = app.workbench_mut();
                json!({
                    "layout": layout,
                    "strips": strips,
                    "flyout": wb.flyout.as_ref().map(|p| json!({
                        "panel": p,
                        "rect": wb.flyout_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    })),
                    "rects": wb.rects.iter().map(|(a, r)| (
                        crate::workbench::area_name(*a),
                        [r.min.x, r.min.y, r.max.x, r.max.y],
                    )).collect::<BTreeMap<_, _>>(),
                    "focused": wb.focused,
                    "zen": wb.zen,
                    "dragging": wb.dragging.as_ref().map(|(d, a, _)| json!({
                        "panel": d.lead(),
                        "group": d.is_group().then(|| d.panels()),
                        "from": crate::workbench::area_name(*a),
                    })),
                    "window_outlines": wb.window_outlines(),
                    "window_drop": wb.window_drop.as_ref().map(|d| json!({
                        "panel": d.panel,
                        "window": d.window,
                        "zone": format!("{:?}", d.zone).to_lowercase(),
                        "refusal": d.refusal,
                    })),
                    "drop_hint": wb.hint.as_ref().map(|h| json!({
                        "name": h.name(),
                        "panel": h.panel,
                        "area": h.area,
                        "rect": [h.rect.min.x, h.rect.min.y, h.rect.max.x, h.rect.max.y],
                        "refusal": h.refusal,
                        "zone": format!("{:?}", h.zone).to_lowercase(),
                        "index": h.index,
                        "armed": h.armed,
                        "preview": h.preview.as_ref().map(|p| json!({
                            "area": p.area,
                            "index": p.index,
                            "rect": [p.rect.min.x, p.rect.min.y, p.rect.max.x, p.rect.max.y],
                        })),
                    })),
                })
            }),
        )
        .expect("distinct names");
        b.register(egui_pop_core::debug::store_collector(h.store()))
            .expect("distinct names");
        b.register(crate::mounts::collector(h.downgrade()))
            .expect("distinct names");
    }

    /// Calls the debug bridge as the agent (`AppHandle::debug_call`);
    /// `commands.run` runs at once and its result is in the feedback.
    pub fn debug_call(&mut self, collector: &str, action: &str, args: &Json) -> Feedback {
        self.debug_call_as(collector, action, args, egui_pop_core::debug::agent())
    }

    /// Calls the debug bridge for `origin` (`AppHandle::debug_call_as`);
    /// `commands.run` runs at once and its result is in the feedback.
    pub fn debug_call_as(
        &mut self,
        collector: &str,
        action: &str,
        args: &Json,
        origin: Origin,
    ) -> Feedback {
        let feedback = self
            .handle
            .debug_call_as(collector, action, args, origin.clone());
        if collector == "commands"
            && action == "run"
            && feedback.ok
            && feedback.data == json!({ "queued": true })
        {
            let queued = self.handle.0.requests.borrow_mut().pop();
            let id = args
                .get("id")
                .and_then(Json::as_str)
                .and_then(|i| CommandId::new(i).ok());
            if let Some(id) = id {
                let a = args.get("args").cloned().unwrap_or(Json::Null);
                let reply = match queued {
                    Some(Request::RunIn { context, .. }) => self.run_in(&id, a, origin, &context),
                    _ => self.run(&id, a, origin),
                };
                let Some(result) = reply.now() else {
                    return Feedback {
                        message: format!("`{id}` is running; its result goes to the journal"),
                        data: json!({ "pending": true }),
                        ..feedback
                    };
                };
                return Feedback {
                    ok: result.is_ok(),
                    message: match &result {
                        Ok(_) => format!("`{id}` ran; the application may have changed"),
                        Err(e) => format!("`{id}` failed: {e}"),
                    },
                    data: result.unwrap_or(Json::Null),
                    ..feedback
                };
            }
        }
        if feedback.ok && feedback.mutates {
            self.process_requests();
        }
        feedback
    }

    fn connected_ids(&self) -> Vec<PluginId> {
        self.plugins
            .iter()
            .filter(|p| p.connected)
            .map(|p| p.id.clone())
            .collect()
    }

    /// Connects one plugin (its requirements must be connected). A
    /// failure removes what it registered.
    fn connect_slot(&mut self, i: usize) -> Result<(), PluginError> {
        let connected = self.connected_ids();
        let slot = &self.plugins[i];
        if let Some(missing) = slot
            .plugin
            .requires()
            .into_iter()
            .find(|r| !connected.contains(r))
        {
            let reason = format!("its requirement `{missing}` is not connected");
            self.handle.0.diagnostics.borrow_mut().warn(
                "plugin-skipped",
                Some(&slot.owner),
                slot.id.as_str(),
                format!("{reason}: it is not connected"),
            );
            self.plugins[i].reason = Some(reason);
            self.update_plugin_infos();
            return Ok(());
        }
        let handle = self.handle.clone();
        let owner = slot.owner.clone();
        let id = slot.id.clone();
        let mut ctx = Ctx {
            owner: owner.clone(),
            plugin: id.clone(),
            rank: i + 1,
            reg: &mut self.reg,
            app: &handle,
            connected: &connected,
        };
        let slot = &mut self.plugins[i];
        // What it writes while connecting is written as the plugin.
        let _scope = egui_pop_model::values::enter_scope(&owner);
        if !slot.plugin.enabled(&ctx) {
            slot.reason = Some("it is disabled".into());
            self.update_plugin_infos();
            return Ok(());
        }
        match slot.plugin.connect(&mut ctx) {
            Ok(()) => {
                slot.connected = true;
                slot.reason = None;
                self.handle
                    .0
                    .gone_commands
                    .borrow_mut()
                    .retain(|_, p| *p != id);
                self.handle.zones_mut().set_rank(&owner, i + 1);
                self.dirty = true;
                self.update_plugin_infos();
                if self.started {
                    // Its listeners take back what it had left (ADR 0029).
                    self.handle.plugin_connected(crate::bus::PluginChange::new(
                        id.as_str(),
                        owner.as_str(),
                        "connected",
                    ));
                    self.emit(&Lifecycle::Connected(id));
                }
                Ok(())
            }
            Err(e) => {
                let removed = self.remove_owner(&owner);
                self.said_gone(&id, &owner, "failed connect", removed);
                let slot = &mut self.plugins[i];
                slot.reason = Some(format!("it failed to connect: {e}"));
                self.handle.0.diagnostics.borrow_mut().error(
                    "connect-failed",
                    Some(&owner),
                    id.as_str(),
                    format!("{e}: what it registered is removed"),
                );
                self.update_plugin_infos();
                Err(e)
            }
        }
    }

    fn remove_owner(&mut self, owner: &OwnerId) -> Removed {
        let commands = self.reg.remove_owner(owner);
        let h = &self.handle.0;
        h.zones.borrow_mut().remove_owner(owner);
        let panels = {
            let mut panels = h.panels.borrow_mut();
            let n = panels.len();
            panels.retain(|_, p| p.owner != *owner);
            n - panels.len()
        };
        h.stories.borrow_mut().remove_owner(owner);
        h.steps.borrow_mut().remove_owner(owner);
        h.step_hooks.borrow_mut().remove_owner(owner);
        h.lists.borrow_mut().remove_owner(owner);
        h.list_traces.borrow_mut().retain(|_, t| t.owner != *owner);
        h.indicators.borrow_mut().remove_owner(owner);
        h.workbench.borrow_mut().templates.retain(|t| t.0 != *owner);
        h.services.borrow_mut().remove_owner(owner);
        // Its listeners on the bus go with it (ADR 0029).
        h.bus.kernel.forget(owner.as_str());
        let mounts = crate::mounts::remove_owner(&self.handle, owner);
        let undo = lock(&h.store).remove_owner_report(owner).dropped;
        crate::history::remove_owner(&self.handle, owner);
        h.diagnostics.borrow_mut().remove_owner(owner);
        egui_pop_core::icon_set::unregister_owner(owner.as_str());
        h.collectors.borrow_mut().retain(|(o, name)| {
            if o == owner {
                h.bridge.borrow_mut().unregister(name);
            }
            o != owner
        });
        self.dirty = true;
        Removed {
            commands,
            panels,
            mounts,
            undo,
        }
    }

    /// Says that a plugin went (ADR 0028): a `plugin.disconnected` event
    /// on the journal, with why and what went by kind, and an info line.
    /// Its commands are kept as gone, so a run of one is refused naming
    /// it.
    fn said_gone(&mut self, plugin: &PluginId, owner: &OwnerId, reason: &str, removed: Removed) {
        let steps: usize = removed.undo.iter().map(|d| d.steps).sum();
        let mixed: usize = removed.undo.iter().map(|d| d.mixed).sum();
        // The bus is asked first: its listeners close or mark what the
        // plugin leaves (its jobs), each counting what it did, before the
        // event that counts them (ADR 0029).
        let did = self.handle.plugin_disconnected(
            crate::bus::PluginChange::new(plugin.as_str(), owner.as_str(), reason).commands(
                removed
                    .commands
                    .iter()
                    .map(|c| c.as_str().to_string())
                    .collect(),
            ),
        );
        let count = |key: &str| did.get(key).and_then(Json::as_u64).unwrap_or(0);
        let (jobs_cancelled, jobs_orphaned) = (count("jobs_cancelled"), count("jobs_orphaned"));
        log::info!(
            target: "egui_pop",
            "plugin `{plugin}` disconnected ({reason}): {} command(s), {} panel(s), {} component(s), {} host(s), {} mount(s), {steps} undo step(s) ({mixed} mixed) removed; {jobs_cancelled} job(s) to cancel, {jobs_orphaned} orphaned",
            removed.commands.len(),
            removed.panels,
            removed.mounts.components,
            removed.mounts.hosts,
            removed.mounts.mounts,
        );
        let undo: Vec<Json> = removed
            .undo
            .iter()
            .map(|d| json!({ "history": d.history, "steps": d.steps, "mixed": d.mixed }))
            .collect();
        let mut counted = json!({
            "commands": removed.commands.len(),
            "panels": removed.panels,
            "components": removed.mounts.components,
            "hosts": removed.mounts.hosts,
            "mounts": removed.mounts.mounts,
            "undo_steps": steps,
            "mixed_undo_steps": mixed,
            // Said without the jobs plugin too: the event keeps its shape.
            "jobs_cancelled": jobs_cancelled,
            "jobs_orphaned": jobs_orphaned,
        });
        for (key, value) in did {
            counted[key] = value;
        }
        self.handle.publish(
            "egui_pop",
            None,
            "plugin.disconnected",
            json!({
                "plugin": plugin,
                "owner": owner,
                "reason": reason,
                "removed": counted,
                "undo": undo,
            }),
        );
        // What it left open is closed, saying why (ADR 0028): its
        // dialogs are cancelled; its commands are kept as gone, so a run
        // of one is refused naming it and a toast's action greyed.
        crate::dialogs::owner_gone(&self.handle, plugin, owner, &removed.commands);
        let mut gone = self.handle.0.gone_commands.borrow_mut();
        for c in removed.commands {
            gone.insert(c, plugin.clone());
        }
    }

    fn update_plugin_infos(&self) {
        *self.handle.0.plugins.borrow_mut() = self
            .plugins
            .iter()
            .map(|s| PluginInfo {
                id: s.id.clone(),
                title: s.plugin.title(),
                requires: s.plugin.requires(),
                priority: s.plugin.priority(),
                connected: s.connected,
                reason: s.reason.clone(),
            })
            .collect();
    }

    /// Disconnects a plugin and those requiring it (dependents first);
    /// everything they registered is removed. Returns the plugins
    /// disconnected. Each leaves a `plugin.disconnected` event on the
    /// journal (ADR 0028).
    pub fn disconnect(&mut self, plugin: &PluginId) -> Vec<PluginId> {
        self.disconnect_because(plugin, "removed")
    }

    /// [`App::disconnect`], saying why on the journal: `removed`,
    /// `disabled`; its dependents say `requirement gone`.
    fn disconnect_because(&mut self, plugin: &PluginId, reason: &str) -> Vec<PluginId> {
        let mut out = Vec::new();
        let Some(i) = self.plugins.iter().position(|p| p.id == *plugin) else {
            return out;
        };
        if !self.plugins[i].connected {
            return out;
        }
        // Dependents first, latest first.
        for j in (i + 1..self.plugins.len()).rev() {
            if self.plugins[j].connected && self.plugins[j].plugin.requires().contains(plugin) {
                let dep = self.plugins[j].id.clone();
                out.extend(self.disconnect_because(&dep, "requirement gone"));
            }
        }
        let handle = self.handle.clone();
        let connected = self.connected_ids();
        let slot = &mut self.plugins[i];
        let owner = slot.owner.clone();
        let mut ctx = Ctx {
            owner: owner.clone(),
            plugin: slot.id.clone(),
            rank: i + 1,
            reg: &mut self.reg,
            app: &handle,
            connected: &connected,
        };
        slot.plugin.disconnect(&mut ctx);
        slot.connected = false;
        slot.reason = Some("it was disconnected".into());
        let removed = self.remove_owner(&owner);
        self.said_gone(plugin, &owner, reason, removed);
        self.update_plugin_infos();
        self.emit(&Lifecycle::Disconnected(plugin.clone()));
        out.push(plugin.clone());
        out
    }

    /// Connects a plugin that is not (its requirements first).
    pub fn connect(&mut self, plugin: &PluginId) -> Result<(), PluginError> {
        let Some(i) = self.plugins.iter().position(|p| p.id == *plugin) else {
            return Err(PluginError::Failed(format!("no plugin `{plugin}`")));
        };
        if self.plugins[i].connected {
            return Ok(());
        }
        for r in self.plugins[i].plugin.requires() {
            self.connect(&r)?;
        }
        self.connect_slot(i)
    }

    fn emit(&mut self, event: &Lifecycle) {
        let handle = self.handle.clone();
        // Handlers get the handle, not `Ctx`: the list cannot change
        // while they run.
        for slot in self.reg.lifecycle.iter_mut() {
            let (on, f) = &mut slot.item;
            if on.matches(event) {
                let _scope = egui_pop_model::values::enter_scope(&slot.owner);
                f(&handle, event);
            }
        }
    }

    /// Rebuilds the derived declarations: menus, palette and settings
    /// through their hooks, and the zones. Runs after plugins come or go,
    /// never per frame.
    pub fn rebuild(&mut self) {
        let mut d = Diagnostics::new();
        // Keys bound to a command that went with its plugin are dormant
        // while it is off (ADR 0028): they stay, and take no key.
        let gone: BTreeMap<CommandId, PluginId> = self
            .handle
            .0
            .gone_commands
            .borrow()
            .iter()
            .filter(|(c, _)| self.reg.commands.spec(c).is_none())
            .map(|(c, p)| (c.clone(), p.clone()))
            .collect();
        self.reg
            .keymap
            .borrow_mut()
            .set_dormant(gone.keys().cloned());
        let reg = &self.reg;
        // Hooks in order: `after` constraints, then priority.
        let hooks: Vec<&Hook> = reg.hooks.iter().map(|s| &s.item).collect();
        let nodes: Vec<Node> = hooks
            .iter()
            .map(|h| {
                let id = egui_pop_model::ids::PluginId::new(h.id.as_str()).expect("same syntax");
                let after = h
                    .after
                    .iter()
                    .filter(|a| {
                        let known = hooks.iter().any(|o| o.id == **a);
                        if !known {
                            d.warn(
                                "dangling-after",
                                None,
                                h.id.as_str(),
                                format!("hook `{}` runs after `{a}`, which is not registered: it runs by priority alone", h.id),
                            );
                        }
                        known
                    })
                    .map(|a| PluginId::new(a.as_str()).expect("same syntax"))
                    .collect();
                Node {
                    id,
                    requires: after,
                    priority: h.priority,
                }
            })
            .collect();
        let hook_order: Vec<usize> = match order(&nodes) {
            Ok(o) => o,
            Err(e) => {
                d.error(
                    "hook-order",
                    None,
                    "hooks",
                    format!("{e}: hooks run in registration order"),
                );
                (0..hooks.len()).collect()
            }
        };
        let mut derived = Derived::default();
        for id in reg.menus.ids() {
            let mut items = reg.menus.items(&id);
            sort_items(&mut items);
            derived.menus.insert(id, items);
        }
        derived.palette = reg
            .commands
            .specs()
            .filter(|s| s.palette)
            .map(|s| PaletteEntry {
                command: s.id.clone(),
                title: s.title.clone(),
                category: s.category.clone(),
                keys: reg
                    .keymap
                    .borrow()
                    .keys_for(&s.id)
                    .iter()
                    .map(|k| k.to_string())
                    .collect(),
            })
            .collect();
        derived
            .palette
            .sort_by(|a, b| (&a.category, &a.title).cmp(&(&b.category, &b.title)));
        let titles: BTreeMap<OwnerId, String> = self
            .plugins
            .iter()
            .map(|s| (s.owner.clone(), s.plugin.title()))
            .chain([(OwnerId::FRAMEWORK, FRAMEWORK_SECTION.to_string())])
            .collect();
        let store = lock(&self.handle.0.store);
        derived.sections.clone_from(&titles);
        derived.settings = reg
            .settings
            .in_order()
            .into_iter()
            .filter_map(|(id, slot)| {
                store.get(&slot.item).map(|e| SettingEntry {
                    id: id.clone(),
                    path: slot.item.clone(),
                    owner: slot.owner.clone(),
                    // The text settings have their page, under Appearance.
                    section: if slot.owner == OwnerId::FRAMEWORK
                        && crate::text::FONT_SETTINGS.contains(id)
                    {
                        crate::settings_window::FONTS.to_string()
                    } else {
                        titles
                            .get(&slot.owner)
                            .cloned()
                            .unwrap_or_else(|| slot.owner.to_string())
                    },
                    descriptor: e.descriptor.clone(),
                })
            })
            .collect();
        drop(store);
        for &i in &hook_order {
            match &hooks[i].alter {
                Alter::Menu(menu, f) => {
                    if let Some(items) = derived.menus.get_mut(menu) {
                        f(items);
                    } else {
                        let mut items = Vec::new();
                        f(&mut items);
                        derived.menus.insert(menu.clone(), items);
                    }
                }
                Alter::Palette(f) => f(&mut derived.palette),
                Alter::Settings(f) => f(&mut derived.settings),
            }
        }
        derived.commands = reg
            .commands
            .specs()
            .map(|s| {
                (
                    s.clone(),
                    reg.commands
                        .owner(&s.id)
                        .cloned()
                        .unwrap_or(OwnerId::FRAMEWORK),
                )
            })
            .collect();
        // Icons set by another plugin replace the declared ones, the last
        // contribution winning.
        for slot in reg.command_icons.iter() {
            let set = &slot.item;
            match derived.commands.iter_mut().find(|(s, _)| s.id == set.command) {
                Some((spec, _)) => {
                    spec.icon = Some(set.icon.clone());
                    spec.icon_on.clone_from(&set.icon_on);
                    derived
                        .icons_set_by
                        .insert(set.command.clone(), slot.owner.clone());
                }
                None => d.warn(
                    "unknown-command",
                    Some(&slot.owner),
                    set.command.as_str(),
                    format!(
                        "`{}` sets the icon of command `{}`, which is not declared: nothing shows it",
                        slot.owner, set.command
                    ),
                ),
            }
        }
        derived.keys = reg
            .commands
            .specs()
            .map(|s| {
                let keys = reg.keymap.borrow().keys_for(&s.id);
                (s.id.clone(), keys.iter().map(|k| k.to_string()).collect())
            })
            .collect();
        derived.sources = reg
            .commands
            .specs()
            .map(|s| (s.id.clone(), reg.keymap.borrow().sources_for(&s.id)))
            .filter(|(_, b)| !b.is_empty())
            .collect();
        derived.panels = reg
            .panels
            .owned()
            .into_iter()
            .map(|(spec, owner)| (spec.clone(), owner.clone()))
            .collect();
        derived.conflicts = reg.keymap.borrow().conflicts();
        derived.system = reg.keymap.borrow().system_bindings();
        derived.dormant = reg
            .keymap
            .borrow()
            .dormant()
            .into_iter()
            .filter_map(|binding| {
                let plugin = match &binding.action {
                    egui_pop_model::keymap::Action::Run(c) => gone.get(c)?.clone(),
                    _ => return None,
                };
                let plugin_title = self
                    .plugins
                    .iter()
                    .find(|s| s.id == plugin)
                    .map_or_else(|| plugin.to_string(), |s| s.plugin.title());
                Some(DormantKey {
                    binding,
                    plugin,
                    plugin_title,
                })
            })
            .collect();
        // Each is said once, when it falls asleep.
        let asleep = self.handle.0.derived.borrow().dormant.clone();
        for k in &derived.dormant {
            if !asleep.contains(k) {
                log::info!(
                    target: "egui_pop",
                    "keys: `{}` ({:?} layer) is dormant: its command `{}` went with plugin `{}`",
                    k.binding.keys,
                    k.binding.layer,
                    k.binding.action,
                    k.plugin
                );
            }
        }
        derived.layers = [
            Layer::Suggestion,
            Layer::Default,
            Layer::Workspace,
            Layer::User,
        ]
        .into_iter()
        .map(|l| (l, reg.keymap.borrow().export_layer(l)))
        .collect();
        // New conflicts are signalled once.
        let before: Vec<String> = self
            .handle
            .0
            .derived
            .borrow()
            .conflicts
            .iter()
            .map(|(l, w)| format!("{} {} {}", l.keys, l.action, w.action))
            .collect();
        for (lose, win) in &derived.conflicts {
            let key = format!("{} {} {}", lose.keys, lose.action, win.action);
            if self.started && !before.contains(&key) {
                self.handle.publish(
                    "egui_pop",
                    None,
                    "keys.conflict",
                    json!({
                        "keys": lose.keys.to_string(),
                        "scope": lose.options.scope.to_string(),
                        "loses": lose.action.to_string(),
                        "wins": win.action.to_string(),
                    }),
                );
            }
        }
        derived.rebound = reg
            .commands
            .specs()
            .filter(|s| {
                reg.keymap
                    .borrow()
                    .rebound(&OwnerId::USER, Layer::User, &s.id)
            })
            .map(|s| s.id.clone())
            .collect();
        derived.rebound_workspace = reg
            .commands
            .specs()
            .filter(|s| {
                reg.keymap
                    .borrow()
                    .rebound(&WORKSPACE_KEYS, Layer::Workspace, &s.id)
            })
            .map(|s| s.id.clone())
            .collect();
        // Menu items naming unknown commands are reported.
        for (menu, items) in &derived.menus {
            for it in items {
                if let Item::Command { id, .. } = &it.item
                    && reg.commands.spec(id).is_none()
                {
                    d.warn(
                        "unknown-command",
                        None,
                        id.as_str(),
                        format!("menu `{menu}` names command `{id}`, which is not declared: the item is shown greyed"),
                    );
                }
            }
        }
        *self.handle.0.derived.borrow_mut() = derived;
        self.check_steps(&mut d);
        self.check_icons(&mut d);
        self.handle.zones_mut().resolve(&mut d);
        // The panels, but a zone shown as a panel only when it has blocks.
        let zone_of = self.handle.workbench_mut().zone_of.clone();
        let specs: Vec<egui_pop_model::panels::PanelSpec> = self
            .reg
            .panels
            .all()
            .into_iter()
            .filter(|p| {
                zone_of
                    .get(&p.id)
                    .is_none_or(|z| self.handle.zone_has_blocks(z))
            })
            .cloned()
            .collect();
        let before = self.handle.workbench_mut().layout.auxiliary.clone();
        let names = self.handle.layout_screens();
        let screens: Vec<&str> = names.iter().map(String::as_str).collect();
        let notes = self.handle.workbench_mut().refresh(specs, &screens);
        self.handle.note_layout("layout.repair");
        for note in notes {
            log::info!(target: "egui_pop", "layout: {note}");
        }
        self.handle.sync_panel_windows(&before);
        let mut all = self.handle.0.diagnostics.borrow_mut();
        // Resolution diagnostics are recomputed each rebuild.
        let kept: Vec<Diagnostic> = all
            .take()
            .into_iter()
            .filter(|x| !RESOLUTION_CODES.contains(&x.code))
            .collect();
        for x in kept {
            all.push_quiet(x);
        }
        all.extend(d.take());
        drop(all);
        self.dirty = false;
        self.rebuilds += 1;
        *self.handle.0.keymap.borrow_mut() = Rc::new(self.reg.keymap.borrow().clone());
        if self.started {
            self.emit(&Lifecycle::Rebuilt);
        }
    }

    /// Every icon name a command or a panel declares is checked against
    /// the icon vocabulary (`unknown-icon`): an unknown one is drawn as a
    /// placeholder (a panel's title letter), never dropped silently.
    fn check_icons(&self, d: &mut Diagnostics) {
        for icon in declared_icons(&self.handle) {
            if !icon.resolves {
                d.warn(
                    "unknown-icon",
                    icon.owner.as_ref(),
                    icon.subject.as_str(),
                    format!(
                        "{} `{}` declares the icon `{}`: {}; a placeholder is drawn",
                        icon.surface,
                        icon.subject,
                        icon.name,
                        egui_pop_core::icon::registry::hint(&icon.name)
                    ),
                );
            }
        }
    }

    /// Hooks on steps nobody declared never run; two run-hooks on one
    /// step: the last wins.
    fn check_steps(&self, d: &mut Diagnostics) {
        let steps = self.handle.0.steps.borrow();
        let hooks = self.handle.0.step_hooks.borrow();
        let mut replaced: BTreeMap<StepId, Vec<OwnerId>> = BTreeMap::new();
        for h in hooks.iter() {
            if !steps.contains(&h.item.step) {
                d.warn(
                    "unknown-step",
                    Some(&h.owner),
                    h.item.step.as_str(),
                    format!(
                        "a {} hook on step `{}`, which nobody declares: it never runs",
                        h.item.f.kind(),
                        h.item.step
                    ),
                );
            }
            if matches!(h.item.f, HookFn::Run(_)) {
                replaced
                    .entry(h.item.step.clone())
                    .or_default()
                    .push(h.owner.clone());
            }
        }
        for (step, owners) in replaced {
            if owners.len() > 1 {
                let last = owners.last().expect("two or more");
                d.warn(
                    "step-replaced-twice",
                    Some(last),
                    step.as_str(),
                    format!(
                        "step `{step}` is replaced by {}: `{last}` (the last) runs it",
                        owners
                            .iter()
                            .map(|o| format!("`{o}`"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                );
            }
        }
    }

    fn load_documents(&mut self) {
        if self.persist.is_none() {
            return;
        }
        if let Some(Outcome::Done(Err(e))) = self.load_layout() {
            self.handle.0.diagnostics.borrow_mut().error(
                "layout-unreadable",
                None,
                "layout",
                format!("{e}: the default layout is used"),
            );
        }
        let Some(p) = &self.persist else { return };
        match p.load::<egui_pop_model::values::SettingsDoc>("settings", &settings_schema()) {
            Ok(Some(read)) => {
                let d = lock(&self.handle.0.store).import(&read.value, &Origin::User);
                self.handle
                    .0
                    .diagnostics
                    .borrow_mut()
                    .extend(d.all().iter().cloned());
            }
            Ok(None) => {}
            Err(e) => self.handle.0.diagnostics.borrow_mut().error(
                "settings-unreadable",
                None,
                "settings",
                format!("{e}: the defaults are used"),
            ),
        }
        match p
            .load::<egui_pop_model::keymap::KeymapDoc>("keymap", &egui_pop_model::keymap_schema())
        {
            Ok(Some(read)) => {
                let d = self
                    .reg
                    .keymap
                    .borrow_mut()
                    .load(&OwnerId::USER, Layer::User, &read.value);
                self.handle
                    .0
                    .diagnostics
                    .borrow_mut()
                    .extend(d.all().iter().cloned());
            }
            Ok(None) => {}
            Err(e) => self.handle.0.diagnostics.borrow_mut().error(
                "keymap-unreadable",
                None,
                "keymap",
                format!("{e}: the default keys are used"),
            ),
        }
        // The notices kept by the last session (docs/notices.md,
        // "Persistence"): a missing file is a first start, an unreadable
        // one is left for the next save to replace.
        match p.load::<egui_pop_model::notice::NoticesDoc>(
            NOTICES_DOC,
            &egui_pop_model::notice::notices_schema(),
        ) {
            Ok(Some(read)) => self.handle.0.bus.notices.restore(&read.value),
            Ok(None) => {}
            Err(e) => {
                log::warn!(target: "egui_pop", "the notices could not be read: {e}");
            }
        }
    }

    /// Saves now the settings, the user's keymap (when a directory was
    /// given), the layout ([`App::save_layout`]) and every document
    /// waiting in the debounced writer.
    pub fn save(&self) -> Result<(), egui_pop_core::persist::PersistError> {
        let Some(p) = &self.persist else {
            return Ok(());
        };
        let (settings, keymap) = self.document_texts()?;
        p.save_text("settings", &settings)?;
        self.handle.saved_already("settings", &settings);
        p.save_text("keymap", &keymap)?;
        self.handle.saved_already("keymap", &keymap);
        let layout = match self.save_layout() {
            Some(Outcome::Done(Err(e))) => Err(egui_pop_core::persist::PersistError::Io {
                path: p.dir().to_path_buf(),
                error: std::io::Error::other(e),
            }),
            _ => Ok(()),
        };
        self.offer_notices();
        let mut flushed = Ok(());
        for (_, r) in self.handle.flush_documents() {
            if let Err(e) = r {
                flushed = Err(e);
            }
        }
        layout.and(flushed)
    }

    /// The settings' and the user keymap's documents as they stand.
    fn document_texts(&self) -> Result<(String, String), PersistError> {
        let doc_error = |name: &str, error| PersistError::Doc {
            path: std::path::PathBuf::from(name),
            error,
            backup: None,
        };
        let mut doc = lock(&self.handle.0.store).export("settings/");
        // A value a library or workspace layer holds is saved as the
        // user's own (the `app` layer's), not as shown.
        if let Some(admin) = self.handle.service(&crate::admin::ADMIN) {
            admin.app_doc(&self.handle, &mut doc.values);
        }
        let settings = settings_schema()
            .save(&doc)
            .map_err(|e| doc_error("settings", e))?;
        let keymap = self.reg.keymap.borrow().export(&OwnerId::USER, Layer::User);
        let keymap = egui_pop_model::keymap_schema()
            .save(&keymap)
            .map_err(|e| doc_error("keymap", e))?;
        Ok((settings, keymap))
    }

    /// What was loaded is what is on disk: the debounced saving writes
    /// only what changes from now on.
    fn autosave_baseline(&mut self) {
        if self.persist.is_none() {
            return;
        }
        if let Ok((settings, keymap)) = self.document_texts() {
            self.handle.saved_already("settings", &settings);
            self.handle.saved_already("keymap", &keymap);
        }
        self.autosave
            .store_seq
            .set(Some(lock(&self.handle.0.store).seq()));
        self.autosave.rebuilds.set(Some(self.rebuilds));
        let notices = &self.handle.0.bus.notices;
        if let Some(text) = notices.doc_text() {
            self.handle.saved_already(NOTICES_DOC, &text);
        }
        self.autosave.notices_rev.set(Some(notices.rev()));
        self.layout_baseline();
    }

    /// Offers the notices to the debounced writer when they changed.
    fn offer_notices(&self) {
        let notices = &self.handle.0.bus.notices;
        let rev = notices.rev();
        if self.autosave.notices_rev.get() != Some(rev) {
            self.autosave.notices_rev.set(Some(rev));
            if let Some(text) = notices.doc_text() {
                self.handle.save_later(NOTICES_DOC, text);
            }
        }
    }

    /// The layout as it stands is the one on disk (just loaded or saved).
    fn layout_baseline(&self) {
        self.handle.layout_said_now();
    }

    /// Saves what changed a short while after it changed: the settings,
    /// the user's keymap and the documents plugins offered. Saving never
    /// waits for the exit, so a crash loses at most the last second. The
    /// layout is saved when it changed, by the `pop.layout.save` listener of
    /// `pop.layout.changed` (`crate::bus::layout`).
    fn autosave(&mut self, ctx: &Context) {
        if self.persist.is_none() {
            return;
        }
        let now = egui_pop_core::motion::now(ctx);
        let seq = lock(&self.handle.0.store).seq();
        let keymap_may_change = self.autosave.rebuilds.get() != Some(self.rebuilds);
        if self.autosave.store_seq.get() != Some(seq) || keymap_may_change {
            self.autosave.store_seq.set(Some(seq));
            self.autosave.rebuilds.set(Some(self.rebuilds));
            if let Ok((settings, keymap)) = self.document_texts() {
                self.handle.save_later("settings", settings);
                self.handle.save_later("keymap", keymap);
            }
        }
        self.offer_notices();
        let due = {
            let mut w = self.handle.0.writer.borrow_mut();
            match w.as_mut() {
                Some(w) => {
                    for (name, r) in w.tick(now) {
                        if let Err(e) = r {
                            log::warn!(target: "egui_pop", "saving `{name}`: {e}");
                        }
                    }
                    w.next_due()
                }
                None => None,
            }
        };
        for d in due.into_iter() {
            if d > now {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64((d - now).max(0.05)));
            }
        }
    }

    /// The document the layout is kept in now, as the host says
    /// (`Host::layout_document`); `None`: the host keeps it.
    pub fn layout_document(&self) -> Option<String> {
        self.handle.with_host(|h| h.layout_document()).flatten()
    }

    /// Loads the layout from the host's document, through the
    /// `layout.load` step (an application switching workspaces calls it
    /// once its host names the new one). `None` when the host keeps the
    /// layout; a document not written yet keeps the layout as it is.
    pub fn load_layout(&mut self) -> Option<Outcome> {
        let document = self.layout_document()?;
        let persist = self.persist.clone();
        let started = self.started;
        Some(self.handle.step(
            &STEP_LAYOUT_LOAD,
            json!({ "document": document }),
            move |app, args| {
                let document = args["document"].as_str().ok_or("`document` is missing")?;
                let Some(p) = persist else {
                    return Ok(json!({ "document": document, "loaded": false }));
                };
                let read = p
                    .load::<egui_pop_model::layout::SavedLayout>(
                        document,
                        &egui_pop_model::layout::schema(),
                    )
                    .map_err(|e| e.to_string())?;
                let Some(read) = read else {
                    return Ok(json!({ "document": document, "loaded": false }));
                };
                // The places kept in it replace those kept so far.
                app.workbench_mut().dormant = read.value.dormant;
                let notes = if started {
                    app.set_layout(read.value.layout)
                } else {
                    // Repaired against the panels when the application is
                    // first resolved.
                    app.workbench_mut().layout = read.value.layout;
                    Vec::new()
                };
                Ok(json!({ "document": document, "loaded": true, "repaired": notes }))
            },
        ))
        .inspect(|o| {
            if o.ok() && self.started {
                self.layout_baseline();
            }
        })
    }

    /// Saves the layout to the host's document, through the
    /// `layout.save` step. `None` when the host keeps the layout.
    pub fn save_layout(&self) -> Option<Outcome> {
        save_layout(&self.handle, self.persist.clone())
    }

    /// Registers egui-pop's listener of `pop.layout.changed`, local to the
    /// interface's thread: the layout saved to the host's document
    /// ([`crate::bus::LAYOUT_SAVE`]).
    fn listen_layout(&mut self) {
        use crate::bus::{LAYOUT_SAVE, LayoutChanged, OWNER, asking};
        let persist = self.persist.clone();
        let listened = self.handle.bus().listen_local::<LayoutChanged>(
            LAYOUT_SAVE,
            bus_contract::ListenOpts::new().owner(OWNER),
            move |_, ()| {
                // Without persistence, nothing is saved (as the autosave
                // of the settings).
                if persist.is_none() {
                    return Ok(());
                }
                let Some(app) = asking() else { return Ok(()) };
                match save_layout(&app, persist.clone()) {
                    Some(Outcome::Done(Err(e))) => Err(format!("saving the layout: {e}").into()),
                    _ => Ok(()),
                }
            },
        );
        if let Err(e) = listened {
            log::error!(target: "egui_pop", "{LAYOUT_SAVE}: {e}");
        }
    }

    /// Declares a command now (see `AppHandle::declare`).
    pub fn declare(&mut self, owner: &OwnerId, spec: CommandSpec) -> Result<(), CtxError> {
        let id = spec.id.clone();
        match crate::ctx::add_command(&mut self.reg, owner, spec, None) {
            Ok(()) => {
                self.rebuild();
                Ok(())
            }
            Err(e) => {
                self.handle.publish(
                    "egui_pop",
                    None,
                    "command.declare_failed",
                    json!({ "command": id, "owner": owner, "error": e.to_string() }),
                );
                Err(e)
            }
        }
    }

    /// Removes a command, its owner's keys and menu items for it; whether
    /// it was declared.
    pub fn undeclare(&mut self, id: &CommandId) -> bool {
        let Some(owner) = self.reg.commands.remove(id) else {
            return false;
        };
        self.reg.keymap.borrow_mut().remove_command(&owner, id);
        self.reg.menus.remove_command(&owner, id);
        self.rebuild();
        true
    }

    /// Loads a keymap document into the user's or the workspace's layer
    /// now, through the `keys.load` step: what changed, what was skipped,
    /// the conflicts after it.
    pub fn load_keymap(
        &mut self,
        doc: &egui_pop_model::keymap::KeymapDoc,
        layer: Layer,
    ) -> Result<egui_pop_model::keymap::KeymapDiff, String> {
        let owner = layer_owner(layer).ok_or("only the user's and the workspace's layers load")?;
        let handle = self.handle.clone();
        let mut keymap = self.reg.keymap.borrow_mut();
        let mut diff = None;
        let out = handle.step(
            &STEP_LOAD_KEYMAP,
            json!({ "layer": layer, "bindings": doc.bindings.len() }),
            |_, _| {
                let before = keymap.export(&owner, layer);
                let d = keymap.load(&owner, layer, doc);
                let mut diff_now = egui_pop_model::keymap::KeymapDiff::between(
                    &before,
                    &keymap.export(&owner, layer),
                );
                diff_now.skipped = d.all().iter().map(|x| x.message.clone()).collect();
                diff_now.conflicts = keymap
                    .conflicts()
                    .iter()
                    .map(|(l, w)| {
                        format!(
                            "{} ({}): {} loses to {}",
                            l.keys, l.options.scope, l.action, w.action
                        )
                    })
                    .collect();
                let summary = json!({
                    "added": diff_now.added.len(),
                    "removed": diff_now.removed.len(),
                    "changed": diff_now.changed.len(),
                    "skipped": diff_now.skipped,
                    "conflicts": diff_now.conflicts,
                });
                diff = Some(diff_now);
                Ok(summary)
            },
        );
        drop(keymap);
        self.rebuild();
        match out {
            Outcome::Done(Ok(_)) => Ok(diff.unwrap_or_default()),
            Outcome::Done(Err(e)) => Err(e),
            Outcome::Vetoed { by, reason } => Err(format!("vetoed by {by}: {reason}")),
        }
    }

    /// The application closes: the requests still asked for after the
    /// drawing heard ([`AppHandle::drain_asks`]), the `on_exit`
    /// functions, then the `app.exit` step, whose default writes what is still waiting
    /// (`App::save`). A vetoed exit writes nothing more: what changed was
    /// written already, a second after it changed.
    pub fn exit(&mut self) -> Outcome {
        let handle = self.handle.clone();
        // No request asked for after the drawing is lost on the way out:
        // those waiting are heard before the `on_exit` functions, and
        // those they ask after them.
        handle.drain_asks();
        for f in &mut self.on_exit {
            f(&handle);
        }
        drain_before_exit(&handle);
        let this: &App = self;
        handle.step(&STEP_EXIT, json!({}), |_, _| {
            this.save()
                .map(|()| json!({ "saved": true }))
                .map_err(|e| e.to_string())
        })
    }

    /// Draws the application, through the `wrap` given to the builder
    /// when there is one.
    pub fn show_wrapped(&mut self, ui: &mut Ui) {
        match self.wrap.take() {
            Some(mut wrap) => {
                let handle = self.handle.clone();
                wrap(ui, &handle, &mut |ui| self.show(ui));
                self.wrap = Some(wrap);
            }
            None => self.show(ui),
        }
    }

    /// Installs the theme where it is not yet (the kits' faces with it),
    /// or again when the theme service's spec changed; the settings are
    /// read once here, then followed by the `pop.theme.install` listener.
    fn install_theme(&mut self) {
        let ctx = self.handle.egui();
        let here = THEME_INSTALLED.get(&ctx).unwrap_or(false);
        if !here {
            for kit in &self.kits {
                kit.register(&ctx);
            }
        }
        let mut follow = self.theme.borrow_mut();
        if !follow.read {
            follow.read_settings(&self.handle);
        }
        follow.install(&self.handle, !here);
    }

    /// Registers egui-pop's listeners of `pop.settings.changed`, local to the
    /// interface's thread: the theme, the pointer profile, the main
    /// window's frame.
    fn listen_settings(&mut self) {
        use crate::bus::{OWNER, SettingsChanged, THEME_INSTALL, asking};
        let bus = self.handle.bus();
        let follow = self.theme.clone();
        let listened = bus.listen_local::<SettingsChanged>(
            THEME_INSTALL,
            bus_contract::ListenOpts::new().owner(OWNER),
            move |change, ()| {
                if !change.is_any(&THEME_SETTINGS) {
                    return Ok(());
                }
                let Some(app) = asking() else { return Ok(()) };
                let Ok(mut follow) = follow.try_borrow_mut() else {
                    return Err("the theme is being installed".into());
                };
                follow.read_settings(&app);
                if THEME_INSTALLED.get(&app.egui()).unwrap_or(false) {
                    follow.install(&app, false);
                    follow.follow_preference(&app);
                }
                Ok(())
            },
        );
        if let Err(e) = listened {
            log::error!(target: "egui_pop", "{THEME_INSTALL}: {e}");
        }
        let keymap = self.reg.keymap.clone();
        let sync = self.pointer.clone();
        let changed = self.keymap_changed.clone();
        let listened = bus.listen_local::<SettingsChanged>(
            crate::bus::POINTER_PROFILE,
            bus_contract::ListenOpts::new().owner(OWNER),
            move |change, ()| {
                if change.id() != crate::pointer::SETTING_PROFILE.as_str() {
                    return Ok(());
                }
                let Some(app) = asking() else { return Ok(()) };
                load_pointer_profile(&app, &keymap, &sync, &changed);
                Ok(())
            },
        );
        if let Err(e) = listened {
            log::error!(target: "egui_pop", "{}: {e}", crate::bus::POINTER_PROFILE);
        }
        crate::frame::listen(&self.handle);
    }

    /// Draws in this context from now on (an application built on one
    /// context and shown in another, as test harnesses do).
    fn attach(&mut self, ctx: &Context) {
        *self.handle.0.ctx.borrow_mut() = ctx.clone();
        install_pass_marker(ctx);
        let commands = self.handle.0.panel_commands.borrow().clone();
        if !strings::panel_commands(ctx).is_some_and(|c| Arc::ptr_eq(&c, &commands)) {
            strings::set_panel_commands(ctx, commands);
        }
        strings::set_application(ctx, &self.handle.0.name.borrow());
        focus::install(ctx);
        // The foreground's ranks, before this pass shows any layer.
        egui_pop_core::layers::install(ctx);
        // egui-pop's interface zoom replaces egui's keys (`zoom`).
        egui_pop_core::scale::disable_keyboard_zoom(ctx);
        let zoom = crate::zoom::current(&self.handle);
        if (ctx.zoom_factor() - zoom).abs() > 1e-3 {
            ctx.set_zoom_factor(zoom);
        }
        if self.waking.as_ref() != Some(ctx) {
            self.waking = Some(ctx.clone());
            self.handle.theme().follow(ctx);
            self.handle.0.bus.wake_with(ctx);
            crate::bus::overlays::watch(ctx, &self.handle);
            let c = ctx.clone();
            if let Some(h) = self.handle.0.host.borrow_mut().as_mut() {
                h.set_waker(Waker::new(move || c.request_repaint()));
            }
        }
        if let Some(modes) = self.handle.service(&FOCUS_MODE) {
            let preference = lock(&self.handle.store())
                .get(&format!("settings/{SETTING_FOCUS}"))
                .and_then(|e| e.value.as_choice().and_then(Preference::parse))
                .unwrap_or_default();
            modes.set_preference(preference);
            focus_mode::set(ctx, &modes);
        }
    }

    /// Runs a command now, in the current context: its result, or a
    /// result to come (`Reply::Later`, kept until it arrives).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn run(&mut self, command: &CommandId, args: Json, origin: Origin) -> Reply {
        let cx = self.handle.when_context();
        self.run_in(command, args, origin, &cx)
    }

    /// Runs a command now, in a given context, through the host.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn run_in(
        &mut self,
        command: &CommandId,
        args: Json,
        origin: Origin,
        cx: &WhenContext,
    ) -> Reply {
        // What it opens (a dialog, a toast, the palette) belongs to the
        // window it was asked in.
        let window = cx.get(crate::windows::CONTEXT_APP_WINDOW);
        let group = (!window.is_empty())
            .then(|| {
                self.handle
                    .window_viewport(&crate::windows::WindowId::new(window))
            })
            .flatten();
        let _group = crate::windows::enter_group(group);
        // A command kept from agents does not run for one, whoever asks.
        if matches!(origin, Origin::Agent(_))
            && self.reg.commands.spec(command).is_some_and(|s| !s.agent)
        {
            let msg = format!("`{command}` is not offered to agents");
            self.handle.publish(
                &source_of(&origin),
                None,
                "command.refused",
                json!({ "command": command, "origin": source_of(&origin), "reason": msg }),
            );
            self.record(command, &args, &origin, Err(msg.clone()));
            return Reply::Done(Err(msg));
        }
        let handler = match self.reg.commands.prepare(command, cx) {
            Ok(h) => h.clone(),
            Err(e) => {
                let msg = e.to_string();
                if matches!(e, egui_pop_model::commands::RunRefused::Unknown { .. }) {
                    // A run of a command no longer there (queued, a menu,
                    // a toast's or a job's action, an accepted dialog):
                    // refused on the journal, naming the plugin that
                    // took it away (ADR 0028).
                    let reason = match self.handle.command_gone_with(command) {
                        Some(p) => format!("its plugin `{p}` is disconnected"),
                        None => msg.clone(),
                    };
                    self.handle.publish(
                        &source_of(&origin),
                        None,
                        "command.refused",
                        json!({ "command": command, "origin": source_of(&origin), "reason": reason }),
                    );
                    self.handle
                        .settle_reported(command, &args, &Err(reason.clone()));
                    return Reply::Done(Err(reason));
                }
                self.record(command, &args, &origin, Err(msg.clone()));
                return Reply::Done(Err(msg));
            }
        };
        // Arguments that do not match the command's JSON Schema are
        // refused before anything else hears of the run, whoever asks it
        // (`pop.command.args`). A command whose arguments are only
        // described (an example, a text) is not checked.
        if let Some(reason) = self
            .reg
            .commands
            .spec(command)
            .and_then(|s| crate::bus::args_refusal(s, &args))
        {
            let msg = format!("refused by `{}`: {reason}", crate::bus::ARGS_VALIDATOR);
            self.handle.publish(
                &source_of(&origin),
                None,
                "command.refused",
                json!({
                    "command": command,
                    "origin": source_of(&origin),
                    "reason": msg,
                    "by": crate::bus::ARGS_VALIDATOR,
                    "failed": false,
                }),
            );
            self.record(command, &args, &origin, Err(msg.clone()));
            return Reply::Done(Err(msg));
        }
        // Its listeners on the bus (`pop.command.run`), in their order, before
        // the handler: one may refuse it, and a failing one refuses it
        // (fail-closed). Nobody listening, it goes on as before.
        let mut ask = crate::bus::CommandAsk::new(command.clone(), args.clone(), origin.clone());
        if !window.is_empty() {
            ask = ask.window(window);
        }
        if let Some(refused) = crate::bus::ask_command_run(&self.handle, ask) {
            let msg = crate::bus::command_refusal(&refused);
            self.handle.publish(
                &source_of(&origin),
                None,
                "command.refused",
                json!({
                    "command": command,
                    "origin": source_of(&origin),
                    "reason": msg,
                    "by": refused.listener,
                    "failed": refused.failed,
                }),
            );
            self.record(command, &args, &origin, Err(msg.clone()));
            return Reply::Done(Err(msg));
        }
        let source = source_of(&origin);
        let _running = RunningCommand::new(&self.handle, command, self.reg.commands.owner(command));
        // A private command's events keep their data, marked: readers
        // that do not read private data get it redacted
        // (`host::redact_private`).
        let mut dispatched = json!({ "command": command, "args": args });
        if self.is_private(command) {
            dispatched["private"] = Json::Bool(true);
        }
        let seq = self
            .handle
            .publish_now(&source, None, "command.dispatched", dispatched);
        if crate::jobs::is_job_command(command) {
            self.handle
                .tag_job_event(seq, egui_pop_model::jobs::JobEventKind::CommandDispatched);
        }
        let owner = self.reg.commands.owner(command).cloned();
        // A command whose run calls the host itself (undo, `history.*`,
        // the context stack's and the clipboard's commands) still goes
        // through the host's dispatch, so a guard there sees it; its
        // handler cannot run inside the dispatch, which holds the host.
        // The dispatch gets a stand-in that approves it (`run_local`
        // answers `null` at once, `Dispatch::deferred` says so), and the
        // handler runs once the host is back.
        let deferred = IN_INTERFACE.contains(command);
        let approved = Rc::new(std::cell::Cell::new(false));
        let stand_in: Option<CommandFn> = (deferred && handler.is_some()).then(|| {
            let approved = approved.clone();
            Rc::new(move |_: &Call<'_>| {
                approved.set(true);
                Ok(Json::Null)
            }) as CommandFn
        });
        let local = if deferred {
            stand_in.as_ref()
        } else {
            handler.as_ref()
        };
        let mut host = self
            .handle
            .0
            .host
            .borrow_mut()
            .take()
            .expect("a command dispatched from inside a dispatch is queued (AppHandle::run)");
        let acting = ActingFor::new(&self.handle, &origin);
        // A group the handler opens (`Call::group`) reaches the host's
        // history through its groups while the host is out of its cell.
        let groups = self.handle.0.dispatch_groups.replace(host.groups());
        let reply = host.dispatch(
            &Dispatch::new(command, &args, &origin, cx, seq, &self.handle, local)
                .owned_by(owner.as_ref())
                .deferring(deferred),
        );
        *self.handle.0.dispatch_groups.borrow_mut() = groups;
        drop(acting);
        *self.handle.0.host.borrow_mut() = Some(host);
        if deferred && approved.get() {
            // The host let it run in the interface: its handler now.
            let result = match &handler {
                Some(h) => {
                    let _scope = owner.as_ref().map(egui_pop_model::values::enter_scope);
                    let _acting = ActingFor::new(&self.handle, &origin);
                    h(&Call {
                        args: &args,
                        origin: &origin,
                        app: &self.handle,
                    })
                }
                None => Err(format!("no handler for `{command}`")),
            };
            self.finish(command, &args, &origin, seq, result.clone());
            return Reply::Done(result);
        }
        match reply {
            Reply::Done(result) => {
                self.finish(command, &args, &origin, seq, result.clone());
                Reply::Done(result)
            }
            Reply::Later(pending) => {
                let waiting = {
                    let mut running = self.handle.0.running.borrow_mut();
                    let n = running.entry(command.clone()).or_default();
                    *n += 1;
                    *n
                };
                if waiting == 1 {
                    let now = egui_pop_core::motion::now(&self.handle.egui());
                    self.handle
                        .0
                        .running_since
                        .borrow_mut()
                        .insert(command.clone(), now);
                }
                self.in_flight.push(InFlight {
                    command: command.clone(),
                    args,
                    origin,
                    seq,
                    pending: pending.clone(),
                });
                Reply::Later(pending)
            }
        }
    }

    /// Whether `command` is declared private (`CommandSpec::private`).
    fn is_private(&self, command: &CommandId) -> bool {
        self.reg.commands.spec(command).is_some_and(|s| s.private)
    }

    /// A result arrived: the history and the journal keep it.
    fn finish(
        &mut self,
        command: &CommandId,
        args: &Json,
        origin: &Origin,
        seq: Seq,
        result: Result<Json, String>,
    ) {
        use egui_pop_model::jobs::JobEventKind;
        let (kind, mut data) = match &result {
            Ok(v) => (
                JobEventKind::CommandDone,
                json!({ "command": command, "result": v }),
            ),
            Err(e) => (
                JobEventKind::CommandFailed,
                json!({ "command": command, "error": e }),
            ),
        };
        if self.is_private(command) {
            data["private"] = Json::Bool(true);
        }
        let done = self
            .handle
            .publish_now(&source_of(origin), Some(seq), kind.name(), data);
        if crate::jobs::is_job_command(command) {
            self.handle.tag_job_event(done, kind);
        }
        self.record(command, args, origin, result);
    }

    /// Takes the results that arrived (each frame does it before
    /// drawing); returns how many.
    pub fn settle(&mut self) -> usize {
        profiling::scope!("pop.app.settle");
        let mut arrived = Vec::new();
        self.in_flight.retain(|f| match f.pending.take() {
            Some(r) => {
                arrived.push((
                    f.command.clone(),
                    f.args.clone(),
                    f.origin.clone(),
                    f.seq,
                    r,
                ));
                false
            }
            None => true,
        });
        let n = arrived.len();
        for (command, args, origin, seq, result) in arrived {
            if let Some(c) = self.handle.0.running.borrow_mut().get_mut(&command) {
                *c = c.saturating_sub(1);
                if *c == 0 {
                    self.handle.0.running_since.borrow_mut().remove(&command);
                }
            }
            if let Err(e) = &result {
                log::warn!(target: "egui_pop", "command `{command}`: {e}");
            }
            self.finish(&command, &args, &origin, seq, result);
        }
        n
    }

    fn record(
        &mut self,
        command: &CommandId,
        args: &Json,
        origin: &Origin,
        result: Result<Json, String>,
    ) {
        self.handle.settle_reported(command, args, &result);
        let run = Run {
            id: command.clone(),
            args: args.clone(),
            origin: origin.clone(),
            result,
        };
        self.reg.commands.record(run.clone());
        let mut h = self.handle.0.history.borrow_mut();
        h.push(run);
        let len = h.len();
        if len > 64 {
            h.drain(..len - 64);
        }
    }

    /// Changes a command's keys through the `keys.rebind` step: `keys`
    /// a text (one shortcut), `null` (none) or an array (several).
    fn rebind_step(&mut self, command: &CommandId, args: Json) {
        let handle = self.handle.clone();
        let mut keymap = self.reg.keymap.borrow_mut();
        let mut changed = false;
        let out = handle.step(&STEP_REBIND, args, |_, args| {
            let command = args
                .get("command")
                .and_then(Json::as_str)
                .and_then(|c| CommandId::new(c).ok())
                .ok_or("`command` is missing")?;
            let layer: Layer = args
                .get("layer")
                .cloned()
                .map_or(Ok(Layer::User), serde_json::from_value)
                .map_err(|e| format!("`layer`: {e}"))?;
            let owner = layer_owner(layer)
                .ok_or("keys change in the user's or the workspace's layer only")?;
            match args.get("keys") {
                Some(Json::Array(list)) => {
                    let keys: Vec<&str> = list.iter().filter_map(Json::as_str).collect();
                    keymap.rebind_all(&owner, layer, &command, &keys)?;
                }
                other => {
                    let keys = other.and_then(Json::as_str);
                    keymap.rebind(&owner, layer, &command, keys)?;
                }
            }
            changed = true;
            Ok(json!({ "command": command, "keys": args.get("keys"), "layer": layer }))
        });
        if changed {
            self.dirty = true;
        }
        if let Outcome::Done(Err(e)) = out {
            log::warn!(target: "egui_pop", "keys for `{command}`: {e}");
        }
    }

    /// Does what blocks and handlers asked for.
    pub fn process_requests(&mut self) {
        profiling::scope!("pop.app.requests");
        loop {
            let requests: Vec<Request> = std::mem::take(&mut *self.handle.0.requests.borrow_mut());
            if requests.is_empty() {
                break;
            }
            for r in requests {
                match r {
                    Request::Run {
                        command,
                        args,
                        origin,
                    } => {
                        if let Reply::Done(Err(e)) = self.run(&command, args, origin) {
                            log::warn!(target: "egui_pop", "command `{command}`: {e}");
                        }
                    }
                    Request::RunIn {
                        command,
                        args,
                        origin,
                        context,
                    } => {
                        if let Reply::Done(Err(e)) = self.run_in(&command, args, origin, &context) {
                            log::warn!(target: "egui_pop", "command `{command}`: {e}");
                        }
                    }
                    Request::Enable(p, true) => {
                        if let Err(e) = self.connect(&p) {
                            log::warn!(target: "egui_pop", "plugin `{p}`: {e}");
                        }
                    }
                    Request::Enable(p, false) => {
                        self.disconnect_because(&p, "disabled");
                    }
                    Request::Rebind {
                        command,
                        keys,
                        layer,
                    } => {
                        let args = json!({ "command": command, "keys": keys, "layer": layer });
                        self.rebind_step(&command, args);
                    }
                    Request::RebindAll {
                        command,
                        keys,
                        layer,
                    } => {
                        let args = json!({ "command": command, "keys": keys, "layer": layer });
                        self.rebind_step(&command, args);
                    }
                    Request::Declare { owner, spec } => {
                        let id = spec.id.clone();
                        if let Err(e) = self.declare(&owner, spec) {
                            log::warn!(target: "egui_pop", "declaring `{id}`: {e}");
                        }
                    }
                    Request::Undeclare(id) => {
                        self.undeclare(&id);
                    }
                    Request::LoadKeymap { doc, layer } => {
                        if let Err(e) = self.load_keymap(&doc, layer) {
                            log::warn!(target: "egui_pop", "loading a keymap: {e}");
                        }
                    }
                    Request::ResetKeys { command, layer } => {
                        if let Some(owner) = layer_owner(layer) {
                            self.reg.keymap.borrow_mut().reset(&owner, layer, &command);
                            self.dirty = true;
                        }
                    }
                    Request::Workbench(change) => {
                        let what = format!("{change:?}");
                        if let Some(Outcome::Done(Err(e))) = self.handle.change_workbench(change) {
                            self.handle.workbench_refused(&what, &e);
                        }
                    }
                }
            }
        }
        if self.keymap_changed.take() {
            self.dirty = true;
        }
        if self.dirty {
            self.rebuild();
        }
    }

    /// Between frames: the theme asked for, requests, declarations, and
    /// the `On::Pass` handlers.
    ///
    /// The `On::Pass` handlers run once per pass: a second call inside
    /// the same egui pass (the same viewport and
    /// `Context::cumulative_pass_nr`) settles again (the theme asked
    /// for, requests, declarations) but does not run them. eframe calls
    /// it from its `logic` hook and [`App::show`] calls it again, so that
    /// an integration without that hook (plain egui, kittest's
    /// `build_ui`) still runs it; a host may also call it a second time
    /// after changing something (a theme, a request) so the change is in
    /// place before the pass draws. Calls between passes always run the
    /// handlers: eframe ticks the logic alone while the window is
    /// hidden, and those ticks share one pass number.
    pub fn logic(&mut self, ctx: &Context) {
        let mut again = false;
        if let Some(pass) = pass_in_progress(ctx) {
            again = self.logic_pass == Some(pass);
            self.logic_pass = Some(pass);
        }
        profiling::scope!("pop.app.logic");
        self.attach(ctx);
        // The settings changed since the last pass, said on the bus: the
        // theme, the pointer profile and the frame follow there.
        self.handle.deliver_settings();
        self.install_theme();
        self.settle();
        self.handle.feed_indicators();
        // The journal's new events to their listeners on the bus, before
        // the pass's handlers read what follows them.
        self.handle.deliver_events();
        if !again {
            // Local listeners queued by emits on other threads, in their
            // order, before the pass's handlers.
            self.handle.run_pending();
            // Passes over a point's budget since the last pass, said.
            self.handle.say_over_budget();
            self.emit(&Lifecycle::Pass);
        }
        if self.pointer.borrow().loaded.is_none() {
            // Read once; then followed by `pop.pointer.profile`.
            load_pointer_profile(
                &self.handle,
                &self.reg.keymap,
                &self.pointer,
                &self.keymap_changed,
            );
        }
        self.process_requests();
        // What the requests changed, followed before the pass draws.
        self.handle.deliver_settings();
        if self.keymap_changed.get() {
            self.process_requests();
        }
        self.publish_pointer(ctx);
        // The layout's changes noted since, said once (`pop.layout.changed`).
        self.handle.settle_layout(ctx);
        self.autosave(ctx);
    }

    /// Publishes the pointer gestures in force to the context, when the
    /// keymap or the settings changed, or the context lacks them.
    fn publish_pointer(&mut self, ctx: &Context) {
        let print = crate::pointer::settings_print(&self.handle);
        let fresh = match &self.pointer.borrow().published {
            Some((map, rebuilds, p)) => {
                *rebuilds == self.rebuilds
                    && *p == print
                    && egui_pop_core::pointer::published(ctx).is_some_and(|m| Arc::ptr_eq(&m, map))
            }
            None => false,
        };
        if fresh {
            return;
        }
        let map = Arc::new(crate::pointer::map(&self.handle, &self.reg.keymap.borrow()));
        egui_pop_core::pointer::set_shared_map(ctx, map.clone());
        self.pointer.borrow_mut().published = Some((map, self.rebuilds, print));
    }

    /// Draws the whole application in a `Ui` covering the window, after
    /// dispatching this frame's keys.
    ///
    /// Runs [`App::logic`] first, which does nothing when the host
    /// already ran it in this pass (eframe's `logic` hook).
    pub fn show(&mut self, ui: &mut Ui) {
        profiling::scope!("pop.app.show");
        let ctx = ui.ctx().clone();
        // What opens while the main window draws belongs to its group.
        let _group = crate::windows::enter_group(Some(egui::ViewportId::ROOT));
        // The style `ui` was made with: a theme installed or a light or
        // dark switch below comes after it.
        let before = ctx.global_style();
        self.logic(&ctx);
        if let Some((from, to)) = egui_pop_core::scale::changed(&ctx) {
            self.handle.publish(
                "egui_pop",
                None,
                "scale.changed",
                json!({ "viewport": "root", "from": from, "to": to }),
            );
            // Strokes are snapped for the scale: install the theme again.
            self.theme.borrow_mut().installed = None;
            self.install_theme();
        }
        // Drawn with the theme of this pass, as `Kit::of` and
        // `Tokens::of` are: else this pass mixes the variants, and what a
        // cache keeps from it stays drawn in the other one. A style the
        // host set on `ui` itself is kept.
        let now = ctx.global_style();
        if !Arc::ptr_eq(&before, &now) && Arc::ptr_eq(ui.style(), &before) {
            ui.set_style(now);
        }
        self.handle.note_window(&ctx);
        // The screens told since the last pass: `pop.screen.added`,
        // `pop.screen.removed`, the windows on a screen gone moved or docked.
        self.handle.follow_screens(&ctx);
        // The files the system says over the main window, read once.
        crate::bus::files::begin_pass(&ctx, crate::windows::WindowId::MAIN);
        // A drag begun here followed; let go, delivered (`bus::drag`).
        crate::bus::drag::begin_pass(&ctx, crate::windows::WindowId::MAIN);
        crate::workbench::forget_closed_windows(&self.handle, &ctx);
        // The system asks the main window's close: a `pop.window.close` of
        // the main window (another window moving into it when one is
        // open, ADR 0025), unless one already ran.
        if ctx.viewport_id() == egui::ViewportId::ROOT {
            self.handle.main_close_seen(&ctx);
        }
        // A dialog open in a detached panel's window blocks this one; one
        // in an application window does not.
        let app = self.handle.clone();
        app.block_window(&ctx, &|v| !crate::windows::is_app_window(&app, v));
        overlay::begin_pass(&ctx);
        self.dispatch_keys(&ctx);
        self.process_requests();
        // The main window asked to the front while a window's content
        // was drawn in it: that content goes back to a window of its own.
        self.handle.ask_home();
        self.handle.declare_windows(&ctx);
        self.handle.mark_pass_start(ui);
        if !self.handle.root_pass(ui) {
            self.outlined(ui);
        }
        let name = self.handle.name();
        let name = if name.is_empty() {
            ctx.input(|i| i.viewport().title.clone())
                .unwrap_or_default()
        } else {
            name
        };
        let handle = self.handle.clone();
        // The detached panels belong to the shell: not drawn while a
        // window's content moved into the main window.
        let mut drawn = Vec::new();
        if !handle.root_has_content() {
            crate::workbench::windows(&handle, &ctx, &name, &mut |c| {
                drawn.push(c.viewport_id());
                self.dispatch_keys(c);
            });
        }
        // A window no longer drawn takes its dispatcher with it.
        self.panel_keys.retain(|v, _| drawn.contains(v));
        handle.show_zone(ui, &zones::OVERLAYS);
        handle.show_zone(ui, &zones::WINDOW_OVERLAYS);
        // Files dropped on the main window: its `pop.files.drop`.
        crate::bus::files::end_pass(&handle, ui);
        crate::bus::drag::end_pass(&handle, &ctx);
        // A focus screen without its page, a window that painted nothing:
        // said and repaired, never left as it is.
        handle.end_shell_pass(ui);
        crate::menus::draw_popup(&ctx, &self.handle);
        a11y::live_regions(ui);
        // Interactive indicators bound to a command, activated this frame.
        for command in egui_pop_core::indicator::take_commands(&ctx) {
            self.handle.run(command, Json::Null);
        }
        // The requests asked while the panels and windows drew, heard now
        // that nothing is borrowed for the drawing (`AppHandle::ask`):
        // in this pass, after it drew. One asked by them waits for the
        // next pass's drain.
        self.handle.drain_asks();
        self.process_requests();
        // What this pass changed (a Settings row, a bound widget), said
        // and followed in it.
        self.handle.deliver_settings();
        if self.keymap_changed.get() {
            self.process_requests();
        }
    }

    /// Dispatches the keys of the window being drawn (`ctx`'s current
    /// viewport: the main window, or a detached panel's) in that window's
    /// context: its focus chain, its overlays, `window`.
    fn dispatch_keys(&mut self, ctx: &Context) {
        self.handle.follow_focus(ctx);
        let cx = self.handle.when_context();
        let v = ctx.viewport_id();
        let keys = if v == egui::ViewportId::ROOT {
            &mut self.keys
        } else {
            self.panel_keys.entry(v).or_default()
        };
        let dispatcher = keys.dispatcher(&self.handle);
        let dispatched = if self.handle.0.capturing.get() {
            Vec::new()
        } else {
            dispatcher.process(ctx, &self.reg.keymap.borrow(), &cx)
        };
        // What the debug bridge shows: the main window's, or the
        // detached window worked in.
        if v == egui::ViewportId::ROOT || self.handle.active_window() == v {
            *self.handle.0.traces.borrow_mut() = dispatcher.traces().cloned().collect();
            *self.handle.0.pending_keys.borrow_mut() = dispatcher.pending().map(|k| k.to_string());
        }
        for d in dispatched {
            // A key bound to a command no longer there is worth a
            // warning; one whose command is not enabled here is not.
            let unknown = self.reg.commands.spec(&d.command).is_none();
            if let Reply::Done(Err(e)) = self.run(&d.command, Json::Null, Origin::User) {
                if unknown {
                    log::warn!(target: "egui_pop", "{}: {e}", d.keys);
                } else {
                    log::info!(target: "egui_pop", "{}: {e}", d.keys);
                }
            }
        }
    }

    /// The shell, inside the kit's outline when the application draws
    /// the window (`window.rest.border-width`).
    fn outlined(&mut self, ui: &mut Ui) {
        if !crate::frame::own_frame(&self.handle) {
            return self.shell(ui);
        }
        let edge = egui_pop_core::frame::window_edge(ui.ctx(), &crate::window::screens());
        egui_pop_core::frame::paint_window_edge(ui.ctx(), edge);
        let outline = edge.stroke;
        if outline.width <= 0.0 {
            return self.shell(ui);
        }
        let rect = ui.max_rect();
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(rect.shrink(outline.width)),
            |ui| self.shell(ui),
        );
    }

    fn shell(&mut self, ui: &mut Ui) {
        let h = self.handle.clone();
        h.follow_zen();
        crate::zen::show(&h, ui.ctx());
        if h.main_zen() {
            // Zen mode: the centre alone, and no caption published.
            h.mark_shell_start(ui);
            egui_pop_core::frame::hide_title_bar(ui.ctx());
            crate::workbench::show(&h, ui);
            return;
        }
        // The bars hold no dock: no dragged tab is dropped there.
        let mut no_drop = Vec::new();
        if h.zone_has_blocks(&zones::TITLE) {
            // No least height: a title zone whose blocks draw nothing (the
            // system draws the frame) takes no room.
            let shown = egui::Panel::top(Id::unique("egui_pop.title"))
                .frame(egui::Frame::NONE)
                // The kit's `title-bar` draws the line under the bar.
                .show_separator_line(false)
                .min_size(0.0)
                .show(ui, |ui| {
                    focus::scope(ui, "titleBar", &[], |ui| h.show_zone(ui, &zones::TITLE));
                });
            no_drop.push(shown.response.rect);
        }
        // What is painted from here on is the shell's content: the paint
        // guard looks for it at the end of the pass.
        h.mark_shell_start(ui);
        // A wizard as a focus screen covers the page: the title bar alone
        // under it (to move or quit), no menus, status bar or centre. Not
        // while its page is not drawn (the Settings closed under it): the
        // shell is drawn then, never the title bar alone.
        if h.hidden_by_focus_screen() {
            h.workbench_mut().no_drop = no_drop;
            return;
        }
        if h.menu_bar() {
            let shown = egui::Panel::top(Id::unique("egui_pop.top")).show(ui, |ui| {
                focus::scope(ui, "topBar", &[], |ui| {
                    egui::MenuBar::new().ui(ui, |ui| {
                        // The top bar's blocks keep the width they took
                        // last pass; the menus overflow before them.
                        let reserve = TOP_BAR_RESERVE.get(ui.ctx()).unwrap_or(0.0);
                        crate::menus::bar_within(ui, &h, &MENU_MAIN, reserve);
                        let mut used = 0.0;
                        if h.zone_has_blocks(&zones::TOP_BAR) {
                            // The bar takes its whole width: the zone is
                            // measured in its own scope.
                            let start = ui.cursor().min.x;
                            ui.separator();
                            let zone = ui.scope(|ui| h.show_zone(ui, &zones::TOP_BAR));
                            used = zone.response.rect.max.x - start + ui.spacing().item_spacing.x;
                        }
                        let commands = crate::menus::has_end_items(&h, &MENU_BAR_END);
                        let blocks = h.zone_has_blocks(&zones::TOP_BAR_END);
                        if commands || blocks {
                            // At the bar's end, whatever the menus and
                            // the zone left: the commands last, the end
                            // zone's blocks before them.
                            let end = ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let mut width = 0.0;
                                    if commands {
                                        width += crate::menus::bar_end(ui, &h, &MENU_BAR_END);
                                    }
                                    if blocks {
                                        if commands {
                                            width += ui.spacing().item_spacing.x;
                                        }
                                        width += top_bar_end(ui, &h);
                                    }
                                    width
                                },
                            );
                            used += end.inner + 2.0 * ui.spacing().item_spacing.x;
                        }
                        if used != reserve {
                            TOP_BAR_RESERVE.set(ui.ctx(), used);
                            // Laid out again at once when a menu moves.
                            if crate::menus::refit_needed(&h, &MENU_MAIN, used) {
                                ui.ctx().request_repaint();
                            }
                        }
                    });
                });
            });
            no_drop.push(shown.response.rect);
        } else if h.zone_has_blocks(&zones::TOP_BAR) || h.zone_has_blocks(&zones::TOP_BAR_END) {
            let shown = egui::Panel::top(Id::unique("egui_pop.top")).show(ui, |ui| {
                focus::scope(ui, "topBar", &[], |ui| {
                    ui.horizontal(|ui| {
                        h.show_zone(ui, &zones::TOP_BAR);
                        if h.zone_has_blocks(&zones::TOP_BAR_END) {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| top_bar_end(ui, &h),
                            );
                        }
                    });
                });
            });
            no_drop.push(shown.response.rect);
        }
        if h.zone_has_blocks(&zones::STATUS_BAR) {
            let shown = egui::Panel::bottom(Id::unique("egui_pop.status")).show(ui, |ui| {
                let region = focus::Region::new("statusBar", crate::workbench::RANK_STATUS_BAR);
                focus::region(ui, &region, |ui| {
                    // One Tab stop, Left and Right between its items.
                    let axis = egui_pop_core::tab::Axis::Horizontal;
                    egui_pop_core::tab::roving(ui, "statusBar", axis, |ui| {
                        ui.horizontal(|ui| h.show_zone(ui, &zones::STATUS_BAR));
                    });
                });
            });
            no_drop.push(shown.response.rect);
        }
        h.workbench_mut().no_drop = no_drop;
        crate::workbench::show(&h, ui);
    }
}

/// Diagnostic codes recomputed by each rebuild.
/// An icon name a declaration gives, as the `icons` collector and the
/// `unknown-icon` diagnostic read it.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct DeclaredIcon {
    /// What declares it: `command`, `command (on)`, `panel`, `frame`,
    /// `status item`.
    pub surface: &'static str,
    /// The command's, panel's or frame's id.
    pub subject: String,
    pub owner: Option<OwnerId>,
    pub name: String,
    /// Whether the name is in the icon vocabulary.
    pub resolves: bool,
}

/// A command's icon names that do not resolve.
fn unknown_icons(spec: &CommandSpec) -> Vec<&str> {
    [&spec.icon, &spec.icon_on]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .filter(|n| !egui_pop_core::icon::registry::is_known(n))
        .collect()
}

/// Every icon name the commands, panels, frames (places and modes) and
/// status items declare.
pub fn declared_icons(app: &AppHandle) -> Vec<DeclaredIcon> {
    let known = |n: &str| egui_pop_core::icon::registry::is_known(n);
    let mut out = Vec::new();
    let derived = app.0.derived.borrow();
    for (spec, owner) in &derived.commands {
        // An icon set by another plugin is that plugin's.
        let owner = derived.icons_set_by.get(&spec.id).unwrap_or(owner);
        for (surface, name) in [("command", &spec.icon), ("command (on)", &spec.icon_on)] {
            if let Some(name) = name {
                out.push(DeclaredIcon {
                    surface,
                    subject: spec.id.to_string(),
                    owner: Some(owner.clone()),
                    name: name.clone(),
                    resolves: known(name),
                });
            }
        }
    }
    for (spec, owner) in &derived.panels {
        if !spec.icon.is_empty() {
            out.push(DeclaredIcon {
                surface: "panel",
                subject: spec.id.to_string(),
                owner: Some(owner.clone()),
                name: spec.icon.clone(),
                resolves: known(&spec.icon),
            });
        }
    }
    drop(derived);
    for slot in app.0.indicators.borrow().iter() {
        let (ind, _) = &slot.item;
        if let Some(name) = &ind.initial.icon {
            out.push(DeclaredIcon {
                surface: "status item",
                subject: ind.id.clone(),
                owner: Some(slot.owner.clone()),
                name: name.clone(),
                resolves: known(name),
            });
        }
    }
    for (frame, name) in crate::contexts::frame_icons(app) {
        out.push(DeclaredIcon {
            surface: "frame",
            subject: frame.to_string(),
            owner: None,
            resolves: known(&name),
            name,
        });
    }
    out
}

const RESOLUTION_CODES: &[&str] = &[
    "unknown-icon",
    "unknown-zone",
    "duplicate-block",
    "dangling-replace",
    "dangling-extend",
    "dangling-wrap",
    "dangling-after",
    "hook-order",
    "unknown-command",
    "unknown-step",
    "step-replaced-twice",
];

/// The asks made by the `on_exit` functions, and by the listeners that
/// hear them, drained before the application closes: a few rounds at
/// most, so a listener asking again each time cannot hold the exit; what
/// is left is said.
fn drain_before_exit(handle: &AppHandle) {
    const ROUNDS: usize = 8;
    for _ in 0..ROUNDS {
        if handle.drain_asks().is_empty() {
            return;
        }
    }
    let left = handle.asks_waiting();
    if left > 0 {
        log::warn!(target: "egui_pop", "{left} request(s) asked for after the drawing still wait at exit");
    }
}

#[cfg(feature = "eframe")]
impl eframe::App for App {
    fn logic(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        App::logic(self, ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show_wrapped(ui);
    }

    /// Transparent where windows are built transparent for their rounded
    /// corners: what egui leaves unpainted outside a corner shows the
    /// desktop. An opaque window ignores the alpha.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if self.handle.rounded_windows() {
            [0.0; 4]
        } else {
            // eframe's own default.
            egui::Color32::from_rgba_unmultiplied(12, 12, 12, 180).to_normalized_gamma_f32()
        }
    }

    fn on_exit(&mut self) {
        match self.exit() {
            Outcome::Done(Err(e)) => log::error!(target: "egui_pop", "saving: {e}"),
            Outcome::Vetoed { by, reason } => {
                log::warn!(target: "egui_pop", "exit step vetoed by {by}: {reason}");
            }
            Outcome::Done(Ok(_)) => {}
        }
    }
}

/// Draws the top bar's end zone (`zones::TOP_BAR_END`) in a right-to-left
/// `Ui`, its blocks left to right in the width they took last pass;
/// returns that width. The first time, the pass is drawn again once
/// measured (`Context::request_discard`), so it is never shown out of
/// place.
fn top_bar_end(ui: &mut Ui, h: &AppHandle) -> f32 {
    let height = ui.available_height();
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let known = TOP_BAR_END_WIDTH.get(ui.ctx());
    let width = known.unwrap_or(0.0);
    let r = ui.allocate_ui_with_layout(egui::vec2(width, height), layout, |ui| {
        h.show_zone(ui, &zones::TOP_BAR_END);
    });
    let took = r.response.rect.width();
    if (took - width).abs() > 0.5 {
        if known.is_none() {
            ui.ctx()
                .request_discard("the top bar's end zone was measured");
        } else {
            ui.ctx().request_repaint();
        }
    }
    TOP_BAR_END_WIDTH.set(ui.ctx(), took);
    took
}

#[cfg(test)]
mod make_tests {
    use super::*;

    /// eframe's clipboard shortcuts go off only with a plugin reading the
    /// system clipboard, or when the options have them off already; the
    /// keymap then runs the chords.
    #[cfg(all(feature = "eframe", not(target_arch = "wasm32")))]
    #[test]
    fn a_reading_clipboard_turns_eframes_clipboard_shortcuts_off() {
        struct Reading;
        impl Plugin for Reading {
            fn id(&self) -> PluginId {
                crate::clipboard::SYSTEM_PLUGIN
            }
            fn connect(&mut self, _: &mut Ctx<'_>) -> Result<(), PluginError> {
                Ok(())
            }
        }
        let mut options = eframe::NativeOptions::default();
        assert!(!App::builder().clipboard_shortcuts(&mut options));
        assert!(options.clipboard_shortcuts, "no reading backend: kept on");
        assert!(
            App::builder()
                .plugin(Reading)
                .clipboard_shortcuts(&mut options)
        );
        assert!(!options.clipboard_shortcuts);
        let mut options = eframe::NativeOptions {
            clipboard_shortcuts: false,
            ..Default::default()
        };
        assert!(App::builder().clipboard_shortcuts(&mut options));
        assert!(
            !options.clipboard_shortcuts,
            "the application's choice kept"
        );
    }

    #[test]
    fn a_failed_make_is_logged_and_published() {
        let app = App::builder().build(&Context::default()).unwrap();
        let h = app.handle().clone();
        let mark = h.last_event();
        let e: MakeError = "the kernel did not start".into();
        report_make_error(&h, e.as_ref());
        let events = h.events_since(mark);
        let ev = events.last().expect("published");
        assert_eq!(ev.name, "app.make_failed");
        assert_eq!(ev.data["error"], "the kernel did not start");
    }

    /// `make` may fail; it compiles with an error of any kind.
    #[cfg(all(feature = "eframe", not(target_arch = "wasm32")))]
    #[allow(
        dead_code,
        reason = "compiled, never called: it checks that `make` may fail with an error of any kind"
    )]
    fn fallible_make(b: AppBuilder) -> eframe::Result {
        b.run_native_with("demo", eframe::NativeOptions::default(), |app, _| {
            if app.handle().panels().is_empty() {
                return Err("nothing to show".into());
            }
            Ok(Box::new(app))
        })
    }
}

#[cfg(test)]
mod names_surface_tests {
    use super::names_surface;

    #[test]
    fn a_kind_names_its_instances_surfaces_an_exact_id_only_its_own() {
        // A surface's name, a panel's id.
        assert!(names_surface("sheet.graph", "sheet.graph"));
        assert!(names_surface("app.log", "app.log"));
        // A kind: its panel declared and its instances.
        assert!(names_surface("app.gallery", "app.gallery_2"));
        assert!(names_surface("app.gallery", "app.gallery_12"));
        assert!(!names_surface("app.gallery", "app.gallery_x"));
        assert!(!names_surface("app.gallery", "app.gallery_"));
        assert!(!names_surface("app.gallery", "app.gallery2"));
        assert!(!names_surface("app.gallery", "app.galleryx_2"));
        // An instance's id: that instance only.
        assert!(names_surface("app.gallery#2", "app.gallery_2"));
        assert!(!names_surface("app.gallery#2", "app.gallery"));
        assert!(!names_surface("app.gallery#2", "app.gallery_3"));
        // Another panel never.
        assert!(!names_surface("app.log", "app.gallery_2"));
    }
}
