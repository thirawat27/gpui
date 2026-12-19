gpui_platform_windows: `App::text_scale_factor` now reports the Windows
accessibility text size independently of display scaling. Applications can
observe changes with `App::on_text_scale_factor_change`.
