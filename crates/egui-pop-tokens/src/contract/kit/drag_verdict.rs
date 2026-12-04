//! The contract of the default kit's `drag-verdict` component.

use super::super::{Required, comp};

pub(crate) const CONTRACT: &[Required] = &[
    comp(
        "drag-verdict.shape",
        "string",
        "the handler drawing what a drop would do",
    ),
    comp("drag-verdict.height", "dimension", "a drop verdict's size"),
    comp("drag-verdict.rest.fill", "color", "a drop the target takes"),
    comp("drag-verdict.rest.text", "color", "a drop verdict's symbol"),
    comp(
        "drag-verdict.disabled.fill",
        "color",
        "a drop the target refuses",
    ),
];
