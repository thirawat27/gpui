gpui: Preserve the size and position of monochrome SVGs when the mask is
rounded or downscaled. Custom `PlatformAtlas` implementations can override
`get_or_insert_svg_with` to retain SVG dimensions on cache hits.
