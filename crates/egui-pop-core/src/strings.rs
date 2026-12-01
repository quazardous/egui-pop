//! The strings egui-pop shows (Cancel, Retry, accessibility
//! descriptions, the titles of what plugins declare), by key with English
//! fallbacks. An application installs a [`Strings`] provider (the
//! `egui-pop-i18n` plugin, for instance); without one, the fallbacks are
//! used.
//!
//! Keys are Fluent message ids, with an optional attribute
//! (`egui-pop-retry`, `command-app-quit.title`), so a provider can read
//! them from `.ftl` catalogues as they are. Placeholders are written as
//! Fluent writes them, `{ $name }`, and filled by [`tr_args`] with text
//! kept as given (a folder named "2026" stays "2026"), or by [`tr_with`]
//! with typed [`Arg`]s, where a number ([`Arg::Num`]) is written as the
//! language writes numbers ("1,234", "1 234").
//!
//! What plugins declare (commands, panels, menus, settings, plugins,
//! the context stack's frames) is
//! translated through keys derived from its stable id, never from its
//! English, so rewording English keeps the translations:
//!
//! | What | Key |
//! |---|---|
//! | a command's title, description | `command-<id>.title`, `.description` |
//! | a command's category | `category-<english>` (categories have no id) |
//! | a panel's title | `panel-<id>.title` |
//! | a submenu's label | `menu-<id>.label` |
//! | a setting's label, description | `setting-<id>.label`, `.description` |
//! | one value of a choice setting | `setting-<id>-choice-<value>` |
//! | a plugin's title (a settings section) | `plugin-<id>.title` |
//! | a frame's title (a crumb, a mode chip) | `frame-<id>.title` |
//!
//! where every id is written with [`slug`] (a category's English in
//! lower case).
//!
//! ```
//! use std::sync::Arc;
//! use egui_pop_core::strings::{self, MapStrings, RETRY};
//!
//! let ctx = egui::Context::default();
//! assert_eq!(strings::tr(&ctx, &RETRY), "Retry");
//! strings::install(&ctx, Arc::new(MapStrings::new("fr").with(RETRY.key, "Réessayer")));
//! assert_eq!(strings::tr(&ctx, &RETRY), "Réessayer");
//! assert_eq!(strings::command_title(&ctx, "app.quit", "Quit"), "Quit");
//! ```

use std::collections::BTreeMap;
use std::sync::Arc;

use egui::Context;

use crate::state::Slot;

/// A string's key and its English fallback. `{ $name }` placeholders are
/// filled by [`tr_args`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StrKey {
    pub key: &'static str,
    pub fallback: &'static str,
}

impl StrKey {
    pub const fn new(key: &'static str, fallback: &'static str) -> Self {
        Self { key, fallback }
    }
}

pub const OK: StrKey = StrKey::new("egui-pop-ok", "OK");
pub const CANCEL: StrKey = StrKey::new("egui-pop-cancel", "Cancel");
pub const CLOSE: StrKey = StrKey::new("egui-pop-close", "Close");
pub const RESET: StrKey = StrKey::new("egui-pop-reset", "Reset");
pub const RETRY: StrKey = StrKey::new("egui-pop-retry", "Retry");
pub const SCROLLABLE_CONTENT: StrKey =
    StrKey::new("egui-pop-scrollable-content", "Scrollable content");
pub const FAULT_TITLE: StrKey = StrKey::new("egui-pop-fault-title", "{ $name } stopped working");
pub const FAULT_BODY: StrKey = StrKey::new(
    "egui-pop-fault-body",
    "The rest of the application is fine. Retry, or report the message below.",
);
pub const HELD_BY: StrKey = StrKey::new("egui-pop-value-held-by", "Being changed by { $origin }");
pub const READ_ONLY: StrKey = StrKey::new("egui-pop-value-read-only", "Read only");
/// A bound widget's tooltip when its path holds no value.
pub const NO_VALUE: StrKey = StrKey::new("egui-pop-value-missing", "no value at `{ $path }`");
/// The window frame's buttons (the close button says [`CLOSE`]).
pub const MINIMIZE: StrKey = StrKey::new("egui-pop-frame-minimize", "Minimize");
pub const MAXIMIZE: StrKey = StrKey::new("egui-pop-frame-maximize", "Maximize");
pub const RESTORE: StrKey = StrKey::new("egui-pop-frame-restore", "Restore");
/// A full screen window's button in place of maximize.
pub const EXIT_FULLSCREEN: StrKey =
    StrKey::new("egui-pop-frame-exit-fullscreen", "Exit full screen");
