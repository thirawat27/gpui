gpui_renderer_wgpu: The cosmic-text backend now reports glyph outline bounds
and bearings instead of advance dimensions in `typographic_bounds`. Spaces
have empty bounds even when they have a positive advance. If no scalable
outline is available, the query returns an error. Use `advance` for spacing.
