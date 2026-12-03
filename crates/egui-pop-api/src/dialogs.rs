//! Dialogs, as a plugin ([`DialogsPlugin`], in `DefaultPlugins`): a
//! question before an action ([`Confirm`]), a form of typed fields
//! ([`Form`], from value descriptors), a choice among options, each
//! answering a value of its own, with a filter field ([`Choose`]), a
//! notice to acknowledge ([`Info`]), and a dialog with a body of its own
//! ([`Custom`], opened with [`Dialogs::open_custom`]). They queue, one
//! shown at a time, modal, drawn from the theme's tokens.
//!
//! A dialog belongs to the window it was opened from (ADR 0025): the
//! application window being drawn, or the one whose command opened it
//! (its `appWindow`), else the active one. Each application window has
//! its own queue, one dialog shown at a time in each, and a dialog blocks
//! its own window only: the main window and an application window each
//! answer their own. In the main window's group, a dialog comes up over
//! the window of it the user worked in last
//! ([`AppHandle::active_window`]): a detached panel's window when the
//! dialog was opened from there, the main window otherwise, or once that
//! window is closed; it blocks the main window and its detached panels
//! (their keys dropped, a backdrop over them; a click there brings the
//! dialog's window to the front). A dialog whose application window
//! closes is cancelled with it, as a file choice asked from there is; one
//! whose window moves into the main window (the main window closed while
//! it was open) goes to the main window's queue.
//!
//! A dialog is a popup on the bus (ADR 0029): coming up, it asks its
//! `pop.popup.open` (`dialog:<id>`, owned by the plugin that opened it or by
//! this one, its parent the window of its group); answered, cancelled, or
//! its plugin gone, its `pop.popup.close`. Its window closing asks that
//! `pop.popup.close` (`parent-closed`), and this plugin's listener on it
//! ([`POPUP_LISTENER`]) cancels the dialog in that call; the dialogs still
//! waiting in that window's queue are cancelled by [`CANCEL_ON_CLOSE`], a
//! listener of `pop.window.close`. The dialogs' block is in the `WINDOW_OVERLAYS` zone, drawn in
//! every window.
//!
//! [`Dialogs::current`], [`Dialogs::answer`] and the `dialogs` collector
//! address the dialog shown in the current window group (the one being
//! drawn, or commanded, or an agent's call names), else the first one
//! queued.
//!
//! A custom dialog is a host of the mount contract (ADR 0013): its body
//! is drawn by a closure kept on the application's side (the queue
//! stays `Clone` and `Send`), in a size of the dialog's own, in a
//! `dialog` focus scope and a fault boundary, every frame (the body's
//! components keep draining their workers' queues). It keeps every
//! dialog rule: the primary button says what it does, Enter accepts and
//! Escape cancels, steps, the debug bridge, movable, closable, the
//! backdrop. Keys the body claims ([`Custom::claims`], from its
//! component's `Mountable`) go to it first: when it claims Enter,
//! Ctrl+Enter accepts; when it claims Escape, Escape goes to the body
//! while it has something to cancel ([`CustomPass::claim_escape`], a
//! drag), and cancels the dialog otherwise. Its values
//! ([`CustomPass::value`]) are merged into the command's arguments; the
//! `dialogs` collector shows its description ([`CustomPass::describe`])
//! and answers it as a form.
//!
//! Rules: the primary button says what it does ("Delete 3 images", never
//! "OK"); a dangerous one is styled as such and the focus starts on
//! Cancel; Enter accepts (except a danger), Escape cancels. Accepting
//! runs the dialog's command (through the host) with its arguments, the
//! form's values and the choice merged in.
//!
//! No header band and no close button by default: Cancel and Escape are
//! the way out. A dialog opened as [`DialogSpec::closable()`] (or every
//! dialog, with the `dialogs.closable` setting) has a ✕ at the right end
//! of its title row, named "Close", which is Escape: the same cancel,
//! through the same step and hooks, refused when Escape is.
//!
//! A notice and a confirmation have a Copy button in their bottom left
//! corner (left out with `.copyable(false)`): it puts their title and
//! text on the clipboard, then their [`Details`], key-value lines for a
//! bug report, under a separator. The details stay off screen, or show
//! in a collapsed "Details" section ([`DetailsMode`]; shown by default
//! on an error, [`Info::error`]).
//!
//! A dialog opened as [`DialogSpec::movable()`] (or every dialog, with
//! the `dialogs.movable` setting) has a header band instead of its title
//! row: its own tone, a separator, the move cursor, the ✕ when it is
//! closable. Dragging the band moves the dialog, kept inside the window
//! (again when the window is resized); a double click on it centres it
//! again; the `dialogs.move` command (Alt+F7) moves it with the arrow
//! keys (Shift for bigger steps), Enter keeping the place and Escape
//! putting it back. A dialog comes up centred, or where it was left when
//! opened with [`DialogSpec::remember_position()`] (kept per key in the
//! host's store, under `ui/dialogs/<key>`).
//!
//! Its backdrop ([`Backdrop`]) dims the interface (`Dim`, the
//! `backdrop.opacity` token's strength, fading while the dialog is
//! dragged) or leaves it untouched (`Clear`, for a dialog previewing its
//! effect on the image); the dialog stays modal either way, and a click
//! on the backdrop never closes it.
//!
//! A form's path field (a descriptor made with `Descriptor::path`) has a
//! Browse button: the file chooser ([`crate::files`]: the system's, or
//! the in-app picker), its result written into the field when it comes;
//! without the files plugin, the in-app picker inside the dialog.
//!
//! Every open dialog is data: the debug bridge's `dialogs` collector
//! shows the current one (a form's values also as a plain `values` map)
//! and answers it (`answer`, the user's unless the application offers it
//! to agents) as its caller, so an agent sees and answers what a person
//! would, with its origin recorded. Accepting a dialog runs its command
//! with the answer's origin; an answer that would run a command not
//! offered to agents (`CommandSpec::no_agent`) is refused to anyone but
//! the user, whoever gives it (`dialog.answer.refused` on the journal),
//! and the dialog stays open.
//!
//! Steps (ADR 0011): `dialog.show` runs when a dialog comes up (a
//! before-hook may veto it: it is cancelled), `dialog.answer` around each
//! answer (a before-hook may veto it, the dialog staying open with the
//! reason, or redirect it to another answer; a run-hook may answer its
//! own way), `dialog.move` when a dialog is dropped, moved by a key or
//! centred again (a before-hook may veto it, the dialog going back, or
//! redirect it elsewhere). The journal says `dialog.answered`, then
//! `dialog.chosen` (the option's index, label and value) or
//! `dialog.cancelled`, `dialog.filtered` as a choice's filter changes,
//! and `dialog.moved` once a move is done.
//!
//! A dialog belongs to the plugin of its command, and a custom one also to
//! the plugin that opened it (whose command, connection or handler was
//! running). When that plugin is disconnected, the dialog is cancelled
//! at once (ADR 0028): `dialog.cancelled` from `egui_pop`, with the reason
//! ("its plugin `x` is disconnected"), and the next queued one shows.
//!
//! ```
//! use egui_pop_api::dialogs::{self, Confirm};
//! use egui_pop_api::App;
//! use egui_pop_model::ids::CommandId;
//!
//! let app = App::builder()
//!     .plugin(dialogs::DialogsPlugin)
//!     .build(&egui::Context::default())
//!     .unwrap();
//! let d = app.handle().service(&dialogs::DIALOGS).unwrap();
//! d.open(Confirm::new("Delete 3 images?", "Delete 3 images", CommandId::from_static("doc.delete"))
//!     .detail("They go to the trash.")
//!     .danger());
//! assert_eq!(d.describe()["kind"], "confirm");
//! ```

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use std::sync::{Arc, Mutex};

use egui::{Key, Modifiers, Response, Ui, Vec2};
use egui_pop_core::band;
use egui_pop_core::debug::FnCollector;
use egui_pop_core::icon::{Icon, Size as IconSize};
use egui_pop_core::kit::{self, Kit};
use egui_pop_core::lock;
use egui_pop_core::overlay::{self, Kind, OverlaySpec};
use egui_pop_core::strings::{self, CANCEL, CLOSE};
use egui_pop_core::theme::Tokens;
use egui_pop_core::ui::{TextRole, UiPop as _};
use egui_pop_core::widgets;
use egui_pop_model::commands::{CommandSpec, Origin};
use egui_pop_model::fuzzy;
use egui_pop_model::ids::{BlockId, CommandId, OwnerId, PluginId, SettingId, StepId};
use egui_pop_model::keymap::BindOptions;
use egui_pop_model::mount::{
    ClaimKey, Dismiss, FocusPolicy, HostOffer, HostSize, Keep, Lifetime, Mountable,
};
use egui_pop_model::values::{Change, Descriptor, PathHint, PathKind, Set, Type, Value};
use serde::Serialize;
use serde_json::{Map, Value as Json, json};

use bus_contract::{ListenOpts, Point as _};

use crate::app::AppHandle;
use crate::bus::{
    CHILDREN, FOCUS, PopupClose, REGISTRY, Reason, WindowClose, WindowKind, WindowRequest,
};
use crate::files::{self, FILES, FilePicker, FileRequest, PickerAnswer};
use crate::host::Pending;
use crate::host::source_of;
use crate::services::ServiceToken;
use crate::steps::{Outcome, StepSpec};
use crate::strings as txt;
use crate::windows::WindowId;
use crate::zones::{self, Block};
use crate::{Ctx, Plugin, PluginError};

/// The dialogs, as a service.
pub const DIALOGS: ServiceToken<Dialogs> = ServiceToken::new("app.dialogs");

/// A dialog comes up: its arguments are its description; a veto cancels
/// it.
pub const STEP_SHOW: StepId = StepId::from_static("dialog.show");
/// A dialog is answered: `{"dialog": description, "answer": answer,
/// "origin": source}`; a veto keeps it open with the reason, a redirect
/// changes the answer.
pub const STEP_ANSWER: StepId = StepId::from_static("dialog.answer");
/// The setting: every dialog has the close button, as if opened
/// [`DialogSpec::closable()`].
pub const SETTING_CLOSABLE: SettingId = SettingId::from_static("dialogs.closable");
/// A dialog is moved: dropped after a drag, moved by a key, centred
/// again. `{"id", "title", "key", "how": "drag" | "keys" | "recentre",
/// "from": [x, y], "to": [x, y]}`, offsets from the window's centre in
/// points; a veto puts it back where it was, a redirect places it at its
/// own `to`.
pub const STEP_MOVE: StepId = StepId::from_static("dialog.move");
/// The setting: every dialog is movable, as if opened
/// [`DialogSpec::movable()`].
pub const SETTING_MOVABLE: SettingId = SettingId::from_static("dialogs.movable");
/// Moves the dialog shown with the arrow keys (Alt+F7): Shift for bigger
/// steps, Enter keeps the place, Escape puts it back.
pub const CMD_MOVE: CommandId = CommandId::from_static("dialogs.move");

/// The plugin's id, owner of the positions it keeps.
pub const PLUGIN: PluginId = PluginId::from_static("egui_pop.dialogs");

/// The dialogs' listener on `pop.popup.close`: the dialog of that popup is
/// cancelled, whoever asked (its window closing, among others).
pub const POPUP_LISTENER: &str = "pop.dialogs.popup";
/// The dialogs' listener on `pop.window.close`: the dialogs waiting in the
/// closing window's queue (never shown, so no popup yet) are cancelled.
pub const CANCEL_ON_CLOSE: &str = "pop.dialogs.cancel-on-close";
/// A dialog's popup id in the registry: `dialog:<id>`.
pub const POPUP_PREFIX: &str = "dialog:";
/// What is left of the backdrop while a dialog is dragged.
const DRAG_DIM: f32 = 0.35;
/// How many arrow steps one Shift+arrow press moves.
const BIG_STEP: f32 = 8.0;

/// A question before an action: a primary button and Cancel, or, with a
/// [`Secondary`], the classic three buttons ("Save", "Don't save",
/// "Cancel") in the platform's order ([`ButtonOrder`]).
///
/// ```
/// use egui_pop_api::dialogs::{Confirm, Secondary};
/// use egui_pop_model::ids::CommandId;
///
/// let ask = Confirm::new("Quit with unsaved edits?", "Retry saving", CommandId::from_static("doc.save"))
///     .secondary(Secondary::new("Quit without saving", CommandId::from_static("app.quit")).danger())
///     .cancel("Keep editing");
/// assert!(ask.secondary.as_ref().is_some_and(|s| s.danger));
/// ```
///
/// Need (dialog): a confirmation dialog.
/// Need (dialog): ask before a destructive action.
/// Need (dialog): a three-button question (Save, Don't save, Cancel).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Confirm {
    pub title: String,
    /// The consequences, in one line.
    pub detail: String,
    /// The primary button: what it does.
    pub verb: String,
    /// Destructive: the danger style, the focus starts on Cancel, Enter
    /// does not accept.
    pub danger: bool,
    pub command: CommandId,
    pub args: Json,
    /// The Copy button in its bottom corner (on by default).
    pub copy: bool,
    /// Technical lines for a bug report (none by default).
    #[serde(skip_serializing_if = "Details::is_empty")]
    pub details: Details,
    /// A second action beside the primary one (none by default):
    /// answered as the choice of index 1 (`{"answer": "choose", "index":
    /// 1}`), the primary one being index 0 or an accept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary: Option<Secondary>,
    /// The Cancel button's text: "Cancel", translated, when empty.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub cancel: String,
    /// The buttons' order: the context's ([`ButtonOrder::of`], the
    /// platform's unless pinned) unless given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<ButtonOrder>,
}