/// A slider's typed entry, open over its bar, as assistive technologies
/// name it.
pub const SLIDER_ENTRY: StrKey = StrKey::new("egui-pop-slider-entry", "{ $label }, typed value");
/// A range slider's thumbs, as assistive technologies name them.
pub const SLIDER_MINIMUM: StrKey = StrKey::new("egui-pop-slider-minimum", "{ $label }, minimum");
pub const SLIDER_MAXIMUM: StrKey = StrKey::new("egui-pop-slider-maximum", "{ $label }, maximum");
/// A slider's or a knob's menu item opening its typed entry.
pub const SLIDER_TYPE_VALUE: StrKey = StrKey::new("egui-pop-slider-type-value", "Type a value");
/// A number input's arrows, as assistive technologies name them.
pub const NUMBER_INCREASE: StrKey = StrKey::new("egui-pop-number-increase", "Increase { $label }");
pub const NUMBER_DECREASE: StrKey = StrKey::new("egui-pop-number-decrease", "Decrease { $label }");
/// Why a number input refused a typed value.
pub const NUMBER_NOT_A_NUMBER: StrKey = StrKey::new("egui-pop-number-not-a-number", "Not a number");
pub const NUMBER_WHOLE: StrKey = StrKey::new("egui-pop-number-whole", "A whole number is expected");
pub const NUMBER_OUT_OF_RANGE: StrKey = StrKey::new(
    "egui-pop-number-out-of-range",
    "Between { $min } and { $max }",
);

/// A busy indicator without a label of its own.
pub const BUSY: StrKey = StrKey::new("egui-pop-busy", "Busy");
/// A skeleton standing in for content that loads.
pub const LOADING: StrKey = StrKey::new("egui-pop-loading", "Loading");
/// A late value's placeholder, its spinner and its Retry button, as
/// assistive technologies name them.
pub const LATE_LOADING: StrKey = StrKey::new("egui-pop-late-loading", "Loading { $name }");
pub const LATE_UPDATING: StrKey = StrKey::new("egui-pop-late-updating", "Updating { $name }");
pub const LATE_RETRY: StrKey = StrKey::new("egui-pop-late-retry", "Retry { $name }");

/// What an indicator means, when the application gives it no name of
/// its own: an LED's state, a flag, a pip, a swatch.
pub const INDICATOR_OFF: StrKey = StrKey::new("egui-pop-indicator-off", "Off");
pub const INDICATOR_ON: StrKey = StrKey::new("egui-pop-indicator-on", "On");
pub const INDICATOR_WARNING: StrKey = StrKey::new("egui-pop-indicator-warning", "Warning");
pub const INDICATOR_ERROR: StrKey = StrKey::new("egui-pop-indicator-error", "Error");
pub const INDICATOR_MODIFIED: StrKey = StrKey::new("egui-pop-indicator-modified", "Modified");
pub const INDICATOR_PINNED: StrKey = StrKey::new("egui-pop-indicator-pinned", "Pinned");
pub const INDICATOR_REQUIRED: StrKey = StrKey::new("egui-pop-indicator-required", "Required");
pub const INDICATOR_INVALID: StrKey = StrKey::new("egui-pop-indicator-invalid", "Invalid");
pub const INDICATOR_DONE: StrKey = StrKey::new("egui-pop-indicator-done", "Done");
pub const INDICATOR_FAILED: StrKey = StrKey::new("egui-pop-indicator-failed", "Failed");
pub const INDICATOR_PERCENT: StrKey = StrKey::new("egui-pop-indicator-percent", "{ $percent }%");
pub const INDICATOR_NO_COLOR: StrKey = StrKey::new("egui-pop-indicator-no-color", "No colour");
pub const INDICATOR_MIXED: StrKey = StrKey::new("egui-pop-indicator-mixed", "Mixed");
/// A value's marks (`indicator::ValueMark`).
pub const INDICATOR_CHANGED: StrKey =
    StrKey::new("egui-pop-indicator-changed", "Changed from its default");
