gpui_platform: On Linux and FreeBSD, the `text-system` feature now also gives
`headless()` apps built without `wayland` or `x11` real text shaping. Previously,
every character in them had the same width.
