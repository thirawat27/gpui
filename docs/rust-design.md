# Designing for Compiler-Assisted Change

When you change a GPUI type, ask **which code should stop compiling if you
add one more field, variant or capability?** Make Rust point to the places
that need a decision. Where the answer is always the same, arrange for the
code to stay correct without an edit.

Consider adding opacity to a paint description. A handwritten cache key
needs a decision about opacity. A derived `Clone` already knows how to copy
it. A helper that reads the width has no reason to change. You want a
diagnostic at the first site, not all three.

## Make new cases visible

### Classifying an enum

```rust
enum Damage {
    None,
    Paint,
    Layout,
}

impl Damage {
    fn needs_paint(&self) -> bool {
        match self {
            Self::None => false,
            Self::Paint | Self::Layout => true,
        }
    }
}
```

Add `Damage::Scroll` and Rust asks whether scrolling needs paint. With
`matches!(self, Self::Paint | Self::Layout)`, the answer silently becomes
`false`. A negative test like `!matches!(self, Self::None)` silently picks
`true`. Neither spelling tells you whether the renderer can reuse pixels.

Use an exhaustive `match` when you classify the whole domain. Put the
classification on the type if several consumers need the same answer.
Keep separate matches when backends make different decisions.

Use `if let`, `let else` or `matches!` to recognize one specific case when
all other cases, including future ones, are irrelevant. A handler waiting
for one particular event need not classify every event.

Use wildcards for open inputs such as integers, strings and OS constants.
For another crate's enum, a fallback can handle unknown variants. For
GPUI's own enums, name the variants so a new one prompts a decision.

### Adding a field

```rust
struct Paint {
    color: u32,
    opacity: u8,
    debug_label: String,
}

#[derive(PartialEq, Eq, Hash)]
struct PaintKey {
    color: u32,
    opacity: u8,
}

impl From<&Paint> for PaintKey {
    fn from(paint: &Paint) -> Self {
        let Paint { color, opacity, debug_label: _ } = paint;
        Self { color: *color, opacity: *opacity }
    }
}
```

The pattern checks the source. The literal checks the destination. Add
`blend_mode` to either struct and Rust points to the conversion. Naming
`debug_label: _` records a decision about that field alone. Writing `..`
would extend the decision to every future field.

Apply the same reasoning to handwritten equality, hashing, merging,
diffing, serialization and cloning. Derive traits when the fieldwise
behavior is right. Deriving `Eq` and `Hash` on the key above keeps both
operations in sync without two more lists of fields.

The compiler can't tell whether you made the right decision. For a reuse
key, change only the new input between frames and check what gets painted.
Make sure the input is available in prepaint, when GPUI decides on reuse.

Use `..Default::default()` when the caller wants the default for every
unspecified option, including future ones. Use `..other` when it wants to
preserve everything else. Neither fits a conversion that must account for
every field.

### Adding a platform capability

A default method returning `None` makes an unexamined backend look like
one that deliberately reports no support. Require the method on internal
traits when each backend needs to decide. Three explicit implementations
returning `None` can be useful: the fourth backend still has to answer.

A default makes sense when it implements the contract for every backend,
for example by composing required operations. On a public trait, adding a
required method also breaks downstream implementations. Account for that
in the API design and migration plan.

Compiler diagnostics cover only the implementations you build. Check the
affected targets and feature combinations, including X11 and Wayland
separately. A clean host build says nothing about code excluded by `cfg`.

### Keeping exceptions local

For a narrow lint exception, prefer `#[expect(lint, reason = "...")]` to
`#[allow(lint)]`. When the code stops triggering the lint, Rust reports
the unfulfilled expectation. Keep the scope small so a different occurrence
can't satisfy it. Run the tool that emits the lint, including Clippy for
Clippy lints.

## Make invalid states unrepresentable

### Put data on the state that owns it

```rust
enum Load<T, E> {
    Idle,
    Loading,
    Ready(T),
    Failed(E),
}
```

With `loading: bool`, `value: Option<T>` and `error: Option<E>`, a retry
can leave the previous error visible. Assigning `Load::Loading` replaces
the entire previous state. A consumer that matches `Ready(value)` has the
value without an `unwrap()` or `unreachable!()`.

If the UI keeps showing the previous value during a refresh, model that
case too, for example as `Refreshing(T)`. If two properties really vary
independently, keep them independent. Focus and hover can both be active.

When two values are always present together, use `Option<Selection>` with
an anchor and a head instead of two optional endpoints. If a relationship
still needs a runtime check, keep the fields private and expose operations
that preserve it. Two setters can expose an invalid intermediate state.

### Make accidental substitutions fail

- Carry `Pixels` and `DevicePixels` through calculations. Convert where
  you know the scale factor and rounding policy. The same principle
  applies to byte offsets and character indices.
- Give identifiers distinct types. If slots get reused, include a
  generation and check it on lookup. A typed index prevents mixing up
  arenas of different types, but not reading a replacement in the same slot.
- Use named fields when swapping two tuple elements would compile but
  change the meaning. For arguments, use distinct types when the roles
  are distinct, or a named options struct when the names carry the meaning.
- Parse constraints once at the boundary. Use `NonZeroU32` for a nonzero
  divisor, `[T; N]` for a fixed count, or a nonempty collection when you
  need a first element. Expose the precise type to downstream code.

## Tie obligations to ownership

### Give cleanup an owner

