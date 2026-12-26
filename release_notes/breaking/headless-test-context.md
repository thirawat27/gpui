gpui: `HeadlessAppContext` has been removed. [Configure `TestAppContext`
for headless rendering](#migration) instead.

## Migrate headless tests to `TestAppContext`

Replace `HeadlessAppContext::with_platform(text_system, assets, renderer_factory)` with:

```rust
let mut cx = TestAppContext::builder()
    .with_text_system(text_system)
    .with_assets(assets)
    .with_renderer_factory(renderer_factory)
    .build();
```

Omit `.with_renderer_factory(...)` for tests that previously used `new` or
`with_asset_source`, and omit `.with_assets(...)` if you don't need a custom
asset source. Use `open_headless_window` instead of `open_window` to create
a hidden, unfocused window with the same fallible constructor.

Screenshot capture requires a factory that returns `Ok(Some(renderer))`.
`cx.capture_screenshot(window.into())` delivers one pending frame for that
window before readback. This can run next-frame callbacks. Call
`cx.run_until_parked()` separately to settle tasks. To read the last rendered
scene without a tick, use `window.render_to_image()` inside a window update.

Import `gpui::AppContext` for `update_window`. Keep calling
`cx.advance_clock(...)`. Move `allow_parking` and `forbid_parking` to
`cx.background_executor()` with `gpui::TestBackgroundExecutorExt` in scope. For a typed window handle, replace
`cx.simulate_window_scale_factor_change(window.into(), scale)` with:

```rust
cx.platform()
    .window(window.into())
    .expect("open headless window")
    .simulate_scale_factor_change(scale);
```
