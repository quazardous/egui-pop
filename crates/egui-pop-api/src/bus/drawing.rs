//! The panel being drawn: a scope egui-pop holds around each panel's
//! draw, so what runs inside it (an emit, a listener, an ask, a sink of
//! the bus's trace tap) knows which panel, window and topology it runs
//! for.
//!
//! The scope is a thread-local stack, as [`super::asking`] is: a panel
//! drawn inside another's draw (a palette's preview) is the innermost.
//! An observer of the bus reads it from its sink, which the kernel calls
//! on the emitting thread ([`trace`](super::trace)):
//!
//! ```ignore
//! use egui_pop_api::bus::BusTrace;
//! let guard = app.bus().trace().unwrap().observe(|event| {
//!     if let Some(drawing) = egui_pop_api::bus::drawing_panel() {
//!         // `event` was made while `drawing.panel` was drawn.
//!     }
//! });
//! ```
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use egui::ViewportId;
use egui_pop_model::ids::PanelId;

use crate::app::{AppHandle, WeakApp};

/// Says which topology an application puts a panel in
/// ([`AppHandle::set_panel_topology`]): the panel, the window holding it
/// ([`DrawingPanel::window`]).
pub type TopologyOf = dyn Fn(&AppHandle, &PanelId, Option<&PanelId>) -> Option<String>;

/// The application's [`TopologyOf`], kept in its locals.
#[derive(Default)]
pub(crate) struct Topologies(RefCell<Option<Rc<TopologyOf>>>);

thread_local! {
    /// The panels being drawn on this thread, innermost last.
    static DRAWING: RefCell<Vec<DrawingPanel>> = const { RefCell::new(Vec::new()) };
}

/// A panel being drawn ([`drawing_panel`]).
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
#[derive(Clone)]
pub struct DrawingPanel {
    panel: PanelId,
    window: Option<PanelId>,
    viewport: ViewportId,
    app: WeakApp,
}

impl fmt::Debug for DrawingPanel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DrawingPanel")
            .field("panel", &self.panel)
            .field("window", &self.window)
            .field("viewport", &self.viewport)
            .finish_non_exhaustive()
    }
}

impl DrawingPanel {
    /// The panel: an instance with its number (`kind#2`).
    pub fn panel(&self) -> &PanelId {
        &self.panel
    }

    /// The window of the layout holding it, named by its first panel;
    /// `None` for the main window.
    pub fn window(&self) -> Option<&PanelId> {
        self.window.as_ref()
    }

    /// The egui viewport drawing it.
    pub fn viewport(&self) -> ViewportId {
        self.viewport
    }

    /// The topology the application puts it in
    /// ([`AppHandle::set_panel_topology`]); `None` when the application
    /// says none, or has no topologies. Asked when read, not while drawing.
    pub fn topology(&self) -> Option<String> {
        let app = self.app.get().ok()?;
        let of = app.local::<Topologies>().0.borrow().clone()?;
        of(&app, &self.panel, self.window.as_ref())
    }

    /// The application drawing it, while it lives.
    pub fn app(&self) -> Option<AppHandle> {
        self.app.get().ok()
    }
}

/// The panel being drawn on this thread now, innermost first; `None`
/// outside a panel's draw.
///
/// <div class="warning">Experimental: may change in any release
/// (docs/stability.md).</div>
pub fn drawing_panel() -> Option<DrawingPanel> {
    DRAWING.with_borrow(|d| d.last().cloned())
}

/// Holds a panel as [`drawing_panel`] until dropped, even by a panic.
pub(crate) struct Drawing(());

impl Drawing {
    pub(crate) fn enter(
        app: &AppHandle,
        panel: &PanelId,
        window: Option<PanelId>,
        viewport: ViewportId,
    ) -> Drawing {
        DRAWING.with_borrow_mut(|d| {
            d.push(DrawingPanel {
                panel: panel.clone(),
                window,
                viewport,
                app: app.downgrade(),
            })
        });
        Drawing(())
    }
}

impl Drop for Drawing {
    fn drop(&mut self) {
        DRAWING.with_borrow_mut(|d| d.pop());
    }
}

impl AppHandle {
    /// Says which topology the application puts a panel in, for
    /// [`DrawingPanel::topology`]: given the panel and the window holding
    /// it, a name of the application's (a group of panels working
    /// together), or `None`. Called only when a reader asks.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn set_panel_topology(
        &self,
        of: impl Fn(&AppHandle, &PanelId, Option<&PanelId>) -> Option<String> + 'static,
    ) {
        *self.local::<Topologies>().0.borrow_mut() = Some(Rc::new(of));
    }
}
