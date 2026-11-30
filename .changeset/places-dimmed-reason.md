---
egui-pop-api: patch
egui-pop: patch
---

A dimmed places-panel item says why it is unavailable: its accessible description is "Unavailable", its line, then its tooltip (its detail, else its path), so a screen reader hears the plain reason ("On uuid:card, unplugged") the pointer reads. egui put a tooltip into the description only when it was empty, which "Unavailable" never was.
