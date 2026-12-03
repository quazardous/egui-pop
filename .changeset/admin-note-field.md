---
egui-pop-model: minor
egui-pop-api: minor
---

Admin forms get an eleventh field kind, `note`: a read-only line of text,
with its icon before it when the field has one (`Field::icon`). Its words
are its draft value, so a host can fill them once the form is open (a
count), and an empty value shows its title (`Field::note`,
`Field::note_text`). A note is never required and is left out of the
wizard's summary. A dialog's form gets the same line: a field whose descriptor is
`Descriptor::note(text)` shows its words under the fields before it,
nothing to edit, and answers no value ("Also updates 2 templates").
