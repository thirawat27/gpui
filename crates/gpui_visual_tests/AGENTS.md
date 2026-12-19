# Working on visual tests

Read [README.md](README.md) before changing scenes, comparisons or baselines.
Follow the [font setup](README.md#fonts) before rendering or running tests.

- Prefer invariant tests when you can express correctness without a
  reference image. Use visual comparisons for properties that require
  inspecting rendered output.
- Describe what correct output looks like for each scene. Vary one input
  at a time so readers can attribute differences to that input.
- Investigate rendering differences before changing comparison tolerances
  or promoting a baseline. Don't change either just to clear a failure.
- Visual CI runs daily, not on PRs or the merge queue. Run affected tests
  and render affected scenes locally where possible.
