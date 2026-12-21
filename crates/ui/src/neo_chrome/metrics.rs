// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Live telemetry graphics ([`render_sparkline`]) and flat open-editorial task
//! rows ([`render_neo_task_row`]) matching NCL's `crates/tasks` visual craft.

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, TypeScale as _, radius_lg, radius_md};

use crate::{Progress, Tag, separator};

/// Configuration for [`render_sparkline`]: smooth GPU-rendered polygon area
/// fill + anti-aliased polyline stroke suitable for download speed, 60-second
/// CPU/RAM telemetry, and KPI mini trends.
#[derive(Clone, Debug, PartialEq)]
pub struct SparklineProps {
    pub samples: Vec<f32>,
    pub max_value: Option<f32>,
    pub color: Hsla,
    pub height: Pixels,
    pub fill_alpha: f32,
}

impl SparklineProps {
    pub fn new(samples: Vec<f32>, color: Hsla) -> Self {
        Self {
            samples,
            max_value: None,
            color,
            height: px(24.0),
            fill_alpha: 0.18,
        }
    }

    pub fn max_value(mut self, max_value: Option<f32>) -> Self {
        self.max_value = max_value;
        self
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    pub fn fill_alpha(mut self, alpha: f32) -> Self {
        self.fill_alpha = alpha;
        self
    }
}

/// Normalizes arbitrary `samples` into `[0.0, 1.0]` safely with zero `NaN`,
/// zero `Inf`, and zero division-by-zero:
/// - Empty `samples` yields an empty `Vec`.
/// - Non-finite (`NaN`, `±Inf`) or negative values clamp to `0.0`.
/// - Explicit finite positive `max_value` defines the vertical ceiling;
///   otherwise the peak sanitized sample is used.
/// - All-zero input yields `0.0` for every slot.
pub fn normalize_sparkline_samples(samples: &[f32], max_value: Option<f32>) -> Vec<f32> {
    if samples.is_empty() {
        return Vec::new();
    }

    let sanitized: Vec<f32> = samples
        .iter()
        .map(|&v| if v.is_finite() && v > 0.0 { v } else { 0.0 })
        .collect();

    let ceiling = match max_value {
        Some(m) if m.is_finite() && m > 0.0 => m,
        _ => sanitized.iter().copied().fold(0.0_f32, f32::max),
    };

    if !ceiling.is_finite() || ceiling <= 0.0 {
        return vec![0.0; sanitized.len()];
    }

    sanitized
        .into_iter()
        .map(|v| (v / ceiling).clamp(0.0, 1.0))
        .collect()
}

/// Projects normalized `[0.0, 1.0]` sparkline values into canvas pixel
/// coordinates inside `bounds` with vertical stroke padding `stroke_pad_px`.
///
/// A single normalized sample expands into a two-point horizontal baseline
/// spanning the full width so 1-sample series remain clearly visible.
pub fn sparkline_points(
    normalized: &[f32],
    bounds: Bounds<Pixels>,
    stroke_pad_px: f32,
) -> Vec<Point<Pixels>> {
    let w = f32::from(bounds.size.width);
    let h = f32::from(bounds.size.height);
    if normalized.is_empty() || !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 {
        return Vec::new();
    }

    let left = f32::from(bounds.origin.x);
    let top = f32::from(bounds.origin.y);
    let pad = if stroke_pad_px.is_finite() && stroke_pad_px > 0.0 {
        stroke_pad_px.min(h * 0.25)
    } else {
        0.0
    };
    let usable_h = (h - pad * 2.0).max(0.0);
    let bottom = top + h - pad;

    if normalized.len() == 1 {
        let v = normalized[0].clamp(0.0, 1.0);
        let y = bottom - v * usable_h;
        return vec![point(px(left), px(y)), point(px(left + w), px(y))];
    }

    let denom = (normalized.len() - 1) as f32;
    normalized
        .iter()
        .enumerate()
        .map(|(idx, &raw)| {
            let frac = idx as f32 / denom;
            let v = if raw.is_finite() {
                raw.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let x = left + frac * w;
            let y = bottom - v * usable_h;
            point(px(x), px(y))
        })
        .collect()
}

/// Renders a smooth GPU-accelerated sparkline via `gpui::canvas` and
/// [`PathBuilder`] (translucent polygon area fill + crisp anti-aliased
/// `1.5px` polyline stroke).
pub fn render_sparkline(id: impl Into<ElementId>, props: SparklineProps) -> AnyElement {
    let normalized = normalize_sparkline_samples(&props.samples, props.max_value);
    let color = props.color;
    let fill_alpha = if props.fill_alpha.is_finite() {
        props.fill_alpha.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let height = if f32::from(props.height).is_finite() && props.height > px(0.0) {
        props.height
    } else {
        px(20.0)
    };

    div()
        .id(id)
        .w_full()
        .h(height)
        .flex_shrink_0()
        .overflow_hidden()
        .child(
            canvas(
                |bounds, _, _| bounds,
                move |_, bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
                    let pts = sparkline_points(&normalized, bounds, 1.5);
                    if pts.len() < 2 {
                        return;
                    }
                    let bottom_y = bounds.origin.y + bounds.size.height;

                    if fill_alpha > 0.001
                        && let (Some(&first), Some(&last)) = (pts.first(), pts.last())
                    {
                        let mut fill = PathBuilder::fill();
                        fill.move_to(point(first.x, bottom_y));
                        for &pt in &pts {
                            fill.line_to(pt);
                        }
                        fill.line_to(point(last.x, bottom_y));
                        fill.close();
                        if let Ok(path) = fill.build() {
                            window.paint_path(path, color.opacity(fill_alpha));
                        }
                    }

                    if let Some((&first, rest)) = pts.split_first() {
                        let mut stroke = PathBuilder::stroke(px(1.5));
                        stroke.move_to(first);
                        for &pt in rest {
                            stroke.line_to(pt);
                        }
                        if let Ok(path) = stroke.build() {
                            window.paint_path(path, color);
                        }
                    }
                },
            )
            .size_full(),
        )
        .into_any_element()
}

/// Visual status for [`NeoTaskRowProps`], mirroring NCL's task statuses
/// without coupling `neo-ui` to any domain crate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NeoTaskStatus {
    Pending,
    #[default]
    Running,
    Completed,
    Paused,
    Failed,
    Cancelled,
}

impl NeoTaskStatus {
    pub const fn is_active(self) -> bool {
        matches!(self, Self::Pending | Self::Running)
    }
}

/// Renders the canonical task status indicator icon/spinner for `status`.
pub fn render_neo_task_status_icon(status: NeoTaskStatus, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let (muted, primary, danger) = (theme.muted_foreground, theme.primary, theme.danger);
    match status {
        NeoTaskStatus::Running => Spinner::new().small().color(primary).into_any_element(),
        NeoTaskStatus::Pending => Icon::new(Lucide::Clock)
            .small()
            .text_color(muted)
            .into_any_element(),
        NeoTaskStatus::Completed => Icon::new(Lucide::CircleCheck)
            .small()
            .text_color(primary)
            .into_any_element(),
        NeoTaskStatus::Failed => Icon::new(Lucide::CircleX)
            .small()
            .text_color(danger)
            .into_any_element(),
        NeoTaskStatus::Paused => Icon::new(Lucide::CirclePause)
            .small()
            .text_color(primary)
            .into_any_element(),
        NeoTaskStatus::Cancelled => Icon::new(Lucide::CircleSlash)
            .small()
            .text_color(muted)
            .into_any_element(),
    }
}

/// Builds a [`Progress`] bar styled consistently for `status` and `progress`.
pub fn build_neo_task_progress(
    id: impl Into<ElementId>,
    status: NeoTaskStatus,
    progress: Option<f32>,
) -> Progress {
    let sanitized_pct = progress
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 100.0));
    let mut bar = Progress::new(id);
    bar = match status {
        NeoTaskStatus::Failed => bar.danger(),
        NeoTaskStatus::Cancelled => bar.muted(),
        _ => bar,
    };
    match sanitized_pct {
        Some(pct) => bar.value(pct),
        None if status.is_active() => bar.loading(true),
        None if status == NeoTaskStatus::Completed => bar.value(100.0),
        None => bar.value(0.0),
    }
}