/// A confirmation's second action ([`Confirm::secondary`]): often the
/// destructive one ("Don't save", "Quit without saving"), in the danger
/// tone, which is never the default: Enter takes the primary button.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Secondary {
    /// Its button: what it does.
    pub verb: String,
    pub command: CommandId,
    pub args: Json,
    /// Destructive: the danger tone.
    pub danger: bool,
}

impl Secondary {
    pub fn new(verb: &str, command: CommandId) -> Self {
        Self {
            verb: verb.into(),
            command,
            args: Json::Null,
            danger: false,
        }
    }

    /// Destructive: drawn in the danger tone.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn args(mut self, args: Json) -> Self {
        self.args = args;
        self
    }
}

/// Where [`ButtonOrder::pin`] keeps a context's order.
const PINNED_ORDER: &str = "egui_pop.dialogs.button_order";

/// The order of a dialog's buttons along its footer, as the platform
/// has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ButtonOrder {
    /// The primary button at the end, Cancel before it, a secondary
    /// action apart at the start: "Don't save … Cancel Save" (macOS,
    /// GNOME).
    PrimaryLast,
    /// The primary button first, then the secondary, then Cancel: "Save
    /// Don't save Cancel" (Windows, KDE Plasma).
    PrimaryFirst,
}

impl ButtonOrder {
    /// The order of this platform: Windows' and Plasma's
    /// ([`ButtonOrder::PrimaryFirst`]), else macOS's and GNOME's.
    pub fn platform() -> Self {
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        Self::for_platform(cfg!(windows), &desktop)
    }

    /// Gives every dialog drawn in `ctx` this order, unless its own says
    /// ([`Confirm::order`]), in place of [`ButtonOrder::platform`]: a
    /// test's, so that its pictures and its keyboard walks are the same
    /// on every platform.
    pub fn pin(ctx: &egui::Context, order: ButtonOrder) {
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(PINNED_ORDER), order));
    }

    /// The order of the dialogs drawn in `ctx`: the one [pinned](ButtonOrder::pin)
    /// there, else the platform's.
    pub fn of(ctx: &egui::Context) -> Self {
        ctx.data(|d| d.get_temp(egui::Id::unique(PINNED_ORDER)))
            .unwrap_or_else(Self::platform)
    }

    /// The order on Windows (`windows`) or on a desktop
    /// (`XDG_CURRENT_DESKTOP`, as `KDE` or `GNOME:Ubuntu`).
    pub fn for_platform(windows: bool, desktop: &str) -> Self {
        let kde = desktop.split(':').any(|d| d.eq_ignore_ascii_case("KDE"));
        if windows || kde {
            Self::PrimaryFirst
        } else {
            Self::PrimaryLast
        }
    }
}

impl Confirm {
    pub fn new(title: &str, verb: &str, command: CommandId) -> Self {
        Self {
            title: title.into(),
            detail: String::new(),
            verb: verb.into(),
            danger: false,
            command,
            args: Json::Null,
            copy: true,
            details: Details::default(),
            secondary: None,
            cancel: String::new(),
            order: None,
        }
    }

    /// A second action beside the primary one: three buttons.
    pub fn secondary(mut self, secondary: Secondary) -> Self {
        self.secondary = Some(secondary);
        self
    }

    /// The Cancel button's own text ("Keep editing").
    pub fn cancel(mut self, label: &str) -> Self {
        self.cancel = label.into();
        self
    }

    /// The buttons in this order rather than the platform's.
    pub fn order(mut self, order: ButtonOrder) -> Self {
        self.order = Some(order);
        self
    }

    /// With or without the Copy button.
    pub fn copyable(mut self, copy: bool) -> Self {
        self.copy = copy;
        self
    }

    /// With technical details: key-value lines the Copy button appends to
    /// the copied text, hidden or shown ([`DetailsMode`]; hidden by
    /// default on a confirmation).
    pub fn details<K: Into<String>, V: Into<String>>(
        mut self,
        lines: impl IntoIterator<Item = (K, V)>,
        mode: DetailsMode,
    ) -> Self {
        self.details = Details::new(lines, mode);
        self
    }

    pub fn detail(mut self, detail: &str) -> Self {
        self.detail = detail.into();
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn args(mut self, args: Json) -> Self {
        self.args = args;
        self
    }
}

/// One field of a form.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Field {
    /// Its key in the command's arguments.
    pub key: String,
    pub descriptor: Descriptor,
    pub value: Value,
}

/// Fields typed by value descriptors, and the command they go to.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Form {
    pub title: String,
    pub fields: Vec<Field>,
    pub verb: String,
    pub command: CommandId,
    /// Arguments the fields are merged into.
    pub args: Json,
}

impl Form {
    pub fn new(title: &str, verb: &str, command: CommandId) -> Self {
        Self {
            title: title.into(),
            fields: Vec::new(),
            verb: verb.into(),
            command,
            args: Json::Null,
        }
    }

    /// Adds a field starting at its descriptor's default.
    pub fn field(mut self, key: &str, descriptor: Descriptor) -> Self {
        let value = descriptor.default.clone();
        self.fields.push(Field {
            key: key.into(),
            descriptor,
            value,
        });
        self
    }

    /// Adds a field starting at a value.
    pub fn field_at(mut self, key: &str, descriptor: Descriptor, value: Value) -> Self {
        self.fields.push(Field {
            key: key.into(),
            descriptor,
            value,
        });
        self
    }
}

/// One option of a [`Choose`]: what it shows and the value it answers.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChooseOption {
    pub label: String,
    /// What the command gets when it is chosen.
    pub value: Json,
    /// A second line, filtered on too (a path, a size).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub hint: String,
}

impl ChooseOption {
    pub fn new(label: &str, value: Json) -> Self {
        Self {
            label: label.into(),
            value,
            hint: String::new(),
        }
    }

    pub fn hint(mut self, hint: &str) -> Self {
        self.hint = hint.into();
        self
    }
}

/// One option among several, under a filter field; the command gets the
/// option's value (under `value_key`, `value` by default), its index
/// (`choice`) and its `label`, merged into `args`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Choose {
    pub title: String,
    pub detail: String,
    pub options: Vec<ChooseOption>,
    pub command: CommandId,
    pub args: Json,
    /// The argument the chosen value goes in.
    pub value_key: String,
}

impl Choose {
    /// Options by label, each answering its label.
    pub fn new(title: &str, options: &[&str], command: CommandId) -> Self {
        Self::with_options(
            title,
            options
                .iter()
                .map(|o| ChooseOption::new(o, json!(o)))
                .collect(),
            command,
        )
    }

    /// Options with values of their own.
    pub fn with_options(title: &str, options: Vec<ChooseOption>, command: CommandId) -> Self {
        Self {
            title: title.into(),
            detail: String::new(),
            options,
            command,
            args: Json::Null,
            value_key: "value".into(),
        }
    }

    /// Adds an option.
    pub fn option(mut self, option: ChooseOption) -> Self {
        self.options.push(option);
        self
    }

    pub fn detail(mut self, detail: &str) -> Self {
        self.detail = detail.into();
        self
    }

    /// Arguments the answer is merged into.
    pub fn args(mut self, args: Json) -> Self {
        self.args = args;
        self
    }

    /// The argument the chosen value goes in (`value` by default).
    pub fn value_key(mut self, key: &str) -> Self {
        self.value_key = key.into();
        self
    }

    /// The options a filter shows, best match first (all, in order,
    /// without a filter): their indexes.
    pub fn visible(&self, filter: &str) -> Vec<usize> {
        if filter.trim().is_empty() {
            return (0..self.options.len()).collect();
        }
        fuzzy::rank(&self.options, filter, |o| format!("{} {}", o.label, o.hint))
            .into_iter()
            .map(|(i, _)| i)
            .collect()
    }
}

/// Something to read and acknowledge: a message, or an error
/// ([`Info::error`]).
///
/// ```
/// use egui_pop_api::dialogs::{DetailsMode, Info};
///
/// let failed = Info::error("Export failed", "The disk is full.")
///     .details([("version", "1.2.0"), ("job", "42")], DetailsMode::Auto);
/// assert!(failed.details.shown(failed.error));
/// assert_eq!(
///     failed.copy_text(),
///     "Export failed\n\nThe disk is full.\n\n---\nversion: 1.2.0\njob: 42"
/// );
/// ```
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Info {
    pub title: String,
    pub text: String,
    /// An error: its details are shown (collapsed) by default.
    pub error: bool,
    /// The Copy button in its bottom corner (on by default).
    pub copy: bool,
    /// Technical lines for a bug report (none by default).
    #[serde(skip_serializing_if = "Details::is_empty")]
    pub details: Details,
}

impl Info {
    pub fn new(title: &str, text: &str) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            error: false,
            copy: true,
            details: Details::default(),
        }
    }

    /// An error to acknowledge: its details are shown by default, in a
    /// collapsed "Details" section.
    pub fn error(title: &str, text: &str) -> Self {
        Self {
            error: true,
            ..Self::new(title, text)
        }
    }

    /// With or without the Copy button.
    pub fn copyable(mut self, copy: bool) -> Self {
        self.copy = copy;
        self
    }

    /// With technical details: key-value lines the Copy button appends to
    /// the copied text, hidden or shown ([`DetailsMode`]; shown on an
    /// error, hidden otherwise, by default).
    pub fn details<K: Into<String>, V: Into<String>>(
        mut self,
        lines: impl IntoIterator<Item = (K, V)>,
        mode: DetailsMode,
    ) -> Self {
        self.details = Details::new(lines, mode);
        self
    }

    /// What its Copy button puts on the clipboard.
    pub fn copy_text(&self) -> String {
        copy_text(&self.title, &self.text, &self.details)
    }
}

impl Confirm {
    /// What its Copy button puts on the clipboard.
    pub fn copy_text(&self) -> String {
        copy_text(&self.title, &self.detail, &self.details)
    }
}

/// Where a dialog's details go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DetailsMode {
    /// The dialog's default: shown on an error ([`Info::error`]), hidden
    /// otherwise.
    #[default]
    Auto,
    /// Only in the copied text, never on screen.
    Hidden,
    /// Also on screen, in a collapsed "Details" section: a read-only,
    /// monospace, selectable area holding the lines the Copy button
    /// copies.
    Shown,
}

/// A dialog's technical details, for a bug report: key-value lines,
/// copied after its text under a `---` separator, each `key: value`.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Details {
    pub lines: Vec<(String, String)>,
    pub mode: DetailsMode,
}

