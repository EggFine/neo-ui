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

#[allow(deprecated)]
use super::metrics::{Sparkline, SparklineProps};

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
    /// The header itself, as a [`Div`]: what the deprecated
    /// [`render_open_section_header`] returned.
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
    /// The strip itself, as a [`Div`]: what the deprecated
    /// [`render_kpi_strip`] returned.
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

// The 0.1 names, kept for one release: `neo_ui::neo_chrome` re-exports them.

/// Renders an open-editorial section header.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::chrome::SectionHeader::new(title).subtitle(..).action(..)`"
)]
pub fn render_open_section_header(
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    right_actions: Vec<AnyElement>,
    cx: &App,
) -> Div {
    SectionHeader {
        subtitle,
        actions: right_actions,
        ..SectionHeader::new(title)
    }
    .into_header(cx)
}

/// One summary metric cell inside [`render_kpi_strip`].
#[deprecated(
    since = "0.2.0",
    note = "use `neo_ui::chrome::Kpi::new(id, label, value)`, in a `KpiStrip`"
)]
#[allow(deprecated)]
#[derive(Clone, Debug, PartialEq)]
pub struct NeoKpiItem {
    pub id: SharedString,
    pub label: SharedString,
    pub value: SharedString,
    pub subtext: Option<SharedString>,
    pub accent: Option<Hsla>,
    pub sparkline: Option<SparklineProps>,
}

#[allow(deprecated)]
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

#[allow(deprecated)]
impl From<NeoKpiItem> for Kpi {
    fn from(item: NeoKpiItem) -> Self {
        let sparkline = item.sparkline.map(|spark| {
            Sparkline::from_props(
                ElementId::Name(format!("neo-kpi-spark-{}", item.id).into()),
                spark,
            )
        });
        Self {
            id: item.id,
            label: item.label,
            value: item.value,
            subtext: item.subtext,
            accent: item.accent,
            sparkline,
        }
    }
}

/// Renders a summary strip of the items.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::chrome::KpiStrip::new(items)`, of `Kpi`s"
)]
#[allow(deprecated)]
pub fn render_kpi_strip(items: Vec<NeoKpiItem>, cx: &App) -> Div {
    KpiStrip::new(items.into_iter().map(Kpi::from).collect()).into_strip(cx)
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
    }

    #[::core::prelude::v1::test]
    #[allow(deprecated)]
    fn a_0_1_kpi_item_becomes_a_kpi_with_its_sparkline_called_as_it_was() {
        let blank = NeoKpiItem::new("cpu", "CPU", "12%").subtext("   ");
        assert!(blank.subtext.is_none());

        let colour = hsla(0.5, 0.8, 0.5, 1.0);
        let old = NeoKpiItem::new("ram", "RAM", "4.2 GB")
            .subtext("of 16 GB")
            .accent(colour)
            .sparkline(SparklineProps::new(vec![10.0, 20.0, 15.0], colour));
        let kpi = Kpi::from(old);
        assert_eq!(kpi.label.as_ref(), "RAM");
        assert_eq!(kpi.value.as_ref(), "4.2 GB");
        assert_eq!(kpi.subtext.as_deref(), Some("of 16 GB"));
        assert_eq!(kpi.accent, Some(colour));
        assert_eq!(
            kpi.sparkline,
            Some(Sparkline::new(
                "neo-kpi-spark-ram",
                vec![10.0, 20.0, 15.0],
                colour
            ))
        );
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

    /// A section header over a strip of two figures, as elements and, under
    /// them, as the 0.1 functions draw them.
    struct Page;

    impl Render for Page {
        #[allow(deprecated)]
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            use super::{NeoKpiItem, render_kpi_strip, render_open_section_header};

            let colour = hsla(0.5, 0.8, 0.5, 1.0);
            let action = |id: &'static str| div().id(id).test_support().w(px(80.)).h(px(24.));
            div()
                .w(px(600.))
                .flex()
                .flex_col()
                .child(SectionHeader::new("最近").action(action("see-all")))
                .child(KpiStrip::new(vec![
                    Kpi::new("cpu", "处理器", "23%").sparkline(Sparkline::new(
                        "cpu-trend",
                        vec![1., 2., 3.],
                        colour,
                    )),
                    Kpi::new("ram", "内存", "5 GB"),
                ]))
                .child(KpiStrip::new(Vec::new()))
                .child(render_open_section_header(
                    "最近",
                    None,
                    vec![action("old-see-all").into_any_element()],
                    cx,
                ))
                .child(render_kpi_strip(
                    vec![NeoKpiItem::new("cpu", "处理器", "23%")],
                    cx,
                ))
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
            assert_eq!(window.find("old-see-all").bounds().left(), px(520.));
        })
        .expect("window is open");
    }
}