/// Properties for a flat open-editorial (or boxed card) task row rendered by
/// [`render_neo_task_row`].
pub struct NeoTaskRowProps {
    pub id: SharedString,
    pub status: NeoTaskStatus,
    pub title: SharedString,
    pub title_tooltip: Option<SharedString>,
    pub subtitle: Option<SharedString>,
    pub subtitle_tooltip: Option<SharedString>,
    pub extra_subtitles: Vec<SharedString>,
    pub status_badge: Option<SharedString>,
    pub extra_badges: Vec<AnyElement>,
    /// Percentage in `0.0..=100.0`, or `None` for an indeterminate active bar.
    pub progress: Option<f32>,
    pub bytes_text: Option<SharedString>,
    pub items_text: Option<SharedString>,
    pub speed_text: Option<SharedString>,
    pub eta_text: Option<SharedString>,
    pub sparkline: Option<SparklineProps>,
    pub sparkline_tooltip: Option<SharedString>,
    pub error_text: Option<SharedString>,
    pub error_action: Option<AnyElement>,
    pub actions: Vec<AnyElement>,
    pub extra_footer: Vec<AnyElement>,
    pub show_separator: bool,
    pub boxed: bool,
}

impl NeoTaskRowProps {
    pub fn new(
        id: impl Into<SharedString>,
        status: NeoTaskStatus,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            status,
            title: title.into(),
            title_tooltip: None,
            subtitle: None,
            subtitle_tooltip: None,
            extra_subtitles: Vec::new(),
            status_badge: None,
            extra_badges: Vec::new(),
            progress: None,
            bytes_text: None,
            items_text: None,
            speed_text: None,
            eta_text: None,
            sparkline: None,
            sparkline_tooltip: None,
            error_text: None,
            error_action: None,
            actions: Vec::new(),
            extra_footer: Vec::new(),
            show_separator: true,
            boxed: false,
        }
    }

    pub fn title_tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        let value: SharedString = tip.into();
        if !value.trim().is_empty() {
            self.title_tooltip = Some(value);
        }
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        let value: SharedString = subtitle.into();
        if !value.trim().is_empty() {
            self.subtitle = Some(value);
        }
        self
    }

    pub fn subtitle_tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        let value: SharedString = tip.into();
        if !value.trim().is_empty() {
            self.subtitle_tooltip = Some(value);
        }
        self
    }

    pub fn extra_subtitle(mut self, note: impl Into<SharedString>) -> Self {
        let value: SharedString = note.into();
        if !value.trim().is_empty() {
            self.extra_subtitles.push(value);
        }
        self
    }

    pub fn status_badge(mut self, badge: impl Into<SharedString>) -> Self {
        let value: SharedString = badge.into();
        if !value.trim().is_empty() {
            self.status_badge = Some(value);
        }
        self
    }

    pub fn extra_badge(mut self, badge: impl IntoElement) -> Self {
        self.extra_badges.push(badge.into_any_element());
        self
    }

    pub fn progress(mut self, percent: Option<f32>) -> Self {
        self.progress = percent;
        self
    }

    pub fn bytes_text(mut self, text: impl Into<SharedString>) -> Self {
        self.bytes_text = Some(text.into());
        self
    }

    pub fn items_text(mut self, text: impl Into<SharedString>) -> Self {
        self.items_text = Some(text.into());
        self
    }

    pub fn speed_text(mut self, text: impl Into<SharedString>) -> Self {
        self.speed_text = Some(text.into());
        self
    }

    pub fn eta_text(mut self, text: impl Into<SharedString>) -> Self {
        self.eta_text = Some(text.into());
        self
    }

    pub fn sparkline(mut self, sparkline: SparklineProps) -> Self {
        self.sparkline = Some(sparkline);
        self
    }

    pub fn sparkline_tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        let value: SharedString = tip.into();
        if !value.trim().is_empty() {
            self.sparkline_tooltip = Some(value);
        }
        self
    }

    pub fn error_text(mut self, error: impl Into<SharedString>) -> Self {
        let value: SharedString = error.into();
        if !value.trim().is_empty() {
            self.error_text = Some(value);
        }
        self
    }

    pub fn error_action(mut self, action: impl IntoElement) -> Self {
        self.error_action = Some(action.into_any_element());
        self
    }

    pub fn actions(mut self, actions: Vec<AnyElement>) -> Self {
        self.actions = actions;
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    pub fn extra_footer(mut self, element: impl IntoElement) -> Self {
        self.extra_footer.push(element.into_any_element());
        self
    }

    pub fn show_separator(mut self, show: bool) -> Self {
        self.show_separator = show;
        self
    }

    /// Renders the task row inside a rounded tinted card surface (NCL TaskCenter
    /// style) instead of an open separator-divided row.
    pub fn boxed(mut self, boxed: bool) -> Self {
        self.boxed = boxed;
        self
    }
}