In [the counter example](../crates/gpui/examples/testing.rs), the field
that keeps the callback active is never read:

```rust,ignore
struct Counter {
    count: i32,
    focus_handle: FocusHandle,
    _subscription: gpui::Subscription,
}
```

Removing `_subscription` and keeping the handle local to `Counter::new`
would cancel the subscription when the constructor returns. In contrast,
[the quit example](../crates/gpui/examples/on_window_close_quit.rs) calls
`.detach()` because the close handler must outlive the setup callback.

GPUI's [Subscription](../crates/gpui/src/subscription.rs) combines three
useful techniques:

- `#[must_use]` warns when you discard the handle as an unused expression.
  Add a message when the consequence is surprising. This is a lint, not a
  lifetime guarantee: `let _ = ...` can still drop the handle immediately.
- `Drop` cancels the subscription on ordinary scope exit, including `?`
  and early returns. Use guards for paired operations such as pushing and
  popping a clip or temporarily overriding a setting.
- `detach(self)` consumes the handle. You can't detach it twice or use it
  to cancel the subscription afterward. Use the same signature for a
  terminal operation like submitting a command buffer.

Don't derive `Copy` or `Clone` if duplicating a handle would duplicate
authority that should belong to one owner. If cleanup can fail and the
caller needs the error, expose an explicit fallible operation. `Drop`
can't return a `Result` to the caller.

### Pass only the capabilities a helper needs

If a helper positions a popup within the window, pass the available bounds
and the popup size rather than `&mut Window`. Let the caller apply the
result. The helper can compute a position without being able to move the
window or change focus.

If the helper later needs to change focus, you have a visible choice:
keep that effect in the caller or change the signature and revisit the
call sites. When the operation itself needs access to a window, pass the
narrowest handle that supports it.

### Limit what can escape

Borrow frame-local data for the frame rather than handing out a pointer
whose validity callers must remember.

When an entity owns a task or callback, capture a `WeakEntity` rather than
keeping the owner alive through a cycle. Handle a failed upgrade as a
normal outcome when the entity can disappear.

## Preserve information at boundaries

If a branch should be impossible, exclude it from the input type instead
of filling in a match arm with `unreachable!()` or a default value. For
example, a helper that draws a loaded image can take the image itself
rather than a `Load` that might still be pending.

When the type can't express an invariant, make violations visible. Return
an error for invalid input or assert an internal precondition where you
rely on it. Don't invent a value that lets the caller proceed as if the
invariant held.

- **Missing or broken?** Use `Result<Option<T>, E>` when a lookup can
  succeed without a match or fail to run. Use `Option<T>` alone when
  callers have no meaningful distinction to make.
- **Fallback or invariant violation?** Before using `.ok()`, `let _ =` or
  `unwrap_or_default()`, name the failures you intend to ignore. If only
  one error means “not available,” handle that error and propagate the rest.
  Don't turn a corrupt record into an empty one.
- **Conversion or truncation?** Use `TryFrom` for integers that might not
  fit, especially at FFI boundaries. Check arithmetic before converting:
  `width.checked_mul(height)` catches overflow that a later conversion
  can't recover. Use saturation or wrapping only when the domain calls for it.
- **Check or required work?** Evaluate required operations outside
  `debug_assert!`. A release build can omit the entire expression,
  including a removal or an iterator advance.

## Keep one source of truth

If two collections correspond by index, ask what happens when someone
filters only one of them. `zip` stops at the shorter input. It won't report
the missing entries, and equal lengths won't detect a reorder.

Store related values together when you can. If a GPU layout requires
separate arrays, give one operation responsibility for appending both.
Check lengths before pairing them and test that the entries correspond.
For frame buffers indexed by cached ranges, preserve order and append
only. Equal lengths don't make old ranges valid after a reorder.

Derive counts and flags from the collection unless you need to cache
them. If you cache a result, keep mutation and invalidation together.
For a closed set of keys, prefer an exhaustive enum mapping to a table
that can omit a key. If you also need to enumerate every key, generate
the list and enum from one definition. An exhaustive lookup doesn't
check a separately maintained list.

## Account for callbacks and suspension

### What can a callback observe?

Finish the state transition before notifying observers. End the scope of
a lock guard or `RefCell` borrow before calling code that can re-enter the
same state. A callback can run before the next line, even on one thread.
For OS callbacks into GPUI, defer app and window updates to the foreground
executor rather than updating synchronously.

Watch for `take()` followed by a later restore. An early return can skip
the restore, and a callback can see the empty slot even if a guard restores
it on exit. Use `take()` when empty is a valid observable state. Otherwise
finish the replacement before calling out.

### What if the operation never resumes?

Suppose request A sets a loading flag and awaits an image. Request B
starts before A finishes. Two different edits can break the UI:

1. A completes last and overwrites B's image.
2. A is cancelled and its cleanup clears B's loading flag.

Give each request an identity. Apply both completion and cleanup only if
the request still owns the current state. A successful `WeakEntity`
upgrade tells you the view still exists, not that it still wants A.

At each `.await`, ask what happens if the future is dropped there. Keep
runtime borrows and locks out of the suspended state. Tie cancellation
to the task owner, and detach only work that should outlive it. Dropping
a future releases its guards but doesn't undo an external operation that
has already started.

Test both orderings by controlling when the requests finish. Cancel A
while B is pending and check that B stays pending. Then let A finish
after B in a separate run and check that B's image stays visible.
