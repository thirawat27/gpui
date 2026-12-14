gpui: `active` and `group_active` styles apply to elements that have no other
mouse interactivity, such as an icon with `group_active` inside a button. Such
elements had no hitbox, so the mouse down that sets their active state was
never handled.
