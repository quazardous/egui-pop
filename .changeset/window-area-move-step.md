---
egui-pop-api: minor
---

A tab dropped in another application window's area, or moved between one
window's own areas, between a window's areas and the main window's, or
from a detached panel's window, runs the `workbench.move` step, as a drop between the main window's areas
does: a plugin's before-hook may veto it, which puts the tab back where it
was, and the move is a step. The step names the window in its `window`
argument (none, or `main`, for the main window), and
`Change::MoveInWindow` moves a panel to an application window's area.
