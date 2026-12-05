//! Application windows: several OS windows in one process, each almost an
//! application of its own (ADR 0025).
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! The application opens a window with [`AppHandle::open_window`], giving
//! a [`WindowSpec`] and the window's content: a closure drawing it each
//! pass, which may hold `Rc` state. Each window is an egui **deferred
//! viewport**: it repaints on its own, so an idle window sleeps while
//! another animates. The windows are declared from the main window's pass
//! ([`App::show`](crate::App::show)); the main window is the root, always
//! the first window, and its content is the application's shell.
//!
//! - **The `Rc` shim.** egui asks a deferred window's callback to be
//!   `Send + Sync`. eframe runs it on the main thread, so the callback
//!   holds only the window's viewport id and finds the window and the
//!   application in a thread-local registry; it asserts (in debug builds)
//!   that it runs on the thread that opened the window. Off that thread
//!   the registry is empty and the window draws nothing.
//! - **Titles come from the content.** [`WindowUi::set_title`] names the
//!   window after what it does ("Import — card 3"), and a change reaches
//!   the system's title bar at once.
//! - **Closing.** A window's close button closes it, unless its content
//!   calls [`WindowUi::keep_open`] in the pass that sees the request
//!   ([`WindowUi::close_requested`]). Closing the main window while other
//!   windows are open does not quit: the close is cancelled and the window
//!   worked in last moves into the main window (its content, title, id,
//!   size and, where the platform tells it, position), its own window
//!   closing. Closing the last window quits.
//!   Raising the main window ([`WindowId::main`]) then sends that content
//!   back to a window of its own and draws the shell again, at the main
//!   window's own size;
//!   [`AppHandle::quit`] closes everything, moving nothing.
//! - **Geometry** is read from each window's own pass (egui's
//!   `ViewportInfo` rects stay empty for deferred windows on Wayland) and
//!   saved per window id in the persistence directory (`windows.json`),
//!   then given back when a window of that id opens again. The position
//!   only where the platform tells it (never on Wayland).
//! - **Frame.** When the application draws the frame
//!   ([`FramePlugin::own`](crate::frame::FramePlugin::own)), each window
//!   is built without the system's decorations and draws the main
//!   window's title bar (its title, minimize, maximize, close); so does a
//!   window's content moved into the main window, the shell's bar having
//!   left with the shell.
//! - **Per window:** its keys are dispatched in its own pass, with the
//!   `appWindow` context key naming it (`when: "appWindow == 'import'"`);
//!   dialogs, the palette and popup menus open over the window worked in
//!   last; a modal open in one application window blocks that window
//!   only (the main window and its detached panels block one another,
//!   as before).
//! - **Present mode.** On Wayland, a FIFO present waits on the compositor
//!   in the one UI thread and can stall every window (seen on headless
//!   mutter). [`AppBuilder::multi_window`](crate::AppBuilder::multi_window)
//!   makes `run_native` use wgpu's `AutoNoVsync` there (paced by winit's
//!   frame callbacks), keeping `AutoVsync` elsewhere; [`present_mode`]
//!   does it for an application running eframe itself.
//!
//! Where the backend has no windows of its own (the web, kittest), egui
//! embeds each window in the main one as an `egui::Window`: the same
//! content runs there.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fmt;
use std::thread::ThreadId;

use egui::{Context, Ui, Vec2, ViewportBuilder, ViewportClass, ViewportCommand, ViewportId};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::app::{AppHandle, WeakApp};
use crate::bus::{Reason, WindowKind, WindowRequest};

/// The context key naming the application window being drawn (its
/// [`WindowId`]; `main` in the main window until another moves into it).
pub const CONTEXT_APP_WINDOW: &str = "appWindow";

/// Where the windows' geometry is kept, under the persistence directory.
pub const GEOMETRY_DOC: &str = "windows";

/// An application window's id: stable across runs, as its geometry is
/// saved under it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WindowId(String);

impl WindowId {
    /// The main window's id at start.
    pub const MAIN: &'static str = "main";

    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The main window's id at start.
    pub fn main() -> Self {
        Self(Self::MAIN.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The viewport a window of this id gets when it is not the main one.
    pub(crate) fn deferred_viewport(&self) -> ViewportId {
        ViewportId::from_hash_of(("egui_pop.app_window", self.0.as_str()))
    }
}

impl fmt::Display for WindowId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for WindowId {
    fn from(s: &str) -> Self {
        Self::new(s)
    }
}

/// What a window opens with.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowSpec {
    pub id: WindowId,
    /// The first title, until the content sets its own.
    pub title: String,
    /// The inner size at its first opening (a saved size wins).
    pub size: Option<Vec2>,
    pub min_size: Option<Vec2>,
    /// Draws the main window's bars in this window too
    /// ([`WindowSpec::shell_bars`]).
    pub shell_bars: bool,
    /// Its middle is its centre area, as the main window's is
    /// ([`WindowSpec::centre_dock`]).
    pub centre_dock: bool,
}

impl WindowSpec {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: WindowId::new(id),
            title: title.into(),
            size: None,
            min_size: None,
            shell_bars: false,
            centre_dock: false,
        }
    }

    /// The window shows the main window's bars, as VS Code's windows do:
    /// its title bar holds the [`zones::CAPTION_START`] zone (the
    /// application's menu button and name, its logo), and the main menu
    /// (`app.main`) is drawn under it when the application has a menu
    /// bar ([`AppBuilder::menu_bar`]). The menus are evaluated and run in
    /// this window's context (`appWindow`): a command whose `when` holds
    /// only in another window is greyed, its tooltip naming that window.
    /// Embedded in the main window (no windows of their own), the main
    /// window's bars are already above it: none is drawn.
    ///
    /// [`zones::CAPTION_START`]: crate::zones::CAPTION_START
    /// [`AppBuilder::menu_bar`]: crate::app::AppBuilder::menu_bar
    pub fn shell_bars(mut self, on: bool) -> Self {
        self.shell_bars = on;
        self
    }

    /// The window's middle is its centre area's dock, as the main
    /// window's is: the panels docked in its centre take the whole middle,
    /// between its sides and above its bottom, and the window draws no
    /// content of its own (the `content` given at opening is not called).
    /// The centre is drawn even with no panel in it, saying so, a target
    /// for a tab dropped there. A window of panels around panels, a home
    /// window for a set of them.
    ///
    /// Without it (the default), the window's content keeps the start of
    /// the middle and its centre's panels go beside it, once one is placed
    /// there.
    pub fn centre_dock(mut self, on: bool) -> Self {
        self.centre_dock = on;
        self
    }

    pub fn size(mut self, size: impl Into<Vec2>) -> Self {
        self.size = Some(size.into());
        self
    }

    pub fn min_size(mut self, size: impl Into<Vec2>) -> Self {
        self.min_size = Some(size.into());
        self
    }
}

/// A window's place, as saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Geometry {
    /// The inner size, in points.
    pub size: [f32; 2],
    /// The outer position, when the platform tells it (not on Wayland).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<[f32; 2]>,
    #[serde(default)]
    pub maximized: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fullscreen: bool,
}

impl Geometry {
    /// The geometry kept once a pass saw `seen`: the states as seen; the
    /// normal size and position only out of maximized and full screen
    /// (a maximized window's size is its screen's); the position only
    /// where the platform tells it, else the one kept earlier stays (a
    /// run on Wayland keeps the place an X11 or Windows run saw).
    pub fn follow(kept: Option<Geometry>, seen: Geometry) -> Geometry {
        let Some(mut g) = kept else { return seen };
        g.maximized = seen.maximized;
        g.fullscreen = seen.fullscreen;
        if !seen.maximized && !seen.fullscreen {
            g.size = seen.size;
            if seen.position.is_some() {
                g.position = seen.position;
            }
        }
        g
    }
}