impl Details {
    pub fn new<K: Into<String>, V: Into<String>>(
        lines: impl IntoIterator<Item = (K, V)>,
        mode: DetailsMode,
    ) -> Self {
        Self {
            lines: lines
                .into_iter()
                .map(|(k, v)| (k.into(), v.into()))
                .collect(),
            mode,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// The lines, `key: value` each, one per line.
    pub fn text(&self) -> String {
        self.lines
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Shown on screen, in a dialog that is an error or not.
    pub fn shown(&self, error: bool) -> bool {
        !self.is_empty()
            && match self.mode {
                DetailsMode::Auto => error,
                DetailsMode::Hidden => false,
                DetailsMode::Shown => true,
            }
    }
}

/// The text a Copy button copies: the title, the message, then the
/// details under a separator.
fn copy_text(title: &str, message: &str, details: &Details) -> String {
    let mut text = title.to_string();
    if !message.is_empty() {
        text.push_str("\n\n");
        text.push_str(message);
    }
    if !details.is_empty() {
        text.push_str("\n\n---\n");
        text.push_str(&details.text());
    }
    text
}

/// A dialog with a body of its own (ADR 0013), drawn by a closure
/// given to [`Dialogs::open_custom`]: a preview, a viewport, a curve.
///
/// ```
/// use egui_pop_api::dialogs::Custom;
/// use egui_pop_model::ids::CommandId;
/// use egui_pop_model::mount::ClaimKey;
///
/// let preview = Custom::new("Export preview", "Export 3 images", CommandId::from_static("doc.export"))
///     .share(0.7)
///     .claims(&[ClaimKey::Escape]);
/// assert_eq!(preview.verb, "Export 3 images");
/// assert!(preview.claims_key(ClaimKey::Escape));
/// ```
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Custom {
    pub title: String,
    /// The primary button: what it does ("Export 3 images"); empty with
    /// no command: a Close button only.
    pub verb: String,
    /// Destructive: the danger style, the focus starts on Cancel, no key
    /// accepts.
    pub danger: bool,
    /// What accepting runs, with `args` and the body's values merged in;
    /// `None`: accepting closes the dialog.
    pub command: Option<CommandId>,
    pub args: Json,
    /// The body's size in points (capped to the window); `None`: a
    /// share of the window.
    pub size: Option<[f32; 2]>,
    /// The share of the window the body takes without a size.
    pub share: f32,
    /// Keys the body claims: Enter (Ctrl+Enter then accepts), Escape (it
    /// goes to the body first).
    pub claims: Vec<ClaimKey>,
    /// What the body's component needs: checked against the custom
    /// dialog's offer when it opens (a refusal opens nothing), and
    /// recorded as a mount while it is open.
    pub needs: Option<Mountable>,
    /// The dialog draws its footer (the primary button and Cancel) and
    /// accepts on Enter; `false` ([`Custom::own_footer`]): the body draws
    /// its own buttons (a wizard's Back, Next and Finish) and answers
    /// through [`CustomPass::accept`] and [`CustomPass::cancel`].
    pub footer: bool,
}

impl Custom {
    /// The share of the window a body takes by default.
    pub const SHARE: f32 = 0.7;

    /// A dialog whose primary button says what it does and runs
    /// `command`.
    pub fn new(title: &str, verb: &str, command: CommandId) -> Self {
        Self {
            title: title.into(),
            verb: verb.into(),
            danger: false,
            command: Some(command),
            args: Json::Null,
            size: None,
            share: Self::SHARE,
            claims: Vec::new(),
            needs: None,
            footer: true,
        }
    }

    /// A dialog that only closes (a Close button).
    pub fn closing(title: &str) -> Self {
        Self {
            title: title.into(),
            verb: String::new(),
            danger: false,
            command: None,
            args: Json::Null,
            size: None,
            share: Self::SHARE,
            claims: Vec::new(),
            needs: None,
            footer: true,
        }
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Arguments the values are merged into.
    pub fn args(mut self, args: Json) -> Self {
        self.args = args;
        self
    }

    /// The body's size, in points.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Some([width.max(1.0), height.max(1.0)]);
        self
    }

    /// The share of the window the body takes (0.2 to 1).
    pub fn share(mut self, share: f32) -> Self {
        self.share = share.clamp(0.2, 1.0);
        self
    }

    /// Keys the body takes first.
    pub fn claims(mut self, keys: &[ClaimKey]) -> Self {
        for k in keys {
            if !self.claims.contains(k) {
                self.claims.push(*k);
            }
        }
        self
    }

    /// What the body's component needs: its claimed keys become the
    /// dialog's, and it is checked against the custom dialog's offer.
    pub fn needs(mut self, needs: Mountable) -> Self {
        let claims = needs.claims.clone();
        self.needs = Some(needs);
        self.claims(&claims)
    }

    /// The body draws its own buttons: no footer, and Enter is the
    /// body's (it claims it). It answers through [`CustomPass::accept`]
    /// and [`CustomPass::cancel`]; Escape still cancels unless the body
    /// claims it too.
    pub fn own_footer(mut self) -> Self {
        self.footer = false;
        self.claims(&[ClaimKey::Enter])
    }

    /// Whether the body claims a key.
    pub fn claims_key(&self, key: ClaimKey) -> bool {
        self.claims.contains(&key)
    }

    /// The body's size in a window of `room` points.
    pub fn body_size(&self, room: Vec2) -> Vec2 {
        let size = match self.size {
            Some([w, h]) => egui::vec2(w.min(room.x - 64.0), h.min(room.y - 160.0)),
            None => egui::vec2(room.x * self.share, room.y * self.share - 120.0),
        };
        size.max(egui::vec2(120.0, 80.0))
    }
}

/// What the custom dialog offers its body (ADR 0013): a size of its
/// own, modal, transient, Enter and Escape given to a body claiming
/// them, a focus scope and a fault boundary, the main window, sRGB first
/// (decided 2026-10-14), outside the context stack's projection.
pub fn custom_host() -> HostOffer {
    HostOffer::new(crate::mounts::CUSTOM_DIALOG, "C", "Custom dialog")
        .source("dialogs: Dialog::Custom, Dialogs::open_custom")
        .size(HostSize::Given)
        .focus(FocusPolicy::ModalExclusive)
        .owns_keys(&[ClaimKey::Enter, ClaimKey::Escape])
        .honours_claims()
        .dismissed_by(&[Dismiss::Answer, Dismiss::Escape])
        .lifetime(Lifetime::Transient)
        .keeps(&[Keep::Place])
}

/// What a custom dialog's body says during a pass: its values, whether
/// the primary action is possible, its description, an Escape it
/// takes, an answer of its own.
#[derive(Debug, Default)]
pub struct CustomPass {
    values: Map<String, Json>,
    ready: bool,
    describe: Json,
    escape: bool,
    answer: Option<Answer>,
}

impl CustomPass {
    /// A value merged into the command's arguments when accepted (kept
    /// from pass to pass).
    pub fn value(&mut self, key: &str, value: Json) {
        self.values.insert(key.into(), value);
    }

    /// The values so far.
    pub fn values(&self) -> &Map<String, Json> {
        &self.values
    }

    /// Whether the primary action is possible now (kept from pass to
    /// pass; possible at first).
    pub fn ready(&mut self, ready: bool) {
        self.ready = ready;
    }

    /// What the debug bridge shows of the body (the `dialogs`
    /// collector's `body`).
    pub fn describe(&mut self, description: Json) {
        self.describe = description;
    }

    /// This pass's Escape is the body's: it has something to cancel (a
    /// drag, a selection, a popup). Only for a body claiming Escape.
    pub fn claim_escape(&mut self) {
        self.escape = true;
    }

    /// Accepts the dialog, as its primary button.
    pub fn accept(&mut self) {
        self.answer = Some(Answer::Accept {
            values: self.values.clone(),
        });
    }

    /// Cancels the dialog.
    pub fn cancel(&mut self) {
        self.answer = Some(Answer::Cancel);
    }
}

/// A custom dialog's body.
type BodyFn = Box<dyn FnMut(&mut Ui, &AppHandle, &mut CustomPass)>;

/// The bodies of the custom dialogs, by dialog id, on the application's
/// side.
#[derive(Default)]
struct Bodies(std::cell::RefCell<std::collections::BTreeMap<u64, BodyFn>>);

/// A dialog.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Dialog {
    Confirm(Confirm),
    Form(Form),
    Choose(Choose),
    Info(Info),
    Custom(Box<Custom>),
}

impl From<Custom> for Dialog {
    fn from(d: Custom) -> Self {
        Dialog::Custom(Box::new(d))
    }
}

impl From<Confirm> for Dialog {
    fn from(d: Confirm) -> Self {
        Dialog::Confirm(d)
    }
}

impl From<Form> for Dialog {
    fn from(d: Form) -> Self {
        Dialog::Form(d)
    }
}

impl From<Choose> for Dialog {
    fn from(d: Choose) -> Self {
        Dialog::Choose(d)
    }
}

impl From<Info> for Dialog {
    fn from(d: Info) -> Self {
        Dialog::Info(d)
    }
}

impl Dialog {
    pub fn title(&self) -> &str {
        match self {
            Dialog::Confirm(d) => &d.title,
            Dialog::Form(d) => &d.title,
            Dialog::Choose(d) => &d.title,
            Dialog::Info(d) => &d.title,
            Dialog::Custom(d) => &d.title,
        }
    }
}

/// What a modal dialog does to the interface behind it. Either way the
/// interface is blocked while the dialog is open, and a click on it never
/// closes the dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Backdrop {
    /// Dimmed, as much as the `backdrop.opacity` token says (less while
    /// the dialog is dragged).
    #[default]
    Dim,
    /// Left untouched: for a dialog previewing its effect on the image.
    Clear,
}

/// A dialog and how it is presented around its content: what
/// [`Dialogs::open`] takes (any dialog converts into one, presented by
/// default).
///
/// ```
/// use egui_pop_api::dialogs::{Backdrop, DialogSpec, Info};
///
/// let spec = DialogSpec::new(Info::new("Saved", "The document was saved.")).closable(true);
/// assert!(spec.closable);
/// let spec = DialogSpec::new(Info::new("Levels", "Drag to adjust."))
///     .movable(true)
///     .backdrop(Backdrop::Clear)
///     .remember_position("levels");
/// assert_eq!(spec.remember.as_deref(), Some("levels"));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct DialogSpec {
    pub dialog: Dialog,
    /// A ✕ at the right end of the title row, doing what Escape does
    /// (off by default; the [`SETTING_CLOSABLE`] setting turns it on for
    /// every dialog).
    pub closable: bool,
    /// A header band to drag the dialog by (off by default; the
    /// [`SETTING_MOVABLE`] setting turns it on for every dialog).
    pub movable: bool,
    /// What the dialog does to the interface behind it.
    pub backdrop: Backdrop,
    /// The key the dialog's place is kept under: it comes up where it
    /// was left instead of centred.
    pub remember: Option<String>,
}

impl DialogSpec {
    pub fn new(dialog: impl Into<Dialog>) -> Self {
        Self {
            dialog: dialog.into(),
            closable: false,
            movable: false,
            backdrop: Backdrop::Dim,
            remember: None,
        }
    }

    /// With the close button (a notice without Cancel, an application
    /// following the web's convention).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// With a header band to drag it by (a dialog hiding what it acts
    /// on).
    pub fn movable(mut self, movable: bool) -> Self {
        self.movable = movable;
        self
    }

    /// What it does to the interface behind it ([`Backdrop::Dim`] by
    /// default).
    pub fn backdrop(mut self, backdrop: Backdrop) -> Self {
        self.backdrop = backdrop;
        self
    }

    /// Comes up where it was last left, kept under `key` (letters,
    /// digits, `. _ - :`) in the host's store; otherwise centred.
    pub fn remember_position(mut self, key: &str) -> Self {
        self.remember = Some(key.into());
        self
    }
}

impl From<Dialog> for DialogSpec {
    fn from(d: Dialog) -> Self {
        Self::new(d)
    }
}

impl From<Confirm> for DialogSpec {
    fn from(d: Confirm) -> Self {
        Self::new(d)
    }
}

impl From<Form> for DialogSpec {
    fn from(d: Form) -> Self {
        Self::new(d)
    }
}

impl From<Choose> for DialogSpec {
    fn from(d: Choose) -> Self {
        Self::new(d)
    }
}

impl From<Info> for DialogSpec {
    fn from(d: Info) -> Self {
        Self::new(d)
    }
}

impl From<Custom> for DialogSpec {
    fn from(d: Custom) -> Self {
        Self::new(d)
    }
}

/// An answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "answer", rename_all = "lowercase")]
pub enum Answer {
    /// The primary action (a form's values as they are, or changed:
    /// `values` by field key).
    Accept {
        values: Map<String, Json>,
    },
    /// One of a choice's options, by index.
    Choose {
        index: usize,
    },
    /// One of a choice's options, by its value.
    Value {
        value: Json,
    },
    Cancel,
}

impl Answer {
    /// As the debug bridge sends it: `{"answer": "accept", "values":
    /// {...}}`, `{"answer": "choose", "index": 1}` or `{"answer":
    /// "choose", "value": ...}`, `{"answer": "cancel"}`.
    pub fn from_json(json: &Json) -> Result<Answer, String> {
        match json.get("answer").and_then(Json::as_str) {
            Some("accept") => Ok(Answer::Accept {
                values: json
                    .get("values")
                    .and_then(Json::as_object)
                    .cloned()
                    .unwrap_or_default(),
            }),
            Some("choose" | "value") => match (json.get("value"), json.get("index")) {
                (Some(v), _) => Ok(Answer::Value { value: v.clone() }),
                (None, Some(i)) => i
                    .as_u64()
                    .map(|i| Answer::Choose { index: i as usize })
                    .ok_or_else(|| "`index` is a number".into()),
                (None, None) => Err("`value` or `index` is missing".into()),
            },
            Some("cancel") => Ok(Answer::Cancel),
            _ => Err("`answer` is accept, choose or cancel".into()),
        }
    }
}

/// An open dialog.
#[derive(Clone, Debug)]
struct Open {
    id: u64,
    dialog: Dialog,
    /// Opened with the close button.
    closable: bool,
    /// Opened movable.
    movable: bool,
    backdrop: Backdrop,
    /// The key its place is kept under.
    remember: Option<String>,
    /// Where it is: its offset from the window's centre, in points.
    offset: Vec2,
    /// Moved by the keys: where it was when that started.
    moving: Option<Vec2>,
    /// Dragged: where it was when the drag started.
    drag_from: Option<Vec2>,
    /// Focus placed on its first pass.
    focused: bool,
    /// When its Copy button was last clicked (egui's time): the "Copied"
    /// note shows a moment.
    copied_at: Option<f64>,
    /// The window it is shown over: the active one of its group when it
    /// came up.
    window: Option<egui::ViewportId>,
    /// The window group it belongs to (`AppHandle::window_group`): the one
    /// current when it was opened, else the active one's when it first
    /// shows.
    group: Option<egui::ViewportId>,
    /// The in-app picker open inside the dialog for a field (without the
    /// files plugin): its key and picker.
    picking: Option<(String, FilePicker)>,
    /// A field's Browse asked for a choice (started by the next frame).
    browse: Option<(String, FileRequest)>,
    /// A choice under way for a field: its key, the choice's id and
    /// result to come.
    choosing: Option<(String, u64, Pending)>,
    error: Option<String>,
    /// A choice's filter, and the option highlighted among those shown.
    filter: String,
    highlight: usize,
    /// A custom dialog's values, readiness and description, as its body
    /// left them.
    values: Map<String, Json>,
    ready: bool,
    body: Json,
    /// The owner it was opened under (`values::current_scope`), if any.
    opener: Option<OwnerId>,
    /// Its `pop.popup.open` was asked (it came up): its end asks `pop.popup.close`.
    on_bus: bool,
}

