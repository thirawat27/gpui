gpui_platform_windows: Report the correct restore position for a window
maximized by dragging it to the top of the screen. Saving `window_bounds`
could reopen the window with its title bar above the screen.
