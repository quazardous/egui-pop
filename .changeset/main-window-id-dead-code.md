---
egui-pop-api: patch
egui-pop: patch
---

Building with `host-loop` but without `create-native` no longer warns that `main_window_id` is never used: the function is compiled only with the runner that calls it.