/// An open window, as [`AppHandle::windows`] lists it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WindowInfo {
    pub id: WindowId,
    pub title: String,
    /// The main window (the root viewport).
    pub main: bool,
    /// The window the user worked in last.
    pub active: bool,
    /// Whether the system says it has the keyboard focus (unknown until
    /// it drew once).
    pub focused: Option<bool>,
    /// Its geometry, as last seen.
    pub geometry: Option<Geometry>,
    #[serde(skip)]
    pub viewport: ViewportId,
}

/// The window being drawn, for its content.
pub struct WindowUi<'a> {
    app: &'a AppHandle,
    id: WindowId,
    title: String,
    class: ViewportClass,
    close_requested: bool,
    keep_open: bool,
    close: bool,
}

impl fmt::Debug for WindowUi<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WindowUi")
            .field("id", &self.id)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

impl<'a> WindowUi<'a> {
    pub fn id(&self) -> &WindowId {
        &self.id
    }

    pub fn app(&self) -> &'a AppHandle {
        self.app
    }

    /// The window's title now.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Names the window after what it shows; the system's title bar
    /// follows at once.
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// The user asked to close the window this pass (its close button,
    /// the system's shortcut).
    pub fn close_requested(&self) -> bool {
        self.close_requested
    }

    /// Keeps the window open after a close request (to ask a question
    /// first, then [`WindowUi::close`]).
    pub fn keep_open(&mut self) {
        self.keep_open = true;
    }

    /// Closes the window at the end of this pass.
    pub fn close(&mut self) {
        self.close = true;
    }

    /// Whether the window is drawn inside the main one (a backend without
    /// windows of its own: the web, kittest).
    pub fn embedded(&self) -> bool {
        self.class == ViewportClass::EmbeddedWindow
    }
}

/// A window's content: drawn each pass of its window.
pub type Content = Box<dyn FnMut(&mut Ui, &mut WindowUi<'_>)>;

pub(crate) struct Entry {
    pub(crate) id: WindowId,
    pub(crate) title: String,
    /// The title the system was last given.
    sent_title: Option<String>,
    /// Out of its cell while it draws.
    content: Option<Content>,
    /// The builder's first geometry, kept as is: a builder changed later
    /// would move the window.
    first: (Option<Vec2>, Option<[f32; 2]>, bool, bool),
    min_size: Option<Vec2>,
    /// [`WindowSpec::shell_bars`].
    shell_bars: bool,
    /// [`WindowSpec::centre_dock`].
    centre_dock: bool,
    pub(crate) geometry: Option<Geometry>,
    pub(crate) focused: Option<bool>,
    /// The panel focused last in this window, its own `focusedPanel`:
    /// the main window's focus never reaches it.
    pub(crate) focused_panel: Option<egui_pop_model::ids::PanelId>,
    dispatcher: Option<crate::app::WindowKeys>,
    pub(crate) closed: bool,
}

/// The main window's slot: the application's shell, or the content of a
/// window moved into it.
pub(crate) struct Root {
    pub(crate) id: WindowId,
    /// The main window's own id (`main`): its geometry is saved under it,
    /// whatever content moved in.
    pub(crate) home: WindowId,
    /// Set by the application or by the content moved in.
    pub(crate) title: Option<String>,
    sent_title: Option<String>,
    content: Option<Content>,
    pub(crate) geometry: Option<Geometry>,
    /// The main window's own title, kept while a window's content holds
    /// it, given back when the shell comes back.
    home_title: Option<String>,
    /// The minimum size of the content moved in, for its own window again.
    min_size: Option<Vec2>,
    /// Whether the content moved in shows the main window's bars.
    shell_bars: bool,
    /// Whether the window moved in has its centre dock for its middle.
    centre_dock: bool,
}

/// The application's windows.
pub(crate) struct Windows {
    pub(crate) root: Root,
    /// The windows other than the main one, in opening order.
    pub(crate) entries: Vec<Entry>,
    saved: Option<BTreeMap<String, Geometry>>,
    /// The main window was asked to its front while a window's content
    /// holds it: that content goes back to a window of its own at the
    /// main window's next pass.
    going_home: bool,
    /// The application quits ([`AppHandle::quit`]): the main window's
    /// next close quits instead of moving a window into it.
    quitting: bool,
    /// The places a `pop.window.reparent` leaves to `pop.window.place`, each
    /// under its own id.
    pub(crate) moved_places: Vec<(WindowId, Geometry)>,
    /// What a `pop.window.reparent` says once its last listener ran.
    pub(crate) moved_events: Vec<(&'static str, serde_json::Value)>,
}

impl Default for Windows {
    fn default() -> Self {
        Self {
            root: Root {
                id: WindowId::main(),
                home: WindowId::main(),
                title: None,
                sent_title: None,
                content: None,
                geometry: None,
                home_title: None,
                min_size: None,
                shell_bars: false,
                centre_dock: false,
            },
            entries: Vec::new(),
            saved: None,
            going_home: false,
            quitting: false,
            moved_places: Vec::new(),
            moved_events: Vec::new(),
        }
    }
}

impl Windows {
    pub(crate) fn entry(&self, id: &WindowId) -> Option<&Entry> {
        self.entries.iter().find(|e| &e.id == id && !e.closed)
    }

    fn entry_mut(&mut self, id: &WindowId) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|e| &e.id == id && !e.closed)
    }

    pub(crate) fn by_viewport(&self, viewport: ViewportId) -> Option<&Entry> {
        self.entries
            .iter()
            .find(|e| !e.closed && e.id.deferred_viewport() == viewport)
    }

    pub(crate) fn viewport_of(&self, id: &WindowId) -> Option<ViewportId> {
        if &self.root.id == id {
            return Some(ViewportId::ROOT);
        }
        self.entry(id).map(|e| e.id.deferred_viewport())
    }
}

thread_local! {
    /// The thread the windows were opened on (the UI thread).
    static MAIN_THREAD: Cell<Option<ThreadId>> = const { Cell::new(None) };
    /// A deferred window's viewport to its application and window.
    static REGISTRY: RefCell<BTreeMap<ViewportId, (WeakApp, WindowId)>> =
        const { RefCell::new(BTreeMap::new()) };
}

thread_local! {
    /// The window group being drawn, or the one a command runs for (its
    /// `appWindow`), or the one an agent's call names: where a dialog, a
    /// toast or the palette opened now belongs.
    static CURRENT: Cell<Option<ViewportId>> = const { Cell::new(None) };
}

/// The window group being drawn or commanded now, if one is (see
/// [`AppHandle::window_group`]).
pub(crate) fn current_group() -> Option<ViewportId> {
    CURRENT.with(Cell::get)
}

/// Puts back the group in force before [`enter_group`].
pub(crate) struct GroupGuard(Option<ViewportId>);

impl Drop for GroupGuard {
    fn drop(&mut self) {
        CURRENT.with(|c| c.set(self.0));
    }
}

/// Makes `group` the current window group until the guard drops (`None`
/// leaves the current one).
pub(crate) fn enter_group(group: Option<ViewportId>) -> GroupGuard {
    let before = current_group();
    if group.is_some() {
        CURRENT.with(|c| c.set(group));
    }
    GroupGuard(before)
}

