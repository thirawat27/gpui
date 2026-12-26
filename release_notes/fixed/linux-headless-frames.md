gpui_platform_linux: Headless windows now redraw after `cx.notify()`, run
`on_next_frame` callbacks and report size changes. Animations therefore run
too. Limit their rate with `WindowOptions::inactive_frame_interval`.
