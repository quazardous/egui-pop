//! The contract of the default kit's `drag-ghost` component.

use super::super::{Required, comp};

pub(crate) const CONTRACT: &[Required] = &[
    comp(
        "drag-ghost.shape",
        "string",
        "the handler drawing a drag's ghost",
    ),
    comp(
        "drag-ghost.width",
        "dimension",
        "a dragged thumbnail's longest side",
    ),
    comp(
        "drag-ghost.height",
        "dimension",
        "a dragged object's chip height",
    ),
    comp(
        "drag-ghost.padding-x",
        "dimension",
        "between a ghost chip's icon, name and sides",
    ),
    comp(
        "drag-ghost.offset",
        "dimension",
        "how far each edge of a dragged stack sits",
    ),
    comp(
        "drag-ghost.opacity",
        "number",
        "how opaque a drag's ghost is",
    ),
    comp("drag-ghost.rest.fill", "color", "a ghost's fill"),
    comp("drag-ghost.rest.border-color", "color", "a ghost's border"),
    comp(
        "drag-ghost.rest.border-width",
        "dimension",
        "a ghost's border width",
    ),
    comp("drag-ghost.rest.radius", "dimension", "a ghost's corners"),
    comp("drag-ghost.rest.text", "color", "a ghost chip's name"),
];
