gpui: `BoxShadow::spread_radius` now changes the radius of a shadow's corners
the way CSS does. The spread of a drop shadow used to leave the radius as it was,
so a ring around a rounded element was thicker at its corners. A negative spread
on an inset shadow no longer rounds the corners of a square element's shadow.
