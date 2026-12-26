gpui_platform_windows: Treat an error from `ImmGetCompositionStringW` as missing data while composing text. The error code could be used as a buffer size, which would end the app.
