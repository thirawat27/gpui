gpui: `ListScrollEvent::visible_range` no longer ends one past the last item
when the viewport extends below it. Slicing the items with that range panicked.
