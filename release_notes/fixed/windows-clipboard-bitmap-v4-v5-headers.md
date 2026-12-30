gpui_platform_windows: Read clipboard bitmaps correctly when their
`BITMAPV4HEADER` or `BITMAPV5HEADER` uses channel masks. Such images failed to
decode or came out shifted.