impl Open {
    /// Its popup's id in the registry.
    fn popup(&self) -> String {
        format!("{POPUP_PREFIX}{}", self.id)
    }

    /// Who owns its popup: the plugin that opened it, else this one.
    fn owner(&self) -> String {
        self.opener
            .as_ref()
            .map_or_else(|| PLUGIN.as_str().to_string(), |o| o.as_str().to_string())
    }
}

#[derive(Debug, Default)]
struct State {
    next: u64,
    queue: VecDeque<Open>,
    /// Answers given (by the bridge) for the next frame.
    given: Vec<(u64, Answer, Origin)>,
    /// What happened to the last dialogs: title and answer.
    answered: VecDeque<(String, Answer, Origin)>,
}

/// The queue of dialogs.
#[derive(Clone, Debug, Default)]
pub struct Dialogs(Arc<Mutex<State>>);

impl Dialogs {
    /// Queues a dialog (or a [`DialogSpec`]); returns its id.
    pub fn open(&self, dialog: impl Into<DialogSpec>) -> u64 {
        let spec = dialog.into();
        let mut s = lock(&self.0);
        s.next += 1;
        let id = s.next;
        s.queue.push_back(Open {
            id,
            dialog: spec.dialog,
            closable: spec.closable,
            movable: spec.movable,
            backdrop: spec.backdrop,
            remember: spec.remember,
            offset: Vec2::ZERO,
            moving: None,
            drag_from: None,
            focused: false,
            copied_at: None,
            window: None,
            group: crate::windows::current_group(),
            picking: None,
            browse: None,
            choosing: None,
            error: None,
            filter: String::new(),
            highlight: 0,
            values: Map::new(),
            ready: true,
            body: Json::Null,
            opener: egui_pop_model::values::current_scope(),
            on_bus: false,
        });
        id
    }

    /// Shows a dialog now, ahead of the queue: a question that the dialog
    /// shown is waiting for (a file picker inside it asking before
    /// replacing a file). That one comes back once this one is answered.
    pub(crate) fn open_now(&self, dialog: impl Into<DialogSpec>) -> u64 {
        let id = self.open(dialog);
        let mut s = lock(&self.0);
        if let Some(open) = s.queue.pop_back() {
            s.queue.push_front(open);
        }
        id
    }

    /// Queues a dialog with a body of its own ([`Custom`]): the body is
    /// kept on the application's side and drawn every frame the dialog
    /// is shown. When the dialog says what its body needs
    /// ([`Custom::needs`]), the need is checked against the custom
    /// dialog's offer first: a refusal is reported with its rule and
    /// opens nothing (ADR 0003, ADR 0013).
    pub fn open_custom(
        &self,
        app: &AppHandle,
        spec: impl Into<DialogSpec>,
        body: impl FnMut(&mut Ui, &AppHandle, &mut CustomPass) + 'static,
    ) -> Result<u64, String> {
        let spec = spec.into();
        let Dialog::Custom(custom) = &spec.dialog else {
            return Err(format!(
                "`{}` is not a custom dialog: open it with `open`",
                spec.dialog.title()
            ));
        };
        if let Some(needs) = &custom.needs {
            app.mount_needs(needs, &custom_host())?;
        }
        let id = self.open(spec);
        app.local::<Bodies>()
            .0
            .borrow_mut()
            .insert(id, Box::new(body));
        Ok(id)
    }

    /// The dialog shown in the current window group (see the module's
    /// documentation), with its id.
    pub fn current(&self) -> Option<(u64, Dialog)> {
        let s = lock(&self.0);
        shown_at(&s, crate::windows::current_group())
            .map(|i| (s.queue[i].id, s.queue[i].dialog.clone()))
    }

    /// The dialog shown in a window group (`AppHandle::window_group`), with
    /// its id.
    pub fn current_in(&self, group: egui::ViewportId) -> Option<(u64, Dialog)> {
        let s = lock(&self.0);
        shown_at(&s, Some(group)).map(|i| (s.queue[i].id, s.queue[i].dialog.clone()))
    }

    /// Where the dialog shown is: its offset from the window's centre, in
    /// points (zero: centred).
    pub fn offset(&self) -> Option<Vec2> {
        let s = lock(&self.0);
        shown_at(&s, crate::windows::current_group()).map(|i| s.queue[i].offset)
    }

    /// Whether a dialog is still open (shown or waiting).
    pub fn is_open(&self, id: u64) -> bool {
        lock(&self.0).queue.iter().any(|o| o.id == id)
    }

    /// How many dialogs wait, the shown one included.
    pub fn len(&self) -> usize {
        lock(&self.0).queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Answers the shown dialog (applied on the next frame), as `origin`.
    pub fn answer(&self, answer: Answer, origin: Origin) -> Result<(), String> {
        let mut s = lock(&self.0);
        let at = shown_at(&s, crate::windows::current_group()).ok_or("no dialog is open")?;
        let id = s.queue[at].id;
        s.given.push((id, answer, origin));
        Ok(())
    }

    /// Answers a dialog by its id, shown or waiting (applied on the next
    /// frame, through the [`STEP_ANSWER`] step, as `origin`): a body that
    /// lives elsewhere (a wizard run as a sheet) ended. Returns whether it
    /// was open.
    pub(crate) fn give(&self, id: u64, answer: Answer, origin: Origin) -> bool {
        let mut s = lock(&self.0);
        if !s.queue.iter().any(|o| o.id == id) {
            return false;
        }
        s.given.push((id, answer, origin));
        true
    }

    /// Cancels a dialog by its id, shown or waiting (applied on the next
    /// frame, through the [`STEP_ANSWER`] step, as `origin`): what opened
    /// it no longer wants an answer, its question expired. Returns
    /// whether it was open.
    pub fn cancel(&self, id: u64, origin: Origin) -> bool {
        let mut s = lock(&self.0);
        if !s.queue.iter().any(|o| o.id == id) {
            return false;
        }
        s.given.push((id, Answer::Cancel, origin));
        true
    }

    /// The dialog shown in the current window group and how many wait
    /// behind it, as the bridge shows them.
    pub fn describe(&self) -> Json {
        let id = {
            let s = lock(&self.0);
            shown_at(&s, crate::windows::current_group()).map(|i| s.queue[i].id)
        };
        id.map_or(Json::Null, |id| self.describe_one(id))
    }

    /// Each window group's dialog shown, by window name, with how many
    /// wait behind it: `[{ "window", "id", "title", "waiting" }]`.
    pub fn windows(&self, app: &AppHandle) -> Vec<Json> {
        let s = lock(&self.0);
        let mut groups: Vec<egui::ViewportId> = Vec::new();
        for o in &s.queue {
            let g = o.group.unwrap_or(egui::ViewportId::ROOT);
            if !groups.contains(&g) {
                groups.push(g);
            }
        }
        groups
            .into_iter()
            .filter_map(|g| {
                let i = shown_at(&s, Some(g))?;
                let o = &s.queue[i];
                Some(json!({
                    "window": app.window_of_group(g),
                    "id": o.id,
                    "title": o.dialog.title(),
                    "waiting": s.queue.iter().filter(|q| q.group == o.group).count() - 1,
                }))
            })
            .collect()
    }

    /// One open dialog, as the bridge shows it.
    fn describe_one(&self, id: u64) -> Json {
        let s = lock(&self.0);
        match s.queue.iter().find(|o| o.id == id) {
            Some(o) => {
                let mut d = serde_json::to_value(&o.dialog).unwrap_or(Json::Null);
                d["id"] = json!(o.id);
                d["closable"] = json!(o.closable);
                d["movable"] = json!(o.movable);
                d["backdrop"] = json!(o.backdrop);
                d["offset"] = json!([o.offset.x, o.offset.y]);
                d["moving"] = json!(o.moving.is_some());
                if let Some(key) = &o.remember {
                    d["remember"] = json!(key);
                }
                d["waiting"] = json!(s.queue.iter().filter(|q| q.group == o.group).count() - 1);
                match &o.dialog {
                    // The typed values as they are, and plainly by key.
                    Dialog::Form(f) => d["values"] = Json::Object(values_of(&f.fields)),
                    Dialog::Choose(c) => {
                        d["filter"] = json!(o.filter);
                        d["shown"] = json!(c.visible(&o.filter));
                    }
                    Dialog::Custom(_) => {
                        d["values"] = Json::Object(o.values.clone());
                        d["ready"] = json!(o.ready);
                        d["body"] = o.body.clone();
                    }
                    _ => {}
                }
                d
            }
            None => Json::Null,
        }
    }

    /// The last answers, oldest first: title, answer, origin.
    pub fn answered(&self) -> Vec<(String, Answer, Origin)> {
        lock(&self.0).answered.iter().cloned().collect()
    }
}

/// The dialog shown in a window group: the first queued in it. Without a
/// group, the first queued at all. A dialog whose group is not known yet
/// counts in the main window's.
fn shown_at(s: &State, group: Option<egui::ViewportId>) -> Option<usize> {
    match group {
        None => (!s.queue.is_empty()).then_some(0),
        Some(g) => s
            .queue
            .iter()
            .position(|o| o.group.unwrap_or(egui::ViewportId::ROOT) == g),
    }
}

/// The plugin.
#[derive(Debug, Default)]
pub struct DialogsPlugin;

impl Plugin for DialogsPlugin {
    fn id(&self) -> PluginId {
        PLUGIN
    }

    fn title(&self) -> String {
        "Dialogs".into()
    }

