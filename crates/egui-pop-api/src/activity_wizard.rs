//! The activity wizard: a window of its own, non-modal, that walks one
//! task through declared steps, each showing registered panels in fixed
//! regions (an import: its sources, then the photos, then the options).
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! It is one of the two kinds of wizard. The other, small and
//! window-modal, is the admin forms' sheet wizard
//! ([`Admin::open_sheet_wizard`](crate::admin::Admin::open_sheet_wizard)):
//! a few steps of form fields over the window it was opened from. An
//! activity wizard hosts panels instead, and stays open beside the other
//! windows while the person works in it.
//!
//! - **Steps.** A bar on top names each step, the one shown selected,
//!   and says "Step n of m, title" to assistive technology as it changes.
//!   The footer holds Cancel on the left; Finish (or Next) and Back on the
//!   right. Next and Finish wait for the step to be ready
//!   ([`ActivityHooks::ready`]); the reason it is not shows beside them.
//! - **Fixed regions.** Each step places panels in its regions (start
//!   side, centre, end side, bottom). A region is no dock: it has no tab
//!   to drag, refuses a tab dropped on it, and its panel cannot be moved
//!   out. While the wizard is open, the panels it hosts are held:
//!   `pop.panel.open` of one of them is refused (the wizard's window is
//!   raised instead), and a panel asked from the wizard's window opens in
//!   the main window, never in the wizard's.
//! - **Nothing is committed before Finish.** Finish calls
//!   [`ActivityHooks::finish`], where the application writes what the
//!   wizard prepared (or hands the run to its jobs); an error keeps the
//!   wizard open with its reason. Cancel, Escape or the window's close
//!   button call [`ActivityHooks::cancel`] and write nothing.
//!
//! Open one in a window of its own with
//! [`AppHandle::open_activity_wizard`], or draw [`ActivityWizard::show`]
//! inside a window the application already owns.

use std::cell::RefCell;
use std::collections::BTreeMap;

use egui::{Align, Key, Ui};
use egui_pop_core::a11y;
use egui_pop_core::note::Note;
use egui_pop_core::strings::{self, Arg};
use egui_pop_core::theme::Tokens;
use egui_pop_model::ids::PanelId;
use egui_pop_model::panels::Area;

use crate::app::AppHandle;
use crate::strings as txt;
use crate::windows::{WindowId, WindowSpec};

/// What the application does at the wizard's moments.
pub trait ActivityHooks {
    /// Whether the person may leave step `step` forward (Next, Finish);
    /// `Err` with the reason, shown beside the greyed button. Ready by
    /// default.
    fn ready(&mut self, _app: &AppHandle, _step: &str) -> Result<(), String> {
        Ok(())
    }

    /// The step shown changed to `step` (Next, Back, or a step chosen in
    /// the bar).
    fn entered(&mut self, _app: &AppHandle, _step: &str) {}

    /// Finish: the one moment the application commits what the wizard
    /// prepared. `Ok` ends the wizard; `Err` keeps it open with the
    /// reason.
    fn finish(&mut self, app: &AppHandle) -> Result<(), String>;

    /// Cancel, Escape or the window closed: nothing is committed.
    fn cancel(&mut self, _app: &AppHandle) {}
}

/// A region of a step, holding one registered panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedRegion {
    /// Where it sits: a side, the bottom, or the centre (the rest).
    pub place: Area,
    pub panel: PanelId,
}

/// A step: its id, its title in the bar, and its regions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityStep {
    pub id: String,
    pub title: String,
    pub regions: Vec<FixedRegion>,
}

impl ActivityStep {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            regions: Vec::new(),
        }
    }

    /// Places `panel` in the step's region `place`; one panel per place,
    /// the last given wins.
    pub fn region(mut self, place: Area, panel: PanelId) -> Self {
        self.regions.retain(|r| r.place != place);
        self.regions.push(FixedRegion { place, panel });
        self
    }

    fn panel_at(&self, place: Area) -> Option<&PanelId> {
        (self.regions.iter())
            .find(|r| r.place == place)
            .map(|r| &r.panel)
    }
}

/// How a wizard ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WizardEnd {
    /// Finish ran and the application committed.
    Finished,
    /// Cancelled: nothing was committed.
    Cancelled,
}

/// An activity wizard: its steps, where it stands, and the application's
/// hooks.
pub struct ActivityWizard {
    id: String,
    title: String,
    steps: Vec<ActivityStep>,
    finish_verb: Option<String>,
    at: usize,
    /// Why the last Finish was refused; cleared by the next move.
    refused: Option<String>,
    ended: Option<WizardEnd>,
    hooks: Box<dyn ActivityHooks>,
}

