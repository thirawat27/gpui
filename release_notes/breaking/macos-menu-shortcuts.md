gpui: Native macOS menus now show the highest-priority active shortcut for
the focused view, including user overrides. In custom `Platform` implementations,
update `on_validate_app_menu_command` to accept a callback returning
`Option<MenuCommandState>` instead of `bool`. Use `state.enabled` for availability
and `state.binding` for the shortcut. Treat `None` as unavailable.
