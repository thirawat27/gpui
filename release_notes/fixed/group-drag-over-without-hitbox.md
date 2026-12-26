gpui: `group_drag_over` styles apply to elements that have no other mouse
interactivity, such as a label inside a drop target. Such elements had no
hitbox, so the style was never evaluated.
