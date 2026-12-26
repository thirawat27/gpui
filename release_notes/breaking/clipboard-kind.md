gpui: Clipboard methods now take a `ClipboardKind` instead of naming the
clipboard. The previous `App` methods are deprecated for one release. Custom
`Platform` implementations must [implement the new methods](#migration).

## Select clipboards with `ClipboardKind`

Pass the clipboard to `App::read_clipboard`, `App::read_clipboard_async` or
`App::write_clipboard`:

```rust
// Before
cx.write_to_clipboard(item);
// After
cx.write_clipboard(ClipboardKind::Standard, item);
```

`ClipboardKind::Primary` replaces the `*_primary` methods and exists only on
Linux and FreeBSD. `ClipboardKind::Find` replaces the `*_find_pasteboard`
methods and exists only on macOS. Gate uses of these variants the same way you
gated the methods.

If you implement `Platform`, replace the separate methods for each clipboard
with `read_clipboard` and `write_clipboard`, and match on the kind. If you
override `read_from_clipboard_async`, rename it to `read_clipboard_async` and
handle the kind there too. Update any direct calls to these `Platform` methods:
unlike `App`, `Platform` has no deprecated aliases.
