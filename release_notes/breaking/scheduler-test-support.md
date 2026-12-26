gpui_scheduler: `TestScheduler`, `TestRuntime`, `TestClock` and
`Scheduler::as_test` now require the `test-support` feature, so applications no
longer compile the test scheduler. If your tests use them through a direct
dependency on `gpui_scheduler`, enable the feature in your dev-dependencies.
`gpui/test-support` enables it for you.