/// A closed window's viewport leaves the shim: a pass of it finds no
/// window (and draws its last page, `paint_guard::orphan_pass`).
pub(crate) fn forget_viewport(viewport: ViewportId) {
    REGISTRY.with(|r| r.borrow_mut().remove(&viewport));
}

fn on_main_thread() -> bool {
    MAIN_THREAD.with(|m| m.get() == Some(std::thread::current().id()))
}

/// The wgpu present mode a multi-window application should use: on
/// Wayland (`WAYLAND_DISPLAY` set), `AutoNoVsync`, as a FIFO present can
/// stall every window behind one surface; `AutoVsync` elsewhere.
#[cfg(all(feature = "eframe", not(target_arch = "wasm32")))]
pub fn wanted_present_mode(wayland: bool) -> eframe::wgpu::PresentMode {
    if wayland {
        eframe::wgpu::PresentMode::AutoNoVsync
    } else {
        eframe::wgpu::PresentMode::AutoVsync
    }
}

/// Sets the options' present mode for several windows
/// ([`wanted_present_mode`], Wayland read from the environment), unless
/// the application chose one other than eframe's default. Returns the
/// mode in force.
#[cfg(all(feature = "eframe", not(target_arch = "wasm32")))]
pub fn present_mode(options: &mut eframe::NativeOptions) -> eframe::wgpu::PresentMode {
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
    if options.wgpu_options.surface.present_mode == eframe::wgpu::PresentMode::AutoVsync {
        options.wgpu_options.surface.present_mode = wanted_present_mode(wayland);
    }
    options.wgpu_options.surface.present_mode
}

