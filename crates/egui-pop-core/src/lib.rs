//! The egui layer of egui-pop (layer L2, see ADR 0001): what an
//! application framework needs from egui, below the application API.
//!
//! - [`theme`]: design tokens into egui's style, typed tokens in the
//!   context;
//! - [`focus`]: focus scopes and the focus chain, rebuilt each pass;
//! - [`frame`]: a window's own title bar and resize edges, publishing
//!   their hit regions in physical pixels;
//! - [`focus_mode`]: whether the pointer gives the keyboard (click or
//!   hover, as the window manager does or as the user chose);
//! - [`keys`]: the key dispatcher (chords, consumption, traces);
//! - [`motion`]: the motion clock (frozen in tests, still under reduced
//!   motion) and the delayed busy indicator;
//! - [`layers`]: ranks fixing the order of the foreground layers (lying-over
//!   zones, then overlays, then menus and popups);
//! - [`overlay`]: the overlay stack (top-layer dismissal, modality,
//!   focus restore);
//! - [`band`]: the header band a movable dialog or a palette is dragged
//!   by;
//! - [`field`]: a field's state (modified, required, invalid, disabled
//!   with a reason, read-only, pending) drawn, announced and reported;
//! - [`input`]: the decorated input (placeholder, slots, clear, attached
//!   and split buttons, a dropdown) and the split button;
//! - [`tab`]: Tab order in focus scopes (reading order, indices,
//!   groups; cycling in a modal) and F6 between panels;
//! - [`regions`]: F6 through a window's parts, built on focus scopes;
//! - [`param`]: the editor a value descriptor calls for, in the three
//!   binding modes;
//! - [`slider`]: darktable-style sliders (soft and hard range, fine
//!   and coarse, reset, typed expressions, a quad button), logarithmic,
//!   on a gradient track, or a range with two thumbs; a hook on every
//!   change;
//! - [`progress`]: progress bars, rings, meters and spinners (delayed),
//!   on the motion clock, named for assistive technologies;
//! - [`placeholder`]: skeletons standing in for loading content, and
//!   empty states;
//! - [`late`]: a cell for a value arriving after asynchronous work
//!   (pending, fresh, refreshing, failed with Retry), its size kept;
//! - [`placement`]: floating elements placed with flip and shift;
//! - [`pointer`](mod@pointer): the pointer gestures in force (the profile's table
//!   canvases read) and the wheel read raw, unit and modifiers kept;
//! - [`scale`]: the window's scales, crisp strokes, the scale-changed
//!   signal, the interface zoom's steps;
//! - [`a11y`]: accessible names and an announcer;
//! - [`strings`]: the library's own strings, by key, with English
//!   fallbacks;
//! - [`icon`]: icons by role, sized and coloured from tokens;
//! - [`areas`]: the area registry: what each interactive area writes
//!   (display, navigate, edit), an edit area's grips at rest, cursor and
//!   hover card drawn by the framework, inert while its panel is stale;
//! - [`hover_card`]: rich hover cards (formatted text, rows, live
//!   values, command links) next to any widget, read by agents as data;
//! - [`indicator`]: micro-indicators (dots and LEDs, badges, pips,
//!   flags, swatches, icons by state) drawn by the kit, passive or
//!   buttons, inline or on a widget, recorded for agents;
//! - [`note`]: an inline message in sentences (an error, a warning),
//!   wrapped, selectable and copyable, announced to screen readers;
//! - [`ui`]: layout helpers named by role on egui's `Ui` (text roles,
//!   spacing by intent, a card and a button in a tone);
//! - [`sections`]: collapsible sections stacked in a panel, each a
//!   band over its own scrolling body, folded and resized, remembered;
//! - [`fold`]: a group folding inside a panel under its header band,
//!   and a hand-built tree's rows with their toggles, kept by id;
//! - [`persist`]: documents written atomically, with a backup and
//!   migrations;
//! - [`fault`]: fault boundaries showing an error card on panic;
//! - [`binding`]: plain, bound and watch-only values;
//! - [`latest`]: a slow load following a selection, the latest asked
//!   winning, nothing run behind a hidden panel;
//! - [`thumbnail`]: thumbnails and a virtualised grid of them;
//! - [`rating`]: rating stars, edited (a preview under the pointer, the
//!   current value as a ghost, a click on it clears) or shown, drawn by
//!   the kit;
//! - [`widgets`]: egui's checkbox, radio button, selectable row and
//!   combo box arrow drawn through the kit, and a toggle chip;
//! - [`state`]: typed slots for the state kept in egui's memory,
//!   listed by the debug bridge;
//! - [`debug`]: the debug bridge and its collectors;
//! - [`inspect`]: the element picker behind devtools' inspect mode.

pub mod a11y;
pub mod areas;
pub mod band;
pub mod binding;
pub mod canvas;
pub mod compact;
pub mod debug;
pub mod fault;
pub mod field;
pub mod focus;
pub mod focus_mode;
pub mod fold;
pub mod fonts;
pub mod frame;
pub mod hover_card;
pub mod icon;
pub mod icon_set;
pub mod indicator;
pub mod input;
pub mod inspect;
pub mod keys;
pub mod kit;
pub mod knob;
pub mod late;
pub mod latest;
pub mod layers;
pub mod motion;
pub mod note;
pub mod number;
pub mod overlay;
pub mod param;
pub mod persist;
mod place;
pub mod placeholder;
pub mod placement;
pub mod pointer;
pub mod progress;
pub mod rating;
pub mod regions;
mod reveal;
mod ring;
mod roving;
pub mod scale;
pub mod schema;
mod scroll_keys;
pub mod sections;
pub mod segmented;
pub mod slider;
mod stay;
pub mod strings;
pub mod tab;
pub mod theme;
pub mod thumbnail;
pub mod tooltip;
pub mod ui;
pub mod widgets;
pub mod window_surface;

pub mod state;

pub use egui;
pub use egui_pop_model as model;
pub use egui_pop_tokens as tokens;
pub use state::lock;
