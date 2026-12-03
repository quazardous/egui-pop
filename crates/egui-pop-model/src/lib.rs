//! The logic of egui-pop applications, without egui (layer L1, see
//! ADR 0001): tested fast and headless, and untouched by egui bumps.
//!
//! - [`ids`]: typed ids, one per namespace, serialized as strings;
//! - [`diagnostics`]: what registration ignored or changed, said out loud;
//! - [`registry`]: items tagged with their owner, removable by owner;
//! - [`when`]: context clauses (`listFocus && !textInputFocus`);
//! - [`clock`]: where "now" comes from, injected so tests fix it;
//! - [`commands`]: every action named, run the same way from anywhere;
//! - [`clipboard`]: the clipboard's pure parts (ADR 0015): formats,
//!   items, slots, boundaries, the negotiation of a paste;
//! - [`context`]: the context stack (places and modes, ADR 0012): its
//!   frames, its state, a pure `apply` and `restore`, its documents;
//! - [`field`]: a field's state (modified, required, invalid, disabled
//!   with a reason, read-only, pending);
//! - [`fuzzy`]: fuzzy matching and ranking for search fields;
//! - [`links`]: links' pure parts (ADR 0017): a target parsed and
//!   classified, the request to open it, the policy deciding how and
//!   whether to confirm;
//! - [`keymap`]: keys bound to commands in layers, resolved by focus
//!   depth, with removal, unbinding and a resolution trace;
//! - [`menus`]: menus declared by id, their items commands;
//! - [`pointer`](mod@pointer): pointer gesture profiles (the wheel, a pinch, the
//!   buttons per canvas kind) as keymap bindings, and the table canvases
//!   read;
//! - [`mount`]: the mount contract (ADR 0013): what a component needs,
//!   what a host offers, the rules matching them, and `docs/hosts.md`
//!   written from them;
//! - [`panels`] and [`layout`]: declared panels, a saved arrangement and
//!   its repair;
//! - [`sections`] (deprecated): how a stack of collapsible sections
//!   shares a panel; moved to `egui_stack::sections::plan`;
//! - [`admin`]: the administration app's declarative form tree
//!   (manifests, value scopes, hooks);
//! - [`values`]: the value store (descriptors, writes with origins,
//!   gestures, undo, listeners, settings);
//! - [`doc`]: versioned documents and their migrations;
//! - [`job_rows`]: the rows an application adds to the jobs list, its
//!   row sources, and the list's filter by source and state;
//! - [`jobs`]: the host's background jobs, folded from its `job.*`
//!   events, each with an estimated overall fraction;
//! - [`notice`]: notices, one message for people raised once (an
//!   error, a warning, a success), their bus points and a bounded store;
//! - [`order`]: plugin ordering;
//! - [`tab`]: the Tab order of a focus scope (reading order, indices,
//!   groups).

pub mod admin;
pub mod clipboard;
pub mod clock;
pub mod commands;
pub mod context;
pub mod diagnostics;
pub mod doc;
pub mod field;
pub mod fuzzy;
pub mod history;
pub mod ids;
pub mod job_rows;
pub mod jobs;
pub mod keymap;
pub mod layout;
pub mod links;
pub mod menus;
pub mod mount;
pub mod notice;
pub mod order;
pub mod panels;
pub mod pointer;
pub mod registry;
#[deprecated(
    since = "0.5.0",
    note = "moved to egui_stack::sections::plan, re-exported as \
            egui_pop_core::sections::plan; this copy goes in the next release"
)]
pub mod sections;
pub mod selection;
pub mod tab;
pub mod values;
pub mod when;

/// The `keymap` document's schema.
pub fn keymap_schema() -> doc::Schema {
    doc::Schema::new("keymap", 3)
        .migration(0, doc::same)
        .migration(1, keymap::drop_placeholder_keys)
        .migration(2, keymap::pointer_chords)
}

pub use serde_json;
