//! The contract of the default kit's `dock-area` component.

use super::super::{Required, comp};

pub(crate) const CONTRACT: &[Required] = &[
    comp(
        "dock-area.shape",
        "string",
        "the handler drawing a dock area",
    ),
    comp(
        "dock-area.padding-x",
        "dimension",
        "between every dock area's start and end edges and its panels (side, bottom and centre alike)",
    ),
    comp(
        "dock-area.padding-y",
        "dimension",
        "between every dock area's top and bottom edges and its panels (side, bottom and centre alike)",
    ),
];
