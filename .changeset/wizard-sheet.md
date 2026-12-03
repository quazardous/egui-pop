---
egui-pop-api: minor
---

A settings-manifest wizard can run as a sheet: `Admin::open_sheet_wizard`
(or `admin.wizard.open` with `"sheet": true`) shows it as a window-modal
dialog over the window it was opened from, blocking that window alone
while the other windows keep working, without opening the Settings app.
It shows where the flow stands (announced to screen readers as the step
changes), the step's form and the wizard's footer; Enter goes next or
finishes, Escape is the wizard's Cancel (asking first once something was
entered). Finishing runs the wizard's command and closes the sheet; the
window closing ends the wizard. The wizard's state says `sheet` (the
dialog's id). `Custom::own_footer` makes a custom dialog whose body draws
its own buttons and answers through `CustomPass::accept` and `cancel`.