pub const INDICATOR_HELD: StrKey = StrKey::new("egui-pop-indicator-held", "Held by { $by }");
pub const INDICATOR_MOVED: StrKey = StrKey::new("egui-pop-indicator-moved", "Moved by { $by }");
/// A decorated input's clear button.
pub const INPUT_CLEAR: StrKey = StrKey::new("egui-pop-input-clear", "Clear { $label }");
/// A decorated input's dropdown chevron.
pub const INPUT_CHOICES: StrKey = StrKey::new("egui-pop-input-choices", "{ $label }, choices");
/// A split button's chevron.
pub const INPUT_MORE: StrKey = StrKey::new("egui-pop-input-more", "{ $label }, more");
/// The boundary between two sections of a stack, named after the one
/// above it (`sections::Sections`).
pub const SECTION_RESIZE: StrKey = StrKey::new("egui-pop-section-resize", "Resize { $section }");
/// A tree row's toggle, named after its row (`fold::TreeRow`).
pub const FOLD_TOGGLE: StrKey = StrKey::new("egui-pop-fold-toggle", "Show or hide { $item }");
pub const DIALOG_RESIZE: StrKey = StrKey::new("egui-pop-dialog-resize", "Resize { $dialog }");
/// A field's states, as markers and assistive technologies say them.
pub const FIELD_REQUIRED: StrKey = StrKey::new("egui-pop-field-required", "Required");
pub const FIELD_MODIFIED_SAVED: StrKey =
    StrKey::new("egui-pop-field-modified-saved", "Changed since saved");
pub const FIELD_MODIFIED_DEFAULT: StrKey = StrKey::new(
    "egui-pop-field-modified-default",
    "Changed from the default",
);
pub const FIELD_RESET: StrKey = StrKey::new("egui-pop-field-reset", "Reset { $label } to default");
pub const FIELD_PENDING: StrKey = StrKey::new("egui-pop-field-pending", "Being checked");
pub const FIELD_DISABLED: StrKey =
    StrKey::new("egui-pop-field-disabled", "Unavailable: { $reason }");
/// Rating stars' accessible name (`rating::RatingStars`).
pub const RATING: StrKey = StrKey::new("egui-pop-rating", "Rating");
/// A rating as read aloud, and a shown rating's name: "3 of 5".
pub const RATING_VALUE: StrKey = StrKey::new("egui-pop-rating-value", "{ $stars } of 5");
/// A star's tooltip and name: what a click on it gives.
pub const RATING_SET: StrKey = StrKey::new("egui-pop-rating-set", "Set { $stars } of 5");
/// The tooltip and name of the star of the current rating: a click clears it.
pub const RATING_CLEAR: StrKey = StrKey::new("egui-pop-rating-clear", "Clear rating");
/// A segmented control's button holding the options that do not fit.
pub const SEGMENTED_MORE: StrKey =
    StrKey::new("egui-pop-segmented-more", "More choices: { $control }");
/// A note's Copy button: its name and tooltip.
pub const NOTE_COPY: StrKey = StrKey::new("egui-pop-note-copy", "Copy");
/// Said beside a note's Copy button for a moment after a click.
pub const NOTE_COPIED: StrKey = StrKey::new("egui-pop-note-copied", "Copied.");
/// The title of a note's folded technical details.
pub const NOTE_DETAILS: StrKey = StrKey::new("egui-pop-note-details", "Details");
/// The name and tooltip of an information note's symbol.
pub const NOTE_INFO: StrKey = StrKey::new("egui-pop-note-info", "Information");
/// The name and tooltip of a success note's symbol.
pub const NOTE_SUCCESS: StrKey = StrKey::new("egui-pop-note-success", "Success");
/// The name and tooltip of a warning note's symbol.
pub const NOTE_WARNING: StrKey = StrKey::new("egui-pop-note-warning", "Warning");
/// The name and tooltip of an error note's symbol.
pub const NOTE_ERROR: StrKey = StrKey::new("egui-pop-note-error", "Error");

