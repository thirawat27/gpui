<!-- Title: see "Pull request titles" in CONTRIBUTING.md, e.g. `gpui_platform_macos: End IME composition on mouse down`. -->

## Summary

What problem does this solve, how, and why does this change matter?
Use "Closes #123" for each issue resolved.
Include artifacts produced when testing: before/after screenshots, GIFs, videos, benchmarks.
For public API changes, link the prior discussion and describe the impact on applications using GPUI.

## Testing

Manually test your changes and report the results.
How can reviewers test this easily? Include the example or application used, setup, and steps.

- Tested on: platforms and display backends you ran it on.
- Not tested on: affected platforms and backends you didn't run it on, and why.
- Automated tests run:
- Not covered by a test:
- Failures that also occur on an unmodified `main`, if any:

## Self-review

Leave an item unticked and say why rather than ticking it anyway.

- [ ] I've reviewed my diff for quality, security, reliability, and performance.
- [ ] Tests cover the new or changed behavior.
- [ ] I've added a [release note fragment](https://github.com/zed-industries/gpui/blob/main/release_notes/README.md), or none is needed.
- [ ] The fragment includes migration steps for nontrivial upgrades, or none are needed.
