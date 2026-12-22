// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::prelude::*;

/// A list of the app's own: each row's fill eases in under the pointer, the
/// file that is open keeps it, Tab reaches every row and Enter opens one.
pub struct RecentFiles {
    files: Vec<SharedString>,
    open: usize,
}

impl Render for RecentFiles {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let rows: Vec<_> = self
            .files
            .iter()
            .enumerate()
            .map(|(ix, name)| {
                // Its hover is kept under its id, so build the id from the
                // row's own key.
                let id = (ElementId::from("recent"), name.clone());
                let row = HoverRow::new(id, window, cx)
                    .surface(RowSurface::Page)
                    .selected(ix == self.open)
                    .focusable()
                    .aria_label(name.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open = ix;
                        cx.notify();
                    }));
                // What the row shows only under the pointer.
                let hover = row.hover_state();
                row.h(neo_look::CONTROL)
                    .px_3()
                    .gap_2()
                    .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                    .when(hover.hovered, |row| {
                        row.child(
                            div()
                                .text_color(quiet)
                                .opacity(hover.progress)
                                .child("Open"),
                        )
                    })
            })
            .collect();
        v_flex().w_full().gap_px().children(rows)
    }
}