impl AppHandle {
    /// Opens an application window, or brings it to the front when one of
    /// that id is open (its content is then left as it was). `content`
    /// draws it each pass of its own; it may hold `Rc` state. The main
    /// window's id (`main`, or a window moved into it) cannot be opened
    /// again.
    ///
    /// It is the `pop.window.open` request ([`AppHandle::request_window_open`])
    /// with the application (`app`) as its owner.
    pub fn open_window(
        &self,
        spec: WindowSpec,
        content: impl FnMut(&mut Ui, &mut WindowUi<'_>) + 'static,
    ) -> WindowId {
        let id = spec.id.clone();
        self.request_window_open(spec, "app", Reason::Command, content);
        id
    }

    /// The `pop.window.open` request of an application window its owner asks
    /// for (ADR 0029): opened, or, open already, brought to the front;
    /// either way its listeners run now, in their declared order (the
    /// owner's first), and `window.opened` is said after the last one
    /// when it opened. What they did, one line each. The owner (a plugin's
    /// id, `app`) is who the window's closes are asked for and whose
    /// listener on `pop.window.close` closes the state it shows.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn request_window_open(
        &self,
        spec: WindowSpec,
        owner: &str,
        reason: Reason,
        content: impl FnMut(&mut Ui, &mut WindowUi<'_>) + 'static,
    ) -> Vec<String> {
        MAIN_THREAD.with(|m| {
            if m.get().is_none() {
                m.set(Some(std::thread::current().id()));
            }
        });
        let id = spec.id.clone();
        let opened = {
            let mut w = self.windows_mut();
            if w.root.id == id || w.entry(&id).is_some() {
                false
            } else {
                self.load_geometry(&mut w);
                let saved = w.saved.as_ref().and_then(|s| s.get(id.as_str()).copied());
                let first = match saved {
                    Some(g) => (
                        Some(Vec2::from(g.size)),
                        g.position,
                        g.maximized,
                        g.fullscreen,
                    ),
                    None => (spec.size, None, false, false),
                };
                // A window of this id closed earlier is forgotten.
                w.entries.retain(|e| e.id != id);
                w.entries.push(Entry {
                    id: id.clone(),
                    title: spec.title.clone(),
                    sent_title: Some(spec.title.clone()),
                    content: Some(Box::new(content)),
                    first,
                    min_size: spec.min_size,
                    shell_bars: spec.shell_bars,
                    centre_dock: spec.centre_dock,
                    geometry: saved,
                    focused: None,
                    focused_panel: None,
                    dispatcher: Some(crate::app::WindowKeys::default()),
                    closed: false,
                });
                true
            }
        };
        if opened {
            REGISTRY.with(|r| {
                r.borrow_mut()
                    .insert(id.deferred_viewport(), (self.downgrade(), id.clone()))
            });
            self.app_window_opened(id.deferred_viewport());
        }
        // The request runs, opened or brought to the front, and
        // `window.opened` follows its last listener.
        let req = WindowRequest::new(id.as_str(), WindowKind::App, owner, reason);
        let mut did = self.ask_window_open(req);
        if !opened && self.windows_ref().entry(&id).is_some() {
            // Open already: brought to the front.
            self.raise_viewport(id.deferred_viewport(), owner);
            did.push(format!("{}: brought to the front", crate::bus::RAISE));
        }
        if opened {
            self.publish(
                "egui_pop",
                None,
                "window.opened",
                json!({ "window": id, "title": spec.title, "owner": owner, "reason": reason, "did": did }),
            );
        }
        self.egui().request_repaint_of(ViewportId::ROOT);
        did
    }

    /// Closes an application window (the main one: as its close button
    /// does, another window moving into it when one is open).
    ///
    /// A window's close is the `pop.window.close` request
    /// ([`AppHandle::request_window_close`]): its owner's state closes
    /// with it, in this call.
    pub fn close_window(&self, id: &WindowId) {
        let is_root = self.windows_mut().root.id == *id;
        if is_root {
            self.ask_main_close(Reason::Command);
            return;
        }
        self.close_entry(id, Some("app"), Reason::Command);
    }

    /// The one way an application window closes, whatever asked (its
    /// close button, its content, [`AppHandle::close_window`], the
    /// system): the `pop.window.close` request, asked by `owner` (`None`: the
    /// window's own owner, for what happens in the window itself).
    /// Whether a window was open under that id and closed.
    pub(crate) fn close_entry(&self, id: &WindowId, owner: Option<&str>, reason: Reason) -> bool {
        if self.windows_ref().entry(id).is_none() {
            return false;
        }
        let owner = match owner {
            Some(o) => o.to_string(),
            None => self
                .windows_list()
                .into_iter()
                .find(|r| r.id == id.as_str())
                .map(|r| r.owner)
                .unwrap_or_else(|| "app".to_string()),
        };
        self.request_window_close(WindowRequest::new(
            id.as_str(),
            WindowKind::App,
            owner,
            reason,
        ))
    }

    /// `pop.window.place`'s part: a closed window's place, kept to be written
    /// with the others. Whether there was one.
    pub(crate) fn keep_closing_place(&self, id: &WindowId) -> bool {
        let geometry = self
            .windows_ref()
            .entries
            .iter()
            .rev()
            .find(|e| &e.id == id)
            .and_then(|e| e.geometry);
        match geometry {
            Some(g) => {
                self.keep_geometry(id, g);
                true
            }
            None => false,
        }
    }

    /// Brings a window to the front and gives it the keyboard focus. The
    /// system may refuse: on Wayland a window cannot take the focus from
    /// another application's, and may only be marked as wanting it.
    ///
    /// The main window's own id ([`WindowId::main`]) while another
    /// window's content holds it (moved in when the main window was
    /// closed): that content goes back to a window of its own (its id,
    /// title and saved geometry), and the main window draws the
    /// application's shell again, at its next pass.
    pub fn raise_window(&self, id: &WindowId) {
        let viewport = {
            let mut w = self.windows_mut();
            if w.root.id == *id {
                Some(ViewportId::ROOT)
            } else if w.root.home == *id {
                // Asked at once below; while the content is being drawn,
                // at the main window's next pass.
                w.going_home = true;
                Some(ViewportId::ROOT)
            } else {
                w.entry(id).map(|e| e.id.deferred_viewport())
            }
        };
        // `pop.window.activate` (`command`): the registry holds it as the
        // active window, `pop.window.raise` brings it to the front.
        if let Some(v) = viewport {
            self.raise_viewport(v, "app");
        }
        if self.windows_ref().root.content.is_some() {
            self.ask_home();
        }
    }

    /// The open windows: the main one first, then the others in opening
    /// order.
    pub fn windows(&self) -> Vec<WindowInfo> {
        let active = self.active_window();
        let w = self.windows_ref();
        let root_title = w.root.title.clone().unwrap_or_else(|| self.name());
        let mut out = vec![WindowInfo {
            id: w.root.id.clone(),
            title: root_title,
            main: true,
            active: active == ViewportId::ROOT,
            focused: self.egui().input(|i| {
                i.raw
                    .viewports
                    .get(&ViewportId::ROOT)
                    .and_then(|v| v.focused)
            }),
            geometry: w.root.geometry,
            viewport: ViewportId::ROOT,
        }];
        for e in w.entries.iter().filter(|e| !e.closed) {
            let viewport = e.id.deferred_viewport();
            out.push(WindowInfo {
                id: e.id.clone(),
                title: e.title.clone(),
                main: false,
                active: active == viewport,
                focused: e.focused,
                geometry: e.geometry,
                viewport,
            });
        }
        out
    }

    /// The application window drawn in a viewport, if one is.
    pub fn window_at(&self, viewport: ViewportId) -> Option<WindowId> {
        let w = self.windows_ref();
        if viewport == ViewportId::ROOT {
            return Some(w.root.id.clone());
        }
        w.by_viewport(viewport).map(|e| e.id.clone())
    }

    /// The viewport an open application window is drawn in.
    pub fn window_viewport(&self, id: &WindowId) -> Option<ViewportId> {
        self.windows_ref().viewport_of(id)
    }

    /// The window group a viewport belongs to: an application window is
    /// a group of its own; the main window and its detached panels are
    /// the main window's (`ViewportId::ROOT`), and so is a window no
    /// longer open. A group's dialogs, toasts and palette are its own,
    /// and a modal open in it blocks it alone (`modalOpen` is per group).
    ///
    /// Where the windows are embedded in the main one (the web, kittest),
    /// they are all the main window's group.
    pub fn window_group(&self, viewport: ViewportId) -> ViewportId {
        if is_app_window(self, viewport) && !self.egui().embed_viewports() {
            viewport
        } else {
            ViewportId::ROOT
        }
    }

    /// The window a group's dialogs, toasts and palette show in: an
    /// application window itself; in the main window's group, the window
    /// of it worked in last (the main window, or a detached panel's).
    pub fn shown_in(&self, group: ViewportId) -> ViewportId {
        let group = self.window_group(group);
        if group != ViewportId::ROOT {
            return group;
        }
        let active = self.active_window();
        if self.window_group(active) == ViewportId::ROOT {
            active
        } else {
            ViewportId::ROOT
        }
    }

    /// The window group what opens now belongs to: the window being drawn,
    /// the one the running command was asked in (its `appWindow`), the
    /// one an agent's call names; else the active window's.
    pub fn current_window_group(&self) -> ViewportId {
        match current_group() {
            Some(g) => self.window_group(g),
            None => self.window_group(self.active_window()),
        }
    }

    /// The group asked for now ([`AppHandle::current_window_group`]), or,
    /// when none is, the one of the window being drawn.
    pub(crate) fn current_window_group_or(&self, drawn: ViewportId) -> ViewportId {
        self.window_group(current_group().unwrap_or(drawn))
    }

    /// The application window of a group (see [`AppHandle::window_group`]).
    pub fn window_of_group(&self, group: ViewportId) -> WindowId {
        self.window_at(self.window_group(group))
            .unwrap_or_else(|| self.windows_ref().root.id.clone())
    }

    /// Tells the overlays which windows are groups of their own.
    pub(crate) fn sync_separate_windows(&self) {
        let embedded = self.egui().embed_viewports();
        let open: Vec<ViewportId> = self
            .windows_ref()
            .entries
            .iter()
            .filter(|e| !e.closed && !embedded)
            .map(|e| e.id.deferred_viewport())
            .collect();
        egui_pop_core::overlay::set_separate_windows(&self.egui(), open);
    }

    /// The ids of the application windows shown now, the main window's
    /// (`main`) first while it shows the shell: where a panel may open.
    pub(crate) fn shown_window_ids(&self) -> Vec<String> {
        let w = self.windows_ref();
        let mut ids = Vec::new();
        if w.root.id == w.root.home {
            ids.push(WindowId::MAIN.to_string());
        } else {
            // Another window's content holds the main window.
            ids.push(w.root.id.as_str().to_string());
        }
        ids.extend(
            w.entries
                .iter()
                .filter(|e| !e.closed)
                .map(|e| e.id.as_str().to_string()),
        );
        ids
    }

    /// The application window the user worked in last (a detached
    /// panel's window counts as the main window's).
    pub fn active_app_window(&self) -> WindowId {
        let active = self.active_window();
        self.window_at(active)
            .unwrap_or_else(|| self.windows_ref().root.id.clone())
    }

    /// Sets a window's title (the content of a window usually sets its
    /// own, through [`WindowUi::set_title`]). The main window's title is
    /// the application's name until set.
    pub fn set_window_title(&self, id: &WindowId, title: impl Into<String>) {
        let title = title.into();
        let mut w = self.windows_mut();
        if w.root.id == *id {
            w.root.title = Some(title);
            drop(w);
            self.egui().request_repaint_of(ViewportId::ROOT);
        } else if let Some(e) = w.entry_mut(id) {
            e.title = title;
            let v = e.id.deferred_viewport();
            drop(w);
            self.egui().request_repaint_of(v);
        }
    }

    /// A window's geometry kept from an earlier run or seen in this one.
    pub fn window_geometry(&self, id: &WindowId) -> Option<Geometry> {
        let mut w = self.windows_mut();
        if w.root.home == *id {
            return w.root.geometry;
        }
        if let Some(e) = w.entry(id) {
            return e.geometry;
        }
        self.load_geometry(&mut w);
        w.saved.as_ref().and_then(|s| s.get(id.as_str()).copied())
    }

    pub(crate) fn windows_ref(&self) -> std::cell::Ref<'_, Windows> {
        self.0.windows.borrow()
    }

