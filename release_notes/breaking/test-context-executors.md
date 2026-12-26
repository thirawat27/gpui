gpui: `TestAppContext` no longer exposes its hidden executor and dispatcher
fields. [Use executor methods and the test app builder](#migration) instead.

## Configure test scheduling and application sessions

Replace `cx.background_executor` and `cx.foreground_executor` with
`cx.background_executor()` and `cx.foreground_executor()`.
For the macOS `VisualTestAppContext`, see [native visual tests](#visual-test-app-context).

Import `gpui::prelude::*` or bring the extension traits you need into scope:

- `gpui::TestBackgroundExecutorExt` for scheduler controls such as
  `allow_parking`.
- `gpui::TestForegroundExecutorExt` for `block_test` on native platforms.
- `gpui::TestEntityExt` for `next_event`, `next_notification` and `condition`
  on entities.

Use `cx.new_app_builder().with_text_system(text).build()` for a second app
with a custom text system. The builder shares the scheduler but starts
with default assets, the default text system and no renderer.
`with_seed` selects an independent scheduler. If you also call
`with_scheduler`, the last call wins.

The hidden `TestDispatcher` wrapper has been removed. Replace
`cx.dispatcher.scheduler()` with `cx.scheduler()` to share the same
`Arc<gpui_scheduler::TestScheduler>` with other test dependencies.
Replace `TestAppContext::build` and `build_with_text_system` with the
builder. To join an existing scheduler in a fresh foreground session:

```rust
let peer = gpui::TestAppContext::builder()
    .with_scheduler(cx.scheduler().clone())
    .build();
```

`run_test` and `run_test_once` pass a
[`gpui_scheduler::TestRuntime`](#test-runtime) to the test function.
