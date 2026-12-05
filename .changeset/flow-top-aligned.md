---
egui-pop-core: patch
---

A flow (`ui.flow`) starts one line high, as egui's `horizontal_wrapped`: its first line sits at the top of the space left and the next ones wrap downward. It was centred in all the height left in the parent, which left a large gap above a flow in a tall panel.
