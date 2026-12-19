gpui_scheduler: Custom `Scheduler` implementations must implement
`schedule_blocking`. Use a separate pool for blocking work, or delegate to
`self.schedule_background(runnable)` for a single-threaded test scheduler.
