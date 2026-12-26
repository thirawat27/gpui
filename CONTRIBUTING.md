# Contributing to GPUI

Thank you for helping us make GPUI better!

## Before you start

- **Discuss features with us before you start writing code for them**.
  If there isn't a GitHub issue with maintainer confirmation that we want it, start a [GitHub discussion](https://github.com/zed-industries/gpui/discussions), not a PR or a new issue.
  This especially applies to changes to GPUI's public API.
  - Before proposing a larger feature, read the [GPUI Feature Process](./docs/feature-process.md) for the context, integration points, and design decisions to cover.

All activity in GPUI forums is subject to our [Code of Conduct](https://zed.dev/code-of-conduct).

### Things we will (probably) not merge

There are few hard-and-fast rules, but we typically don't merge:

- **Public API changes without prior discussion** involving GPUI maintainers.
- **Features whose complexity outweighs their benefit**, in our judgement, for the number of people who would use them.
- **Giant refactorings.**
- **Non-trivial changes without tests.**
- **Style-only code changes that don't alter library behavior.** Reducing allocations, removing `.unwrap()`s, and fixing typos are welcome; making code "more readable" alone may not be.
- **LLM-generated work the author doesn't understand.**

### We love PRs that...

- **Fix or extend the docs and examples.**
- **Fix bugs**, especially those with confirmed reproduction steps.
- **Make existing features work for more people** through small enhancements, such as improvements to platform support, accessibility, or input handling.
- **Build features we've explicitly invited contributions for.**

## AI Policy

We welcome the use of LLMs for coding, but we hold a high bar for all contributions, and **we expect a human in the loop who genuinely understands the work an LLM produces** on their behalf.

**Agents may work on the code of your pull request.** An agent can write the PR description, open the pull request and push fixes until CI passes.

**Agents may not hold the conversation.** Reviewers are not there to relay messages to your model: don't paste review comments into an LLM and post its answers back. Answer reviewers yourself, and expect to explain why the change looks the way it does. Pull requests whose discussion appears to come from an agent may be closed without notice.

**Don't rely on LLMs to write entire replies to maintainers.** The readers are humans, and we'd like to hear from you, not from a model (we have models at home). [Writing for maintainers](#writing-for-maintainers) lists the habits that make text read like a chat reply.

If you're a non-native English speaker using an LLM to thoroughly edit or translate your messages to the maintainers, we'd encourage you to **put the machine translation in a quote block and include the original text in your native language after it**.

If you think it's helpful/necessary to **share context from a chat with an LLM**, please put the **relevant part of it** in a quote block (e.g., using `>`), **disclose it as AI-generated**, and add your own commentary explaining **why it's relevant and what you take from it**.

This policy was adapted from [ripgrep's AI policy](https://github.com/BurntSushi/ripgrep/blob/f0cec341ab95c25c691ad3d5754d4bd9eedde21f/AI_POLICY.md).

## Where to put tests

**Choose the test by the behavior you expect, not where you found the bug.**
If two backends should behave the same way, write one test in
[`crates/gpui_platform/tests/`](./crates/gpui_platform/tests/) that runs against
both real implementations. Do this even if only one backend fails today.

The [text system suite](./crates/gpui_platform/tests/text_system.rs) is a good
example. Its font fallback test shapes `Ab` with the same bundled fonts on
CoreText, DirectWrite and cosmic-text. It checks that the primary font supplies
`A` and the fallback supplies `b`. Each backend resolves its own glyph IDs.
The inputs and the expected behavior are the same; the IDs don't have to be.

| What the test needs | Where to put it |
| --- | --- |
| GPUI logic that doesn't depend on an OS implementation | Next to the code it exercises. Use `#[test]` for pure logic or `#[gpui::test]` for a test app, simulated input or deterministic scheduling. |
| A real text system or renderer, without a window | Extend [text_system.rs](./crates/gpui_platform/tests/text_system.rs) or [renderer.rs](./crates/gpui_platform/tests/renderer.rs). For another platform feature, add a sibling suite if it doesn't need an event loop. |
| A real desktop window or event loop | Add a case under [native/](./crates/gpui_platform/tests/native/). Import `crate::test` and use `#[test]`. Async cases can take `&mut AsyncApp`. |
| A guarantee unique to one OS, or a test requiring native APIs or tools | Write a unit test in the backend crate. For AppKit cases that require the process main thread, use [macOS native tests](./crates/gpui_platform_macos/tests/native/). |
| Application startup, frame presentation, quit policies and process exit | Add a scenario to [lifecycle/](./crates/gpui_platform/tests/lifecycle/). Each runs in a fresh process because the native window runner keeps its app alive between cases. |

Split a regression into shared and backend-specific assertions when necessary.
For example, [test resizing](./crates/gpui_platform/tests/native/bounds.rs) by
waiting for a bounds observer to see the requested viewport size. Don't assume
every compositor sends the same sequence of callbacks. Keep the stronger Win32
check that resizing leaves the native frame origin unchanged in the Windows
crate.

If only some backends support a capability, run the same case on all that do.
Gate only the unsupported part and explain why. If a backend violates a shared
guarantee, treat that as a bug rather than giving it a different expected result.

Use `#[test(window_manager)]` for native cases that need a managed window or
disrupt the desktop. They are ignored by default. On a dedicated desktop, run
`GPUI_TEST_WINDOW_MANAGER=1 cargo test -p gpui_platform --test native`.
Add `-p gpui_platform_macos` on macOS to also run the AppKit cases. The
[Linux window script](./.github/scripts/linux-window-tests.sh) runs the ordinary
X11 cases on bare Xvfb before starting Openbox for the managed cases. On Wayland
it runs both groups under Sway. Use the [transition helpers](./crates/gpui_platform/tests/native/transition.rs)
to subscribe before making a request and wait for the state you need, not a
specific number of callbacks.

The [test platform suite](./crates/gpui/tests/test_platform/main.rs) runs the
cases in `bounds.rs` and `window.rs` against GPUI's simulated windows too, so
a mismatch between `TestPlatform` and the real backends fails a test. Run it
with `cargo test -p gpui --features test-support --test test_platform`. If a
case fails only there, fix `TestPlatform`.

Keep `gpui_platform/tests` independent of OS APIs, raw handles and external
display tools. Use `inspect_window_on` in the [Windows backend](./crates/gpui_platform_windows/src/window.rs)
for tests that need a real HWND and message loop.

Run the [pasteboard tests](./crates/gpui_platform_macos/src/pasteboard.rs)
on macOS with `cargo test -p gpui_platform_macos --lib pasteboard::`.
Each case uses a private AppKit pasteboard. On Windows only disposable GitHub-hosted
desktops run clipboard writes. Use the Linux window script for isolated selections.
Never save and restore the developer's clipboard: another app can replace it
during the test, and some formats cannot be copied back.

AppKit events and Win32 messages target only the test window.
Run [Linux input tests](./crates/gpui_platform_linux/src/linux/platform/display_tests.rs) through the
window script, never against a personal display. Xvfb uses `setxkbmap` to
provide a dead key for composition, `xdotool` for input and
`xclip`; Sway uses `wtype` and `wl-paste`. Both verify that a second client
can paste the text GPUI copies in response to a key press.

## Sending changes

**Build GPUI locally and run an example that exercises your changes, then manually test them before opening a PR.** Follow the [platform setup](./docs/src/installation.md#system-dependencies), [source checkout](./docs/src/quick-start.md#from-source), and [testing](./docs/src/concepts/testing.md) guides.

When preparing your PR:

- **Review your own work**, including any AI-assisted code. Follow the [pull request template](./.github/pull_request_template.md) for testing details and the self-review checklist.
- **For visual changes, attach screenshots or a video.** For non-visual improvements and changes, include benchmarks or other artifacts produced when testing.
- **Add a [release note fragment](./release_notes/README.md)** for breaking changes, noteworthy new features, observable behavior changes and bug fixes, or changes to platform support or system requirements. Skip minor API additions unless they give applications a noteworthy new capability.
- **[Document nontrivial migrations](./release_notes/README.md#documenting-migrations)** in the same fragment. Run `./script/release-notes check` to validate it.
- **Keep each PR about one thing**, leaving unrelated features and refactoring for another PR.
- **Sign the [Contributor License Agreement](https://zed.dev/cla)** so that your contribution can be merged.

Maintainers cutting a release should follow the [GPUI release runbook](./RELEASING.md).

### Pull request titles

We squash-merge pull requests, so the PR title becomes the commit subject on `main`.

- **When the change has a clear focus, prefix the title with the crate or directory it centers on**, spelled exactly like its directory: `gpui_platform_windows:`, `gpui_macros:`, `sum_tree:` for `crates/`, and `docs:` or `website:` for those directories.
- **Use the primary crate even when supporting files change alongside it**, such as another crate it calls into, `Cargo.lock`, tests, examples, or release notes. For example, `gpui_macros: Route Criterion through gpui's private re-exports` also touched `gpui`.
- **Use `ci:`** for changes to `.github/`, including workflows, actions, and their scripts.
- **Leave out the prefix when the change is cross-cutting** and has no single focus, such as a rename across many crates, a dependency bump, or root-level tooling. For example: `` Rename `ZED_` environment variables to `GPUI_` ``, `Drop dependency patches and document them as optional`.
- **After the prefix, write an imperative, sentence-case description with no trailing period.** Put identifiers, types, and commands in backticks: `` gpui: Count app-level action handlers in `Window::is_action_available` ``.

### Writing for maintainers

Docs, PR descriptions, release notes, and replies to reviewers should read like a contributor explaining the change to a colleague who knows GPUI.

- Start with the problem, then what the change does about it. Edge cases and design reasons come after.
- One idea per sentence. Use active voice and the real names of types, functions, crates, and platforms.
- State limits plainly: what doesn't work yet, and on which platform.

Some habits make text vague or padded. Prefer the plain form:

| Instead of | Write |
| --- | --- |
| an em dash joining two clauses | a full stop, a colon, or parentheses |
| "seamless", "robust", "powerful", "simply" | what actually happens |
| "not X, but Y" | Y |
| a list of three added for rhythm | only the items that matter |
| a bold label before every bullet | plain bullets, or a table |
| an "Overview" heading or a closing summary | a heading that names the topic, and an end when the content ends |

Read your text aloud before posting it. If it sounds like marketing copy or a chat reply, rewrite it.

Adapted from [kache's contributing guide](https://github.com/kunobi-ninja/kache/blob/main/.github/CONTRIBUTING.md#writing-docs).

**Opening a PR does not guarantee a merge.** We may decline a change that doesn't fit GPUI's direction or quality standards, even after you've put work into it. Confirming interest early and following this guide give your PR the best chance.

**Pinging maintainers by username or emailing them does not raise your PR's priority**; it takes time away from review.
