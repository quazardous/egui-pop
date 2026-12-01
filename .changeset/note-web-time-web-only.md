---
egui-pop-core: patch
---

The note's wall clock comes from `web-time` on the web only; native builds use `std::time`, so a view or an editor built without its default features keeps its dependency count.