impl std::fmt::Debug for ActivityWizard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActivityWizard")
            .field("id", &self.id)
            .field("steps", &self.steps)
            .field("at", &self.at)
            .field("ended", &self.ended)
            .finish_non_exhaustive()
    }
}

impl ActivityWizard {
    /// A wizard named `id` (its window's id when it opens in one), titled
    /// `title`, with no step yet.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        hooks: impl ActivityHooks + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            steps: Vec::new(),
            finish_verb: None,
            at: 0,
            refused: None,
            ended: None,
            hooks: Box::new(hooks),
        }
    }

    /// Adds a step after the others.
    pub fn step(mut self, step: ActivityStep) -> Self {
        self.steps.push(step);
        self
    }

    /// The Finish button's word ("Import"); "Finish" by default.
    pub fn finish_verb(mut self, verb: impl Into<String>) -> Self {
        self.finish_verb = Some(verb.into());
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn steps(&self) -> &[ActivityStep] {
        &self.steps
    }

    /// The step shown, from 0.
    pub fn at(&self) -> usize {
        self.at
    }

    /// The id of the step shown.
    pub fn step_id(&self) -> Option<&str> {
        self.steps.get(self.at).map(|s| s.id.as_str())
    }

    /// How it ended, once it did.
    pub fn ended(&self) -> Option<WizardEnd> {
        self.ended
    }

    /// The hooks given, for the application to read back its state.
    pub fn hooks_mut(&mut self) -> &mut dyn ActivityHooks {
        self.hooks.as_mut()
    }

    fn last(&self) -> bool {
        self.at + 1 >= self.steps.len()
    }

    /// Whether the step shown lets the person go forward; the reason
    /// otherwise.
    pub fn ready(&mut self, app: &AppHandle) -> Result<(), String> {
        let Some(step) = self.step_id().map(str::to_string) else {
            return Ok(());
        };
        self.hooks.ready(app, &step)
    }

    /// Next: to the following step, when the one shown is ready.
    pub fn next(&mut self, app: &AppHandle) -> Result<(), String> {
        if self.ended.is_some() || self.last() {
            return Err("no step after this one".into());
        }
        self.ready(app)?;
        self.go(app, self.at + 1);
        Ok(())
    }

    /// Back: to the step before; nothing is undone, what was chosen stays.
    pub fn back(&mut self, app: &AppHandle) -> Result<(), String> {
        if self.ended.is_some() || self.at == 0 {
            return Err("no step before this one".into());
        }
        self.go(app, self.at - 1);
        Ok(())
    }

    /// Shows step `index` directly: any step before the one shown, or
    /// after it when every step in between is ready.
    pub fn go_to(&mut self, app: &AppHandle, index: usize) -> Result<(), String> {
        if self.ended.is_some() || index >= self.steps.len() {
            return Err(format!("no step {index}"));
        }
        while self.at < index {
            self.next(app)?;
        }
        if index < self.at {
            self.go(app, index);
        }
        Ok(())
    }

    fn go(&mut self, app: &AppHandle, index: usize) {
        self.at = index;
        self.refused = None;
        if let Some(step) = self.step_id().map(str::to_string) {
            self.hooks.entered(app, &step);
        }
    }

    /// Finish, on the last step once it is ready: the application commits
    /// ([`ActivityHooks::finish`]). Refused, the wizard stays open with
    /// the reason.
    pub fn finish(&mut self, app: &AppHandle) -> Result<(), String> {
        if self.ended.is_some() {
            return Err("the wizard has ended".into());
        }
        if !self.last() {
            return Err("Finish waits for the last step".into());
        }
        self.ready(app)?;
        match self.hooks.finish(app) {
            Ok(()) => {
                self.end(app, WizardEnd::Finished);
                Ok(())
            }
            Err(e) => {
                self.refused = Some(e.clone());
                Err(e)
            }
        }
    }

    /// Cancel: nothing is committed ([`ActivityHooks::cancel`]).
    pub fn cancel(&mut self, app: &AppHandle) {
        if self.ended.is_none() {
            self.hooks.cancel(app);
            self.end(app, WizardEnd::Cancelled);
        }
    }

    fn end(&mut self, app: &AppHandle, how: WizardEnd) {
        self.ended = Some(how);
        release(app, &self.id);
    }

    /// Draws the wizard filling `ui`: the step bar, the step's regions,
    /// the footer. `window` is the window it is drawn in: the panels it
    /// hosts are held there while it is open. How it ended, in the pass it
    /// did.
    pub fn show(&mut self, ui: &mut Ui, app: &AppHandle, window: &WindowId) -> Option<WizardEnd> {
        if let Some(end) = self.ended {
            return Some(end);
        }
        hold(app, &self.id, window, &self.steps);
        let ctx = ui.ctx().clone();
        let space = Tokens::of(&ctx).space.m;
        let wid = self.id.clone();
        let salt = |part: &str| egui::Id::unique(("egui_pop.activity_wizard", wid.as_str(), part));
        egui::Panel::top(salt("steps")).show(ui, |ui| {
            ui.add_space(space * 0.5);
            self.step_bar(ui, app);
            ui.add_space(space * 0.5);
        });
        egui::Panel::bottom(salt("footer")).show(ui, |ui| {
            ui.add_space(space * 0.5);
            self.footer(ui, app);
            ui.add_space(space * 0.5);
        });
        if self.ended.is_none() {
            self.regions(ui, app);
        }
        if self.ended.is_none()
            && !app.keys_captured()
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape))
        {
            self.cancel(app);
        }
        self.ended
    }

    /// The bar of steps: each step a selectable button, numbered; a step
    /// after one not ready is greyed.
    fn step_bar(&mut self, ui: &mut Ui, app: &AppHandle) {
        let ctx = ui.ctx().clone();
        let count = self.steps.len();
        let here = self
            .steps
            .get(self.at)
            .map_or_else(String::new, |s| s.title.clone());
        let position = strings::tr_with(
            &ctx,
            &txt::ADMIN_WIZARD_STEP_OF,
            &[
                ("n", (self.at + 1).into()),
                ("count", count.into()),
                ("title", Arg::Str(&here)),
            ],
        );
        let said = egui::Id::unique(("egui_pop.activity_wizard.said", self.id.as_str()));
        if ctx.data(|d| d.get_temp::<String>(said)).as_deref() != Some(position.as_str()) {
            ctx.data_mut(|d| d.insert_temp(said, position.clone()));
            a11y::announce(&ctx, position.clone(), a11y::Politeness::Polite);
        }
        let ready = self.ready(app).is_ok();
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            for (i, step) in self.steps.iter().enumerate() {
                if i > 0 {
                    ui.weak("›");
                }
                let reachable = i <= self.at || (i == self.at + 1 && ready);
                let r = ui.add_enabled(
                    reachable,
                    egui::Button::selectable(i == self.at, format!("{}. {}", i + 1, step.title)),
                );
                if r.clicked() && i != self.at {
                    chosen = Some(i);
                }
            }
        });
        if let Some(i) = chosen {
            let _ = self.go_to(app, i);
        }
    }

    /// Cancel on the left; Finish or Next, then Back, on the right.
    fn footer(&mut self, ui: &mut Ui, app: &AppHandle) {
        let ctx = ui.ctx().clone();
        let blocking = self.ready(app).err();
        let last = self.last();
        ui.horizontal(|ui| {
            if ui
                .button(strings::tr(&ctx, &txt::ADMIN_WIZARD_CANCEL))
                .clicked()
            {
                self.cancel(app);
                return;
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let label = if last {
                    (self.finish_verb.clone())
                        .unwrap_or_else(|| strings::tr(&ctx, &txt::ADMIN_WIZARD_FINISH))
                } else {
                    strings::tr(&ctx, &txt::ADMIN_WIZARD_NEXT)
                };
                let on = blocking.is_none();
                let r = ui.add_enabled(on, egui::Button::new(&label).selected(true));
                let reason = blocking.clone().or_else(|| self.refused.clone());
                if r.clicked() {
                    let _ = if last {
                        self.finish(app)
                    } else {
                        self.next(app)
                    };
                } else if !on && let Some(reason) = &reason {
                    r.on_disabled_hover_text(reason);
                }
                if self.at > 0
                    && ui
                        .button(strings::tr(&ctx, &txt::ADMIN_WIZARD_BACK))
                        .clicked()
                {
                    let _ = self.back(app);
                }
                if let Some(reason) = reason {
                    Note::error(reason).compact().show(ui);
                }
            });
        });
    }

    /// The step's regions: sides and bottom around the centre, each its
    /// panel drawn in place, with no tab to drag and no drop target.
    fn regions(&self, ui: &mut Ui, app: &AppHandle) {
        let Some(step) = self.steps.get(self.at) else {
            return;
        };
        let size = ui.available_size();
        let salt = |area: Area| {
            egui::Id::unique((
                "egui_pop.activity_wizard.region",
                self.id.as_str(),
                step.id.as_str(),
                crate::workbench::area_name(area),
            ))
        };
        let region = |ui: &mut Ui, area: Area, panel: &PanelId| {
            let name = format!("region.wizard.{}", crate::workbench::area_name(area));
            let r = egui_pop_core::focus::Region::new(name, 0);
            egui_pop_core::focus::region(ui, &r, |ui| app.show_panel(ui, panel));
        };
        if let Some(p) = step.panel_at(Area::StartSide) {
            egui::Panel::left(salt(Area::StartSide))
                .resizable(true)
                .default_size((size.x * 0.22).max(180.0))
                .show(ui, |ui| region(ui, Area::StartSide, p));
        }
        if let Some(p) = step.panel_at(Area::EndSide) {
            egui::Panel::right(salt(Area::EndSide))
                .resizable(true)
                .default_size((size.x * 0.25).max(200.0))
                .show(ui, |ui| region(ui, Area::EndSide, p));
        }
        if let Some(p) = step.panel_at(Area::Bottom) {
            egui::Panel::bottom(salt(Area::Bottom))
                .resizable(true)
                .default_size((size.y * 0.25).max(100.0))
                .show(ui, |ui| region(ui, Area::Bottom, p));
        }
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(p) = step.panel_at(Area::Center) {
                region(ui, Area::Center, p);
            }
        });
    }
}

