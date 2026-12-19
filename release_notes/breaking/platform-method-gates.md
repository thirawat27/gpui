gpui: `Platform` and `PlatformWindow` now expose backend-specific methods only
on their supported targets. Application calls on unsupported targets are
deprecated for one release. [Gate platform-specific calls](#migration).

## Gate platform-specific calls

Custom backends must implement every platform-specific method available on
their target. These methods no longer have defaults. Remove methods for other
targets or gate them to match GPUI. Applications can use the
same conditions around calls instead of relying on no-ops:

```rust
#[cfg(target_os = "macos")]
window.show_character_palette();
```

- macOS: activation policy, hiding applications, document metadata, simple
  fullscreen, the character palette and native window tabs.
- Windows: jump lists, dock action dispatch and the window-control hit-test callback.
- Linux and FreeBSD: decoration requests. Window mapping also requires GPUI's
  `x11` feature. Exclusive zones and client corner radii require `wayland`.

Cargo features belong to the crate being compiled. If your application supports
multiple Linux backends, forward its features to the corresponding GPUI features
and gate calls on your application's features. Enabling both still permits
runtime selection of either backend.

In a custom `PlatformWindow` implementation, wrap X11 methods in
`gpui::if_x11! { ... }` and Wayland methods in `gpui::if_wayland! { ... }`.
These macros follow GPUI's enabled features even when another dependency
enables a protocol your backend doesn't use. Implement an explicit no-op for
operations that don't apply to your window.
