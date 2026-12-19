gpui: `PlatformWindow::draw` now returns `DrawOutcome`. Custom platform implementations should return `DrawOutcome::Presented` at the end of `draw`.
