gpui: A key press now removes the whole `hover` and `group_hover` style until
the pointer moves again. Text color, size and other styles used for layout
stayed hovered while the background went back to normal, which could leave
text unreadable.
