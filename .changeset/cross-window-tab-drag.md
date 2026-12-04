---
egui-pop-api: minor
---

A tab drags from one application window's areas into another's: each
window's areas are docks of the workbench's one `egui_stack` space, which
spans the windows, instead of a space of their own. The tab lands where
it is let go (among a group's tabs, or splitting it), with the same drop
zones and refusals as between the main window's areas (an area a panel
stays out of refuses it in every window), and its new place is saved with
the layout. Where the system hides window positions, the window the
pointer reaches after the release takes the tab.