/// The panels held by open activity wizards: panel → (wizard, window).
#[derive(Default)]
struct Held(RefCell<BTreeMap<PanelId, (String, WindowId)>>);

/// Holds every panel of `steps` for wizard `wizard` in `window`.
fn hold(app: &AppHandle, wizard: &str, window: &WindowId, steps: &[ActivityStep]) {
    let held = app.local::<Held>();
    let mut held = held.0.borrow_mut();
    for r in steps.iter().flat_map(|s| &s.regions) {
        held.entry(r.panel.clone())
            .or_insert_with(|| (wizard.to_string(), window.clone()));
    }
}

/// Lets go of wizard `wizard`'s panels.
fn release(app: &AppHandle, wizard: &str) {
    let held = app.local::<Held>();
    held.0.borrow_mut().retain(|_, (w, _)| w != wizard);
}

/// Lets go of the panels of wizards whose window is gone (closed
/// without the wizard seeing it).
fn forget_closed(app: &AppHandle) {
    let shown: Vec<WindowId> = app.windows().into_iter().map(|w| w.id).collect();
    let held = app.local::<Held>();
    held.0.borrow_mut().retain(|_, (_, w)| shown.contains(w));
}

/// Whether one of these windows shows an activity wizard.
fn wizard_window(app: &AppHandle, window: &str) -> bool {
    forget_closed(app);
    let held = app.local::<Held>();
    let held = held.0.borrow();
    held.values().any(|(_, w)| w.as_str() == window)
}