/// Every string egui-pop core shows, for catalogues and tests.
pub const ALL: &[StrKey] = &[
    OK,
    CANCEL,
    CLOSE,
    RESET,
    RETRY,
    SCROLLABLE_CONTENT,
    FAULT_TITLE,
    FAULT_BODY,
    HELD_BY,
    READ_ONLY,
    NO_VALUE,
    MINIMIZE,
    MAXIMIZE,
    RESTORE,
    EXIT_FULLSCREEN,
    SLIDER_ENTRY,
    SLIDER_MINIMUM,
    SLIDER_MAXIMUM,
    SLIDER_TYPE_VALUE,
    NUMBER_INCREASE,
    NUMBER_DECREASE,
    NUMBER_NOT_A_NUMBER,
    NUMBER_WHOLE,
    NUMBER_OUT_OF_RANGE,
    BUSY,
    LOADING,
    LATE_LOADING,
    LATE_UPDATING,
    LATE_RETRY,
    INDICATOR_OFF,
    INDICATOR_ON,
    INDICATOR_WARNING,
    INDICATOR_ERROR,
    INDICATOR_MODIFIED,
    INDICATOR_PINNED,
    INDICATOR_REQUIRED,
    INDICATOR_INVALID,
    INDICATOR_DONE,
    INDICATOR_FAILED,
    INDICATOR_PERCENT,
    INDICATOR_NO_COLOR,
    INDICATOR_MIXED,
    INDICATOR_CHANGED,
    INDICATOR_HELD,
    INDICATOR_MOVED,
    INPUT_CLEAR,
    INPUT_CHOICES,
    INPUT_MORE,
    SECTION_RESIZE,
    FOLD_TOGGLE,
    DIALOG_RESIZE,
    FIELD_REQUIRED,
    FIELD_MODIFIED_SAVED,
    FIELD_MODIFIED_DEFAULT,
    FIELD_RESET,
    FIELD_PENDING,
    FIELD_DISABLED,
    RATING,
    RATING_VALUE,
    RATING_SET,
    RATING_CLEAR,
    SEGMENTED_MORE,
    NOTE_COPY,
    NOTE_COPIED,
    NOTE_DETAILS,
    NOTE_INFO,
    NOTE_SUCCESS,
    NOTE_WARNING,
    NOTE_ERROR,
];

/// A value placed in a `{ $name }` placeholder.
///
/// Text is placed as it is, even when it looks like a number (a folder
/// named "2026", a file named "1e3"); a number is written as the
/// language writes numbers, its thousands grouped, and selects a plural
/// form in a catalogue. Built with `into()` from text or a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arg<'a> {
    /// Text, placed verbatim.
    Str(&'a str),
    /// A number, formatted for the language.
    Num(f64),
}

impl<'a> From<&'a str> for Arg<'a> {
    fn from(s: &'a str) -> Self {
        Arg::Str(s)
    }
}

impl<'a> From<&'a String> for Arg<'a> {
    fn from(s: &'a String) -> Self {
        Arg::Str(s)
    }
}

macro_rules! arg_from_number {
    ($($t:ty),*) => {$(
        impl From<$t> for Arg<'_> {
            fn from(n: $t) -> Self {
                Arg::Num(n as f64)
            }
        }
    )*};
}
arg_from_number!(f64, f32, usize, isize, u8, u16, u32, u64, i8, i16, i32, i64);

impl Arg<'_> {
    /// The value as plain text: text as it is, a number as Rust writes
    /// it (`1234`, `0.5`), for a provider with no number formatting.
    pub fn plain(&self) -> String {
        match self {
            Arg::Str(s) => (*s).to_string(),
            Arg::Num(n) => n.to_string(),
        }
    }
}

/// Text arguments as [`Arg::Str`].
fn text_args<'a>(args: &[(&'a str, &'a str)]) -> Vec<(&'a str, Arg<'a>)> {
    args.iter().map(|(k, v)| (*k, Arg::Str(v))).collect()
}

/// Gives the text of a key in the current language, if it has one.
pub trait Strings: Send + Sync {
    /// The text for a key; `None` falls back to English.
    fn get(&self, key: &str) -> Option<String>;

