# Testing

GPUI tests run headless with `#[gpui_kit::test]` (the kit's `test-support`
feature, as a dev-dependency): open a window on the `TestAppContext`, draw a
frame, then find controls by id and read them as a screen reader would.

## A view's test

```rust
// Name the kit's types: with its test support on, `gpui_kit::*` also
// brings a `test` macro that would stand in for Rust's own.
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AppContext, Bounds, Context, IntoElement, ParentElement, Render, TestAppContext, Window,
    WindowBounds, WindowOptions, div, px, size,
};
use neo_look::{Look, Motion};
use neo_ui::Switch;

struct Panel {
    wifi: bool,
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().child(
            Switch::new("wifi")
                .label("Wi-Fi")
                .checked(self.wifi)
                .on_click(cx.listener(|this, on: &bool, _, cx| {
                    this.wifi = *on;
                    cx.notify();
                })),
        )
    }
}

#[gpui_kit::test]
async fn the_switch_is_named_by_its_label_and_turns_off(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        // No motion: what a frame draws is where everything ends up.
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            Default::default(),
            size(px(480.), px(240.)),
        ))),
        ..Default::default()
    };
    // The window's root is the kit's `Root`, which holds the view; the view
    // itself comes back beside the window's handle.
    let (window, panel) = cx
        .update(|cx| gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Panel { wifi: true })))
        .await
        .expect("open test window");
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        // Found by its id, read as a screen reader reads it.
        let wifi = window.find("wifi");
        assert_eq!(wifi.label(), Some("Wi-Fi"));
        assert_eq!(wifi.checked(), Some(true));
        // Pressed as the user would; `press` and `input` type keys and text.
        window.click("wifi", cx);
        window.render_frame(cx);
        assert_eq!(window.find("wifi").checked(), Some(false));
    })
    .expect("window is open");
    // The view's own state, read through the handle.
    cx.update(|cx| assert!(!panel.read(cx).wifi));
}
```

- Turn the motion off (`Look::default().with_motion(Motion::Off)`): what one
  frame draws is then where every animation ends.
- Name the kit's types in a test module rather than `use gpui_kit::*;`: with
  `test-support` on, the glob also brings a `test` macro that stands in for
  Rust's own `#[test]` (or write `#[::core::prelude::v1::test]`).
- `gpui_kit::open_window` gives back the window's handle and the view's
  `Entity`: keep both. The window's root is the kit's `Root`, which holds the
  view, so the handle does not reach the view itself; read and change the
  view through its `Entity` (`panel.read(cx)`, `panel.update(cx, ..)`).
- `gpui_kit::test::TestWindowExt` gives `window.find(id)`, whose snapshot has
  `label()`, `checked()`, `role()` and the like, and acts as the user does:
  `click(id, cx)`, `right_click`, `double_click`, `hover`, `press("enter",
  cx)` for keys and `input("text", cx)` for typing. Draw a frame
  (`render_frame`) before the first and after each, so that what is found
  is what was drawn.

## The locale

rust-i18n and the kit keep one locale for the whole process, and `cargo
test` runs tests on several threads of that one process. A test that sets
the locale, or checks text drawn in one, holds a lock for as long as it
runs, and puts the locale back when it is done; neo-ui's own tests do this
with `test_locale`, which is private to neo-ui. An app writes the same:

```rust
use std::sync::{Mutex, MutexGuard};

/// `rust-i18n` and the kit keep one locale for the whole process, and
/// `cargo test` runs tests on several threads of it: a test that sets the
/// locale, or checks text drawn in one, holds this while it runs.
static LOCALE: Mutex<()> = Mutex::new(());

pub struct InLocale {
    previous: String,
    _held: MutexGuard<'static, ()>,
}

impl Drop for InLocale {
    fn drop(&mut self) {
        neo_i18n::set_locale(&self.previous);
    }
}

pub fn in_locale(locale: &str) -> InLocale {
    let held = LOCALE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let previous = neo_i18n::current_locale();
    neo_i18n::set_locale(locale);
    InLocale {
        previous,
        _held: held,
    }
}
```

## Running them

`cargo test --workspace` runs every test, the GPUI ones included, with no
display; CI runs it on Linux, Windows and macOS.