/// Renders a clean flat open-editorial (or boxed card) task row separated by
/// [`separator`]: status icon, title, optional badges & subtitle/target,
/// [`Progress`] bar, percentage + bytes + items + speed + optional mini
/// [`render_sparkline`], optional inline error banner, right-aligned action
/// buttons, and optional footer sections.
pub fn render_neo_task_row(props: NeoTaskRowProps, cx: &App) -> Div {
    let theme = cx.theme();
    let (fg, muted, danger, border, muted_bg) = (
        theme.foreground,
        theme.muted_foreground,
        theme.danger,
        theme.border,
        theme.muted,
    );

    let status_icon = render_neo_task_status_icon(props.status, cx);

    let status_tag = props.status_badge.map(|label| {
        let tag = match props.status {
            NeoTaskStatus::Failed => Tag::danger(),
            NeoTaskStatus::Running => Tag::primary(),
            NeoTaskStatus::Pending
            | NeoTaskStatus::Completed
            | NeoTaskStatus::Paused
            | NeoTaskStatus::Cancelled => Tag::secondary(),
        };
        tag.small().child(label)
    });

    let sanitized_pct = props
        .progress
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 100.0));

    let progress_bar = build_neo_task_progress(
        ElementId::Name(format!("neo-task-bar-{}", props.id).into()),
        props.status,
        sanitized_pct,
    )
    // The bar says how far; the task's title says what of.
    .accessibility_label(props.title.clone());

    let mut left_metrics: Vec<SharedString> = Vec::new();
    if let Some(pct) = sanitized_pct {
        left_metrics.push(SharedString::from(format!("{}%", pct.round() as u8)));
    }
    if let Some(bytes) = props.bytes_text.filter(|s| !s.trim().is_empty()) {
        left_metrics.push(bytes);
    }
    if let Some(items) = props.items_text.filter(|s| !s.trim().is_empty()) {
        left_metrics.push(items);
    }

    let mut right_metrics: Vec<AnyElement> = Vec::new();
    if let Some(spark) = props.sparkline {
        let spark_id = ElementId::Name(format!("neo-task-spark-{}", props.id).into());
        let spark_wrap = div()
            .id(ElementId::Name(
                format!("neo-task-spark-wrap-{}", props.id).into(),
            ))
            .w(px(72.0))
            .flex_shrink_0()
            .child(render_sparkline(spark_id, spark));
        let spark_el = match props.sparkline_tooltip {
            // A picture of the rate, named by what its tooltip says of it.
            Some(tip) => spark_wrap
                .role(Role::Image)
                .aria_label(tip.clone())
                .test_support()
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                .into_any_element(),
            None => spark_wrap.into_any_element(),
        };
        right_metrics.push(spark_el);
    }
    if let Some(speed) = props.speed_text.filter(|s| !s.trim().is_empty()) {
        right_metrics.push(
            div()
                .font_medium()
                .text_color(fg.opacity(0.85))
                .child(speed)
                .into_any_element(),
        );
    }
    if let Some(eta) = props.eta_text.filter(|s| !s.trim().is_empty()) {
        right_metrics.push(div().child(eta).into_any_element());
    }

    let numbers_row = (!left_metrics.is_empty() || !right_metrics.is_empty()).then(|| {
        h_flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_x_3()
            .gap_y_1()
            .text_caption()
            .text_color(muted)
            .child(h_flex().items_center().gap_x_3().children(left_metrics))
            .when(!right_metrics.is_empty(), |row| {
                row.child(h_flex().items_center().gap_x_2().children(right_metrics))
            })
    });

    let error_action = props.error_action;
    let error_banner = props.error_text.map(|err| {
        h_flex()
            .items_start()
            .gap_2()
            .px(rems(0.625))
            .py(rems(0.375))
            .rounded(radius_md(cx))
            .border_1()
            .border_color(danger.opacity(0.25))
            .bg(danger.opacity(0.10))
            .text_caption()
            .text_color(danger)
            .child(div().flex_1().min_w_0().child(err))
            .children(error_action)
    });

    let title_el = {
        let base = div()
            .id(ElementId::Name(format!("neo-task-title-{}", props.id).into()))
            .min_w_0()
            .text_size(BODY)
            .font_medium()
            .text_color(fg)
            .truncate()
            .child(props.title);
        match props.title_tooltip {
            Some(tip) => base
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                .into_any_element(),
            None => base.into_any_element(),
        }
    };

    let subtitle_tip = props.subtitle_tooltip;
    let subtitle_el = props.subtitle.map(|sub| {
        let base = div()
            .id(ElementId::Name(
                format!("neo-task-subtitle-{}", props.id).into(),
            ))
            .pl_6()
            .min_w_0()
            .text_caption()
            .text_color(muted)
            .truncate()
            .child(sub);
        match subtitle_tip {
            Some(tip) => base
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                .into_any_element(),
            None => base.into_any_element(),
        }
    });

    let has_actions = !props.actions.is_empty();
    let inner = v_flex()
        .w_full()
        .gap_2()
        .map(|col| {
            if props.boxed {
                col.p_3()
                    .rounded(radius_lg(cx))
                    .border_1()
                    .border_color(if props.status == NeoTaskStatus::Failed {
                        danger.opacity(0.35)
                    } else {
                        border
                    })
                    .bg(muted_bg.opacity(0.3))
            } else {
                col.py_3()
            }
        })
        .child(
            h_flex()
                .items_start()
                .gap_2()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(
                            h_flex()
                                .min_w_0()
                                .items_center()
                                .gap_2()
                                .child(div().flex_shrink_0().child(status_icon))
                                .child(title_el)
                                .children(status_tag)
                                .children(props.extra_badges),
                        )
                        .children(subtitle_el)
                        .children(props.extra_subtitles.into_iter().map(|note| {
                            div().pl_6().text_caption().text_color(muted).child(note)
                        })),
                )
                .when(has_actions, |row| {
                    row.child(
                        h_flex()
                            .flex_shrink_0()
                            .items_center()
                            .gap(rems(0.125))
                            .children(props.actions),
                    )
                }),
        )
        .child(progress_bar)
        .children(numbers_row)
        .children(error_banner)
        .children(props.extra_footer);

    if props.boxed {
        inner
    } else {
        v_flex()
            .w_full()
            .child(inner)
            .when(props.show_separator, |col| col.child(separator(cx)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn sparkline_normalization_handles_empty_single_flat_nan_inf_and_max_scaling() {
        // Empty series.
        assert!(normalize_sparkline_samples(&[], None).is_empty());
        assert!(normalize_sparkline_samples(&[], Some(100.0)).is_empty());

        // Single point without max -> peaks at 1.0.
        assert_eq!(normalize_sparkline_samples(&[42.0], None), vec![1.0]);
        // Single point with explicit max -> scaled linearly.
        assert_eq!(normalize_sparkline_samples(&[25.0], Some(100.0)), vec![0.25]);

        // Flat positive line without max -> constant 1.0.
        assert_eq!(
            normalize_sparkline_samples(&[10.0, 10.0, 10.0], None),
            vec![1.0, 1.0, 1.0]
        );
        // Flat all-zero line -> constant 0.0 (no division by zero or NaN).
        let zeros = normalize_sparkline_samples(&[0.0, 0.0, 0.0], None);
        assert_eq!(zeros, vec![0.0, 0.0, 0.0]);
        assert!(zeros.iter().all(|v| v.is_finite()));

        // NaN, +inf, -inf, and negative values clamp cleanly to 0.0.
        let mixed = normalize_sparkline_samples(
            &[f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -5.0, 50.0, 100.0],
            None,
        );
        assert_eq!(mixed, vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0]);
        assert!(mixed.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));

        // Non-finite or non-positive max_value falls back to peak sample.
        assert_eq!(
            normalize_sparkline_samples(&[20.0, 80.0], Some(f32::NAN)),
            vec![0.25, 1.0]
        );
        assert_eq!(
            normalize_sparkline_samples(&[20.0, 80.0], Some(0.0)),
            vec![0.25, 1.0]
        );
        // Values exceeding explicit max_value clamp at 1.0.
        assert_eq!(
            normalize_sparkline_samples(&[50.0, 150.0], Some(100.0)),
            vec![0.5, 1.0]
        );
    }

    #[::core::prelude::v1::test]
    fn sparkline_points_projects_empty_single_and_multi_samples_cleanly() {
        let bounds = Bounds::new(point(px(10.0), px(20.0)), size(px(100.0), px(40.0)));

        assert!(sparkline_points(&[], bounds, 1.5).is_empty());

        // Zero-area bounds produce no geometry.
        let empty_bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(0.0), px(40.0)));
        assert!(sparkline_points(&[0.5, 1.0], empty_bounds, 1.5).is_empty());

        // Single normalized point expands into a full-width horizontal segment.
        let single = sparkline_points(&[0.5], bounds, 2.0);
        assert_eq!(single.len(), 2);
        assert_eq!(single[0].x, px(10.0));
        assert_eq!(single[1].x, px(110.0));
        assert_eq!(single[0].y, single[1].y);

        // Multi-point series spans left-to-right with bottom=0.0 and top=1.0.
        let multi = sparkline_points(&[0.0, 0.5, 1.0], bounds, 2.0);
        assert_eq!(multi.len(), 3);
        assert_eq!(multi[0], point(px(10.0), px(58.0)));
        assert_eq!(multi[1], point(px(60.0), px(40.0)));
        assert_eq!(multi[2], point(px(110.0), px(22.0)));
    }
}

