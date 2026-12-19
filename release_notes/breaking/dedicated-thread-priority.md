gpui: [Request realtime scheduling on a dedicated thread](#migration)
with `ThreadPriority::High` instead of `Priority::RealtimeAudio` or
`gpui_scheduler::BackgroundExecutor::spawn_realtime`.

## Set dedicated thread priority

Replace `executor.spawn_with_priority(Priority::RealtimeAudio, future)` or
`executor.spawn_realtime(future)` with:

```rust
executor.spawn_dedicated_with_priority(ThreadPriority::High, move |_| future)
```

The closure runs on the dedicated thread, so it can also construct a `!Send`
future there. Its output must be `Send + Sync`. The old APIs remain deprecated
for one release. Tests now run this work on the deterministic scheduler, so
avoid blocking waits. On the web, dedicated work requires threading support
and runs on a worker without OS priority control.

For custom schedulers, `DedicatedOptions::priority` now uses `ThreadPriority`.
Convert existing `Priority` values with `.into()` to preserve interactive
and utility QoS on Apple platforms. Custom schedulers must now implement
`Scheduler::spawn_dedicated_thread` to start the supplied body on a named
thread without blocking the caller. On the web, create a worker in this
method; `wasm-threads` alone no longer creates workers.
