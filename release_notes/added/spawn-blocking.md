gpui: `BackgroundExecutor::spawn_blocking` runs synchronous work on a separate
native pool without counting it as a slow async poll. Web and deterministic
tests use the regular background queue. Native tests can opt into the pool
with `cx.executor().allow_blocking_threads()`.
