# Changing platform backends

When you change a platform capability, check how each backend implements it,
which callbacks drive it and which builds compile it. A shared trait can
expose missing implementations, but it can't check callback ordering or
code excluded by `cfg`.

## Decide what each backend supports

Put platform-specific helpers in the platform crate, not in `gpui`. When
each backend needs to decide whether or how to support a capability, use a
[required trait method](rust-design.md#adding-a-platform-capability).
Make unsupported cases explicit in each implementation.

Check which callbacks fire and when on each backend. For example, Wayland
doesn't send a resize callback for every configure. If you wait for a
resize before completing an update, what happens when the size stays the
same?

## Handle reentrancy and blocking calls

Win32 and AppKit can re-enter window procedures and delegates while GPUI
is already updating. Updating `App` or a window synchronously from an OS
callback can cause a double borrow or deadlock. Defer the update to the
foreground executor.

Deferring work doesn't make a blocking call safe on the foreground thread.
Watch for XPC and notification services, modal dialogs, the credential
store and system font refreshes. Use GPUI's background executor for
blocking work. If the work needs its own thread, such as blocking calls
into a COM apartment, use `BackgroundExecutor::dedicated().name(..).spawn(..)`
instead of `std::thread` so the test scheduler can drive it.

## Select and check targets

When you need one implementation per target, use one `cfg_select!` with a
`_` arm for the rest. It takes the first matching arm. Separate `#[cfg]`
blocks with a hand-written `not(any(...))` fallback can select two
implementations or none when you add a platform.

Build or test on each affected target. A macOS workspace build can compile
an empty Linux or Windows backend without checking the code you changed.
Check `x11` and `wayland` independently when changing Linux feature gates.
For the [browser gallery](src/platforms/web.md#run-the-gallery), run from
`crates/gpui_platform_web/examples/hello_web` so Cargo and rustup use the
gallery's workspace and toolchain. Root workspace tests don't run it.

In the PR, distinguish backends you left out of the implementation from
those you implemented but couldn't test. Explain any missing support.
