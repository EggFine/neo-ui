// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The arrow keys moving the focus along a set of controls drawn in a row,
//! a column or a grid, as the kit's own tabs and radio groups do: round from
//! either end, `Home` and `End` to the first and the last. Only the focus
//! moves: what is chosen changes when a control is pressed.

use gpui_kit::base::LayoutDirection;
use gpui_kit::{App, FocusHandle, KeyDownEvent, Window};

/// Which arrow keys move the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Along {
    /// Left and Right, the other way round in a right-to-left layout.
    Row,
    /// Up and Down.
    Column,
    /// All four: a grid read as one line, Up and Left back, Down and Right on.
    Both,
}

/// Where the focus goes from `at` of `len` for `key`, if the key moves it.
fn step(len: usize, at: usize, key: &str, along: Along, rtl: bool) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let back = at.checked_sub(1).unwrap_or(last);
    let on = if at >= last { 0 } else { at + 1 };
    let (rows, columns) = (along != Along::Column, along != Along::Row);
    match key {
        "left" if rows => Some(if rtl { on } else { back }),
        "right" if rows => Some(if rtl { back } else { on }),
        "up" if columns => Some(back),
        "down" if columns => Some(on),
        "home" => Some(0),
        "end" => Some(last),
        _ => None,
    }
}

/// Moves the focus from whichever of `controls` has it for the arrow key of
/// `event`, and keeps the key from going further. Says whether it did.
pub(crate) fn move_focus(
    controls: &[FocusHandle],
    along: Along,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if event.keystroke.modifiers.modified() || window.default_prevented() {
        return false;
    }
    let Some(at) = controls
        .iter()
        .position(|control| control.is_focused(window))
    else {
        return false;
    };
    let rtl = LayoutDirection::global(cx).is_rtl();
    let Some(to) = step(controls.len(), at, &event.keystroke.key, along, rtl) else {
        return false;
    };
    window.focus(&controls[to], cx);
    window.prevent_default();
    cx.stop_propagation();
    true
}

#[cfg(test)]
mod tests {
    use super::{Along, step};

    #[::core::prelude::v1::test]
    fn the_keys_go_round_and_keep_to_their_axis() {
        assert_eq!(step(3, 0, "up", Along::Column, false), Some(2));
        assert_eq!(step(3, 2, "down", Along::Column, false), Some(0));
        assert_eq!(step(3, 1, "left", Along::Column, false), None);
        assert_eq!(step(3, 1, "up", Along::Row, false), None);
        assert_eq!(step(3, 0, "right", Along::Row, false), Some(1));
        assert_eq!(
            step(3, 0, "right", Along::Row, true),
            Some(2),
            "right-to-left"
        );
        assert_eq!(step(3, 1, "down", Along::Both, false), Some(2));
        assert_eq!(step(3, 1, "left", Along::Both, false), Some(0));
        assert_eq!(step(3, 1, "home", Along::Row, false), Some(0));
        assert_eq!(step(3, 1, "end", Along::Column, false), Some(2));
        assert_eq!(step(3, 1, "a", Along::Both, false), None);
        assert_eq!(step(0, 0, "down", Along::Both, false), None);
    }
}
