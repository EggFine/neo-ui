// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::prelude::*;

/// A toast after a save, and a question before what cannot be undone.
pub fn actions() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(
            Button::new("save")
                .primary()
                .label("Save")
                .on_click(|_, window, cx| {
                    Toast::success("Saved").show(window, cx);
                }),
        )
        .child(
            Button::new("delete")
                .danger()
                .label("Delete…")
                .on_click(|_, window, cx| {
                    Confirm::new("Delete this file?", "Delete", "Cancel")
                        .detail("It cannot be brought back.")
                        .dangerous()
                        .ask(window, cx, |window, cx| {
                            Toast::info("Deleted").show(window, cx);
                        });
                }),
        )
}
