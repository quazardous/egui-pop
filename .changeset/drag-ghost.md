---
egui-pop-core: minor
egui-pop-tokens: minor
egui-pop-api: minor
egui-pop-views: patch
---

A drag carries a ghost under the pointer, declared by its source and
painted by the drag session from the kit: the first item's thumbnail with
the edges of a stack and a count badge for several (photos, files), or an
object's icon and name (a keyword, a folder): `bus::drag::start_with`,
`set_ghost` and `Ghost::thumbs`, `Ghost::object`. A target the drag
hovers says what a drop would do (`bus::drag::verdict`, an `Action`: add,
move, copy, tag, link): its symbol on the ghost's corner at once, its
title in a tooltip after a short pause; a refusal shows a no-entry symbol
and its reason at once. The hovered target is outlined, in the accent or
the danger colour. Four kit components style it: `drag-ghost`,
`drag-ghost-count`, `drag-verdict` and `drop-target`; a library grid's
own carry count gives way to the ghost (`pointer::ghost_shown`). A
gallery page, "Drag ghosts", shows them. The look follows macOS's
Finder (a stacked, counted ghost), Windows Explorer's drop descriptions
(a symbol and a verb), VS Code's named list drags and darktable's
dragged thumbnail.
