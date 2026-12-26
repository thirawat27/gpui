gpui: Lists now apply each scroll event in order, even when direction or units change between paints. Reversing at an edge moves the list immediately. A line still counts as 20 px.
`ScrollDelta::coalesce` is deprecated. Use `delta.pixel_delta(line_height, viewport_size)` and clamp the scroll position after each event instead.
