gpui: `TestAppContext::quit()` requests shutdown without running tasks.
`TestAppContext::on_quit` is removed. [Migrate test cleanup](#migration)
to application quit observers or Rust ownership.

## Drive shutdown in tests

`#[gpui::test]` and `#[gpui::property_test]` request shutdown and drive the
scheduler for the apps they supply when the test returns. Dropping a context
does not request shutdown or run the scheduler.

For apps you create with `TestAppContext::single()`, `TestAppContext::builder().build()` or
`cx.new_app()`, keep the context alive while processing the quit request.
Use the same sequence before asserting on shutdown in a macro test:

```rust
cx.quit();
cx.run_until_parked();
```

For `VisualTestAppContext`, use `cx.read(gpui::App::quit)` followed by
`cx.run_until_parked()`.
Run the scheduler outside app reads and updates.
It can run ready tasks from every app sharing the scheduler. If you process
the request while the app is borrowed, shutdown cannot start. Request quit
again after the borrow ends.

Replace `cx.on_quit(...)` with `App::on_app_quit` for work that belongs to
application shutdown. Keep the subscription alive or detach it:

```rust
cx.read(|app| {
    app.on_app_quit(|_app| async {
        // Flush application state here.
    })
    .detach();
});
```

For test resources that should be released even if the app never quits, use
a local variable or a guard with a `Drop` implementation instead.
