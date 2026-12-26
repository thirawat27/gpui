gpui_platform_macos: Quitting an app started with `headless()` now runs
`App::on_app_quit` callbacks and returns from `Application::run`, as on Linux
and Windows. Previously the process exited immediately.