    fn connect(&mut self, ctx: &mut Ctx<'_>) -> Result<(), PluginError> {
        let dialogs = Dialogs::default();
        ctx.service(&DIALOGS, dialogs.clone())?;
        ctx.setting(
            SETTING_CLOSABLE,
            Descriptor::bool("Close button on every dialog", false).description(
                "A close button at the right end of each dialog's title row, doing what Escape does.",
            ),
        )?;
        ctx.setting(
            SETTING_MOVABLE,
            Descriptor::bool("Movable dialogs", false).description(
                "Every dialog has a header band to drag it by; Alt+F7 moves it with the arrow keys.",
            ),
        )?;
        let moved = dialogs.clone();
        ctx.command(
            CommandSpec::new(CMD_MOVE, "Move dialog", "Dialogs")
                .description("Moves the dialog shown with the arrow keys; Enter keeps the place, Escape puts it back.")
                .when("modalOpen")
                .key_with("Alt+F7", BindOptions::global().through_modal()),
            move |call| {
                let all = setting(call.app, SETTING_MOVABLE);
                let mut s = lock(&moved.0);
                let at = shown_at(&s, crate::windows::current_group()).ok_or("no dialog is open")?;
                let o = &mut s.queue[at];
                if !(o.movable || all) {
                    return Err("the dialog shown is not movable".into());
                }
                o.moving = Some(o.offset);
                o.drag_from = None;
                call.app.egui().request_repaint();
                Ok(json!({ "id": o.id }))
            },
        )?;
        ctx.step(
            StepSpec::new(
                STEP_MOVE,
                "A dialog is moved (dropped, moved by a key, centred again); a veto puts it back, a redirect places it elsewhere.",
            )
            .args(json!({ "id": 1, "title": "Levels", "key": "levels", "how": "drag", "from": [0.0, 0.0], "to": [120.0, -40.0] })),
        )?;
        ctx.step(
            StepSpec::new(STEP_SHOW, "A dialog comes up; a veto cancels it.")
                .args(json!({ "kind": "confirm", "id": 1, "title": "Delete 3 images?" })),
        )?;
        ctx.step(
            StepSpec::new(
                STEP_ANSWER,
                "A dialog is answered; a veto keeps it open, a redirect changes the answer.",
            )
            .args(json!({ "dialog": { "kind": "choose", "id": 1 }, "answer": { "answer": "choose", "index": 0 }, "origin": "user" })),
        )?;
        let (a, b) = (dialogs.clone(), dialogs);
        let weak = ctx.app().downgrade();
        let weak_a = ctx.app().downgrade();
        ctx.collector(
            FnCollector::new(
                "dialogs",
                "The dialog shown (kind, title, fields, verb, command) and how many wait; `answer` answers it as its caller.",
            )
            .snapshot(move |_| {
                let windows = weak_a.get().map(|app| a.windows(&app)).unwrap_or_default();
                json!({ "current": a.describe(), "windows": windows, "answered": a.answered() })
            })
            .action_as("answer", "Answers the dialog shown as its caller: accept (with `values`), choose (`value` or `index`) or cancel. An answer that would run a command not offered to agents is the user's only.", true, move |_, args, origin| {
                let answer = Answer::from_json(args)?;
                let app = weak.get()?;
                let open = {
                    let s = lock(&b.0);
                    let at = shown_at(&s, crate::windows::current_group()).ok_or("no dialog is open")?;
                    s.queue[at].clone()
                };
                refuse_unoffered(&app, &open, &answer, origin)?;
                b.answer(answer, origin.clone())?;
                Ok(json!({ "queued": true }))
            })
            .args(json!({ "answer": "accept", "values": {} })),
        )?;
        ctx.block(
            zones::WINDOW_OVERLAYS,
            Block::add(BlockId::from_static("egui_pop.dialogs"), 10, show),
        );
        listen(&ctx.app());
        Ok(())
    }
}

/// The overlay a dialog is drawn in.
pub(crate) fn overlay_id(dialog: u64) -> egui::Id {
    egui::Id::unique(("egui_pop.dialog", dialog))
}

/// How many answers are remembered.
const ANSWERED: usize = 16;

/// The command an answer runs, with its arguments: `None` when it runs
/// none (a cancel, an information).
fn target(open: &Open, answer: &Answer) -> Result<Option<(CommandId, Json)>, String> {
    Ok(match (&open.dialog, &answer) {
        (_, Answer::Cancel) => None,
        (Dialog::Confirm(c), Answer::Accept { .. } | Answer::Choose { index: 0 }) => {
            Some((c.command.clone(), c.args.clone()))
        }
        (Dialog::Confirm(c), Answer::Choose { index: 1 }) => {
            let s = c
                .secondary
                .as_ref()
                .ok_or_else(|| format!("{} has no second action", c.title))?;
            Some((s.command.clone(), s.args.clone()))
        }
        (Dialog::Info(_), Answer::Accept { .. }) => None,
        (Dialog::Custom(c), Answer::Accept { values }) => {
            if !open.ready {
                return Err(format!("{} cannot be accepted yet", c.title));
            }
            c.command.as_ref().map(|command| {
                let mut args = match &c.args {
                    Json::Object(m) => m.clone(),
                    _ => Map::new(),
                };
                args.extend(open.values.clone());
                args.extend(values.clone());
                (command.clone(), Json::Object(args))
            })
        }
        (Dialog::Form(f), Answer::Accept { values }) => {
            let mut args = match &f.args {
                Json::Object(m) => m.clone(),
                _ => Map::new(),
            };
            // A note answers nothing.
            for field in f.fields.iter().filter(|x| !x.descriptor.note) {
                let v = match values.get(&field.key) {
                    Some(j) => Value::from_json(field.descriptor.ty, j)
                        .map_err(|e| format!("`{}`: {e}", field.key))?,
                    None => field.value.clone(),
                };
                args.insert(field.key.clone(), v.to_json());
            }
            Some((f.command.clone(), Json::Object(args)))
        }
        (Dialog::Choose(c), Answer::Choose { .. } | Answer::Value { .. }) => {
            let index = match &answer {
                Answer::Choose { index } => *index,
                Answer::Value { value } => c
                    .options
                    .iter()
                    .position(|o| o.value == *value)
                    .ok_or_else(|| format!("no option of value {value}"))?,
                _ => unreachable!("matched above"),
            };
            let option = c
                .options
                .get(index)
                .ok_or_else(|| format!("no option {index}"))?;
            let mut args = match &c.args {
                Json::Object(m) => m.clone(),
                _ => Map::new(),
            };
            args.insert("choice".into(), json!(index));
            args.insert("label".into(), json!(option.label));
            args.insert(c.value_key.clone(), option.value.clone());
            Some((c.command.clone(), Json::Object(args)))
        }
        (_, a) => return Err(format!("{a:?} does not answer this dialog")),
    })
}

/// Refuses an answer that would run, for anyone but the user, a command
/// not offered to agents (`CommandSpec::no_agent`): said on the journal
/// (`dialog.answer.refused`, from the caller) and as the error.
fn refuse_unoffered(
    app: &AppHandle,
    open: &Open,
    answer: &Answer,
    origin: &Origin,
) -> Result<(), String> {
    if *origin == Origin::User {
        return Ok(());
    }
    let Some((command, _)) = target(open, answer)? else {
        return Ok(());
    };
    let offered = app
        .commands()
        .iter()
        .any(|(s, _)| s.id == command && s.agent);
    if offered {
        return Ok(());
    }
    let reason = format!(
        "accepting `{}` runs `{command}`, which is not offered to agents; only the user may",
        open.dialog.title()
    );
    app.publish(
        &source_of(origin),
        None,
        "dialog.answer.refused",
        json!({
            "id": open.id,
            "title": open.dialog.title(),
            "answer": answer,
            "command": command,
            "reason": reason,
        }),
    );
    Err(reason)
}

/// Applies an answer to the shown dialog: runs its command if accepted,
/// as `origin`; refused when that command is not offered to agents and
/// `origin` is not the user.
fn apply(
    app: &AppHandle,
    d: &Dialogs,
    id: u64,
    answer: Answer,
    origin: Origin,
) -> Result<(), String> {
    let open = lock(&d.0)
        .queue
        .iter()
        .find(|o| o.id == id)
        .cloned()
        .ok_or("no dialog is open")?;
    refuse_unoffered(app, &open, &answer, &origin)?;
    let run = target(&open, &answer)?;
    if let Dialog::Custom(c) = &open.dialog {
        app.local::<Bodies>().0.borrow_mut().remove(&open.id);
        if let Some(needs) = &c.needs {
            app.unmount(&needs.id, crate::mounts::CUSTOM_DIALOG);
        }
    }
    {
        let mut s = lock(&d.0);
        s.queue.retain(|o| o.id != id);
        if s.answered.len() == ANSWERED {
            s.answered.pop_front();
        }
        s.answered.push_back((
            open.dialog.title().to_string(),
            answer.clone(),
            origin.clone(),
        ));
    }
    let source = source_of(&origin);
    app.publish(
        &source,
        None,
        "dialog.answered",
        json!({ "title": open.dialog.title(), "answer": answer }),
    );
    match (&open.dialog, &run) {
        (_, None) if answer == Answer::Cancel => app.publish(
            &source,
            None,
            "dialog.cancelled",
            json!({ "id": open.id, "title": open.dialog.title() }),
        ),
        (Dialog::Choose(c), Some((_, args))) => app.publish(
            &source,
            None,
            "dialog.chosen",
            json!({
                "id": open.id,
                "title": c.title,
                "index": args["choice"],
                "label": args["label"],
                "value": args[c.value_key.as_str()],
            }),
        ),
        _ => {}
    }
    if open.on_bus {
        let reason = if origin == Origin::User {
            Reason::User
        } else {
            Reason::Command
        };
        app.request_popup_close(WindowRequest::new(
            open.popup(),
            WindowKind::Popup,
            open.owner(),
            reason,
        ));
    }
    if let Some((command, args)) = run {
        app.run_as(command, args, origin);
    }
    Ok(())
}

/// The command a dialog runs when accepted, if any.
fn command_of(dialog: &Dialog) -> Option<&CommandId> {
    match dialog {
        Dialog::Confirm(c) => Some(&c.command),
        Dialog::Form(f) => Some(&f.command),
        Dialog::Choose(c) => Some(&c.command),
        Dialog::Custom(c) => c.command.as_ref(),
        Dialog::Info(_) => None,
    }
}

/// A plugin went (ADR 0028): the dialogs open on one of its commands, and
/// the custom ones it opened, are cancelled at once, `dialog.cancelled`
/// saying why. No hook may keep them: their owner is gone. Returns how
/// many.
pub(crate) fn owner_gone(
    app: &AppHandle,
    plugin: &PluginId,
    owner: &OwnerId,
    commands: &[CommandId],
) -> usize {
    let Some(d) = app.service(&DIALOGS) else {
        return 0;
    };
    let gone: Vec<Open> = {
        let mut s = lock(&d.0);
        let (gone, kept): (VecDeque<Open>, VecDeque<Open>) =
            std::mem::take(&mut s.queue).into_iter().partition(|o| {
                command_of(&o.dialog).is_some_and(|c| commands.contains(c))
                    || (matches!(o.dialog, Dialog::Custom(_)) && o.opener.as_ref() == Some(owner))
            });
        s.queue = kept;
        gone.into()
    };
    let reason = format!("its plugin `{plugin}` is disconnected");
    let ctx = app.egui();
    for open in &gone {
        // Its overlay leaves the stack now: the next dialog comes up as
        // the top one, not under a modal no one draws.
        overlay::close(&ctx, overlay_id(open.id));
        if let Dialog::Custom(c) = &open.dialog {
            app.local::<Bodies>().0.borrow_mut().remove(&open.id);
            if let Some(needs) = &c.needs {
                app.unmount(&needs.id, crate::mounts::CUSTOM_DIALOG);
            }
        }
        {
            let mut s = lock(&d.0);
            if s.answered.len() == ANSWERED {
                s.answered.pop_front();
            }
            s.answered.push_back((
                open.dialog.title().to_string(),
                Answer::Cancel,
                Origin::User,
            ));
        }
        log::info!(
            target: "egui_pop",
            "dialog `{}` cancelled: {reason}",
            open.dialog.title()
        );
        app.publish(
            "egui_pop",
            None,
            "dialog.cancelled",
            json!({ "id": open.id, "title": open.dialog.title(), "reason": reason }),
        );
        if open.on_bus {
            app.request_popup_close(WindowRequest::new(
                open.popup(),
                WindowKind::Popup,
                open.owner(),
                Reason::OwnerGone,
            ));
        }
    }
    if !gone.is_empty() {
        app.egui().request_repaint();
    }
    gone.len()
}

/// Answers the shown dialog through the [`STEP_ANSWER`] step: hooks may
/// stop the answer (the reason is the error) or change it.
fn answer_step(
    app: &AppHandle,
    d: &Dialogs,
    id: u64,
    answer: Answer,
    origin: Origin,
) -> Result<(), String> {
    let args = json!({
        "dialog": d.describe_one(id),
        "answer": answer,
        "origin": source_of(&origin),
    });
    let out = app.step(&STEP_ANSWER, args, |app, args| {
        let answer = Answer::from_json(&args["answer"])?;
        apply(app, d, id, answer, origin.clone()).map(|()| Json::Null)
    });
    match out {
        Outcome::Done(r) => r.map(|_| ()),
        Outcome::Vetoed { reason, .. } => Err(reason),
    }
}

/// Registers the dialogs' listeners on the bus, replacing those of an
/// earlier connection: [`POPUP_LISTENER`] on `pop.popup.close`,
/// [`CANCEL_ON_CLOSE`] on `pop.window.close`.
fn listen(app: &AppHandle) {
    let bus = app.bus();
    bus.unlisten(&PopupClose::ID, POPUP_LISTENER);
    bus.unlisten(&WindowClose::ID, CANCEL_ON_CLOSE);
    let mine = || ListenOpts::new().owner(PLUGIN.as_str());
    let listened = [
        bus.listen::<PopupClose>(POPUP_LISTENER, mine().before(REGISTRY), |req, did| {
            let Some(id) = req
                .window
                .strip_prefix(POPUP_PREFIX)
                .and_then(|n| n.parse::<u64>().ok())
            else {
                return Ok(());
            };
            let Some(app) = crate::bus::asking() else {
                return Ok(());
            };
            let Some(d) = app.service(&DIALOGS) else {
                return Ok(());
            };
            // Its popup closes now: the cancel asks no second one.
            let title = {
                let mut s = lock(&d.0);
                s.queue.iter_mut().find(|o| o.id == id).map(|o| {
                    o.on_bus = false;
                    o.dialog.title().to_string()
                })
            };
            let Some(title) = title else {
                return Ok(());
            };
            overlay::close(&app.egui(), overlay_id(id));
            apply(&app, &d, id, Answer::Cancel, Origin::User)?;
            did.push(format!(
                "{POPUP_LISTENER}: `{title}` cancelled ({})",
                req.reason.as_str()
            ));
            Ok(())
        }),
        bus.listen::<WindowClose>(
            CANCEL_ON_CLOSE,
            mine().after(CHILDREN).before(FOCUS),
            |req, did| {
                if req.kind != WindowKind::App {
                    return Ok(());
                }
                let Some(app) = crate::bus::asking() else {
                    return Ok(());
                };
                let (Some(d), Some(window)) = (
                    app.service(&DIALOGS),
                    app.window_viewport(&WindowId::new(&req.window)),
                ) else {
                    return Ok(());
                };
                let waiting: Vec<u64> = lock(&d.0)
                    .queue
                    .iter()
                    .filter(|o| o.group == Some(window))
                    .map(|o| o.id)
                    .collect();
                for id in &waiting {
                    apply(&app, &d, *id, Answer::Cancel, Origin::User)?;
                }
                if !waiting.is_empty() {
                    did.push(format!(
                        "{CANCEL_ON_CLOSE}: {} waiting dialogs cancelled",
                        waiting.len()
                    ));
                }
                Ok(())
            },
        ),
    ];
    for l in listened {
        if let Err(e) = l {
            log::error!(target: "egui_pop", "{e}");
        }
    }
}

/// Draws the dialog shown, and applies the answers given meanwhile.
fn show(ui: &mut Ui, app: &AppHandle) {
    let Some(d) = app.service(&DIALOGS) else {
        return;
    };
    let ctx = ui.ctx().clone();
    let here = ctx.viewport_id();
    let group = app.window_group(here);
    // Each dialog's group: the one it was opened in, while that window is
    // open (the main window's otherwise); the active one's when unknown.
    {
        let active = app.window_group(app.active_window());
        let mut s = lock(&d.0);
        for o in s.queue.iter_mut() {
            let g = app.window_group(o.group.unwrap_or(active));
            if o.group != Some(g) {
                o.group = Some(g);
                o.window = None;
            }
        }
    }
    let given: Vec<(u64, Answer, Origin)> = std::mem::take(&mut lock(&d.0).given);
    for (id, answer, origin) in given {
        if d.is_open(id)
            && let Err(e) = answer_step(app, &d, id, answer, origin)
            && let Some(o) = lock(&d.0).queue.iter_mut().find(|o| o.id == id)
        {
            o.error = Some(e);
        }
    }
    // Shown over the window of its group it was opened from (the active
    // one when it came up), or the main window once that one is closed;
    // drawn in that window's pass only, the others of the group blocked
    // meanwhile.
    let Some((window, shown_id)) = ({
        let mut s = lock(&d.0);
        shown_at(&s, Some(group)).map(|i| {
            let o = &mut s.queue[i];
            (*o.window.get_or_insert_with(|| app.shown_in(group)), o.id)
        })
    }) else {
        return;
    };
    if app.still_open(window) != here {
        return;
    }
    let Some(mut open_dialog) = lock(&d.0).queue.iter().find(|o| o.id == shown_id).cloned() else {
        return;
    };
    // A dialog a question was put in front of leaves the stack before the
    // question enters it: it would close what was opened above it once it
    // stopped being shown. It comes back with the answer.
    for under in lock(&d.0)
        .queue
        .iter()
        .filter(|o| o.group == Some(group) && o.id != shown_id)
        .map(|o| o.id)
        .collect::<Vec<_>>()
    {
        overlay::close(&ctx, overlay_id(under));
    }
    if !open_dialog.focused {
        // It comes up: hooks may stop it (it is cancelled).
        let out = app.step(&STEP_SHOW, d.describe_one(shown_id), |_, _| Ok(Json::Null));
        if out.vetoed().is_some() {
            if let Err(e) = apply(app, &d, shown_id, Answer::Cancel, Origin::User) {
                log::warn!(target: "egui_pop", "dialog: {e}");
            }
            return;
        }
        // It is on screen: a popup of its group's window.
        if !open_dialog.on_bus {
            let req = WindowRequest::new(
                open_dialog.popup(),
                WindowKind::Popup,
                open_dialog.owner(),
                Reason::Command,
            )
            .parent(app.registry_window_of(group));
            app.overlay_on_its_own(overlay_id(open_dialog.id));
            if app.request_popup_open(req) {
                open_dialog.on_bus = true;
                if let Some(o) = lock(&d.0).queue.iter_mut().find(|o| o.id == shown_id) {
                    o.on_bus = true;
                }
            }
        }
        // Where it was left, when it keeps its place; centred otherwise.
        if let Some(key) = &open_dialog.remember {
            open_dialog.offset = remembered(app, key).unwrap_or(Vec2::ZERO);
        }
    }
    let filter = open_dialog.filter.clone();
    let closable = open_dialog.closable || setting(app, SETTING_CLOSABLE);
    let movable = open_dialog.movable || setting(app, SETTING_MOVABLE);
    let id = overlay_id(open_dialog.id);
    if movable {
        // Inside the window, again when the window was resized.
        open_dialog.offset = clamp(&ctx, id, open_dialog.offset);
        if let Some(start) = open_dialog.moving {
            move_by_keys(app, &ctx, &mut open_dialog, start);
        }
    } else {
        open_dialog.offset = Vec2::ZERO;
        open_dialog.moving = None;
        open_dialog.drag_from = None;
    }
    // The dim fades while the dialog is dragged.
    let dragged = ctx.animate_bool_with_time(
        id.with("dragged"),
        open_dialog.drag_from.is_some(),
        Tokens::of(&ctx).motion_duration,
    );
    let dim = match open_dialog.backdrop {
        Backdrop::Dim => 1.0 - (1.0 - DRAG_DIM) * dragged,
        Backdrop::Clear => 0.0,
    };
    let mut spec = OverlaySpec::new(
        ("egui_pop.dialog", open_dialog.id),
        open_dialog.dialog.title(),
        Kind::Modal,
    )
    .offset(open_dialog.offset)
    .dim(dim);
    debug_assert_eq!(spec.id, id);
    let mut open = true;
    let mut answer: Option<Answer> = None;
    // The ✕ is shown only where Escape works.
    let closable = closable && spec.dismiss_on_escape;
    if let Dialog::Custom(c) = &open_dialog.dialog {
        spec = spec.width(
            c.body_size(ctx.content_rect().size())
                .x
                .min(overlay::modal_max_size(&ctx).x),
        );
        if c.claims_key(ClaimKey::Escape) {
            // The body sees Escape first; the dialog cancels after it.
            spec = spec.keep_on_escape();
        }
    }
    if open_dialog.moving.is_some() {
        // Escape puts the dialog back instead of closing it.
        spec = spec.keep_on_escape();
    }
    let mut closed = false;
    let mut band = Band::default();
    overlay::show(&ctx, &spec, &mut open, None, |ui| {
        let header = Header {
            closable,
            movable,
            closed: &mut closed,
            band: &mut band,
        };
        answer = body(ui, app, &mut open_dialog, header);
    });
    if movable {
        drag(app, &ctx, id, &mut open_dialog, &band);
    }
    // The ✕ is Escape: the overlay dismissed, whatever else the pass
    // said (Enter on the ✕ included), answered as a cancel below.
    if closed {
        open = false;
        answer = None;
    }
    if !open && answer.is_none() {
        answer = Some(Answer::Cancel);
    }
    if open_dialog.filter != filter
        && let Dialog::Choose(c) = &open_dialog.dialog
    {
        app.publish(
            "user",
            None,
            "dialog.filtered",
            json!({
                "id": open_dialog.id,
                "filter": open_dialog.filter,
                "shown": c.visible(&open_dialog.filter).len(),
            }),
        );
    }
    browse(app, &mut open_dialog);
    match answer {
        Some(a) => {
            if let Err(e) = answer_step(app, &d, shown_id, a, Origin::User) {
                open_dialog.error = Some(e);
                if let Some(o) = lock(&d.0).queue.iter_mut().find(|o| o.id == shown_id) {
                    *o = open_dialog;
                }
            } else {
                overlay::close(&ctx, spec.id);
            }
        }
        None => {
            if let Some(o) = lock(&d.0).queue.iter_mut().find(|o| o.id == shown_id) {
                *o = open_dialog;
            }
        }
    }
}

/// One row of a choice: a selectable row, wrapped, of the same size
/// whether it is at rest, hovered or highlighted (as every row is).
fn choice_row(ui: &mut Ui, selected: bool, text: egui::WidgetText) -> egui::Response {
    ui.add(widgets::SelectableRow::new(selected, text).wrap())
}

/// A custom dialog's state between passes, as its body left it.
struct CustomState<'a> {
    id: u64,
    values: &'a mut Map<String, Json>,
    ready: &'a mut bool,
    describe: &'a mut Json,
}

