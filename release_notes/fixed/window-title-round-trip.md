gpui: `Window::window_title` now returns the initial title and subsequent
updates on Windows, X11, Wayland toplevels, and Web. On Web, an explicit
initial title sets the page title; omitting it preserves the existing title.
