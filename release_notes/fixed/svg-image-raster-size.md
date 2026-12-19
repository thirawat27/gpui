gpui: `img()` rasterizes vector-only SVGs at their painted size for sharper
edges. SVGs containing bitmaps keep using the image loaded initially.
GPUI scales down rasters larger than 16,777,216 pixels without changing layout.
Fractional clipping stays within the image's atlas tile.
