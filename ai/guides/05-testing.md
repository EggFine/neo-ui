# Testing

GPUI tests run headless with `#[gpui_kit::test]` (the kit's `test-support`
feature, as a dev-dependency): open a window on the `TestAppContext`, draw a
frame, then find controls by id and read them as a screen reader would.

## A view's test

<!-- snippet: testing.rs -->

- Turn the motion off (`Look::default().with_motion(Motion::Off)`): what one
  frame draws is then where every animation ends.
- Name the kit's types in a test module rather than `use gpui_kit::*;`: with
  `test-support` on, the glob also brings a `test` macro that stands in for
  Rust's own `#[test]` (or write `#[::core::prelude::v1::test]`).
- `gpui_kit::test::TestWindowExt` gives `window.find(id)`, whose snapshot has
  `label()`, `checked()`, `role()` and the like.

## The locale

rust-i18n and the kit keep one locale for the whole process, and `cargo
test` runs tests on several threads of that one process. A test that sets
the locale, or checks text drawn in one, holds a lock for as long as it
runs, and puts the locale back when it is done; neo-ui's own tests do this
with `test_locale`, which is private to neo-ui. An app writes the same:

<!-- snippet: locale_lock.rs -->

## Running them

`cargo test --workspace` runs every test, the GPUI ones included, with no
display; CI runs it on Linux, Windows and macOS.
