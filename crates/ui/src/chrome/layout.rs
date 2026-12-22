// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Open-editorial layout primitives enforcing NCL's calm visual hierarchy:
//! - [`SectionHeader`]: `HEADING` + quiet subtitle + right ghost actions
//!   with zero nested bordered boxes.
//! - [`KpiStrip`]: Clean horizontal soft-surface summary strip of [`Kpi`]s,
//!   each with a `label`, `value`, `subtext`, and an optional live
//!   [`Sparkline`].

use gpui_kit::component::StyledExt as _;
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, HEADING, card, mix, radius_xl};

use super::metrics::Sparkline;

/// An open-editorial section header: the section's title in `HEADING`, an
/// optional quiet subtitle under it, and ghost actions at the right, with
/// no nested bordered boxes.
///
/// ```ignore
/// SectionHeader::new("Recent").subtitle("By last opened").action(see_all)
/// ```
#[derive(IntoElement)]
pub struct SectionHeader {
    title: SharedString,
    subtitle: Option<SharedString>,
    actions: Vec<AnyElement>,
    style: StyleRefinement,
}

impl SectionHeader {
    /// The header of the section called `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            actions: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The quiet line under the title; none when blank.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Puts `action` at the right, after those before it.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Puts each of `actions` at the right, in order, after those before
    /// them: a group of buttons, such as sort and filter, or a list the app
    /// builds.
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl IntoElement>) -> Self {
        let actions = actions.into_iter().map(IntoElement::into_any_element);
        self.actions.extend(actions);
        self
    }
}

impl Styled for SectionHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SectionHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_header(cx)
    }
}

impl SectionHeader {
    /// The header itself, as a [`Div`].
    fn into_header(self, cx: &App) -> Div {
        let theme = cx.theme();
        let (fg, muted) = (theme.foreground, theme.muted_foreground);
        let subtitle = self.subtitle.filter(|s| !s.trim().is_empty());
        let right_actions = self.actions;
        let has_actions = !right_actions.is_empty();

        let mut header = h_flex()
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
                            .child(self.title),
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
            });
        header.style().refine(&self.style);
        header
    }
}

/// One figure of a [`KpiStrip`]: what it is, its value, an optional line
/// under it, its colour and an optional [`Sparkline`] of its trend. Its
/// cell is called `neo-kpi-{id}`.
pub struct Kpi {
    id: SharedString,
    label: SharedString,
    value: SharedString,
    subtext: Option<SharedString>,
    accent: Option<Hsla>,
    sparkline: Option<Sparkline>,
}

impl Kpi {
    /// The figure `id`, called `label`, at `value`.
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

    /// The quiet line under the value; none when blank.
    pub fn subtext(mut self, subtext: impl Into<SharedString>) -> Self {
        let value: SharedString = subtext.into();
        if !value.trim().is_empty() {
            self.subtext = Some(value);
        }
        self
    }

    /// The value's colour, in place of the text's.
    pub fn accent(mut self, color: Hsla) -> Self {
        self.accent = Some(color);
        self
    }

    /// A mini trend beside the value.
    pub fn sparkline(mut self, sparkline: Sparkline) -> Self {
        self.sparkline = Some(sparkline);
        self
    }
}

/// A clean horizontal soft-surface summary strip of [`Kpi`]s with hairline
/// internal dividers (label, bold value, optional subtext, and optional mini
/// [`Sparkline`]). Nothing shows without a figure.
#[derive(IntoElement)]
pub struct KpiStrip {
    items: Vec<Kpi>,
    style: StyleRefinement,
}

impl KpiStrip {
    /// The strip of `items`, in order.
    pub fn new(items: Vec<Kpi>) -> Self {
        Self {
            items,
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for KpiStrip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for KpiStrip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_strip(cx)
    }
}

impl KpiStrip {
    /// The strip itself, as a [`Div`].
    fn into_strip(self, cx: &App) -> Div {
        let items = self.items;
        if items.is_empty() {
            let mut empty = div();
            empty.style().refine(&self.style);
            return empty;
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
            let spark_el = item
                .sparkline
                .map(|spark| div().w(rems(4.5)).flex_shrink_0().child(spark));
            let subtext = item.subtext.filter(|s| !s.trim().is_empty());

            strip = strip.child(
                v_flex()
                    .id(ElementId::Name(format!("neo-kpi-{}", item.id).into()))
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

        strip.style().refine(&self.style);
        strip
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn kpi_builder_filters_blank_subtext_and_preserves_sparkline() {
        let blank = Kpi::new("cpu", "CPU", "12%").subtext("   ");
        assert!(blank.subtext.is_none());

        let with_sub = Kpi::new("ram", "RAM", "4.2 GB")
            .subtext("of 16 GB")
            .sparkline(Sparkline::new(
                "ram-trend",
                vec![10.0, 20.0, 15.0],
                hsla(0.5, 0.8, 0.5, 1.0),
            ));
        assert_eq!(with_sub.subtext.as_deref(), Some("of 16 GB"));
        assert!(with_sub.sparkline.is_some());

        let header = SectionHeader::new("最近使用")
            .subtitle("按打开时间排列")
            .action(div());
        assert_eq!(header.title.as_ref(), "最近使用");
        assert_eq!(header.subtitle.as_deref(), Some("按打开时间排列"));
        assert_eq!(header.actions.len(), 1);
        let header = header.actions([div(), div()]).actions(Vec::<Div>::new());
        assert_eq!(header.actions.len(), 3);
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod drawn {
    use gpui_kit::test::{TestSupportExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, Render,
        Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, hsla, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{Kpi, KpiStrip, SectionHeader};
    use crate::chrome::Sparkline;

    /// A section header over a strip of two figures.
    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let colour = hsla(0.5, 0.8, 0.5, 1.0);
            let action = |id: &'static str| div().id(id).test_support().w(px(80.)).h(px(24.));
            div()
                .w(px(600.))
                .flex()
                .flex_col()
                .child(SectionHeader::new("最近").action(action("see-all")))
                .child(SectionHeader::new("文件").actions([action("sort"), action("filter")]))
                .child(KpiStrip::new(vec![
                    Kpi::new("cpu", "处理器", "23%").sparkline(Sparkline::new(
                        "cpu-trend",
                        vec![1., 2., 3.],
                        colour,
                    )),
                    Kpi::new("ram", "内存", "5 GB"),
                ]))
                .child(KpiStrip::new(Vec::new()))
        }
    }

    #[gpui_kit::test]
    async fn the_actions_stand_at_the_right_and_the_figures_draw(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(800.), px(600.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Page),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            // At the right of the 600px header, its 80px.
            assert_eq!(window.find("see-all").bounds().left(), px(520.));
            // A group in order, the last at the right, a small gap apart.
            let (sort, filter) = (window.find("sort").bounds(), window.find("filter").bounds());
            assert_eq!(filter.left(), px(520.));
            let gap = filter.left() - sort.right();
            assert!(gap > px(4.) && gap < px(8.), "{gap:?}");
        })
        .expect("window is open");
    }
}
