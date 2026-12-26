gpui: Platform backends now decide what `QuitMode::Default` means and always
report window hover themselves. [Update custom backends](#migration).
Applications using GPUI's own backends don't need changes. On iOS and the web,
closing the last window no longer attempts to quit.

## Update custom platform backends

If you implement `Platform`, add `quits_after_last_window_by_default`. Return
`false` to keep the application running after its last window closes, as on
macOS:

```rust
fn quits_after_last_window_by_default(&self) -> bool {
    true
}
```

`Window::is_window_hovered` used to follow window activation on targets other
than macOS, Windows, Linux, FreeBSD and the web. It now returns what the backend
reports on every target. The compiler doesn't point this out. If your backend
doesn't track the pointer, return the activation state from
`PlatformWindow::is_hovered` and invoke the `on_hover_status_change` callback
whenever activation changes. Otherwise the window never counts as hovered, and
GPUI doesn't update its cursor style.
