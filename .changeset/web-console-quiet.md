---
egui-pop-api: patch
egui-pop-platform: patch
---

On the web, the console stays free of two warnings: the window frame no
longer sends eframe a `Decorations` command a web page cannot follow, and
crash reports no longer try to write their session marker where there is
no file system.
