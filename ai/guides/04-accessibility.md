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

<!-- snippet: focus.rs -->

## Checking it

A test finds a control by its id and reads what a screen reader would:
`window.find("wifi").label()`, `.checked()`, `.role()` (see the testing
guide).
