gpui: Deprecated `em_width`, `em_advance`, `em_layout_width`, and `ch_width`.
Use the computed font size for one `em` and `ch_advance` for the advance of `0`
in horizontal text. To keep measuring `m`, use `typographic_bounds`, `advance`,
or `layout_width` with `'m'` respectively. For the bounds of `0`, use
`typographic_bounds` with `'0'`.
