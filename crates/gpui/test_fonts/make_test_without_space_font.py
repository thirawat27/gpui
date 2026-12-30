#!/usr/bin/env python3
"""Generate GpuiTestWithoutSpace.ttf: a font without a space, whose missing glyph is empty.

Icon fonts often leave out the space, and some give `.notdef` no width. Tests use
this font to verify that such a font still shapes the characters it covers.

Run from this directory: `python3 make_test_without_space_font.py`. Needs fontTools.
"""

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

UPEM = 1000
FAMILY = "GpuiTestWithoutSpace"
ADVANCE = 600


def box():
    pen = TTGlyphPen(None)
    pen.moveTo((100, 0))
    pen.lineTo((100, 700))
    pen.lineTo((500, 700))
    pen.lineTo((500, 0))
    pen.closePath()
    return pen.glyph()


def main():
    glyph_order = [".notdef", "m", "x"]
    builder = FontBuilder(UPEM, isTTF=True)
    builder.setupGlyphOrder(glyph_order)
    builder.setupCharacterMap({ord("m"): "m", ord("x"): "x"})
    builder.setupGlyf(
        {".notdef": TTGlyphPen(None).glyph(), "m": box(), "x": box()}
    )
    builder.setupHorizontalMetrics({".notdef": (0, 0), "m": (ADVANCE, 100), "x": (ADVANCE, 100)})
    builder.setupHorizontalHeader(ascent=800, descent=-200)
    builder.setupNameTable(
        {
            "familyName": FAMILY,
            "styleName": "Regular",
            "uniqueFontIdentifier": f"{FAMILY}-Regular",
            "fullName": f"{FAMILY} Regular",
            "psName": f"{FAMILY}-Regular",
            "version": "Version 1.0",
        }
    )
    builder.setupOS2(
        sTypoAscender=800,
        sTypoDescender=-200,
        usWinAscent=800,
        usWinDescent=200,
    )
    builder.setupPost()
    builder.save(f"{FAMILY}.ttf")


if __name__ == "__main__":
    main()