    pub(crate) fn windows_mut(&self) -> std::cell::RefMut<'_, Windows> {
        self.0.windows.borrow_mut()
    }

    fn load_geometry(&self, w: &mut Windows) {
        if w.saved.is_some() {
            return;
        }
        let saved = self
            .persist()
            .and_then(|p| std::fs::read_to_string(p.path(GEOMETRY_DOC)).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        w.saved = Some(saved);
    }

    /// Notes a window's geometry, saved a short while later.
    fn keep_geometry(&self, id: &WindowId, g: Geometry) {
        let text = {
            let mut w = self.windows_mut();
            self.load_geometry(&mut w);
            let saved = w.saved.get_or_insert_with(BTreeMap::new);
            if saved.get(id.as_str()) == Some(&g) {
                return;
            }
            saved.insert(id.to_string(), g);
            serde_json::to_string_pretty(saved).unwrap_or_default()
        };
        self.save_later(GEOMETRY_DOC, text);
    }

    /// The window a close of the main window moves into it: the one
    /// worked in last, when one is open.
    pub(crate) fn window_to_move_in(&self) -> Option<WindowId> {
        self.app_windows_by_recency()
            .into_iter()
            .map(|id| WindowId::new(&id))
            .find(|id| self.windows_ref().entry(id).is_some())
    }

    /// `pop.window.registry`'s part of a `pop.window.reparent` into the main
    /// window: `id`'s content is drawn by the main window from its next
    /// pass, which takes its geometry; its own window is no longer
    /// declared. The places each keeps are left to `pop.window.place`, what is
    /// said to the request. Whether it moved.
    pub(crate) fn move_into_root(&self, id: &WindowId) -> bool {
        let moved = {
            let mut w = self.windows_mut();
            let Some(at) = w.entries.iter().position(|e| &e.id == id && !e.closed) else {
                return false;
            };
            let e = w.entries.remove(at);
            // Each keeps its own geometry: the main window's under its own
            // id, the content moving in under its id (the main window's
            // size is not the content's).
            let kept = [
                (w.root.home.clone(), w.root.geometry),
                (e.id.clone(), e.geometry),
            ];
            // The main window takes the moved window's geometry: as last
            // seen, else as it opened.
            let geometry = e.geometry.or_else(|| {
                let (size, position, maximized, fullscreen) = e.first;
                size.map(|s| Geometry {
                    size: [s.x, s.y],
                    position,
                    maximized,
                    fullscreen,
                })
            });
            let left = std::mem::replace(&mut w.root.id, e.id.clone());
            let shell_title = w.root.title.replace(e.title.clone());
            if left == w.root.home {
                // The shell leaves: its title comes back with it.
                w.root.home_title = shell_title;
            }
            w.root.min_size = e.min_size;
            w.root.shell_bars = e.shell_bars;
            w.root.centre_dock = e.centre_dock;
            w.root.sent_title = None;
            w.root.content = e.content;
            (left, e.id, kept, geometry)
        };
        let (left, id, kept, geometry) = moved;
        if let Some(g) = geometry {
            self.apply_root_geometry(g);
        }
        REGISTRY.with(|r| r.borrow_mut().remove(&id.deferred_viewport()));
        self.sync_separate_windows();
        {
            let mut w = self.windows_mut();
            w.moved_places
                .extend(kept.into_iter().filter_map(|(at, g)| g.map(|g| (at, g))));
            w.moved_events
                .push(("window.closed", json!({ "window": left })));
            w.moved_events
                .push(("window.moved", json!({ "window": id, "to": "main" })));
        }
        self.egui().request_repaint_of(ViewportId::ROOT);
        true
    }

    /// `pop.window.place`'s part of a `pop.window.reparent`: the places the move
    /// left, each kept under its own id. How many.
    pub(crate) fn keep_moved_places(&self) -> usize {
        let places = std::mem::take(&mut self.windows_mut().moved_places);
        let n = places.len();
        for (id, g) in places {
            self.keep_geometry(&id, g);
        }
        n
    }

    /// Gives the main window a geometry, through viewport commands: the
    /// size always, the position where the platform tells positions (a
    /// geometry seen on Wayland has none), maximized or not.
    fn apply_root_geometry(&self, g: Geometry) {
        let ctx = self.egui();
        let root = ViewportId::ROOT;
        log::info!(
            target: "egui_pop::window_size",
            "the main window asked {g:?}: a window's content moved into it"
        );
        if g.fullscreen {
            ctx.send_viewport_cmd_to(root, ViewportCommand::Fullscreen(true));
            return;
        }
        ctx.send_viewport_cmd_to(root, ViewportCommand::Fullscreen(false));
        if g.maximized {
            ctx.send_viewport_cmd_to(root, ViewportCommand::Maximized(true));
            return;
        }
        ctx.send_viewport_cmd_to(root, ViewportCommand::Maximized(false));
        ctx.send_viewport_cmd_to(root, ViewportCommand::InnerSize(Vec2::from(g.size)));
        if let Some([x, y]) = g.position {
            ctx.send_viewport_cmd_to(root, ViewportCommand::OuterPosition(egui::pos2(x, y)));
        }
    }

    /// The main window's own id, whatever content it shows now: `main`.
    pub fn main_window(&self) -> WindowId {
        self.windows_ref().root.home.clone()
    }

    /// Quits the application: the main window closes, and the other
    /// windows with it, none moving into the main window as closing it
    /// does otherwise. It is the `pop.window.close` request of the main window
    /// with the reason `quit`: each other window is closed by its own
    /// `pop.window.close` (`quit`), its owner's state with it. A close vetoed
    /// (a before-hook on the `window.close` step: unsaved work) leaves the
    /// application as it was.
    pub fn quit(&self) {
        self.windows_mut().quitting = true;
        if !self.ask_main_close(Reason::Quit) {
            self.windows_mut().quitting = false;
        }
        self.egui().request_repaint_of(ViewportId::ROOT);
    }

    /// Whether [`AppHandle::quit`] was asked and its close not yet seen.
    pub fn quitting(&self) -> bool {
        self.windows_ref().quitting
    }

    /// The main window's close is seen: whether it quits
    /// ([`AppHandle::quit`] asked it), the flag being spent.
    pub(crate) fn take_quitting(&self) -> bool {
        std::mem::take(&mut self.windows_mut().quitting)
    }

    /// The main window was asked to its front while a window's content
    /// holds it ([`AppHandle::raise_window`]): the window whose content it
    /// is, the flag spent.
    pub(crate) fn take_going_home(&self) -> Option<WindowId> {
        let mut w = self.windows_mut();
        let going = std::mem::take(&mut w.going_home);
        (going && w.root.id != w.root.home && w.root.content.is_some()).then(|| w.root.id.clone())
    }

    /// `pop.window.registry`'s part of a `pop.window.reparent` out of the main
    /// window, the inverse of [`AppHandle::move_into_root`]: the content
    /// it holds goes back to a window of its own, and the main window
    /// draws the shell again. Whether one went back.
    pub(crate) fn move_out_of_root(&self) -> bool {
        let back = {
            let mut w = self.windows_mut();
            w.going_home = false;
            if w.root.id == w.root.home {
                return false;
            }
            let Some(content) = w.root.content.take() else {
                return false;
            };
            self.load_geometry(&mut w);
            let home = w.root.home.clone();
            let id = std::mem::replace(&mut w.root.id, home.clone());
            let title = w.root.title.take().unwrap_or_default();
            let home_title = w.root.home_title.take();
            w.root.title = home_title.or_else(|| Some(self.name()).filter(|n| !n.is_empty()));
            w.root.sent_title = None;
            let min_size = w.root.min_size.take();
            let shell_bars = std::mem::take(&mut w.root.shell_bars);
            let centre_dock = std::mem::take(&mut w.root.centre_dock);
            // The content's geometry was saved under its id when it moved
            // in: its window opens again with it. The main window's own was
            // saved under its id then: it takes it back.
            let saved = w.saved.as_ref().and_then(|s| s.get(id.as_str()).copied());
            let home_geometry = w.saved.as_ref().and_then(|s| s.get(home.as_str()).copied());
            let first = match saved {
                Some(g) => (
                    Some(Vec2::from(g.size)),
                    g.position,
                    g.maximized,
                    g.fullscreen,
                ),
                None => (None, None, false, false),
            };
            w.entries.retain(|e| e.id != id);
            w.entries.push(Entry {
                id: id.clone(),
                title: title.clone(),
                sent_title: Some(title.clone()),
                content: Some(content),
                first,
                min_size,
                shell_bars,
                centre_dock,
                geometry: saved,
                focused: None,
                focused_panel: None,
                dispatcher: Some(crate::app::WindowKeys::default()),
                closed: false,
            });
            (home, id, title, home_geometry)
        };
        let (home, id, title, home_geometry) = back;
        if let Some(g) = home_geometry {
            self.apply_root_geometry(g);
        }
        REGISTRY.with(|r| {
            r.borrow_mut()
                .insert(id.deferred_viewport(), (self.downgrade(), id.clone()))
        });
        self.sync_separate_windows();
        {
            let mut w = self.windows_mut();
            w.moved_events.push((
                "window.moved",
                json!({ "window": id, "from": home, "to": id, "title": title }),
            ));
            w.moved_events
                .push(("window.opened", json!({ "window": home })));
        }
        self.egui().request_repaint_of(ViewportId::ROOT);
        true
    }

    /// Whether window `id`'s middle is its centre area's dock
    /// ([`WindowSpec::centre_dock`]), in its own window or moved into the
    /// main one.
    pub(crate) fn window_centre_dock(&self, id: &WindowId) -> bool {
        let w = self.windows_ref();
        if w.root.id == *id {
            return w.root.centre_dock;
        }
        w.entry(id).is_some_and(|e| e.centre_dock)
    }

    /// Whether the main window shows a window's content moved into it
    /// rather than the application's shell.
    pub(crate) fn root_has_content(&self) -> bool {
        self.windows_ref().root.content.is_some()
    }

    /// The main window's part of the pass: its title, its geometry, and
    /// the content moved into it, if any (drawn in `ui`; `false` when the
    /// shell is to be drawn).
    pub(crate) fn root_pass(&self, ui: &mut Ui) -> bool {
        let ctx = ui.ctx().clone();
        if let Some(seen) = read_geometry(&ctx) {
            // While a window's content holds it, the geometry is that
            // window's: the main window's own stays as it was.
            let (id, g) = {
                let mut w = self.windows_mut();
                let g = if w.root.id == w.root.home {
                    let g = Geometry::follow(w.root.geometry, seen);
                    w.root.geometry = Some(g);
                    g
                } else {
                    seen
                };
                (w.root.id.clone(), g)
            };
            if ctx.input(|i| i.viewport().close_requested()) {
                self.keep_geometry(&id, g);
            }
        }
        let content = self.windows_mut().root.content.take();
        let drawn = match content {
            Some(mut content) => {
                let (id, title, bars) = {
                    let w = self.windows_ref();
                    (
                        w.root.id.clone(),
                        w.root.title.clone().unwrap_or_default(),
                        w.root.shell_bars,
                    )
                };
                let mut wui = WindowUi {
                    app: self,
                    id,
                    title,
                    class: ViewportClass::Root,
                    close_requested: false,
                    keep_open: false,
                    close: false,
                };
                // The shell's title bar left with the shell: the content
                // gets the frame an application window has.
                let title = wui.title.clone();
                let drawn_id = wui.id.clone();
                framed(ui, self, &title, bars, |ui| {
                    crate::workbench::window_areas::show(self, ui, &drawn_id, |ui| {
                        content(ui, &mut wui);
                    });
                });
                let mut w = self.windows_mut();
                // A request asked while it drew (the main window closed,
                // another window moved in) may have changed what the main
                // window holds: this content then went.
                if w.root.id == drawn_id {
                    if w.root.content.is_none() {
                        w.root.content = Some(content);
                    }
                    w.root.title = Some(wui.title);
                }
                drop(w);
                if wui.close {
                    self.ask_main_close(Reason::User);
                }
                true
            }
            None => false,
        };
        let title = {
            let w = self.windows_ref();
            w.root
                .title
                .clone()
                .filter(|t| w.root.sent_title.as_ref() != Some(t))
        };
        if let Some(t) = title {
            ctx.send_viewport_cmd(ViewportCommand::Title(t.clone()));
            self.windows_mut().root.sent_title = Some(t);
        }
        drawn
    }

    /// An application window moved to `at` by `pop.window.place` (its screen
    /// gone): its builder asks that place from now on, so the next pass
    /// does not move it back.
    pub(crate) fn app_window_moved(&self, viewport: ViewportId, at: egui::Pos2) {
        let mut w = self.windows_mut();
        if let Some(e) = w
            .entries
            .iter_mut()
            .find(|e| e.id.deferred_viewport() == viewport)
        {
            e.first.1 = Some([at.x, at.y]);
        }
    }

    /// Declares the open windows, from the main window's pass: a window
    /// not declared in a pass of its parent is closed by egui.
    pub(crate) fn declare_windows(&self, ctx: &Context) {
        if ctx.viewport_id() != ViewportId::ROOT {
            return;
        }
        let app_id = self.app_id();
        // The application draws each window's frame as the main window's
        // (`frame::window_frame`), or the system draws them all.
        let own = crate::frame::own_frame(self);
        let rounded = egui_pop_core::frame::rounding(ctx);
        let screens = crate::window::screens();
        let builders: Vec<(ViewportId, ViewportBuilder)> = {
            let mut w = self.windows_mut();
            // Not declared from this pass: the backend lets their system
            // window go, and their last page with it.
            for e in w.entries.iter().filter(|e| e.closed) {
                crate::paint_guard::closed_for_good(e.id.deferred_viewport());
            }
            w.entries.retain(|e| !e.closed);
            w.entries
                .iter()
                .map(|e| {
                    let mut b = ViewportBuilder::default()
                        .with_title(e.title.clone())
                        .with_decorations(!own);
                    // Transparent for its rounded corners.
                    if own && rounded {
                        b = b.with_transparent(true);
                    }
                    if !app_id.is_empty() {
                        b = b.with_app_id(app_id.clone());
                    }
                    let (size, pos, maximized, fullscreen) = e.first;
                    // A kept place off every screen comes back onto one.
                    let place = size.map(|s| {
                        crate::window::WindowState {
                            position: pos.map(egui::Pos2::from),
                            size: s,
                            maximized,
                            fullscreen,
                        }
                        .repair(&screens)
                    });
                    if let Some(p) = place {
                        b = b.with_inner_size(p.size);
                        if let Some(at) = p.position {
                            b = b.with_position(at);
                        }
                    }
                    if maximized {
                        b = b.with_maximized(true);
                    }
                    if fullscreen {
                        b = b.with_fullscreen(true);
                    }
                    if let Some(m) = e.min_size {
                        b = b.with_min_inner_size(m);
                    }
                    (e.id.deferred_viewport(), b)
                })
                .collect()
        };
        self.sync_separate_windows();
        for (viewport, builder) in builders {
            ctx.show_viewport_deferred(viewport, builder, move |ui, class| {
                window_pass(viewport, ui, class)
            });
        }
        // A closed window the backend still lists past the delay: shown
        // hidden for one pass (egui's backend hides it), then dropped.
        for viewport in self.watch_closed_windows(ctx) {
            ctx.show_viewport_deferred(
                viewport,
                ViewportBuilder::default().with_visible(false),
                move |ui, _| {
                    crate::paint_guard::orphan_pass(ui, viewport, "it is closed");
                },
            );
        }
    }

    /// A deferred window's keys, dispatched in its own pass with its
    /// dispatcher; the commands run before the main window's next pass,
    /// in this window's context: its own focused panel, its `appWindow`.
    fn dispatch_window_keys(&self, ctx: &Context, id: &WindowId) {
        self.follow_window_focus(ctx, id);
        let Some(mut keys) = self
            .windows_mut()
            .entry_mut(id)
            .and_then(|e| e.dispatcher.take())
        else {
            return;
        };
        let keymap = self.shared_keymap();
        let mut cx = self.when_context();
        cx.set(CONTEXT_APP_WINDOW, id.as_str());
        let dispatched = if self.capturing_keys() {
            Vec::new()
        } else {
            keys.dispatcher(self).process(ctx, &keymap, &cx)
        };
        if let Some(e) = self.windows_mut().entry_mut(id) {
            e.dispatcher = Some(keys);
        }
        for d in dispatched {
            // F6 goes through this window's regions, which only its own
            // pass knows: run here, not before the main window's pass.
            let back = if d.command == crate::workbench::CMD_NEXT_REGION {
                Some(false)
            } else if d.command == crate::workbench::CMD_PREVIOUS_REGION {
                Some(true)
            } else {
                None
            };
            if let Some(back) = back {
                let user = egui_pop_model::commands::Origin::User;
                if let Err(e) = crate::workbench::go_to_region(self, &user, back) {
                    log::debug!("F6 in window `{id}`: {e}");
                }
                continue;
            }
            self.run_in_context(d.command, serde_json::Value::Null, cx.clone());
        }
    }
}

