---
egui-pop-api: minor
---

A place can show its kind and its state at once: `PlaceItem::badge_icon`
puts a small state icon (a struck cloud for an offline node) on the
corner of the kind icon, and `PlaceItem::icon_tip` names the kind icon.
Each shows its own tooltip under the pointer, and both are said in the
item's description, what the place is before how it is.
