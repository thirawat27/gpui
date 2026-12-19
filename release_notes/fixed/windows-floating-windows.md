gpui_platform_windows: Keep `WindowKind::Floating` windows above their active
GPUI owner without blocking it. They hide when the owner is minimized and close
when it is destroyed.