impl AppHandle {
    /// Keeps an application window's own focused panel up with where its
    /// focus went: the last panel the pointer pressed in or a widget of
    /// which took the focus, kept while the focus goes elsewhere.
    fn follow_window_focus(&self, ctx: &Context, id: &WindowId) {
        let Some(moved) = egui_pop_core::focus::take_moved(ctx) else {
            return;
        };
        let chain = match moved {
            egui_pop_core::focus::Moved::Pressed(c) | egui_pop_core::focus::Moved::Focused(c) => c,
            egui_pop_core::focus::Moved::Left => return,
        };
        let Some(panel) = self.workbench_mut().panel_of(&chain) else {
            return;
        };
        if let Some(e) = self.windows_mut().entry_mut(id) {
            e.focused_panel = Some(panel);
        }
    }

    /// An application window's own focused panel (`None` for the main
    /// window, whose focus is the workbench's).
    pub(crate) fn window_focused_panel(
        &self,
        viewport: ViewportId,
    ) -> Option<egui_pop_model::ids::PanelId> {
        self.windows_ref()
            .by_viewport(viewport)
            .and_then(|e| e.focused_panel.clone())
    }
}

/// An application window's frame around its content, with the main
/// window's bars when it asks for them ([`WindowSpec::shell_bars`]).
fn framed(ui: &mut Ui, app: &AppHandle, title: &str, bars: bool, content: impl FnOnce(&mut Ui)) {
    crate::frame::window_frame(ui, app, title, bars, |ui| {
        if bars {
            menu_bar(ui, app);
        }
        content(ui);
    });
}

