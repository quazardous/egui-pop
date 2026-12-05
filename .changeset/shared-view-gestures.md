---
egui-pop-core: minor
egui-pop-viewport: major
egui-pop-views: major
egui-pop: major
---

The library's comparison and the image viewport share one implementation of their gestures: each pane of `CompareView` now zooms, pans and answers clicks, double clicks and keys exactly as the image does under the pointer profile in force. A pane gains the profile's click and double-click actions (darktable's middle click cycles 100 %, 200 % and fit; its double click is the new `Intent::Leave`), Space and a drag to pan, and the zoom keys (`+`, `-`, `0` fit, `1` 100 %, `2` 200 %) on the active pane. The zoom counts physical pixels per image pixel, as in the viewport: it goes below fit, the wheel stops at 100 %, and a free zoom or a pinch passes it. Synced panes show one `View`, its centre taken to the same place of each photo.

Breaking, in `egui_pop_views::library::compare`: `PaneView` and `MAX_ZOOM` are gone; `CompareState::view` returns an `egui_pop_core::pointer::view::View` (and `CompareState::set_view` sets one); `Pane` has a `size` field, the image's size in pixels (`Pane::size`, what 100 % is counted against; by default the thumbnail's).

Breaking, in `egui_pop_viewport`: its view model and gestures are now re-exports of `egui_pop_core`'s, a new major for `cargo semver-checks`. The view model (`View`, `Zoom`, `Mapping`, the zoom ladder) and the image canvas's gestures (`CanvasGestures`, `Cause`, `Phase`, and `pan`, `click`, `double_click`, `wheel` and `keys` over a `ZoomPan`) now live in `egui_pop_core::pointer::view`; `egui_pop_viewport::view`, `gestures::Gestures`, `Cause` and `Phase` re-export them, unchanged.
