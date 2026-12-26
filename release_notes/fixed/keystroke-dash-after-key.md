gpui: Reject keystrokes with a dash after the key, such as `ctrl-k-`. They were
parsed as a binding for the dash key, without the key before it.
