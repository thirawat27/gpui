gpui: Use `App::prevent_app_nap(reason)` instead of
`BackgroundExecutor::prevent_app_nap(reason)`. For background work, acquire
the guard before spawning and move it into the task. This still allows idle
sleep. Custom `Platform` implementations must provide `prevent_app_nap`;
return `ActivityGuard::noop()` where unsupported.
Custom `gpui_scheduler::Scheduler` implementations must now report
`is_main_thread()` and `num_cpus()` and accept `LocalDispatch` as the last
argument to `schedule_local`. Queues without idle scheduling can ignore it.
