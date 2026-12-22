# Keyboard and screen readers

neo-ui's controls can be reached and used from the keyboard and say what
they are to a screen reader. Code built on them keeps that true.

## Names

- A control with a label is named by it (`Switch::new("wifi").label(..)`,
  `Checkbox`, `Button::label`).
- An icon alone says nothing: give the button a tooltip and, when the
  tooltip carries more than a name (a shortcut), an
  `accessibility_label(..)`. Selects, sliders, inputs and menus take
  `accessibility_label` too, for when no label stands beside them.
- A button that shows and hides something says so with
  `.accessibility_expanded(is_open)`; the reader's own expand and collapse
  then press it.

## The keyboard

- Tab reaches every control, in reading order; the focus ring shows only
  when the keyboard moved the focus (`neo_ui::keyboard_focus`).
- Enter and Space press a button; arrow keys move inside a group
  (`Segmented`, swatches, menus, lists); Escape closes the topmost popover,
  menu or dialog.
- `Button::autofocus(true)` gives a dialog the answer Enter should press;
  a dialog otherwise starts on its first control. Never autofocus the
  dangerous answer.
- A context menu (`.context_menu(..)`) opens with Shift+F10 on the area
  that has the focus, as with a right click.

## A control of your own

Build on a neo-ui control, or the kit's unstyled ones in `gpui_kit::base`,
which bring the keyboard and the screen reader with them. A control drawn
from a bare `div` must do all of it itself:

```rust
use gpui_kit::*;
use neo_look::radius_lg;
use neo_ui::prelude::*;

/// A control drawn from scratch still has to be reached with Tab, wear the
/// focus ring only when the keyboard brought it there, take Enter and
/// Space, and say what it is to a screen reader.
#[derive(IntoElement)]
pub struct Tile {
    id: ElementId,
    label: SharedString,
    on_press: Option<PressHandler>,
}

type PressHandler = Box<dyn Fn(&mut Window, &mut App)>;

impl Tile {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            on_press: None,
        }
    }

    pub fn on_press(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Tile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The focus it keeps under its id, and whether to ring it.
        let (focus, ringed) = neo_ui::keyboard_focus(&self.id, window, cx);
        let theme = cx.theme();
        let press = std::rc::Rc::new(self.on_press);
        let by_key = press.clone();
        div()
            .id(self.id)
            .track_focus(&focus)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .p_3()
            .rounded(radius_lg(cx))
            .border_2()
            .border_color(if ringed { theme.ring } else { theme.border })
            .on_click(move |_, window, cx| {
                if let Some(press) = press.as_ref() {
                    press(window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space")
                    && let Some(press) = by_key.as_ref()
                {
                    press(window, cx);
                }
            })
            .child(self.label)
    }
}
```

## Checking it

A test finds a control by its id and reads what a screen reader would:
`window.find("wifi").label()`, `.checked()`, `.role()` (see the testing
guide).
