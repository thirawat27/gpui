gpui_platform_linux: Don't trigger a binding such as `ctrl-ö` when Alt is also
held. `Keystroke::key_char` is now `None` while Control and Alt are both held,
because they don't type text on Linux.
