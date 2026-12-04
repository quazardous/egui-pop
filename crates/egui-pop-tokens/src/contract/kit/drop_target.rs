//! The contract of the default kit's `drop-target` component.

use super::super::{Required, comp};

pub(crate) const CONTRACT: &[Required] = &[
    comp(
        "drop-target.shape",
        "string",
        "the handler drawing a hovered drop target",
    ),
    comp(
        "drop-target.rest.border-color",
        "color",
        "a drop target that takes the drag",
    ),
    comp(
        "drop-target.rest.border-width",
        "dimension",
        "a drop target's outline width",
    ),
    comp(
        "drop-target.disabled.border-color",
        "color",
        "a drop target that refuses the drag",
    ),
];
