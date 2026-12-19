gpui_platform_windows: Reduce CPU use when visible windows have nothing to draw. As on macOS, a window is asked for a frame at vsync only while GPUI wants one, not on every vsync.
