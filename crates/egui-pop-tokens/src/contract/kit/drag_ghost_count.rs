//! The contract of the default kit's `drag-ghost-count` component.

use super::super::{Required, comp};

pub(crate) const CONTRACT: &[Required] = &[
    comp(
        "drag-ghost-count.shape",
        "string",
        "the handler drawing a ghost's count",
    ),
    comp(
        "drag-ghost-count.rest.fill",
        "color",
        "a ghost's count badge",
    ),
    comp("drag-ghost-count.rest.text", "color", "a ghost's count"),
];
