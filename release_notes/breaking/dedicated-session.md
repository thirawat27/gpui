gpui_scheduler: Custom `Scheduler` implementations now start dedicated
sessions through `start_dedicated_session`, and `Task::downcast` is removed.
[Migrate custom schedulers and dedicated tasks](#migration).

## Start a dedicated session

If you implement `Scheduler`, replace `Scheduler::spawn_dedicated` and
`Scheduler::spawn_dedicated_with` with `Scheduler::start_dedicated_session`.
Allocate a fresh session ID and call
`DedicatedExecutor::start_thread(session_id, options, spawn_thread)` instead of
the free `spawn_dedicated_thread` helpers. `spawn_thread` receives a name, a
`ThreadPriority` and a body. It must start the body on a new thread without
blocking the caller. On the web, create a worker there; `wasm-threads` alone no
longer creates workers.
For a custom queue, use `DedicatedExecutor::from_dispatch(session_id, dispatch)`
to enqueue runnables without blocking. Run and drop them on the same session
thread. Keep draining the queue while any submitted future can still wake.
Dropping the thread body before it runs cancels the queued work.

The `gpui_scheduler` feature `wasm-threads` is deprecated and has no effect.
Remove it from your dependency features. `gpui_platform_web` still uses
`multithreaded` to enable Web Workers.

Applications can keep using `executor.dedicated().spawn(...)` or `.executor()`.
Dedicated task outputs still require `Send` but no longer need `Sync`.
On real workers, panics propagate to the task's awaiter rather than stopping
the session. Under `TestScheduler`, panics unwind the scheduler so detached
tasks cannot silently swallow failed assertions.

Dropping a `DedicatedExecutor` still cancels its unfinished tasks, including
detached ones. If a task is waiting for an external wake, its destructors now
run right away on the session's thread, not when the wake arrives.

`Task::downcast` has been removed. Dedicated tasks return their concrete
output directly. If you explicitly boxed a result as `dyn Any + Send + Sync`,
use `task.await.downcast::<T>()` and handle the result instead of calling
`task.downcast::<T>().await`.
