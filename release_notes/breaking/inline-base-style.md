gpui: `Interactivity::base_style` is now a `StyleRefinement` instead of a
`Box<StyleRefinement>`. Assign styles directly without `Box::new` and borrow
the field with `&` or `&mut` instead of `as_ref()` or `as_mut()`.
