gpui: Stateful elements without an `active` or `group_active` style no longer
allocate click state or register the mouse handlers that track it. Their
`Interactivity::active` stays `Some(false)` while the mouse is down.