/// A custom dialog's body, its footer and its keys; its answer when
/// given.
fn custom_body(
    ui: &mut Ui,
    app: &AppHandle,
    c: &Custom,
    state: CustomState<'_>,
    first: bool,
) -> Option<Answer> {
    let CustomState {
        id,
        values,
        ready,
        describe,
    } = state;
    let (enter, ctrl_enter) = ui.input(|i| {
        let pressed = i.key_pressed(Key::Enter);
        let command = i.modifiers.command || i.modifiers.ctrl;
        (pressed && !command && !i.modifiers.alt, pressed && command)
    });
    // The body's size, held to what the window leaves it once the frame,
    // the header above and the footer below have theirs: the footer stays
    // whole in the window.
    let size = {
        let t = Tokens::of(ui.ctx());
        let spacing = ui.spacing().item_spacing.y;
        let above = ui.cursor().min.y - ui.min_rect().top();
        let below = t.space.m + ui.spacing().interact_size.y + 2.0 * spacing;
        let room = overlay::modal_max_size(ui.ctx()) - egui::vec2(0.0, above + below);
        c.body_size(ui.ctx().content_rect().size())
            .min(room)
            .max(Vec2::ZERO)
    };
    let mut pass = CustomPass {
        values: std::mem::take(values),
        ready: *ready,
        describe: std::mem::take(describe),
        escape: false,
        answer: None,
    };
    let bodies = app.local::<Bodies>();
    let taken = bodies.0.borrow_mut().remove(&id);
    match taken {
        Some(mut draw) => {
            ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_min_size(size);
                ui.set_max_size(size);
                egui_pop_core::focus::scope(ui, "dialog", &[], |ui| {
                    egui_pop_core::fault::boundary(
                        ui,
                        ("egui_pop.dialog.body", id),
                        &c.title,
                        |ui| draw(ui, app, &mut pass),
                    );
                });
            });
            bodies.0.borrow_mut().insert(id, draw);
        }
        None => {
            log::warn!(target: "egui_pop", "dialog `{}`: its body is gone", c.title);
            ui.allocate_space(size);
        }
    }
    // Escape after the body: the body's when it claims Escape and has
    // something to cancel, the dialog's otherwise (without a claim, the
    // overlay closed the dialog on Escape before the body saw it).
    let escape =
        c.claims_key(ClaimKey::Escape) && !pass.escape && ui.input(|i| i.key_pressed(Key::Escape));
    let mut answer = pass.answer.take();
    *values = std::mem::take(&mut pass.values);
    *ready = pass.ready;
    *describe = std::mem::take(&mut pass.describe);
    // A body claiming Enter keeps the focus: a focused button would take
    // Enter from it.
    let focus_button = first && !c.claims_key(ClaimKey::Enter);
    if !c.footer {
        // The body's own buttons answered, or will.
    } else if c.command.is_none() && c.verb.is_empty() {
        let t = Tokens::of(ui.ctx());
        ui.add_space(t.space.m);
        let close = ui.button(strings::tr(ui.ctx(), &CLOSE));
        if focus_button {
            close.request_focus();
        }
        if close.clicked() {
            answer = Some(Answer::Accept {
                values: values.clone(),
            });
        }
    } else if let Some(a) = footer(
        ui,
        Buttons::two(ui.ctx(), &c.verb, c.danger),
        focus_button,
        None,
    ) {
        answer = Some(match a {
            Answer::Accept { .. } => Answer::Accept {
                values: values.clone(),
            },
            other => other,
        });
    }
    // Enter accepts, unless the body claims it (Ctrl+Enter does then) or
    // a text input owns the keyboard (a text field, or an open typed
    // entry, which commits on Enter); no key accepts a danger.
    let by_key = if !c.footer {
        false
    } else if c.claims_key(ClaimKey::Enter) {
        ctrl_enter
    } else {
        ctrl_enter || (enter && !egui_pop_core::focus::text_input_owns_keyboard(ui.ctx()))
    };
    if answer.is_none() && by_key && !c.danger && *ready {
        answer = Some(Answer::Accept {
            values: values.clone(),
        });
    }
    if answer.is_none() && escape {
        answer = Some(Answer::Cancel);
    }
    answer
}

/// The values of a form's fields, by key.
fn values_of(fields: &[Field]) -> Map<String, Json> {
    fields
        .iter()
        .filter(|f| !f.descriptor.note)
        .map(|f| (f.key.clone(), f.value.to_json()))
        .collect()
}

/// What a dialog's head shows, and what happened to it.
struct Header<'a> {
    closable: bool,
    movable: bool,
    /// Its ✕ was pressed.
    closed: &'a mut bool,
    /// Its header band (when movable).
    band: &'a mut Band,
}

