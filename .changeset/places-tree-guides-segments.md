---
egui-pop-core: minor
egui-pop-api: minor
egui-pop-tokens: patch
---

A places panel's trees can draw VS Code's indent guides, a thin line down
each nesting level: `PlacesPanel::indent_guides` takes `IndentGuides`
(`Never` by default, `OnHover` while the pointer is over the panel, or
`Always`), and `indent_guide_highlight` lights the guide of the hovered
row's parent. The guides are the kit's `list-guide`, its new `hover`
state (`list-guide.hover.border-color`) for the lit one; hand-built trees
paint the same through `fold::IndentGuides::paint`. An item's name can be
a compacted chain, `a / b / c` (`PlaceItem::segments`, `PlaceSegment`):
each segment underlined under the pointer, its own click target and its
own accessible node, named by the chain up to it; a click comes back in
`PlacesOutput::segment` (`PlaceSegmentClick`: the segment's index and id),
the row keeping its selection, hover and keyboard.
