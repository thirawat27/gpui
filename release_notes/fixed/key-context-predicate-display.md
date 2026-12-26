gpui: Keep the parentheses around `>` when formatting a
`KeyBindingContextPredicate`. `(a > b) && c` was written as `a > b && c`, which
parses as `a > (b && c)`.
