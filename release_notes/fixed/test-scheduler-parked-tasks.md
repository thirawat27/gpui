gpui_scheduler: Tests now cancel tasks parked on external wake sources when
they end, on the test's own thread and even if the test panics. Previously a
late wake could run their destructors inside the waker's call, or abort the
process by dropping a local task on another thread.
