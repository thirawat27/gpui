gpui: Dropping onto an element with several `on_drop` listeners for the same
type calls each of them. It used to panic after the first one.