impl AppHandle {
    /// Opens `wizard` in a window of its own (`spec`; its id should be the
    /// wizard's), or brings it to the front when open. Closing the window
    /// cancels it; it closes once it ends.
    pub fn open_activity_wizard(&self, spec: WindowSpec, wizard: ActivityWizard) -> WindowId {
        let mut wizard = wizard;
        let title = wizard.title.clone();
        let spec = WindowSpec {
            title: if spec.title.is_empty() {
                title
            } else {
                spec.title
            },
            ..spec
        };
        self.open_window(spec, move |ui, w| {
            let app = w.app().clone();
            if w.close_requested() {
                wizard.cancel(&app);
            }
            let id = w.id().clone();
            if wizard.show(ui, &app, &id).is_some() {
                w.close();
            }
        })
    }

    /// The window of the activity wizard holding `panel`, while one does.
    pub fn wizard_holding(&self, panel: &PanelId) -> Option<WindowId> {
        forget_closed(self);
        let held = self.local::<Held>();
        let held = held.0.borrow();
        held.get(panel).map(|(_, w)| w.clone())
    }

    /// Whether `window` shows an activity wizard: its regions are fixed,
    /// so a panel asked from it opens in the main window.
    pub fn is_wizard_window(&self, window: &str) -> bool {
        wizard_window(self, window)
    }
}