// Kept apart from `tests`: its glob import brings in GPUI's `test` attribute,
// so the `#[test]` that `#[gpui_kit::test]` expands to would expand again.
#[cfg(test)]
mod names {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, ParentElement, Render, Role, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, hsla, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{NeoTaskRowProps, NeoTaskStatus, SparklineProps, render_neo_task_row};

    struct Rows;

    impl Render for Rows {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let row = NeoTaskRowProps::new("pack", NeoTaskStatus::Running, "下载安装包")
                .progress(Some(41.))
                .sparkline(SparklineProps::new(
                    vec![1., 3., 2., 4.],
                    hsla(0.5, 0.6, 0.5, 1.),
                ))
                .sparkline_tooltip("近一分钟的下载速度");
            div().w(px(480.)).child(render_neo_task_row(row, cx))
        }
    }

    #[gpui_kit::test]
    async fn a_task_bar_is_named_by_its_task(cx: &mut TestAppContext) {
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
                            size(px(640.), px(240.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Rows),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let bar = window.find("neo-task-bar-pack");
            assert_eq!(bar.label(), Some("下载安装包"));
            assert_eq!(bar.numeric_value(), Some(41.));
            let spark = window.find("neo-task-spark-wrap-pack");
            assert_eq!(spark.role(), Some(Role::Image));
            assert_eq!(spark.label(), Some("近一分钟的下载速度"));
        })
        .expect("window is open");
    }
}
