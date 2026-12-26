# Working on GPUI

These are traps that past changes fell into. For how GPUI works, read the code
and `docs/`. For what we merge, read [CONTRIBUTING.md](CONTRIBUTING.md).

## Public API and dependencies

- When a bug lives in a dependency (wgpu, Swash, cosmic-text, ...), fix or
  report it upstream rather than working around it in GPUI. If GPUI needs a
  workaround until the upstream fix ships, link the upstream issue next to it.
- In GPUI, re-export items from other crates only in `crates/gpui/src/gpui.rs`.
  Other modules import them privately and re-export only their own submodules,
  in one block between the `mod` declarations and the private imports.
- When renaming or removing public API, prefer a deprecated alias for one
  release unless preserving compatibility would change the final API design.
  Follow the [deprecation and migration rules](release_notes/README.md#deprecations).
- Add a [release note fragment](release_notes/README.md) for breaking changes,
  noteworthy new features, observable behavior changes and bug fixes, or
  changes to platform support or system requirements. Skip minor API additions
  unless they give applications a noteworthy new capability. Run
  `./script/release-notes check`.

## Platform backends

Before changing platform behavior, OS callbacks or target selection, read
[Changing platform backends](docs/platform-backends.md).

- Implement capabilities on every backend. Build or test on affected targets.
  In the PR, explain any omissions and name the platforms you didn't test.
- Never update `App` or a window synchronously from an OS callback. Defer
  the update to the foreground executor. Keep blocking calls off that thread.
- Run work on GPUI's executors, not `std::thread`.

## Unsafe code and FFI

- Don't trust OS nullability annotations. AppKit and Win32 APIs documented as
  non-null do return null; check before use.
- Memory passed to the OS by pointer must outlive every use the OS can make of
  it, not only the call.
- Structs shared with shaders must match the shader's layout on Metal, HLSL and
  WGSL, with no implicit padding.
- Write a `SAFETY` comment for each `unsafe` block. Don't mark a function
  `unsafe fn` only because its body contains `unsafe`.

## Rendering and caching

- For changes to rendered output, check the [visual test catalog](crates/gpui_visual_tests/README.md)
  for relevant scenes and invariants. Visual CI doesn't run on PRs.
- Anything that changes what a cached view paints, such as inherited opacity,
  must be part of its reuse key and must be available in prepaint, where reuse
  is decided.
- Frame buffers that cached views index by recorded ranges are append-only.
  Removing or reordering entries makes reused ranges point at the wrong data.
- Atlas and texture lookups can miss after eviction or device loss. Handle the
  `None` instead of unwrapping.
- Callbacks and tasks stored on an entity capture `WeakEntity`, not `Entity`,
  so they don't keep it alive.

## Types and matching

Prefer representations that make incomplete changes fail to compile. When
adding a field, variant or capability, ask which code should have to
acknowledge it. Treat compiler errors as a worklist of decisions. Don't add
a fallback just to get back to a clean build.

When designing types, changing interfaces or refactoring state machines,
read [Designing for Compiler-Assisted Change](docs/rust-design.md).

- Match GPUI enums exhaustively. When a new variant needs a decision,
  `matches!` and `if let` can hide it as readily as `_`.
- Destructure whole structs in handwritten equality, hashing, cache keys,
  conversions and diffs. Name ignored fields (`field: _`). Avoid `..` in
  patterns and constructors where new fields need a decision.
- Don't pass identifiers or keys as bare `String`/`SharedString`; give them a
  newtype. Prefer an enum to a `bool` parameter when call sites would read
  as `foo(true, false)`.
- Parse platform and FFI input into precise types at the boundary rather
  than checking it and passing the raw value on.

## Tests and benchmarks

- Prefer [shared platform tests](CONTRIBUTING.md#where-to-put-tests) for
  behavior implemented by multiple backends, even when fixing only one.
  Use the same inputs and assertions against each real implementation in
  `crates/gpui_platform/tests/`, as in `text_system.rs`. Keep only private
  implementation details and platform-specific guarantees in backend tests.
- Put `#[cfg(test)]` modules at the end of the file, after all non-test code,
  not between the items they test.
- When fixing a bug, write the regression test first and confirm it fails, then
  make the fix and confirm the test passes. Drive the real event sequence rather
  than calling the fixed function directly.
- A new test that passes has not yet shown that it checks anything. Break the
  code it covers by hand (invert a condition, drop a call, return early), watch
  the test fail, then revert. If it still passes, it is not exercising the
  branch you meant it to.
- For GPUI tests, follow [gpui-test](.agents/skills/gpui-test/SKILL.md) for
  scheduler timers, seeds and diagnostics. Gate test-only helpers with
  `cfg(any(test, feature = "test-support"))`, but branch on `cx.is_test()`
  for runtime behavior. Applications can enable `test-support` in production.
- Never assert wall-clock durations in tests, and never sleep in a test to wait
  for, order or make time pass for other work. Wait on a channel, barrier or
  task, and advance the test scheduler's clock. Sleep only when real elapsed
  time is the behavior under test, such as a timeout or a profiler measuring a
  slow poll, and then assert only lower bounds, which a sleep always meets.
- For benchmarks, use `bench-support`, not `test-support`. Read
  [gpui-bench](.agents/skills/gpui-bench/SKILL.md) alongside
  [gpui-bench-contributing](.agents/skills/gpui-bench-contributing/SKILL.md).
- Test the [browser gallery](docs/src/platforms/web.md#run-the-gallery)
  from its own workspace, not the root. For the gallery and
  `website/demos/counter`, update only the root `Cargo.lock`;
  [script/sync-lockfile](script/sync-lockfile) derives their uncommitted lockfiles.
