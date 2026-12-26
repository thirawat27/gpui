gpui: Simulated mouse moves now hover their window, and simulated keystrokes
now release each key. [Update tests](#migration) that count renders or rely on
missing key-up events.

## Account for simulated window hover and key releases

Tests using `TestAppContext`, `VisualTestContext` or `VisualTestAppContext`
now receive a key-up event after each keystroke. As a result,
`simulate_keystrokes("enter")` clicks a focused element with an `on_click`
handler, and `on_key_up` handlers run. If a test worked around this by
dispatching its own `KeyUpEvent`, remove that event. To hold a key down, pass
a `KeyDownEvent` to `VisualTestContext::simulate_event` instead.

On `VisualTestContext`, the first simulated mouse move now makes
`Window::is_window_hovered` return `true` on desktop platforms and applies
cursor styles. Send a `MouseExitEvent` with `simulate_event` to leave the
window. As on native platforms, entering or leaving redraws the whole window,
including cached views. If a test counts renders, enter the window before
taking the baseline. Likewise, enter it before painting an element with
`VisualTestContext::draw`, since redrawing the window discards that element:

```rust
cx.simulate_mouse_move(position, None, Modifiers::none());
cx.run_frame();
let initial_renders = renders.get();
```
