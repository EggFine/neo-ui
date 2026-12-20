// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! One sample: a title, a line on when to use it, the thing itself and the
//! code that drew it.

use gpui_kit::component::{ActiveTheme as _, StyledExt as _, v_flex};
use gpui_kit::*;
use neo_look::{BODY, card, radius_xl};

use crate::code::code_panel;
use crate::ui_text;

/// A sample as a page lists it.
pub struct Sample {
    /// Its id: element ids and the dictionary's `sample.<id>.*`.
    id: &'static str,
    /// The source that drew [`Self::preview`], word for word.
    code: &'static str,
    preview: AnyElement,
}

impl Sample {
    pub fn new(id: &'static str, code: &'static str, preview: impl IntoElement) -> Self {
        Self {
            id,
            code,
            preview: preview.into_any_element(),
        }
    }

    pub fn render(self, cx: &App) -> Div {
        let theme = cx.theme();
        let title = ui_text!(&format!("sample.{}.title", self.id));
        let note = ui_text!(&format!("sample.{}.note", self.id));
        v_flex()
            .w_full()
            .gap_2()
            .child(
                v_flex()
                    .gap_0p5()
                    .child(
                        div()
                            .text_size(BODY)
                            .font_semibold()
                            .text_color(theme.foreground)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child(note),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .overflow_hidden()
                    .rounded(radius_xl(cx))
                    .border_1()
                    .border_color(theme.border)
                    .child(div().w_full().p_5().bg(card(cx)).child(self.preview))
                    .child(div().h(px(1.)).w_full().bg(theme.border))
                    .child(code_panel(&format!("sample-{}", self.id), self.code, cx)),
            )
    }
}
