gpui_scheduler: `TestRuntime` now owns a `TestScheduler` and cancels its
pending tasks when dropped. `TestScheduler::new`, `end_test` and `drain_tasks`
are removed.
[Keep a `TestRuntime`](#migration) in tests that create a scheduler.

## Own the test scheduler with `TestRuntime`

Tests that use `#[gpui::test]`, `#[gpui::property_test]`,
`TestScheduler::once` or `TestScheduler::many` don't need code changes. If you
create a scheduler yourself, replace:

```rust
let scheduler = Arc::new(TestScheduler::new(config));
// ...
scheduler.end_test();
```

with a runtime that lives until the end of the test:

```rust
let runtime = TestRuntime::new(config);
let scheduler = runtime.scheduler().clone();
// ...
runtime.finish();
```

`finish` also panics if the scheduler saw nondeterministic activity. Dropping
the runtime only cancels tasks. Executors that outlive it can still read the
clock, but tasks spawned on them are cancelled without running. Don't await a
task that another thread spawned through a `SendLocalExecutor` or on a dedicated
session after that, because it never finishes. Replace
`scheduler.drain_tasks()` with dropping the runtime. Don't drop the runtime
early, as in `TestRuntime::new(config).scheduler().foreground()`.

A context from `TestAppContext::single()` or `TestAppContext::builder()` owns
its scheduler together with its clones and `new_app()` peers. Keep one of them
while the test needs tasks to run. An `ApplicationHandle`, executor or task
isn't enough. A context built using `with_scheduler` doesn't own the scheduler,
so keep the original owner alive. `VisualTestAppContext` and its clones also own
their scheduler.

Callbacks passed to `gpui::run_test` and `gpui::run_test_once` receive the
runtime and must call `finish` after shutting down their apps.
`VisualTestPlatform::new` takes a foreground executor instead of a seed:

```rust
let runtime = TestRuntime::new(TestSchedulerConfig::with_seed(seed));
let platform = VisualTestPlatform::new(platform, runtime.scheduler().foreground().into());
```

Running a scheduler or creating a local executor for it, such as with
`foreground()`, now panics on a thread other than the one that created it. To
submit work from another thread, create the executor on the test's thread and
send its `to_send()` handle.
