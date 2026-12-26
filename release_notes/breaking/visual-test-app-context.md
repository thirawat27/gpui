gpui: `VisualTestAppContext` now uses `ApplicationHandle` for executor and text
system access and `AppContext` for shared window and global operations.
[Update native visual tests](#migration) to use those interfaces.

## Migrate native macOS `VisualTestAppContext` calls

These changes apply to offscreen macOS windows, not the simulated
`VisualTestContext` returned by `TestAppContext::add_empty_window()`.

- Replace the executor fields and `cx.executor()` / `cx.foreground_executor()`
  with `cx.application_handle().background_executor()` or
  `cx.application_handle().foreground_executor()`. Clone the returned
  references if you need owned executors.
- Use `cx.advance_clock(...)` and `cx.run_until_parked()` instead of
  `cx.platform().dispatcher()`. `wait_for` now measures its timeout and
  polling intervals on the same virtual clock.
- Replace `cx.text_system()` with `cx.application_handle().text_system()`
  and `cx.spawn(future)` with
  `cx.application_handle().foreground_executor().spawn(future)`.
- Import `gpui::AppContext` to keep calling `cx.update_window(...)` and
  `cx.read_global(...)`.
- Import `gpui::{ClipboardKind, Platform}` and call
  `cx.platform().read_clipboard(ClipboardKind::Standard)` or
  `cx.platform().write_clipboard(ClipboardKind::Standard, item)` for clipboard
  access.
- Input and action dispatch now panic if the window has closed instead of
  silently skipping the event. Screenshot capture still returns an error.
- Pointer input, actions and screenshots redraw dirty windows first so they
  use the current layout and handlers.
