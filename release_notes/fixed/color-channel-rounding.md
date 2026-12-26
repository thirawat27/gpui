gpui: Round color channels to the nearest byte when converting `Rgba` to `u32`
and when unpremultiplying SVG and color glyph pixels. They were truncated, so
many colors came out one step too dark.