    /// The text for a key with its arguments placed; `None` falls back
    /// to English. By default [`Strings::get`] with its `{ $name }`
    /// placeholders filled; a provider formatting its own (plurals,
    /// numbers) overrides it.
    ///
    /// Text arguments ([`Arg::Str`]) are placed verbatim; only numbers
    /// ([`Arg::Num`]) may be formatted.
    fn get_args(&self, key: &str, args: &[(&str, Arg<'_>)]) -> Option<String> {
        self.get(key).map(|t| fill_with(&t, args))
    }

    /// The language, as a BCP 47 tag.
    fn language(&self) -> &str {
        "en"
    }

    /// A number as the language writes it, with exactly `decimals`
    /// digits after the separator and its thousands grouped; `None`
    /// writes it as Rust does (`1234.50`). A provider that knows the
    /// locale's separators overrides it.
    fn number(&self, value: f64, decimals: usize) -> Option<String> {
        let _ = (value, decimals);
        None
    }

    /// A number already written (by [`Strings::number`]) followed by its
    /// unit (`EV`, `px`, `%`), with the space the language puts between
    /// them: French puts a narrow no-break space. `None` puts a plain
    /// space, as English does.
    fn quantity(&self, number: &str, unit: &str) -> Option<String> {
        let _ = (number, unit);
        None
    }
}

/// No translations: every string is its English fallback.
#[derive(Clone, Copy, Debug, Default)]
pub struct English;

impl Strings for English {
    fn get(&self, _key: &str) -> Option<String> {
        None
    }
}

/// Translations from a map, for tests and small applications.
#[derive(Clone, Debug, Default)]
pub struct MapStrings {
    language: String,
    map: BTreeMap<String, String>,
}

impl MapStrings {
    pub fn new(language: &str) -> Self {
        Self {
            language: language.into(),
            map: BTreeMap::new(),
        }
    }

    pub fn with(mut self, key: &str, text: &str) -> Self {
        self.map.insert(key.into(), text.into());
        self
    }
}

impl Strings for MapStrings {
    fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }

    fn language(&self) -> &str {
        &self.language
    }
}

/// The installed provider.
const PROVIDER: Slot<Arc<dyn Strings>> = Slot::opaque("core.strings.provider");

/// Installs a provider for a context.
pub fn install(ctx: &Context, strings: Arc<dyn Strings>) {
    PROVIDER.set(ctx, strings);
}

/// Which provider is installed, as an identity that changes when another
/// one is installed (`None`: the built-in English). A cache of translated
/// texts keys on it.
pub fn provider_id(ctx: &Context) -> Option<usize> {
    PROVIDER
        .get(ctx)
        .map(|s| Arc::as_ptr(&s).cast::<()>() as usize)
}

/// The installed provider (English when none is).
pub fn provider(ctx: &Context) -> Arc<dyn Strings> {
    PROVIDER.get(ctx).unwrap_or_else(|| Arc::new(English))
}

/// A number in the interface's language, with exactly `decimals` digits
/// after the separator (slider values, readouts):
/// [`Strings::number`], else as Rust writes it.
///
/// ```
/// assert_eq!(egui_pop_core::strings::number(&egui::Context::default(), 1234.5, 2), "1234.50");
/// ```
pub fn number(ctx: &Context, value: f64, decimals: usize) -> String {
    provider(ctx)
        .number(value, decimals)
        .unwrap_or_else(|| format!("{value:.decimals$}"))
}

/// A number already written followed by its unit, in the interface's
/// language: [`Strings::quantity`], else with a plain space between
/// them. An empty unit gives the number alone.
///
/// ```
/// let ctx = egui::Context::default();
/// assert_eq!(egui_pop_core::strings::quantity(&ctx, "1.50", "EV"), "1.50 EV");
/// assert_eq!(egui_pop_core::strings::quantity(&ctx, "3", ""), "3");
/// ```
pub fn quantity(ctx: &Context, number: &str, unit: &str) -> String {
    if unit.is_empty() {
        return number.to_string();
    }
    provider(ctx)
        .quantity(number, unit)
        .unwrap_or_else(|| format!("{number} {unit}"))
}

/// The English shown when a provider has nothing: the fallback, else
/// the key itself.
fn english(key: &str, fallback: &str) -> String {
    if fallback.is_empty() {
        key.to_string()
    } else {
        fallback.to_string()
    }
}

/// The text of a key.
pub fn tr(ctx: &Context, key: &StrKey) -> String {
    lookup(ctx, key.key, key.fallback)
}

/// The text of a key with its `{ $name }` placeholders filled with
/// text, placed verbatim even when it looks like a number. A count or a
/// size to write as the language writes numbers goes through
/// [`tr_with`].
pub fn tr_args(ctx: &Context, key: &StrKey, args: &[(&str, &str)]) -> String {
    lookup_args(ctx, key.key, key.fallback, args)
}

/// The text of a key with its `{ $name }` placeholders filled with typed
/// arguments: text verbatim, numbers formatted for the language.
///
/// ```
/// use egui_pop_core::strings::{self, StrKey};
///
/// const OPENED: StrKey = StrKey::new("opened", "{ $folder }: { $count } items");
/// let ctx = egui::Context::default();
/// let text = strings::tr_with(&ctx, &OPENED, &[("folder", "2026".into()), ("count", 3.into())]);
/// assert_eq!(text, "2026: 3 items");
/// ```
pub fn tr_with(ctx: &Context, key: &StrKey, args: &[(&str, Arg<'_>)]) -> String {
    lookup_with(ctx, key.key, key.fallback, args)
}

/// The text of any key, with the English to show without a translation
/// (the key itself when `fallback` is empty).
pub fn lookup(ctx: &Context, key: &str, fallback: &str) -> String {
    provider(ctx)
        .get(key)
        .unwrap_or_else(|| english(key, fallback))
}

/// [`lookup`] with text arguments, placed verbatim.
pub fn lookup_args(ctx: &Context, key: &str, fallback: &str, args: &[(&str, &str)]) -> String {
    lookup_with(ctx, key, fallback, &text_args(args))
}

/// [`lookup`] with typed arguments (see [`tr_with`]).
pub fn lookup_with(ctx: &Context, key: &str, fallback: &str, args: &[(&str, Arg<'_>)]) -> String {
    provider(ctx)
        .get_args(key, args)
        .unwrap_or_else(|| fill_with(&english(key, fallback), args))
}

/// Fills `{ $name }` (and `{$name}`) placeholders with text.
pub fn fill(text: &str, args: &[(&str, &str)]) -> String {
    fill_with(text, &text_args(args))
}

/// Fills `{ $name }` (and `{$name}`) placeholders with typed arguments,
/// numbers written plain ([`Arg::plain`]).
pub fn fill_with(text: &str, args: &[(&str, Arg<'_>)]) -> String {
    let mut text = text.to_string();
    for (name, value) in args {
        let value = value.plain();
        text = text
            .replace(&format!("{{ ${name} }}"), &value)
            .replace(&format!("{{${name}}}"), &value);
    }
    text
}

/// A stable id written as part of a Fluent identifier: ASCII letters,
/// digits and `-` are kept, every other character becomes `-`
/// (`app.quit` gives `app-quit`). Two ids that differ only by those
/// characters share a key.
pub fn slug(id: &str) -> String {
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

/// The kinds of declarations translated by derived keys.
pub mod kind {
    pub const COMMAND: &str = "command";
    pub const CATEGORY: &str = "category";
    pub const PANEL: &str = "panel";
    pub const MENU: &str = "menu";
    pub const SETTING: &str = "setting";
    pub const PLUGIN: &str = "plugin";
    /// A frame of the context stack: a place or a mode.
    pub const FRAME: &str = "frame";
    /// A type of clipboard item (its title: "a colour").
    pub const CLIP: &str = "clip";
}

/// The key of a declaration's text: `<kind>-<slug(id)>`, then
/// `.<attr>` when given.
pub fn declared_key(kind: &str, id: &str, attr: Option<&str>) -> String {
    match attr {
        Some(a) => format!("{kind}-{}.{a}", slug(id)),
        None => format!("{kind}-{}", slug(id)),
    }
}

/// A declaration's text in the current language, else its English.
pub fn declared(ctx: &Context, kind: &str, id: &str, attr: Option<&str>, english: &str) -> String {
    lookup(ctx, &declared_key(kind, id, attr), english)
}

/// A command derived from a panel (`<panel>.focus`, `<panel>.toggle`):
/// its title and description are shared texts with a `{ $panel }`
/// placeholder, filled with the panel's title in the interface's
/// language, so a catalogue translates them once for every panel. A
/// translation under the command's own keys still wins.
#[derive(Clone, Debug, PartialEq)]
pub struct PanelCommand {
    pub title: StrKey,
    pub description: StrKey,
    /// The panel's id.
    pub panel: String,
    /// The panel's English title.
    pub panel_title: String,
}

/// The commands derived from panels, by command id.
pub type PanelCommands = Arc<BTreeMap<String, PanelCommand>>;

const PANEL_COMMANDS: Slot<PanelCommands> = Slot::new("core.strings.panel_commands");

/// Installs the commands derived from panels for a context (see
/// [`PanelCommand`]); the application does it for each context it is
/// drawn in.
pub fn set_panel_commands(ctx: &Context, commands: PanelCommands) {
    PANEL_COMMANDS.set(ctx, commands);
}

/// The commands derived from panels installed for a context.
pub fn panel_commands(ctx: &Context) -> Option<PanelCommands> {
    PANEL_COMMANDS.get(ctx)
}

/// The panel a command is derived from, with its shared texts.
pub fn panel_command(ctx: &Context, command: &str) -> Option<PanelCommand> {
    panel_commands(ctx).and_then(|m| m.get(command).cloned())
}

/// A panel command's text: its own key when translated, else the shared
/// text, `{ $panel }` filled.
fn panel_command_text(
    ctx: &Context,
    id: &str,
    attr: &str,
    shared: &StrKey,
    p: &PanelCommand,
) -> String {
    let panel = panel_title(ctx, &p.panel, &p.panel_title);
    let args = [("panel", Arg::Str(&panel))];
    provider(ctx)
        .get_args(&declared_key(kind::COMMAND, id, Some(attr)), &args)
        .unwrap_or_else(|| tr_with(ctx, shared, &args))
}

const APPLICATION: Slot<String> = Slot::new("core.strings.application");

/// Sets the application's name for a context: what `{ $application }`
/// says in a command's title ("About { $application }"). The
/// application does it for each context it is drawn in.
pub fn set_application(ctx: &Context, name: &str) {
    if APPLICATION.get(ctx).as_deref() != Some(name) {
        APPLICATION.set(ctx, name.to_string());
    }
}

/// The application's name set for a context (empty when none was).
pub fn application(ctx: &Context) -> String {
    APPLICATION.get(ctx).unwrap_or_default()
}

/// A command's title. A title saying `{ $application }` (in English or
/// in its translation) has it filled with the application's name
/// ([`set_application`]).
///
/// ```
/// use egui_pop_core::strings;
///
/// let ctx = egui::Context::default();
/// strings::set_application(&ctx, "Helios");
/// assert_eq!(strings::command_title(&ctx, "about", "About { $application }"), "About Helios");
/// ```
pub fn command_title(ctx: &Context, id: &str, english: &str) -> String {
    if let Some(p) = panel_command(ctx, id) {
        return panel_command_text(ctx, id, "title", &p.title, &p);
    }
    let name = application(ctx);
    lookup_args(
        ctx,
        &declared_key(kind::COMMAND, id, Some("title")),
        english,
        &[("application", &name)],
    )
}

/// A command's title as a menu, a toolbar or a tray shows it: without the
/// trailing hint of its arguments (``Open a workspace (`path`)`` reads
/// `Open a workspace`), which only the palette, where arguments are
/// typed, keeps. It works on a translated title as on the English one.
///
/// ```
/// use egui_pop_core::strings::without_argument_hint;
///
/// assert_eq!(without_argument_hint("Open a workspace (`path`)"), "Open a workspace");
/// assert_eq!(without_argument_hint("Ouvrir (`chemin` : un dossier)"), "Ouvrir");
/// assert_eq!(without_argument_hint("Zoom (fit)"), "Zoom (fit)");
/// ```
pub fn without_argument_hint(title: &str) -> &str {
    match title.find(" (`") {
        Some(i) if title.ends_with(')') => &title[..i],
        _ => title,
    }
}

/// A command's description (empty stays empty).
pub fn command_description(ctx: &Context, id: &str, english: &str) -> String {
    if english.is_empty() {
        return String::new();
    }
    if let Some(p) = panel_command(ctx, id) {
        return panel_command_text(ctx, id, "description", &p.description, &p);
    }
    declared(ctx, kind::COMMAND, id, Some("description"), english)
}

/// The key of a command category, derived from its English (categories
/// have no id).
pub fn category_key(english: &str) -> String {
    declared_key(kind::CATEGORY, &english.to_lowercase(), None)
}

/// A command category.
pub fn category(ctx: &Context, english: &str) -> String {
    lookup(ctx, &category_key(english), english)
}

/// A panel's title.
pub fn panel_title(ctx: &Context, id: &str, english: &str) -> String {
    declared(ctx, kind::PANEL, id, Some("title"), english)
}

/// A submenu's label.
pub fn menu_label(ctx: &Context, id: &str, english: &str) -> String {
    declared(ctx, kind::MENU, id, Some("label"), english)
}

/// A setting's label.
pub fn setting_label(ctx: &Context, id: &str, english: &str) -> String {
    declared(ctx, kind::SETTING, id, Some("label"), english)
}

/// A setting's description (empty stays empty).
pub fn setting_description(ctx: &Context, id: &str, english: &str) -> String {
    if english.is_empty() {
        return String::new();
    }
    declared(ctx, kind::SETTING, id, Some("description"), english)
}

/// The key of one value of a choice setting.
pub fn setting_choice_key(id: &str, value: &str) -> String {
    format!(
        "{}-choice-{}",
        declared_key(kind::SETTING, id, None),
        slug(value)
    )
}

/// One value of a choice setting, as shown (the value itself without a
/// translation).
pub fn setting_choice(ctx: &Context, id: &str, value: &str) -> String {
    lookup(ctx, &setting_choice_key(id, value), value)
}

/// A plugin's title (the settings form's section).
pub fn plugin_title(ctx: &Context, id: &str, english: &str) -> String {
    declared(ctx, kind::PLUGIN, id, Some("title"), english)
}

/// A frame's title (a place's crumb, a mode's chip): `frame-<id>.title`.
pub fn frame_title(ctx: &Context, id: &str, english: &str) -> String {
    declared(ctx, kind::FRAME, id, Some("title"), english)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derived_keys_are_fluent_ids() {
        assert_eq!(
            declared_key(kind::COMMAND, "app.quit", Some("title")),
            "command-app-quit.title"
        );
        assert_eq!(
            setting_choice_key("appearance.focus", "hover"),
            "setting-appearance-focus-choice-hover"
        );
        assert_eq!(category_key("View"), "category-view");
        assert_eq!(slug("a b/é_c"), "a-b---c");
    }

    #[test]
    fn every_key_is_a_unique_fluent_id() {
        let mut seen = std::collections::BTreeSet::new();
        for k in ALL {
            assert!(seen.insert(k.key), "`{}` twice", k.key);
            assert!(k.key.starts_with("egui-pop-"), "{}", k.key);
            assert!(
                k.key
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{}",
                k.key
            );
        }
    }

    #[test]
    fn a_missing_text_shows_english_then_the_key() {
        let ctx = Context::default();
        assert_eq!(lookup(&ctx, "nowhere", ""), "nowhere");
        assert_eq!(lookup(&ctx, "nowhere", "Here"), "Here");
        assert_eq!(
            lookup_args(&ctx, "k", "Hi { $who }, {$who}", &[("who", "Ada")]),
            "Hi Ada, Ada"
        );
        assert_eq!(category(&ctx, "View"), "View");
        assert_eq!(command_description(&ctx, "x", ""), "");
    }

    #[test]
    fn only_a_trailing_argument_hint_is_stripped() {
        assert_eq!(without_argument_hint("Open (`path`)"), "Open");
        assert_eq!(without_argument_hint("Open (`a`, `b` (opt))"), "Open");
        assert_eq!(
            without_argument_hint("Open (`path`) now"),
            "Open (`path`) now"
        );
        assert_eq!(without_argument_hint("Fit (100%)"), "Fit (100%)");
        assert_eq!(without_argument_hint("(`x`)"), "(`x`)");
        assert_eq!(without_argument_hint(""), "");
    }
}