/// A dialog's content and footer; its answer when given.
fn body(ui: &mut Ui, app: &AppHandle, o: &mut Open, header: Header<'_>) -> Option<Answer> {
    let t = Tokens::of(ui.ctx());
    let first = !o.focused;
    o.focused = true;
    let title = o.dialog.title().to_string();
    let Header {
        closable,
        movable,
        closed,
        band,
    } = header;
    let heading = if movable {
        header_band(ui, &title, closable, closed, band)
    } else {
        title_row(ui, &title, closable, closed)
    };
    ui.add_space(t.space.s);
    let mut answer = None;
    let enter = ui.input(|i| i.key_pressed(Key::Enter));
    match &mut o.dialog {
        Dialog::Confirm(c) => {
            if !c.detail.is_empty() {
                ui.label(&c.detail);
            }
            if c.details.shown(false) {
                details_section(ui, o.id, &c.details);
            }
            let (verb, danger) = (c.verb.clone(), c.danger);
            let buttons = Buttons {
                verb: &verb,
                danger,
                secondary: c.secondary.as_ref().map(|s| (s.verb.as_str(), s.danger)),
                cancel: &c.cancel,
                order: c.order.unwrap_or_else(|| ButtonOrder::of(ui.ctx())),
            };
            let copy = c.copy.then(|| (c.copy_text(), &mut o.copied_at));
            if let Some(a) = footer(ui, buttons, first, copy) {
                answer = Some(a);
            } else if enter && !danger && !copied_now(ui, o.copied_at) {
                answer = Some(Answer::Accept { values: Map::new() });
            }
        }
        Dialog::Info(i) => {
            ui.label(&i.text);
            if i.details.shown(i.error) {
                details_section(ui, o.id, &i.details);
            }
            ui.add_space(t.space.m);
            let copy = i.copy.then(|| (i.copy_text(), &mut o.copied_at));
            let close = ui
                .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let close = ui.button(strings::tr(ui.ctx(), &CLOSE));
                    if let Some((text, at)) = copy {
                        copy_corner(ui, &text, at);
                    }
                    close
                })
                .inner;
            if first {
                close.request_focus();
            }
            // Enter on the Copy button copies, it does not close.
            if close.clicked() || (enter && !copied_now(ui, o.copied_at)) {
                answer = Some(Answer::Accept { values: Map::new() });
            }
        }
        Dialog::Choose(c) => {
            if !c.detail.is_empty() {
                ui.label(&c.detail);
            }
            ui.add_space(t.space.s);
            // Arrows move the highlight, typing filters, Enter chooses.
            let (down, up) = ui.input_mut(|i| {
                (
                    i.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
                )
            });
            let field = ui
                .add(
                    egui::TextEdit::singleline(&mut o.filter)
                        .hint_text(strings::tr(ui.ctx(), &txt::DIALOG_FILTER))
                        .desired_width(f32::INFINITY),
                )
                .labelled_by(heading.id);
            if first {
                field.request_focus();
            }
            let shown = c.visible(&o.filter);
            if field.changed() {
                o.highlight = 0;
            }
            if down {
                o.highlight = (o.highlight + 1).min(shown.len().saturating_sub(1));
            }
            if up {
                o.highlight = o.highlight.saturating_sub(1);
            }
            ui.add_space(t.space.s);
            ui.scroll_area(
                egui::ScrollArea::vertical()
                    .id_salt("egui_pop.choose")
                    .max_height(320.0),
                |ui| {
                    // Full-width rows, their text left-aligned and wrapped.
                    let rows = egui::Layout::top_down_justified(egui::Align::Min);
                    ui.with_layout(rows, |ui| {
                        for (n, &i) in shown.iter().enumerate() {
                            let option = &c.options[i];
                            let text = if option.hint.is_empty() {
                                egui::WidgetText::from(option.label.as_str())
                            } else {
                                egui::WidgetText::from(format!(
                                    "{}  ·  {}",
                                    option.label, option.hint
                                ))
                            };
                            let b = choice_row(ui, n == o.highlight, text);
                            if n == o.highlight && (down || up) {
                                b.scroll_to_me(None);
                            }
                            if b.clicked() {
                                answer = Some(Answer::Choose { index: i });
                            }
                        }
                    });
                    if shown.is_empty() {
                        ui.weak(strings::tr(ui.ctx(), &txt::NOTHING_MATCHES));
                    }
                },
            );
            if enter && let Some(&i) = shown.get(o.highlight) {
                answer = Some(Answer::Choose { index: i });
            }
            ui.add_space(t.space.m);
            if ui.button(strings::tr(ui.ctx(), &CANCEL)).clicked() {
                answer = Some(Answer::Cancel);
            }
        }
        Dialog::Custom(c) => {
            let state = CustomState {
                id: o.id,
                values: &mut o.values,
                ready: &mut o.ready,
                describe: &mut o.body,
            };
            answer = custom_body(ui, app, c, state, first);
        }
        Dialog::Form(f) => {
            let browse = &mut o.browse;
            egui::Grid::new(("egui_pop.form", &f.title))
                .num_columns(2)
                .spacing([t.space.m, t.space.s])
                .show(ui, |ui| {
                    for (n, field) in f.fields.iter_mut().enumerate() {
                        // A note: its words, nothing to edit.
                        if field.descriptor.note {
                            ui.label("");
                            ui.weak(&field.descriptor.label);
                            ui.end_row();
                            continue;
                        }
                        let label = ui.label(&field.descriptor.label);
                        let r = edit_field(ui, field, browse, &f.command, label.id);
                        if first && n == 0 {
                            r.request_focus();
                        }
                        ui.end_row();
                    }
                });
            if let Some((key, picker)) = o.picking.as_mut()
                && let Some(field) = f.fields.iter_mut().find(|x| x.key == *key)
            {
                ui.separator();
                match picker.show(
                    ui,
                    &files::Places {
                        home: files::home(),
                        ..Default::default()
                    },
                ) {
                    Some(PickerAnswer::Chosen(p)) => {
                        if let Some(p) = p.first() {
                            field.value = Value::Text(p.display().to_string());
                        }
                        o.picking = None;
                    }
                    Some(PickerAnswer::Cancel) => o.picking = None,
                    // This picker chooses an existing file or a folder:
                    // it has no question to ask, a folder it makes has no
                    // one to tell, and it lists no bookmarks.
                    Some(_) | None => {}
                }
            }
            // The file chooser's in-app picker, inside the dialog.
            if let Some(id) = o.choosing.as_ref().map(|(_, id, _)| *id)
                && let Some(files) = app.service(&FILES)
            {
                ui.separator();
                files.show_inline(ui, app, id);
            }
            let verb = f.verb.clone();
            if let Some(a) = footer(ui, Buttons::two(ui.ctx(), &verb, false), false, None) {
                answer = Some(match a {
                    Answer::Accept { .. } => Answer::Accept {
                        values: values_of(&f.fields),
                    },
                    other => other,
                });
            } else if enter
                && !ui.ctx().text_edit_focused()
                && o.picking.is_none()
                && o.choosing.is_none()
            {
                answer = Some(Answer::Accept {
                    values: values_of(&f.fields),
                });
            }
        }
    }
    if let Some(e) = &o.error {
        ui.colored_label(t.status.danger, e);
    }
    paint_band(ui, band);
    answer
}

/// Where a dialog's header band sits: reaching the dialog's edges, with
/// the dialog header's room below its title.
fn band_style(k: &Kit) -> band::BandStyle {
    band::BandStyle {
        padding: k.dialog.data.padding_x,
        gap: k.dialog_header.data.padding_y,
    }
}

/// The header band: the title and the ✕ (when closable) on the kit's
/// `header-band`, above its line, under the move cursor
/// ([`egui_pop_core::band`]).
fn header_band(
    ui: &mut Ui,
    title: &str,
    closable: bool,
    closed: &mut bool,
    out: &mut Band,
) -> Response {
    let kit = Kit::of(ui.ctx());
    let side = close_side(ui);
    let (heading, b) = band::begin(ui, &band_style(&kit), |ui, state| {
        ui.horizontal_top(|ui| {
            let room = if closable {
                (ui.available_width() - side - ui.spacing().item_spacing.x).max(0.0)
            } else {
                ui.available_width()
            };
            // Not selectable: a press on the title drags the dialog.
            let heading = ui
                .allocate_ui(egui::vec2(room, side), |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(title)
                                .heading()
                                .color(kit.dialog_header.style(state).text),
                        )
                        .wrap()
                        .selectable(false),
                    )
                })
                .inner;
            if closable {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if close_button(ui, side).clicked() {
                        *closed = true;
                    }
                });
            }
            heading
        })
        .inner
    });
    *out = Band(Some(b));
    heading
}

/// Paints the header band, when there is one.
fn paint_band(ui: &Ui, b: &Band) {
    if let Some(b) = &b.0 {
        band::paint(ui, b, &band_style(&Kit::of(ui.ctx())));
    }
}

/// A movable dialog's header band as laid out this pass.
#[derive(Debug, Default)]
struct Band(Option<band::Band>);

/// Whether a boolean setting is on.
fn setting(app: &AppHandle, id: SettingId) -> bool {
    lock(&app.store())
        .get(&format!("settings/{id}"))
        .and_then(|e| e.value.as_bool())
        .unwrap_or(false)
}

/// An offset keeping the dialog inside the window (its size is the last
/// pass's; unchanged before it was drawn).
fn clamp(ctx: &egui::Context, id: egui::Id, offset: Vec2) -> Vec2 {
    let Some(rect) = overlay::rect(ctx, id) else {
        return offset;
    };
    let room = ((ctx.content_rect().size() - rect.size()) / 2.0).max(Vec2::ZERO);
    offset.clamp(-room, room)
}

/// What the pointer did to the band: a drag moves the dialog freely
/// (clamped), the drop goes through the move step; a double click
/// centres it again.
fn drag(app: &AppHandle, ctx: &egui::Context, id: egui::Id, o: &mut Open, band: &Band) {
    let Some(band) = &band.0 else {
        return;
    };
    if band.double_clicked {
        o.drag_from = None;
        o.moving = None;
        let from = o.offset;
        move_to(app, o, "recentre", from, Vec2::ZERO);
        return;
    }
    if band.dragging && o.drag_from.is_none() {
        o.drag_from = Some(o.offset);
        o.moving = None;
    }
    if band.dragging && band.delta != Vec2::ZERO {
        o.offset = clamp(ctx, id, o.offset + band.delta);
        ctx.request_repaint();
    }
    // Dropped (or the drag lost): the move step decides.
    if !band.dragging
        && let Some(from) = o.drag_from.take()
    {
        let to = o.offset;
        move_to(app, o, "drag", from, to);
        ctx.request_repaint();
    }
}

/// Moving by the keys: an arrow moves it one step (Shift: bigger ones),
/// Enter keeps the place, Escape puts it back where it was.
fn move_by_keys(app: &AppHandle, ctx: &egui::Context, o: &mut Open, start: Vec2) {
    let step = Tokens::of(ctx).space.m;
    let (by, enter, escape) = ctx.input_mut(|i| {
        let mut by = Vec2::ZERO;
        for (key, dir) in [
            (Key::ArrowLeft, egui::vec2(-1.0, 0.0)),
            (Key::ArrowRight, egui::vec2(1.0, 0.0)),
            (Key::ArrowUp, egui::vec2(0.0, -1.0)),
            (Key::ArrowDown, egui::vec2(0.0, 1.0)),
        ] {
            // Shift first: a plain match ignores an extra Shift.
            while i.consume_key(Modifiers::SHIFT, key) {
                by += dir * step * BIG_STEP;
            }
            while i.consume_key(Modifiers::NONE, key) {
                by += dir * step;
            }
        }
        (
            by,
            i.consume_key(Modifiers::NONE, Key::Enter),
            i.consume_key(Modifiers::NONE, Key::Escape),
        )
    });
    let id = overlay_id(o.id);
    if by != Vec2::ZERO {
        let from = o.offset;
        let to = clamp(ctx, id, from + by);
        move_to(app, o, "keys", from, to);
    }
    if escape {
        let from = o.offset;
        move_to(app, o, "keys", from, start);
        o.moving = None;
    } else if enter {
        o.moving = None;
    }
}

/// Moves the dialog through the [`STEP_MOVE`] step: a veto leaves it
/// where it was, a redirect places it elsewhere. Done, it is published
/// (`dialog.moved`) and its place kept when it keeps one.
fn move_to(app: &AppHandle, o: &mut Open, how: &str, from: Vec2, to: Vec2) {
    if from == to {
        o.offset = to;
        return;
    }
    let args = json!({
        "id": o.id,
        "title": o.dialog.title(),
        "key": o.remember,
        "how": how,
        "from": [from.x, from.y],
        "to": [to.x, to.y],
    });
    let out = app.step(&STEP_MOVE, args, |_, args| Ok(json!({ "to": args["to"] })));
    let placed = match out {
        Outcome::Done(Ok(result)) => vec2_of(&result["to"]),
        Outcome::Done(Err(e)) => {
            log::info!(target: "egui_pop", "dialog.move: {e}");
            None
        }
        Outcome::Vetoed { .. } => None,
    };
    let Some(at) = placed else {
        o.offset = from;
        return;
    };
    o.offset = at;
    app.publish(
        "user",
        None,
        "dialog.moved",
        json!({ "id": o.id, "title": o.dialog.title(), "how": how, "offset": [at.x, at.y] }),
    );
    if let Some(key) = &o.remember {
        remember(app, key, at);
    }
}

/// `[x, y]` as a vector.
fn vec2_of(json: &Json) -> Option<Vec2> {
    let a = json.as_array()?;
    match a.as_slice() {
        [x, y] => Some(egui::vec2(x.as_f64()? as f32, y.as_f64()? as f32)),
        _ => None,
    }
}

/// Where a dialog's place is kept, declared in the host's store (a value
/// saved before is picked up then).
fn position_path(app: &AppHandle, key: &str) -> Option<String> {
    let path = format!("ui/dialogs/{key}");
    let store = app.store();
    let mut s = lock(&store);
    if s.get(&path).is_none()
        && let Err(e) = s.declare(
            &OwnerId::from(&PLUGIN),
            &path,
            Descriptor::floats("Dialog position", 2, -1.0e6, 1.0e6, &[0.0, 0.0])
                .description("A dialog's offset from the window's centre, in points."),
        )
    {
        log::warn!(target: "egui_pop", "dialog position `{key}`: {e}");
        return None;
    }
    Some(path)
}

