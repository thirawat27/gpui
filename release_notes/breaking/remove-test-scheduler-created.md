gpui_scheduler: Remove `test_scheduler_created`. Use `is_test()` on a
`BackgroundExecutor` or `LocalExecutor` to check whether it runs on the test
scheduler.
