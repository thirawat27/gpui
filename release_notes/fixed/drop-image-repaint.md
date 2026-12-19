gpui: `Window::drop_image` now evicts a visible image once it stops being
painted, even if the window repaints it in the meantime.
