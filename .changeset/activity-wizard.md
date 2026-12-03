---
egui-pop-api: minor
egui-pop-gallery: internal
---

An activity wizard (`egui_pop::api::activity_wizard`): a non-modal window of
its own that walks one task through declared steps, each step showing
registered panels in fixed regions (start side, centre, end side, bottom).
A bar on top names the steps, the one shown selected, and says "Step n of m"
to screen readers; the footer holds Cancel, Back, and Next or Finish (its
word chosen by the application). Next and Finish wait for the step to be
ready (`ActivityHooks::ready`), the reason shown beside them. Finish is the
one moment the application commits (`ActivityHooks::finish`; an error keeps
the wizard open); Cancel, Escape and the window's close button commit
nothing (`ActivityHooks::cancel`). A region is no dock: its panel has no tab
to drag and refuses drops. While the wizard is open, its panels are held:
`pop.panel.open` of one of them is refused and raises the wizard's window
(`AppHandle::wizard_holding`), and a panel asked from the wizard's window
opens in the main window, never in the wizard's. Open one with
`AppHandle::open_activity_wizard`, or draw `ActivityWizard::show` inside a
window the application owns. The gallery has an "Activity wizard" page.
