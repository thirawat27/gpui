gpui: `linear_gradient` now treats equal or decreasing stop positions as a
hard edge at the first stop, matching CSS. If you specified stops in decreasing
order, swap the two `linear_color_stop` arguments to preserve the smooth fade.
([#812](https://github.com/zed-industries/gpui/pull/812))
