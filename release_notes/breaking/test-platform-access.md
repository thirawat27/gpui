gpui: `TestAppContext` exposes its simulated platform through `platform()`.
[Use `TestPlatform` and `TestWindow`](#migration) for low-level simulation and
inspection instead of forwarding methods on the app context.

## Migrate test platform and window calls

For platform-wide operations such as dialogs, display changes, system
notifications and restart expectations, insert `platform()`
before the existing method name. For example, replace `cx.opened_url()` with
`cx.platform().opened_url()`. For clipboard access, import
`gpui::{ClipboardKind, Platform as _}` and call
`cx.platform().read_clipboard(ClipboardKind::Standard)` or
`cx.platform().write_clipboard(ClipboardKind::Standard, item)`.

For window-specific operations, look up the window first and drop `window_`
from the simulation method name. For example, replace
`cx.simulate_window_resize(handle, size)` with:

```rust
cx.platform()
    .window(handle)
    .expect("open window")
    .simulate_resize(size);
```

Here `handle` is an `AnyWindowHandle`. On a `VisualTestContext`, use
`visual.simulate_resize(size)` directly. See
[simulated window lookup](#test-window-lookup) for typed handles, closed
windows and input simulation.

To change displays, connect the display with
`cx.platform().simulate_display_added(id, interval)` and call
`visual.platform_window().simulate_move_to_display(id)` on the visual context.

High-level helpers such as `run_until_parked`, `dispatch_action`, and
`simulate_keystrokes` stay on `TestAppContext`.
Call `visual.run_until_parked()` as before. If you passed the method as a
function, replace `VisualTestContext::run_until_parked` with
`|visual: &VisualTestContext| visual.run_until_parked()`.

For app state, call `set_image_decoder`, `set_name` and `disable_accessibility`
inside `cx.update(|app| ...)`. Replace `cx.refresh().unwrap()` with
`cx.update(gpui::App::refresh_windows)`. Import `gpui::AppContext as _` to
keep calling `cx.read_global(...)`.
