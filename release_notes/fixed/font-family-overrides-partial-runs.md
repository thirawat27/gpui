gpui: `StyledText::with_font_family_overrides` applies to ranges that cover only
part of a text run. Such overrides, including any on text without highlights
that didn't cover all of it, used to be ignored.
