// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! One out of a list that drops down (`select.tsx`).
//!
//! The list, the search in it and the keyboard are the kit's own select: it
//! already takes its outline, its corners and its focus ring from the theme.
//! What it is given here is the launcher's height, padding and type size, so
//! that it stands level with a field or a button beside it.

use gpui_kit::component::select::{Select, SelectDelegate, SelectItem, SelectState};
use gpui_kit::*;
use neo_look::{BODY, CONTROL, CONTROL_2XS, CONTROL_SM, radius_control_sm, radius_control_xs};

/// A select as tall as a field: for a form.
pub fn select<D>(state: &Entity<SelectState<D>>) -> Select<D>
where
    D: SelectDelegate + 'static,
    <D::Item as SelectItem>::Value: PartialEq + Clone,
{
    Select::new(state)
        .h(CONTROL)
        .px_3()
        .py_0()
        .text_size(BODY)
        .line_height(relative(1.45))
}

/// A select as tall as the small controls: for a toolbar.
pub fn select_small<D>(state: &Entity<SelectState<D>>, cx: &App) -> Select<D>
where
    D: SelectDelegate + 'static,
    <D::Item as SelectItem>::Value: PartialEq + Clone,
{
    Select::new(state)
        .h(CONTROL_SM)
        .px(rems(0.625))
        .py_0()
        .rounded(radius_control_sm(cx))
        .text_size(BODY)
        .line_height(relative(1.45))
}

/// A select as tall as a ribbon's row of compact controls, such as Word's
/// font and font size lists.
pub fn select_compact<D>(state: &Entity<SelectState<D>>, cx: &App) -> Select<D>
where
    D: SelectDelegate + 'static,
    <D::Item as SelectItem>::Value: PartialEq + Clone,
{
    Select::new(state)
        .h(CONTROL_2XS)
        .px(rems(0.5))
        .py_0()
        .rounded(radius_control_xs(cx))
        .text_size(BODY)
        .line_height(relative(1.45))
}