/// The main menu (`app.main`) at the top of an application window, in
/// its context, when the application has a menu bar.
fn menu_bar(ui: &mut Ui, app: &AppHandle) {
    if !app.menu_bar() {
        return;
    }
    let id = egui::Id::unique(("egui_pop.window_menu", ui.ctx().viewport_id()));
    egui::Panel::top(id).show(ui, |ui| {
        egui_pop_core::focus::scope(ui, "topBar", &[], |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                crate::menus::bar(ui, app, &crate::app::MENU_MAIN);
            });
        });
    });
}

/// Reads a window's geometry from its own pass.
fn read_geometry(ctx: &Context) -> Option<Geometry> {
    ctx.input(|i| {
        let v = i.viewport();
        let size = v
            .inner_rect
            .map(|r| r.size())
            .unwrap_or_else(|| i.viewport_rect().size());
        if size.x <= 0.0 || size.y <= 0.0 {
            return None;
        }
        Some(Geometry {
            size: [size.x, size.y],
            position: v.outer_rect.map(|r| [r.min.x, r.min.y]),
            maximized: v.maximized.unwrap_or(false),
            fullscreen: v.fullscreen.unwrap_or(false),
        })
    })
}

/// A deferred window's pass: the shim from egui's `Send + Sync` callback
/// to the application's `Rc` state, through the thread-local registry.
fn window_pass(viewport: ViewportId, ui: &mut Ui, class: ViewportClass) {
    let on_main = on_main_thread();
    debug_assert!(on_main, "an application window drawn off the UI thread");
    if !on_main {
        log::error!(target: "egui_pop", "an application window drawn off the UI thread");
        return;
    }
    let Some((weak, id)) = REGISTRY.with(|r| r.borrow().get(&viewport).cloned()) else {
        crate::paint_guard::orphan_pass(ui, viewport, "no application window has it");
        return;
    };
    let Ok(app) = weak.get() else {
        crate::paint_guard::orphan_pass(ui, viewport, "its application is gone");
        return;
    };
    // What opens while it draws (a dialog, a toast, a command asked from
    // its content) belongs to it.
    let _group = enter_group(Some(viewport));
    let ctx = ui.ctx().clone();
    let own_window = class != ViewportClass::EmbeddedWindow;
    let (content, title, bars) = {
        let mut w = app.windows_mut();
        let Some(e) = w.entry_mut(&id) else {
            drop(w);
            crate::paint_guard::orphan_pass(ui, viewport, "its window is closed");
            return;
        };
        let Some(content) = e.content.take() else {
            return;
        };
        if own_window {
            e.focused = ctx.input(|i| i.viewport().focused);
            if let Some(g) = read_geometry(&ctx) {
                e.geometry = Some(Geometry::follow(e.geometry, g));
            }
        }
        (content, e.title.clone(), e.shell_bars)
    };
    let mut content = content;
    if own_window {
        app.note_window(&ctx);
        crate::bus::files::begin_pass(&ctx, id.as_str());
        crate::bus::drag::begin_pass(&ctx, id.as_str());
        app.block_window(&ctx, &|v| v == viewport);
        egui_pop_core::overlay::begin_pass(&ctx);
        app.dispatch_window_keys(&ctx, &id);
        app.raise_in_pass(&ctx);
    }
    if let Some((from, to)) = egui_pop_core::scale::changed(&ctx) {
        app.publish(
            "egui_pop",
            None,
            "scale.changed",
            json!({ "viewport": id, "from": from, "to": to }),
        );
    }
    let close_requested = own_window && ctx.input(|i| i.viewport().close_requested());
    let mut wui = WindowUi {
        app: &app,
        id: id.clone(),
        title,
        class,
        close_requested,
        keep_open: false,
        close: false,
    };
    let mut painted = false;
    let mut fallback = false;
    if own_window {
        let title = wui.title.clone();
        framed(ui, &app, &title, bars, |ui| {
            // What the content paints, under the title bar.
            let mark = crate::paint_guard::mark(ui);
            crate::workbench::window_areas::show(&app, ui, &id, |ui| content(ui, &mut wui));
            painted = crate::paint_guard::painted_since(ui.ctx(), &mark);
        });
    } else {
        // Embedded in the main window: egui's window frame is its frame.
        crate::workbench::window_areas::show(&app, ui, &id, |ui| content(ui, &mut wui));
    }
    if own_window {
        app.show_zone(ui, &crate::zones::WINDOW_OVERLAYS);
        // Files dropped on this window: its `pop.files.drop`.
        crate::bus::files::end_pass(&app, ui);
        // A drag's target under the pointer kept; what it did said.
        crate::bus::drag::end_pass(&app, &ctx);
        // A menu opened as a popup in this window (`menus::popup_at`).
        crate::menus::draw_popup(&ctx, &app);
        // A window whose content paints nothing: said, and a page that
        // closes it.
        if app.watch_app_window(&ctx, &id, painted) && app.app_window_fallback(&ctx) {
            wui.close = true;
            fallback = true;
        }
    }
    let closing = wui.close || (close_requested && !wui.keep_open);
    let send_title = {
        let mut w = app.windows_mut();
        let Some(e) = w.entry_mut(&id) else { return };
        e.content = Some(content);
        e.title = wui.title;
        let send = (e.sent_title.as_ref() != Some(&e.title)).then(|| e.title.clone());
        if send.is_some() {
            e.sent_title = send.clone();
        }
        send
    };
    if let Some(t) = send_title
        && own_window
        && !closing
    {
        ctx.send_viewport_cmd(ViewportCommand::Title(t));
    }
    if closing {
        let reason = if fallback {
            Reason::Guard
        } else {
            Reason::User
        };
        app.close_entry(&id, None, reason);
        // The page of this pass is the one its passes until the backend
        // drops it draw again (never an empty frame).
        crate::paint_guard::keep_last_page(&ctx, viewport);
    }
    if app.has_requests() {
        ctx.request_repaint_of(ViewportId::ROOT);
    }
}

