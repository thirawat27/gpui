gpui: Scroll containers, lists, and uniform lists now use the padding resolved
by layout. Vertical percentage padding is based on the containing block's
width, just like horizontal padding. List scrollbars now include vertical
padding and borders in the scroll range.
