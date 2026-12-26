gpui: `KeyContext::parse` returns an error for characters that a key context
can't contain, such as the dot in `Editor.main`, instead of overflowing the
stack. `key_context` logs that error.
