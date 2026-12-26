gpui: `TestAppContext` can now advance the test clock with `advance_clock` and
run a single task with `tick`. The `advance_clock`, `run_until_parked` and
`tick` methods on `BackgroundExecutor` are deprecated. They only work on the
test's own thread, but an executor can be sent to any thread. Replace
`cx.executor().advance_clock(duration)` with `cx.advance_clock(duration)`, and
the others likewise.