/// The place kept for a dialog.
fn remembered(app: &AppHandle, key: &str) -> Option<Vec2> {
    let path = position_path(app, key)?;
    match &lock(&app.store()).get(&path)?.value {
        Value::Floats(v) if v.len() == 2 => Some(egui::vec2(v[0] as f32, v[1] as f32)),
        _ => None,
    }
}

/// Keeps a dialog's place (no undo step).
fn remember(app: &AppHandle, key: &str, offset: Vec2) {
    let Some(path) = position_path(app, key) else {
        return;
    };
    let set = Set::new(
        &path,
        Change::To(Value::Floats(vec![
            f64::from(offset.x),
            f64::from(offset.y),
        ])),
        Origin::User,
    )
    .by(&OwnerId::FRAMEWORK)
    .untracked();
    if let Err(e) = lock(&app.store()).set(set) {
        log::warn!(target: "egui_pop", "dialog position `{key}`: {e:?}");
    }
}

/// The title row: the title, and the ✕ at its right end when the dialog
/// is closable. No band behind it: a movable dialog has its header band
/// instead ([`header_band`]).
fn title_row(ui: &mut Ui, title: &str, closable: bool, closed: &mut bool) -> Response {
    let text = egui::RichText::new(title)
        .heading()
        .color(Kit::of(ui.ctx()).dialog_header.style(kit::State::REST).text);
    if !closable {
        return ui.label(text);
    }
    let side = close_side(ui);
    ui.horizontal_top(|ui| {
        // The title wraps before the ✕.
        let room = (ui.available_width() - side - ui.spacing().item_spacing.x).max(0.0);
        let heading = ui
            .allocate_ui(egui::vec2(room, side), |ui| {
                ui.add(egui::Label::new(text).wrap())
            })
            .inner;
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            if close_button(ui, side).clicked() {
                *closed = true;
            }
        });
        heading
    })
    .inner
}

/// The close button's side: a target of at least 24 points (WCAG 2.5.8),
/// as tall as a control.
fn close_side(ui: &Ui) -> f32 {
    Tokens::of(ui.ctx()).size.control_height.max(24.0)
}

/// The ✕: the kit's close glyph on a `band-icon-button`, named "Close".
/// Never focused when the dialog opens (nothing asks it to be).
fn close_button(ui: &mut Ui, side: f32) -> Response {
    let name = strings::tr(ui.ctx(), &CLOSE);
    let glyph = Kit::of(ui.ctx()).glyph(kit::Glyph::Close);
    band::button(ui, side, glyph, &name, false)
}

/// Cancel and the primary button, right-aligned; the Copy button in the
/// other corner, given its text and when it last copied.
/// A confirmation's buttons: its primary verb, a second action (its verb
/// and whether it is destructive), Cancel's text (the default when
/// empty), and their order.
struct Buttons<'a> {
    verb: &'a str,
    danger: bool,
    secondary: Option<(&'a str, bool)>,
    cancel: &'a str,
    order: ButtonOrder,
}

impl<'a> Buttons<'a> {
    /// The primary button and Cancel, in `ctx`'s order
    /// ([`ButtonOrder::of`]).
    fn two(ctx: &egui::Context, verb: &'a str, danger: bool) -> Self {
        Self {
            verb,
            danger,
            secondary: None,
            cancel: "",
            order: ButtonOrder::of(ctx),
        }
    }
}

/// A button in the danger tone when `danger`: the verb and the outline
/// in the danger colour, on the button's own background (no new
/// contrast pair).
fn toned_button(ui: &mut Ui, verb: &str, danger: bool) -> egui::Response {
    let t = Tokens::of(ui.ctx());
    let button = if danger {
        egui::Button::new(egui::RichText::new(verb).color(t.status.danger))
            .stroke(egui::Stroke::new(1.0, t.status.danger))
    } else {
        egui::Button::new(verb)
    };
    ui.add(button)
}

fn footer(
    ui: &mut Ui,
    buttons: Buttons<'_>,
    first: bool,
    copy: Option<(String, &mut Option<f64>)>,
) -> Option<Answer> {
    let t = Tokens::of(ui.ctx());
    ui.add_space(t.space.m);
    let mut answer = None;
    let Buttons {
        verb,
        danger,
        secondary,
        cancel,
        order,
    } = buttons;
    let cancel_text = if cancel.is_empty() {
        strings::tr(ui.ctx(), &CANCEL)
    } else {
        cancel.to_string()
    };
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        // Laid from the end: the platform's order read backwards.
        let (p, second, cancel) = match order {
            ButtonOrder::PrimaryLast => {
                let p = toned_button(ui, verb, danger);
                let cancel = ui.button(&cancel_text);
                let second = secondary.map(|(v, d)| {
                    ui.add_space(t.space.l);
                    toned_button(ui, v, d)
                });
                (p, second, cancel)
            }
            ButtonOrder::PrimaryFirst => {
                let cancel = ui.button(&cancel_text);
                let second = secondary.map(|(v, d)| toned_button(ui, v, d));
                let p = toned_button(ui, verb, danger);
                (p, second, cancel)
            }
        };
        // The focus starts on the default: the primary button, or Cancel
        // when the primary one is destructive; never the second action.
        if first {
            if danger {
                cancel.request_focus();
            } else {
                p.request_focus();
            }
        }
        if p.clicked() {
            answer = Some(Answer::Accept { values: Map::new() });
        }
        if second.as_ref().is_some_and(egui::Response::clicked) {
            answer = Some(Answer::Choose { index: 1 });
        }
        if cancel.clicked() {
            answer = Some(Answer::Cancel);
        }
        if let Some((text, at)) = copy {
            copy_corner(ui, &text, at);
        }
    });
    answer
}

/// How long the "Copied" note stays, in seconds.
const COPIED_FOR: f64 = 2.0;

/// The Copy button, at the start of the row left before it (the bottom
/// left corner): the kit's `icon-button` with the copy icon, named and
/// tooltipped "Copy", in the focus order after the dialog's buttons. A
/// click puts `text` on the clipboard (egui's `copy_text`) and shows a
/// short "Copied" note beside it.
fn copy_corner(ui: &mut Ui, text: &str, at: &mut Option<f64>) {
    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
        let ctx = ui.ctx().clone();
        let name = strings::tr(&ctx, &txt::DIALOG_COPY);
        let button = ui.add(Icon::Copy.size(IconSize::Inline).label(&name).sense_click());
        let now = ctx.input(|i| i.time);
        if button.clicked() {
            ctx.copy_text(text.to_string());
            *at = Some(now);
        }
        if let Some(when) = *at {
            let left = COPIED_FOR - (now - when);
            if left > 0.0 {
                ui.text_role(TextRole::Muted, strings::tr(&ctx, &txt::DIALOG_COPIED));
                ctx.request_repaint_after_secs(left as f32);
            } else {
                *at = None;
            }
        }
    });
}

/// The Copy button copied during this pass (Enter on it copies only).
fn copied_now(ui: &Ui, at: Option<f64>) -> bool {
    at == Some(ui.input(|i| i.time))
}

/// A dialog's details on screen: a collapsed "Details" section holding a
/// read-only, monospace, selectable area with the lines its Copy button
/// copies.
fn details_section(ui: &mut Ui, id: u64, details: &Details) {
    let text = details.text();
    let title = strings::tr(ui.ctx(), &txt::DIALOG_DETAILS);
    egui::CollapsingHeader::new(&title)
        .id_salt(("egui_pop.dialog.details", id))
        .default_open(false)
        .show(ui, |ui| {
            let mut shown = text.as_str();
            ui.add(
                egui::TextEdit::multiline(&mut shown)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .desired_rows(details.lines.len().clamp(1, 8)),
            )
            .on_hover_text(&title);
        });
}

/// A field's editor, labelled by `label`.
fn edit_field(
    ui: &mut Ui,
    field: &mut Field,
    browse: &mut Option<(String, FileRequest)>,
    command: &CommandId,
    label: egui::Id,
) -> Response {
    let d = &field.descriptor;
    let r = match (&mut field.value, d.ty) {
        (Value::Bool(v), _) => widgets::checkbox(ui, v, ""),
        (Value::Float(v), _) => {
            let (lo, hi) = d.soft.or(d.hard).unwrap_or((0.0, 1.0));
            ui.add(
                egui::DragValue::new(v)
                    .range(lo..=hi)
                    .speed(d.step)
                    .max_decimals(d.precision as usize),
            )
        }
        (Value::Int(v), _) => {
            let (lo, hi) = d.hard.unwrap_or((i64::MIN as f64, i64::MAX as f64));
            ui.add(egui::DragValue::new(v).range(lo as i64..=hi as i64))
        }
        (Value::Choice(v), _) => {
            let mut picked = v.clone();
            let combo = widgets::combo_box(("egui_pop.form.choice", &field.key))
                .selected_text(picked.as_str());
            let r = ui
                .combo_box(combo, |ui| {
                    for c in &d.choices {
                        widgets::selectable_value(ui, &mut picked, c.clone(), c);
                    }
                })
                .response;
            *v = picked;
            r
        }
        (Value::Text(v), Type::Text) => {
            let path = d.path.clone();
            ui.horizontal(|ui| {
                let r = ui.text_edit_singleline(v);
                egui_pop_core::focus_mode::follow_pointer(&r);
                if let Some(hint) = path
                    && ui
                        .button(strings::tr(ui.ctx(), &txt::DIALOG_BROWSE))
                        .clicked()
                {
                    *browse = Some((
                        field.key.clone(),
                        request_for(
                            &field.descriptor.label,
                            v,
                            &hint,
                            &format!("{command}.{}", field.key),
                        ),
                    ));
                }
                r
            })
            .inner
        }
        (v, _) => ui.monospace(v.to_json().to_string()),
    };
    r.labelled_by(label)
}

/// The choice a path field's Browse asks for: titled by the hint, else by
/// the field's label; its last folder remembered under the hint's purpose,
/// else `purpose`. A value naming a folder (or a file in one) starts there,
/// over the purpose's last folder.
fn request_for(label: &str, value: &str, hint: &PathHint, purpose: &str) -> FileRequest {
    let title = hint.title.as_deref().unwrap_or(label);
    let mut r = match hint.kind {
        PathKind::Dir => FileRequest::folder(title),
        PathKind::File => FileRequest::open(title),
    }
    .purpose(hint.purpose.as_deref().unwrap_or(purpose));
    r = match value_dir(value) {
        Some(dir) => r.force_directory(dir),
        None => r.directory(start_dir(value)),
    };
    if !hint.extensions.is_empty() {
        let exts: Vec<&str> = hint.extensions.iter().map(String::as_str).collect();
        let name = hint.filter_name.clone().unwrap_or_else(|| exts.join(", "));
        r = r.filter(&name, &exts);
    }
    r
}

/// The folder a value names, or holds its file: none for an empty value or
/// one whose folder is gone.
fn value_dir(value: &str) -> Option<PathBuf> {
    if value.trim().is_empty() {
        return None;
    }
    let p = Path::new(value);
    if p.is_dir() {
        return Some(p.to_path_buf());
    }
    p.parent().filter(|d| d.is_dir()).map(Path::to_path_buf)
}

/// Starts the choice a Browse asked for (through the files plugin, else
/// the in-app picker inside the dialog), and writes a finished choice
/// into its field.
fn browse(app: &AppHandle, o: &mut Open) {
    if let Some((key, request)) = o.browse.take() {
        match app.service(&FILES) {
            Some(f) => {
                let (id, pending) = f.choose_inline(app, request);
                o.choosing = Some((key, id, pending));
            }
            None => o.picking = Some((key, FilePicker::new(&request))),
        }
    }
    let Some(result) = o.choosing.as_ref().and_then(|(_, _, p)| p.take()) else {
        return;
    };
    let Some((key, ..)) = o.choosing.take() else {
        return;
    };
    match files::chosen(&result) {
        Ok(files::Chosen::Paths(paths)) => {
            if let (Dialog::Form(f), Some(p)) = (&mut o.dialog, paths.first())
                && let Some(field) = f.fields.iter_mut().find(|x| x.key == key)
            {
                field.value = Value::Text(p.display().to_string());
            }
        }
        Ok(files::Chosen::Cancelled) => {}
        Err(e) => o.error = Some(e),
    }
}

/// Where a chooser starts: the value's folder, else home, else the root.
fn start_dir(value: &str) -> PathBuf {
    let p = Path::new(value);
    if p.is_dir() {
        return p.to_path_buf();
    }
    if let Some(parent) = p.parent().filter(|d| d.is_dir()) {
        return parent.to_path_buf();
    }
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .filter(|d| d.is_dir())
        .unwrap_or_else(|| PathBuf::from("/"))
}

/// The entries of a folder a picker lists: folders, then the files the
/// hint accepts (none for a folder picker), by name; hidden ones left
/// out.
pub fn entries(dir: &Path, hint: &PathHint) -> Vec<(PathBuf, bool)> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<(PathBuf, bool)> = read
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            !p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with('.'))
        })
        .filter_map(|p| {
            let is_dir = p.is_dir();
            (is_dir || (hint.kind == PathKind::File && hint.accepts(&p))).then_some((p, is_dir))
        })
        .collect();
    out.sort_by(|a, b| (!a.1, &a.0).cmp(&(!b.1, &b.0)));
    out
}
