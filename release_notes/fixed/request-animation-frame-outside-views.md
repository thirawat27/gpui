gpui: `Window::request_animation_frame` now refreshes the window when called
outside of a view's rendering, as documented. It used to panic.
