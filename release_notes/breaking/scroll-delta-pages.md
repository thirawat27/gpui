gpui: Add `ScrollDelta::Pages` for wheel input measured in screens, and pass the
size of the scrolled viewport to `ScrollDelta::pixel_delta`. [Handle page
scrolls](#migration) in custom scroll listeners.

## Handle page scrolls

If you convert scroll deltas to pixels yourself, also pass the size of the area
being scrolled. Before:

```rust
let delta = event.delta.pixel_delta(line_height);
```

After:

```rust
let delta = event.delta.pixel_delta(line_height, viewport_bounds.size);
```

Where scrolling isn't tied to a viewport, such as zooming, pass the distance one
wheel notch should cover.

If you match on `ScrollDelta`, add an arm for `ScrollDelta::Pages`. Its value is
a number of pages per axis, and can be fractional. Windows reports pages when
the mouse wheel is set to "One screen at a time", and browsers can report them
for wheel events.
