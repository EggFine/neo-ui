// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Open-editorial layout primitives enforcing NCL's calm visual hierarchy:
//! - [`render_open_section_header`]: `HEADING` + quiet subtitle + right ghost
//!   actions with zero nested bordered boxes.
//! - [`render_kpi_strip`]: Clean horizontal soft-surface summary strip
//!   supporting `label`, `value`, `subtext`, and an optional live
//!   [`SparklineProps`].

use gpui_kit::component::StyledExt as _;
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, HEADING, card, mix, radius_xl};

use super::metrics::{SparklineProps, render_sparkline};

/// Renders an open-editorial section header (`HEADING` + optional quiet
/// subtitle + right-aligned ghost actions, ZERO nested bordered boxes).
pub fn render_open_section_header(
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    right_actions: Vec<AnyElement>,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let (fg, muted) = (theme.foreground, theme.muted_foreground);
    let subtitle = subtitle.filter(|s| !s.trim().is_empty());
    let has_actions = !right_actions.is_empty();

    h_flex()
        .w_full()
        .min_w_0()
        .items_end()
        .justify_between()
        .gap_3()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(rems(0.125))
                .child(
                    div()
                        .text_size(HEADING)
                        .line_height(rems(1.5))
                        .font_semibold()
                        .text_color(fg)
                        .truncate()
                        .child(title.into()),
                )
                .when_some(subtitle, |col, note| {
                    col.child(
                        div()
                            .text_size(CAPTION)
                            .line_height(relative(1.5))
                            .text_color(muted)
                            .child(note),
                    )
                }),
        )
        .when(has_actions, |row| {
            row.child(
                h_flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1p5()
                    .children(right_actions),
            )
        })
}

/// One summary metric cell inside [`render_kpi_strip`].
#[derive(Clone, Debug, PartialEq)]
pub struct NeoKpiItem {
    pub id: SharedString,
    pub label: SharedString,
    pub value: SharedString,
    pub subtext: Option<SharedString>,
    pub accent: Option<Hsla>,
    pub sparkline: Option<SparklineProps>,
}

impl NeoKpiItem {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.into(),
            subtext: None,
            accent: None,
            sparkline: None,
        }
    }

    pub fn subtext(mut self, subtext: impl Into<SharedString>) -> Self {
        let value: SharedString = subtext.into();
        if !value.trim().is_empty() {
            self.subtext = Some(value);
        }
        self
    }

    pub fn accent(mut self, color: Hsla) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn sparkline(mut self, sparkline: SparklineProps) -> Self {
        self.sparkline = Some(sparkline);
        self
    }
}

/// Renders a clean horizontal soft-surface summary strip with hairline
/// internal dividers (`label`, bold `value`, optional `subtext`, and optional
/// mini [`SparklineProps`]).
pub fn render_kpi_strip(items: Vec<NeoKpiItem>, cx: &App) -> Div {
    if items.is_empty() {
        return div();
    }

    let theme = cx.theme();
    let dark = theme.is_dark();
    let (fg, muted, border) = (theme.foreground, theme.muted_foreground, theme.border);
    let strip_bg = mix(card(cx), if dark { 0.65 } else { 0.72 }, theme.sidebar);

    let mut strip = h_flex()
        .w_full()
        .flex_wrap()
        .items_stretch()
        .rounded(radius_xl(cx))
        .border_1()
        .border_color(border.opacity(0.65))
        .bg(strip_bg)
        .overflow_hidden();

    for (idx, item) in items.into_iter().enumerate() {
        if idx > 0 {
            strip = strip.child(
                div()
                    .w(px(1.0))
                    .my_3()
                    .flex_shrink_0()
                    .bg(border.opacity(0.60)),
            );
        }
        let value_color = item.accent.unwrap_or(fg);
        let spark_el = item.sparkline.map(|spark| {
            let spark_id = ElementId::Name(format!("neo-kpi-spark-{}", item.id).into());
            div()
                .w(rems(4.5))
                .flex_shrink_0()
                .child(render_sparkline(spark_id, spark))
        });
        let subtext = item.subtext.filter(|s| !s.trim().is_empty());

        strip = strip.child(
            v_flex()
                .flex_1()
                .min_w(rems(9.0))
                .px_4()
                .py_3p5()
                .gap_1()
                .child(
                    div()
                        .text_size(CAPTION)
                        .text_color(muted)
                        .truncate()
                        .child(item.label),
                )
                .child(
                    h_flex()
                        .min_w_0()
                        .items_end()
                        .justify_between()
                        .gap_2()
                        .child(
                            div()
                                .min_w_0()
                                .text_size(rems(1.375))
                                .line_height(relative(1.25))
                                .font_semibold()
                                .text_color(value_color)
                                .truncate()
                                .child(item.value),
                        )
                        .children(spark_el),
                )
                .when_some(subtext, |col, sub| {
                    col.child(
                        div()
                            .text_size(CAPTION)
                            .text_color(muted)
                            .truncate()
                            .child(sub),
                    )
                }),
        );
    }

    strip
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn kpi_item_builder_filters_blank_subtext_and_preserves_sparkline() {
        let blank = NeoKpiItem::new("cpu", "CPU", "12%").subtext("   ");
        assert!(blank.subtext.is_none());

        let with_sub = NeoKpiItem::new("ram", "RAM", "4.2 GB")
            .subtext("of 16 GB")
            .sparkline(SparklineProps::new(vec![10.0, 20.0, 15.0], hsla(0.5, 0.8, 0.5, 1.0)));
        assert_eq!(with_sub.subtext.as_deref(), Some("of 16 GB"));
        assert!(with_sub.sparkline.is_some());
    }
}
