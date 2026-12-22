// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! One sample: a title, a line on when to use it (and, for one with much to
//! try, a short list after it), the thing itself and the code that drew it.

use gpui_kit::component::{ActiveTheme as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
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
                    .child(note_block(&note, cx)),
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

/// A sample's note: its first line as a sentence, then each line that
/// starts with "- " as an item of a list, so that a sample with much to try
/// says it in short lines rather than in one long paragraph.
fn note_block(note: &str, cx: &App) -> Div {
    let muted = cx.theme().muted_foreground;
    let mut lines = note.lines();
    let lead = lines.next().unwrap_or_default().to_string();
    let items: Vec<String> = lines
        .filter_map(|line| line.trim().strip_prefix("- ").map(str::to_string))
        .collect();
    v_flex()
        .gap_1()
        .text_sm()
        .text_color(muted)
        .child(div().child(lead))
        .when(!items.is_empty(), |block| {
            block.child(v_flex().gap_0p5().children(items.into_iter().map(|item| {
                h_flex()
                    .items_start()
                    .gap_2()
                    .child(div().flex_none().child("•"))
                    .child(div().flex_1().min_w_0().child(item))
            })))
        })
}