/// The application's windows, for a test or a host: whether a viewport
/// is one of an application's windows, so that a modal open there blocks
/// it alone.
pub(crate) fn is_app_window(app: &AppHandle, viewport: ViewportId) -> bool {
    viewport != ViewportId::ROOT && app.windows_ref().by_viewport(viewport).is_some()
}

/// What the `app_windows` part of the `windows` collector shows.
pub(crate) fn describe(app: &AppHandle) -> serde_json::Value {
    json!(app.windows())
}

/// Brings a window to the front: `{ "window": id }`, or, without one,
/// the next open window after the active one (cycling).
pub const CMD_SWITCH: egui_pop_model::ids::CommandId =
    egui_pop_model::ids::CommandId::from_static("window.switch");
/// Closes a window: `{ "window": id }`, or the active one.
pub const CMD_CLOSE: egui_pop_model::ids::CommandId =
    egui_pop_model::ids::CommandId::from_static("window.close");
/// A quick pick of the open windows by title, as the palette lists
/// commands: the one chosen comes to the front ([`CMD_SWITCH`]).
pub const CMD_PICK: egui_pop_model::ids::CommandId =
    egui_pop_model::ids::CommandId::from_static("window.pick");
/// The Window menu.
pub const MENU_WINDOW: egui_pop_model::ids::MenuId =
    egui_pop_model::ids::MenuId::from_static("app.menu.window");
/// The list of open windows, by title, in the Window menu.
pub const LIST_WINDOWS: &str = "app.windows";

/// The window menu and its commands, for an application opening windows
/// of its own: Window lists the open windows by title (the active one
/// ticked) and switches to one; `window.switch` and `window.close` are
/// offered to agents and the palette; `window.pick` (Switch to Window…)
/// lists the open windows in a choice with a filter field, opened in the
/// window it is asked in (with the dialogs plugin).
#[derive(Debug, Default)]
pub struct WindowsPlugin;

fn window_arg(app: &AppHandle, args: &serde_json::Value) -> Result<Option<WindowId>, String> {
    match args.get("window").and_then(|w| w.as_str()) {
        None => Ok(None),
        Some(w) => {
            let id = WindowId::new(w);
            // The main window's own id stays valid while another window's
            // content holds it: raising it brings the shell back.
            if app.window_viewport(&id).is_none() && id != app.main_window() {
                return Err(format!("no open window `{w}`"));
            }
            Ok(Some(id))
        }
    }
}

impl crate::Plugin for WindowsPlugin {
    fn id(&self) -> egui_pop_model::ids::PluginId {
        egui_pop_model::ids::PluginId::from_static("egui_pop.windows")
    }

    fn title(&self) -> String {
        "Windows".into()
    }

    fn connect(&mut self, ctx: &mut crate::Ctx<'_>) -> Result<(), crate::PluginError> {
        use egui_pop_model::commands::CommandSpec;
        use egui_pop_model::menus::MenuItem;
        ctx.command(
            CommandSpec::new(CMD_SWITCH, "Switch window", "Window")
                .description("Brings a window to the front: the one named, or the next one.")
                .args(json!({ "window": "main" })),
            |call| {
                let app = call.app;
                let id = match window_arg(app, call.args)? {
                    Some(id) => id,
                    None => {
                        let open = app.windows();
                        let at = open.iter().position(|w| w.active).unwrap_or(0);
                        open[(at + 1) % open.len()].id.clone()
                    }
                };
                app.raise_window(&id);
                Ok(json!({ "window": id }))
            },
        )?
        .command(
            CommandSpec::new(CMD_CLOSE, "Close window", "Window")
                .description("Closes a window: the one named, or the active one.")
                .args(json!({ "window": "main" })),
            |call| {
                let app = call.app;
                let id = window_arg(app, call.args)?.unwrap_or_else(|| app.active_app_window());
                app.close_window(&id);
                Ok(json!({ "window": id }))
            },
        )?;
        ctx.command(
            CommandSpec::new(CMD_PICK, "Switch to window…", "Window")
                .description("Lists the open windows by title; the one chosen comes to the front."),
            |call| {
                let app = call.app;
                let dialogs = app
                    .service(&crate::dialogs::DIALOGS)
                    .ok_or("no dialogs plugin")?;
                // The others first, in their order: Enter goes to
                // another window; the active one last.
                let mut open = app.windows();
                open.sort_by_key(|w| w.active);
                let options = open
                    .iter()
                    .map(|w| crate::dialogs::ChooseOption::new(&w.title, json!(w.id)))
                    .collect();
                let id = dialogs.open(
                    crate::dialogs::Choose::with_options("Switch to window", options, CMD_SWITCH)
                        .value_key("window"),
                );
                Ok(json!({ "dialog": id, "windows": open.len() }))
            },
        )?;
        ctx.submenu(crate::app::MENU_MAIN, "2_window", 0, MENU_WINDOW, "Window")?;
        ctx.menu_item(MenuItem::command(MENU_WINDOW, "0_pick", 0, CMD_PICK))?;
        ctx.menu_item(MenuItem::command(MENU_WINDOW, "1_close", 0, CMD_CLOSE))?;
        ctx.menu_item(MenuItem::list(MENU_WINDOW, "2_windows", 0, LIST_WINDOWS))?;
        ctx.list_provider(LIST_WINDOWS, |app, _| {
            app.windows()
                .into_iter()
                .map(|w| {
                    crate::menus::ListItem::new(&w.title, CMD_SWITCH, json!({ "window": w.id }))
                        .checked(w.active)
                })
                .collect()
        });
        Ok(())
    }
}
