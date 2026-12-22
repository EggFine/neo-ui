// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Atmospheric hero banners ([`HeroBanner`], NCL `OverviewHero` aesthetic)
//! and spatial entity headers ([`EntityHeader`], NCL `InstanceHeader`
//! aesthetic) for Clusters, Nodes, and Instances.

use std::sync::Arc;

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, TypeScale as _, card, mix, radius_md, radius_sm, radius_xl};

use super::Press;
use crate::focus::{Ring, focus_ring};
use crate::{Tag, Tooltip, keyboard_focus};

/// Extracts crisp 1-2 character uppercase monogram initials from a cluster,
/// node, or instance name (handling ASCII, CJK, and whitespace safely without
/// ever panicking on UTF-8 boundaries). Words are runs of letters and digits,
/// so punctuation around them (`"-abc"`, `"(beta) x"`) is never an initial.
pub fn monogram_initials(name: &str) -> SharedString {
    let words: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|segment| !segment.is_empty())
        .collect();
    let mut out = String::new();
    match words.as_slice() {
        [] => {}
        [word] => {
            let mut chars = word.chars();
            if let Some(first) = chars.next() {
                out.extend(first.to_uppercase());
                // Keep a single glyph for CJK/non-ASCII ideographs so the tile stays balanced.
                if first.is_ascii()
                    && let Some(second) = chars.next()
                    && second.is_ascii_alphanumeric()
                {
                    out.extend(second.to_uppercase());
                }
            }
        }
        [first, second, ..] => {
            for word in [first, second] {
                if let Some(initial) = word.chars().next() {
                    out.extend(initial.to_uppercase());
                }
            }
        }
    }
    if out.is_empty() {
        SharedString::new_static("N")
    } else {
        SharedString::from(out)
    }
}

/// Atmospheric overview hero banner matching NCL's `OverviewHero` aesthetic:
/// `radius_xl`, soft multi-stop diagonal tint derived from `theme.primary` and
/// `theme.sidebar`, generous breathing padding, bold headline, crisp subtitle,
/// ONE primary CTA, optional secondary CTA, and an optional right-side
/// quick-stat or quick-switch slot — zero harsh boxy borders.
#[derive(IntoElement)]
pub struct HeroBanner {
    eyebrow: Option<SharedString>,
    headline: SharedString,
    subtitle: Option<SharedString>,
    accent_override: Option<Hsla>,
    primary_cta: Option<AnyElement>,
    secondary_cta: Option<AnyElement>,
    right_slot: Option<AnyElement>,
    style: StyleRefinement,
}

impl HeroBanner {
    /// A banner whose headline is `headline`.
    pub fn new(headline: impl Into<SharedString>) -> Self {
        Self {
            eyebrow: None,
            headline: headline.into(),
            subtitle: None,
            accent_override: None,
            primary_cta: None,
            secondary_cta: None,
            right_slot: None,
            style: StyleRefinement::default(),
        }
    }

    /// The small accent line over the headline.
    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    /// The line under the headline.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn accent(mut self, color: Hsla) -> Self {
        self.accent_override = Some(color);
        self
    }

    pub fn primary_cta(mut self, cta: impl IntoElement) -> Self {
        self.primary_cta = Some(cta.into_any_element());
        self
    }

    pub fn secondary_cta(mut self, cta: impl IntoElement) -> Self {
        self.secondary_cta = Some(cta.into_any_element());
        self
    }

    pub fn right_slot(mut self, slot: impl IntoElement) -> Self {
        self.right_slot = Some(slot.into_any_element());
        self
    }
}

impl Styled for HeroBanner {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for HeroBanner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_banner(cx)
    }
}

impl HeroBanner {
    /// The banner itself, with multi-stop luminous ambient washes derived from
    /// `theme.primary` and `theme.sidebar`, as a [`Div`]: what the deprecated
    /// [`render_neo_hero_banner`] returned.
    fn into_banner(self, cx: &App) -> Div {
        let banner = self;
        let theme = cx.theme();
        let dark = theme.is_dark();
        let accent = banner.accent_override.unwrap_or(theme.primary);
        let sidebar = theme.sidebar;
        let fg = theme.foreground;
        let muted = theme.muted_foreground;

        let base_surface = mix(accent, if dark { 0.08 } else { 0.06 }, sidebar);
        let primary_wash_a = accent.opacity(if dark { 0.22 } else { 0.16 });
        let secondary_wash_a =
            mix(accent, 0.55, theme.accent).opacity(if dark { 0.14 } else { 0.11 });
        let calm_floor = sidebar.opacity(if dark { 0.36 } else { 0.24 });
        let clear = gpui_kit::transparent_black();

        let has_actions = banner.primary_cta.is_some() || banner.secondary_cta.is_some();

        let mut root = div()
        .relative()
        .w_full()
        .flex_shrink_0()
        .overflow_hidden()
        .rounded(radius_xl(cx))
        .bg(base_surface)
        // Soft primary diagonal ambient wash.
        .child(
            div().absolute().inset_0().bg(linear_gradient(
                135.,
                linear_color_stop(primary_wash_a, 0.0),
                linear_color_stop(clear, 0.78),
            )),
        )
        // Secondary upper-right luminous radial-like highlight.
        .child(
            div().absolute().inset_0().bg(linear_gradient(
                225.,
                linear_color_stop(secondary_wash_a, 0.0),
                linear_color_stop(clear, 0.62),
            )),
        )
        // Subtle lower-left grounding wash so typography always holds contrast.
        .child(
            div().absolute().inset_0().bg(linear_gradient(
                25.,
                linear_color_stop(calm_floor, 0.0),
                linear_color_stop(clear, 0.55),
            )),
        )
        .child(
            h_flex()
                .relative()
                .w_full()
                .px(rems(1.75))
                .py(rems(1.5))
                .items_end()
                .justify_between()
                .flex_wrap()
                .gap_x_6()
                .gap_y_4()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(rems(16.0))
                        .gap_1p5()
                        .when_some(banner.eyebrow, |col, eyebrow| {
                            col.child(
                                div()
                                    .text_caption()
                                    .font_medium()
                                    .text_color(accent)
                                    .truncate()
                                    .child(eyebrow),
                            )
                        })
                        .child(
                            div()
                                .text_size(rems(1.6875))
                                .line_height(relative(1.35))
                                .font_semibold()
                                .text_color(fg)
                                .truncate()
                                .child(banner.headline),
                        )
                        .when_some(banner.subtitle, |col, subtitle| {
                            col.child(
                                div()
                                    .text_size(BODY)
                                    .line_height(relative(1.5))
                                    .text_color(muted)
                                    .child(subtitle),
                            )
                        })
                        .when(has_actions, |col| {
                            col.child(
                                h_flex()
                                    .mt_2()
                                    .items_center()
                                    .flex_wrap()
                                    .gap_2p5()
                                    .children(banner.primary_cta)
                                    .children(banner.secondary_cta),
                            )
                        }),
                )
                .when_some(banner.right_slot, |row, slot| {
                    row.child(div().flex_shrink_0().child(slot))
                }),
        );

        root.style().refine(&banner.style);
        root
    }
}

/// One segment of [`EntityHeader`]'s breadcrumb trail: where the page
/// stands, or, given [`Self::on_click`], a button that leads back there.
pub struct Breadcrumb {
    label: SharedString,
    on_click: Option<Press>,
}

impl Breadcrumb {
    /// A segment that says `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            on_click: None,
        }
    }

    /// Makes it a button that `Tab` reaches, calling `on_click` when pressed.
    pub fn on_click(mut self, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(std::rc::Rc::new(on_click));
        self
    }

    /// A segment that only says `label`.
    #[deprecated(since = "0.2.0", note = "use `Breadcrumb::new(label)`")]
    pub fn label_only(label: impl Into<SharedString>) -> Self {
        Self::new(label)
    }

    /// A segment that leads back, calling `on_click`.
    #[deprecated(
        since = "0.2.0",
        note = "use `Breadcrumb::new(label).on_click(on_click)`"
    )]
    pub fn clickable(
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::new(label).on_click(on_click)
    }
}

/// A crumb that leads back: a button, named by its label, that `Tab`
/// reaches and `Enter` or `Space` presses.
#[derive(IntoElement)]
struct Crumb {
    id: ElementId,
    label: SharedString,
    /// Its text colour under the pointer.
    hover: Hsla,
    on_click: Press,
}

impl RenderOnce for Crumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focus, ringed) = keyboard_focus(&self.id, window, cx);
        let (hover, on_click) = (self.hover, self.on_click);
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .test_support()
            .track_focus(&focus.tab_stop(true))
            .min_w_0()
            .rounded(radius_sm(cx))
            .cursor_pointer()
            .hover(move |s| s.text_color(hover))
            .on_click(move |_, window, cx| on_click(window, cx))
            // The text truncates inside, so that the ring round the crumb is
            // not cut off with it.
            .child(div().truncate().child(self.label))
            .when(ringed, |this| focus_ring(this, Ring::Outside, window, cx))
    }
}

/// Icon source rendered in [`EntityHeader`]'s `56x56` (`52x52` compact)
/// rounded squircle tile.
pub enum EntityIcon {
    /// Custom decoded raster artwork such as a 64x64 `server-icon.png`.
    Image(Arc<RenderImage>),
    /// Procedural core-colored monogram tile (1-2 crisp uppercase initials).
    Monogram { text: SharedString, color: Hsla },
    /// Core-colored Lucide icon inside a soft tinted tile.
    Icon { icon: Lucide, color: Hsla },
    /// Arbitrary caller-provided icon element (e.g. NCL's `InstanceIcon`).
    Custom(AnyElement),
}

impl EntityIcon {
    pub fn image(image: Arc<RenderImage>) -> Self {
        Self::Image(image)
    }

    pub fn monogram(name: &str, color: Hsla) -> Self {
        Self::Monogram {
            text: monogram_initials(name),
            color,
        }
    }

    pub fn icon(icon: Lucide, color: Hsla) -> Self {
        Self::Icon { icon, color }
    }

    pub fn custom(element: impl IntoElement) -> Self {
        Self::Custom(element.into_any_element())
    }

    fn accent_color(&self) -> Option<Hsla> {
        match self {
            Self::Monogram { color, .. } | Self::Icon { color, .. } => Some(*color),
            Self::Image(_) | Self::Custom(_) => None,
        }
    }
}

/// Status dot shown beside [`EntityHeader`]'s title.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusIndicator {
    color: Hsla,
    tooltip: Option<SharedString>,
}

impl StatusIndicator {
    /// A dot of `color`.
    pub fn new(color: Hsla) -> Self {
        Self {
            color,
            tooltip: None,
        }
    }

    /// What the dot means, in its tooltip and to a screen reader.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
}

/// The status dot, with what its tooltip says as its name: the colour alone
/// says nothing to a reader. A dot without a tooltip is left unsaid.
fn status_with_name(dot: Stateful<Div>, tooltip: Option<SharedString>) -> AnyElement {
    match tooltip {
        Some(tip) => dot
            .role(Role::Image)
            .aria_label(tip.clone())
            .test_support()
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .into_any_element(),
        None => dot.into_any_element(),
    }
}

/// The header's core tag: a chip with an edge of its own, so that it reads
/// as a tag on the header's tinted ground, whose colour its own ground all
/// but matches, and not as text set in a little.
fn core_chip(tag: SharedString, cx: &App) -> Tag {
    Tag::chip()
        .small()
        .border_1()
        .border_color(cx.theme().border)
        .child(tag)
}

/// Spatial entity header matching NCL's `InstanceHeader` aesthetic for
/// Clusters, Nodes, and Instances, sitting flush above [`crate::PageTabs`].
#[derive(IntoElement)]
pub struct EntityHeader {
    breadcrumbs: Vec<Breadcrumb>,
    icon: EntityIcon,
    compact_icon: bool,
    title: SharedString,
    status: Option<StatusIndicator>,
    core_tag: Option<SharedString>,
    metadata: Option<SharedString>,
    accent_override: Option<Hsla>,
    primary_action: Option<AnyElement>,
    secondary_actions: Vec<AnyElement>,
    bottom_border: bool,
    /// Sleek single-line `~42-44px` horizontal bar mode (see [`Self::compact`]).
    compact: bool,
    style: StyleRefinement,
}

impl EntityHeader {
    /// The header of the entity called `title`, shown by `icon`.
    pub fn new(title: impl Into<SharedString>, icon: EntityIcon) -> Self {
        Self {
            breadcrumbs: Vec::new(),
            icon,
            compact: false,
            compact_icon: false,
            title: title.into(),
            status: None,
            core_tag: None,
            metadata: None,
            accent_override: None,
            primary_action: None,
            secondary_actions: Vec::new(),
            bottom_border: true,
            style: StyleRefinement::default(),
        }
    }

    pub fn breadcrumbs(mut self, items: Vec<Breadcrumb>) -> Self {
        self.breadcrumbs = items;
        self
    }

    pub fn breadcrumb(mut self, item: Breadcrumb) -> Self {
        self.breadcrumbs.push(item);
        self
    }

    /// Uses `52x52` (`3.25rem`) icon tile instead of the default `56x56`
    /// (`3.5rem`).
    pub fn compact_icon(mut self, compact: bool) -> Self {
        self.compact_icon = compact;
        self
    }

    pub fn status(mut self, status: StatusIndicator) -> Self {
        self.status = Some(status);
        self
    }

    /// Single core/version tag (strictly max 1 per header).
    pub fn core_tag(mut self, tag: impl Into<SharedString>) -> Self {
        let value: SharedString = tag.into();
        if !value.trim().is_empty() {
            self.core_tag = Some(value);
        }
        self
    }

    /// Quiet inline metadata string shown next to the core tag.
    pub fn metadata(mut self, metadata: impl Into<SharedString>) -> Self {
        let value: SharedString = metadata.into();
        if !value.trim().is_empty() {
            self.metadata = Some(value);
        }
        self
    }

    pub fn accent(mut self, color: Hsla) -> Self {
        self.accent_override = Some(color);
        self
    }

    pub fn primary_action(mut self, action: impl IntoElement) -> Self {
        self.primary_action = Some(action.into_any_element());
        self
    }

    pub fn secondary_actions(mut self, actions: Vec<AnyElement>) -> Self {
        self.secondary_actions = actions;
        self
    }

    pub fn secondary_action(mut self, action: impl IntoElement) -> Self {
        self.secondary_actions.push(action.into_any_element());
        self
    }

    pub fn bottom_border(mut self, show: bool) -> Self {
        self.bottom_border = show;
        self
    }

    /// Renders a sleek single-line `~42-44px` horizontal bar (`py_1p5 px_4`)
    /// instead of the tall spatial header: inline `/`-separated breadcrumb,
    /// `24px` icon tile, title, status dot, max 1 core tag, and the actions.
    /// Metadata is omitted in compact mode. Callers should pass `xsmall` /
    /// `small` buttons as actions so the bar stays slim.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl Styled for EntityHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for EntityHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_header(cx)
    }
}

impl EntityHeader {
    /// The header itself, sitting seamlessly flush above [`crate::PageTabs`],
    /// as a [`Div`]: what the deprecated [`render_neo_entity_header`] returned.
    fn into_header(self, cx: &App) -> Div {
        let header = self;
        if header.compact {
            return header.into_compact_header(cx);
        }
        let theme = cx.theme();
        let dark = theme.is_dark();
        let (bg, fg, muted, border) = (
            theme.background,
            theme.foreground,
            theme.muted_foreground,
            theme.border,
        );
        let accent = header
            .accent_override
            .or_else(|| header.icon.accent_color());
        let tile_size = if header.compact_icon {
            rems(3.25)
        } else {
            rems(3.5)
        };
        let tile_radius = radius_xl(cx);

        let wash = accent.map(|acc| {
            let alpha = if dark { 0.14 } else { 0.09 };
            div().absolute().inset_0().bg(linear_gradient(
                90.,
                linear_color_stop(acc.opacity(alpha), 0.0),
                linear_color_stop(acc.opacity(0.0), 0.55),
            ))
        });

        let icon_tile: Div = match header.icon {
            EntityIcon::Image(image) => div()
                .size(tile_size)
                .flex_shrink_0()
                .overflow_hidden()
                .rounded(tile_radius)
                .bg(card(cx))
                .border_1()
                .border_color(accent.map_or(border, |c| c.opacity(0.35)))
                .child(img(image).size_full().object_fit(ObjectFit::Cover)),
            EntityIcon::Monogram { text, color } => {
                let soft_top = color.opacity(if dark { 0.24 } else { 0.18 });
                let soft_bot = color.opacity(if dark { 0.10 } else { 0.07 });
                div()
                    .relative()
                    .size(tile_size)
                    .flex_shrink_0()
                    .overflow_hidden()
                    .rounded(tile_radius)
                    .bg(card(cx))
                    .border_1()
                    .border_color(color.opacity(if dark { 0.38 } else { 0.30 }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().absolute().inset_0().bg(linear_gradient(
                        135.,
                        linear_color_stop(soft_top, 0.0),
                        linear_color_stop(soft_bot, 1.0),
                    )))
                    .child(
                        div()
                            .relative()
                            .text_size(rems(1.25))
                            .font_semibold()
                            .text_color(color)
                            .child(text),
                    )
            }
            EntityIcon::Icon { icon, color } => {
                let soft = color.opacity(if dark { 0.20 } else { 0.14 });
                div()
                    .size(tile_size)
                    .flex_shrink_0()
                    .rounded(tile_radius)
                    .bg(mix(color, if dark { 0.14 } else { 0.10 }, card(cx)))
                    .border_1()
                    .border_color(color.opacity(if dark { 0.35 } else { 0.25 }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .rounded(radius_md(cx))
                            .bg(soft)
                            .p_1p5()
                            .child(Icon::new(icon).size(rems(1.375)).text_color(color)),
                    )
            }
            EntityIcon::Custom(el) => div()
                .size(tile_size)
                .flex_shrink_0()
                .overflow_hidden()
                .rounded(tile_radius)
                .flex()
                .items_center()
                .justify_center()
                .child(el),
        };

        let breadcrumb_row = (!header.breadcrumbs.is_empty()).then(|| {
            let last_idx = header.breadcrumbs.len().saturating_sub(1);
            let mut row = h_flex()
                .min_w_0()
                .items_center()
                .gap_1()
                .text_size(CAPTION)
                .text_color(muted);
            for (idx, crumb) in header.breadcrumbs.into_iter().enumerate() {
                let is_last = idx == last_idx;
                let segment: AnyElement = match crumb.on_click {
                    Some(cb) => Crumb {
                        id: ElementId::Name(format!("neo-entity-crumb-{idx}").into()),
                        label: crumb.label,
                        hover: fg,
                        on_click: cb,
                    }
                    .into_any_element(),
                    None => div()
                        .min_w_0()
                        .truncate()
                        .when(is_last, |d| d.text_color(fg.opacity(0.85)))
                        .child(crumb.label)
                        .into_any_element(),
                };
                row = row.child(segment);
                if !is_last {
                    row = row.child(
                        Icon::new(Lucide::ChevronRight)
                            .size(rems(0.75))
                            .flex_shrink_0()
                            .text_color(muted.opacity(0.65)),
                    );
                }
            }
            row
        });

        let status_dot = header.status.map(|status| {
            let dot = h_flex()
                .id("neo-entity-status-dot")
                .size(rems(0.75))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(status.color.opacity(0.20))
                .child(div().size(rems(0.4375)).rounded_full().bg(status.color));
            status_with_name(dot, status.tooltip)
        });

        let core_chip = header.core_tag.map(|tag| core_chip(tag, cx));
        let meta_row = (core_chip.is_some() || header.metadata.is_some()).then(|| {
            h_flex()
                .min_w_0()
                .flex_wrap()
                .items_center()
                .gap_2()
                .children(core_chip)
                .when_some(header.metadata, |row, meta| {
                    row.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(BODY)
                            .text_color(muted)
                            .child(meta),
                    )
                })
        });

        let has_actions = header.primary_action.is_some() || !header.secondary_actions.is_empty();
        let has_breadcrumbs = breadcrumb_row.is_some();

        let mut root = div()
            .relative()
            .w_full()
            .flex_shrink_0()
            .overflow_hidden()
            .bg(bg)
            .when(header.bottom_border, |d| {
                d.border_b_1().border_color(border)
            })
            .children(wash)
            .child(
                v_flex()
                    .relative()
                    .w_full()
                    .px(rems(1.75))
                    .pt(if has_breadcrumbs {
                        rems(0.875)
                    } else {
                        rems(1.25)
                    })
                    .pb(rems(1.25))
                    .gap_2p5()
                    .children(breadcrumb_row)
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .items_center()
                            .gap(rems(1.125))
                            .child(icon_tile)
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
                                            .child(
                                                div()
                                                    .min_w_0()
                                                    .text_size(rems(1.5))
                                                    .line_height(relative(1.35))
                                                    .font_semibold()
                                                    .text_color(fg)
                                                    .truncate()
                                                    .child(header.title),
                                            )
                                            .children(status_dot),
                                    )
                                    .children(meta_row),
                            )
                            .when(has_actions, |row| {
                                row.child(
                                    h_flex()
                                        .flex_shrink_0()
                                        .items_center()
                                        .gap_2()
                                        .children(header.primary_action)
                                        .children(header.secondary_actions),
                                )
                            }),
                    ),
            );

        root.style().refine(&header.style);
        root
    }

    /// The header as a sleek single-line `~42-44px` bar.
    fn into_compact_header(self, cx: &App) -> Div {
        let header = self;
        let theme = cx.theme();
        let dark = theme.is_dark();
        let (bg, fg, muted, border) = (
            theme.background,
            theme.foreground,
            theme.muted_foreground,
            theme.border,
        );
        let accent = header
            .accent_override
            .or_else(|| header.icon.accent_color());
        let tile_size = px(COMPACT_ICON_PX);
        let tile_radius = radius_md(cx);

        let wash = accent.map(|acc| {
            let alpha = if dark { 0.12 } else { 0.08 };
            div().absolute().inset_0().bg(linear_gradient(
                90.,
                linear_color_stop(acc.opacity(alpha), 0.0),
                linear_color_stop(acc.opacity(0.0), 0.45),
            ))
        });

        let icon_tile: Div = match header.icon {
            EntityIcon::Image(image) => div()
                .size(tile_size)
                .flex_shrink_0()
                .overflow_hidden()
                .rounded(tile_radius)
                .bg(card(cx))
                .border_1()
                .border_color(accent.map_or(border, |c| c.opacity(0.35)))
                .child(img(image).size_full().object_fit(ObjectFit::Cover)),
            EntityIcon::Monogram { text, color } => div()
                .size(tile_size)
                .flex_shrink_0()
                .overflow_hidden()
                .rounded(tile_radius)
                .bg(mix(color, if dark { 0.18 } else { 0.12 }, card(cx)))
                .border_1()
                .border_color(color.opacity(if dark { 0.38 } else { 0.30 }))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .text_size(rems(0.625))
                        .font_semibold()
                        .text_color(color)
                        .child(text),
                ),
            EntityIcon::Icon { icon, color } => div()
                .size(tile_size)
                .flex_shrink_0()
                .rounded(tile_radius)
                .bg(mix(color, if dark { 0.14 } else { 0.10 }, card(cx)))
                .border_1()
                .border_color(color.opacity(if dark { 0.35 } else { 0.25 }))
                .flex()
                .items_center()
                .justify_center()
                .child(Icon::new(icon).size(rems(0.875)).text_color(color)),
            EntityIcon::Custom(el) => div()
                .size(tile_size)
                .flex_shrink_0()
                .overflow_hidden()
                .rounded(tile_radius)
                .flex()
                .items_center()
                .justify_center()
                .child(el),
        };

        let crumb_count = header.breadcrumbs.len();
        let mut crumbs = h_flex()
            .flex_shrink(1.)
            .min_w_0()
            .items_center()
            .gap_1()
            .text_size(CAPTION)
            .text_color(muted);
        for (idx, crumb) in header.breadcrumbs.into_iter().enumerate() {
            let segment: AnyElement = match crumb.on_click {
                Some(cb) => Crumb {
                    id: ElementId::Name(format!("neo-entity-compact-crumb-{idx}").into()),
                    label: crumb.label,
                    hover: fg,
                    on_click: cb,
                }
                .into_any_element(),
                None => div()
                    .min_w_0()
                    .truncate()
                    .child(crumb.label)
                    .into_any_element(),
            };
            crumbs = crumbs.child(segment).child(
                div()
                    .flex_shrink_0()
                    .text_color(muted.opacity(0.55))
                    .child("/"),
            );
        }

        let status_dot = header.status.map(|status| {
            let dot = h_flex()
                .id("neo-entity-compact-status-dot")
                .size(rems(0.625))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(status.color.opacity(0.20))
                .child(div().size(rems(0.375)).rounded_full().bg(status.color));
            status_with_name(dot, status.tooltip)
        });

        let core_chip = header
            .core_tag
            .map(|tag| div().flex_shrink_0().child(core_chip(tag, cx)));
        let has_actions = header.primary_action.is_some() || !header.secondary_actions.is_empty();

        let mut root = div()
            .relative()
            .w_full()
            .flex_shrink_0()
            .overflow_hidden()
            .bg(bg)
            .when(header.bottom_border, |d| {
                d.border_b_1().border_color(border)
            })
            .children(wash)
            .child(
                h_flex()
                    .relative()
                    .w_full()
                    .min_w_0()
                    .min_h(px(42.))
                    .px_4()
                    .py_1p5()
                    .items_center()
                    .gap_2p5()
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .gap_2()
                            .when(crumb_count > 0, |row| row.child(crumbs))
                            .child(icon_tile)
                            .child(
                                div()
                                    .min_w_0()
                                    .text_size(BODY)
                                    .font_semibold()
                                    .text_color(fg)
                                    .truncate()
                                    .child(header.title),
                            )
                            .children(status_dot)
                            .children(core_chip),
                    )
                    .when(has_actions, |row| {
                        row.child(
                            h_flex()
                                .flex_shrink_0()
                                .items_center()
                                .gap_1p5()
                                .children(header.primary_action)
                                .children(header.secondary_actions),
                        )
                    }),
            );

        root.style().refine(&header.style);
        root
    }
}

/// Pixel size of the icon tile in [`EntityHeader::compact`] mode.
pub(crate) const COMPACT_ICON_PX: f32 = 24.0;

// The 0.1 names, kept for one release: `neo_ui::neo_chrome` re-exports them.

/// Pixel size of the icon tile in the entity header's compact mode.
#[deprecated(since = "0.2.0", note = "neo-ui's own: it leaves the API in 0.3")]
pub const COMPACT_ENTITY_ICON_PX: f32 = COMPACT_ICON_PX;

/// Atmospheric overview hero banner.
#[deprecated(since = "0.2.0", note = "use `neo_ui::chrome::HeroBanner`")]
pub type NeoHeroBanner = HeroBanner;

/// One segment in the entity header's breadcrumb trail.
#[deprecated(
    since = "0.2.0",
    note = "use `neo_ui::chrome::Breadcrumb::new(label)`, with `.on_click(..)` for one that leads back"
)]
pub type NeoBreadcrumbItem = Breadcrumb;

/// Icon source rendered in the entity header's tile.
#[deprecated(since = "0.2.0", note = "use `neo_ui::chrome::EntityIcon`")]
pub type NeoEntityIcon = EntityIcon;

/// Status dot shown beside the entity header's title.
#[deprecated(since = "0.2.0", note = "use `neo_ui::chrome::StatusIndicator`")]
pub type NeoStatusIndicator = StatusIndicator;

/// Spatial entity header.
#[deprecated(since = "0.2.0", note = "use `neo_ui::chrome::EntityHeader`")]
pub type NeoEntityHeader = EntityHeader;

/// Renders a hero banner.
#[deprecated(
    since = "0.2.0",
    note = "`HeroBanner` is an element: give it to `child` as it is"
)]
pub fn render_neo_hero_banner(banner: HeroBanner, cx: &App) -> Div {
    banner.into_banner(cx)
}

/// Renders an entity header.
#[deprecated(
    since = "0.2.0",
    note = "`EntityHeader` is an element: give it to `child` as it is"
)]
pub fn render_neo_entity_header(header: EntityHeader, cx: &App) -> Div {
    header.into_header(cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn entity_header_compact_defaults_off_and_toggles() {
        let icon = EntityIcon::icon(Lucide::Server, gpui_kit::black());
        let header = EntityHeader::new("lobby", icon);
        assert!(!header.compact);
        assert!(!header.compact_icon);
        let header = header.compact(true);
        assert!(header.compact);
        assert!(!header.compact_icon);
        let header = header.compact(false);
        assert!(!header.compact);
        assert!((COMPACT_ICON_PX - 24.0).abs() < f32::EPSILON);
    }

    #[::core::prelude::v1::test]
    fn a_breadcrumb_leads_back_only_with_on_click_and_a_status_says_its_tooltip() {
        let here = Breadcrumb::new("构建服务器");
        assert_eq!(here.label.as_ref(), "构建服务器");
        assert!(here.on_click.is_none());
        assert!(
            Breadcrumb::new("全部")
                .on_click(|_, _| {})
                .on_click
                .is_some()
        );
        let dot = StatusIndicator::new(gpui_kit::black()).tooltip("运行中");
        assert_eq!(dot.tooltip.as_deref(), Some("运行中"));
        assert_eq!(dot.color, gpui_kit::black());
    }

    #[::core::prelude::v1::test]
    #[allow(deprecated)]
    fn the_0_1_names_are_the_elements() {
        let crumb: NeoBreadcrumbItem = NeoBreadcrumbItem::clickable("全部", |_, _| {});
        assert!(crumb.on_click.is_some());
        assert!(NeoBreadcrumbItem::label_only("这里").on_click.is_none());
        let header: NeoEntityHeader =
            NeoEntityHeader::new("lobby", NeoEntityIcon::monogram("lobby", gpui_kit::black()))
                .status(NeoStatusIndicator::new(gpui_kit::black()))
                .compact(true);
        assert!(header.compact && header.status.is_some());
        let banner: NeoHeroBanner = NeoHeroBanner::new("欢迎").eyebrow("早上好");
        assert_eq!(banner.eyebrow.as_deref(), Some("早上好"));
        assert!((COMPACT_ENTITY_ICON_PX - COMPACT_ICON_PX).abs() < f32::EPSILON);
    }

    #[::core::prelude::v1::test]
    fn monogram_initials_handles_ascii_multiword_cjk_and_empty_safely() {
        assert_eq!(monogram_initials(""), "N");
        assert_eq!(monogram_initials("   "), "N");
        assert_eq!(monogram_initials("Paper"), "PA");
        assert_eq!(monogram_initials("pixel-map"), "PM");
        assert_eq!(monogram_initials("Velocity Proxy"), "VP");
        assert_eq!(monogram_initials("生存主服"), "生");
        assert_eq!(monogram_initials("主服 一区"), "主一");
    }

    #[::core::prelude::v1::test]
    fn monogram_initials_skip_punctuation_around_words() {
        assert_eq!(monogram_initials("-abc"), "AB");
        assert_eq!(monogram_initials("_srv"), "SR");
        assert_eq!(monogram_initials("(beta) x"), "BX");
        assert_eq!(monogram_initials("“生存”"), "生");
        assert_eq!(monogram_initials("---"), "N");
    }
}

// Kept apart from `tests`: its glob import brings in GPUI's `test` attribute,
// so the `#[test]` that `#[gpui_kit::test]` expands to would expand again.
#[cfg(test)]
mod names {
    use gpui_kit::assets::IconName as Lucide;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, ParentElement, Render, Role, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, hsla, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{Breadcrumb, EntityHeader, EntityIcon, StatusIndicator};

    /// Both headers, as elements or, when `old`, drawn by the 0.1
    /// `render_neo_entity_header`.
    struct Headers {
        old: bool,
    }

    impl Render for Headers {
        #[allow(deprecated)]
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let green = hsla(0.4, 0.6, 0.45, 1.);
            let header = |compact: bool| {
                EntityHeader::new("构建服务器", EntityIcon::icon(Lucide::Server, green))
                    .breadcrumb(Breadcrumb::new("全部服务器").on_click(|_, _| {}))
                    .breadcrumb(Breadcrumb::new("构建服务器"))
                    .status(StatusIndicator::new(green).tooltip("运行中"))
                    .compact(compact)
            };
            let page = div().w_full().flex().flex_col();
            if self.old {
                page.child(super::render_neo_entity_header(header(false), cx))
                    .child(super::render_neo_entity_header(header(true), cx))
            } else {
                page.child(header(false)).child(header(true))
            }
        }
    }

    #[gpui_kit::test]
    async fn a_crumb_that_leads_back_and_the_status_are_named(cx: &mut TestAppContext) {
        names_are_given(false, cx).await;
    }

    #[gpui_kit::test]
    async fn the_0_1_render_fn_draws_the_same_names(cx: &mut TestAppContext) {
        names_are_given(true, cx).await;
    }

    async fn names_are_given(old: bool, cx: &mut TestAppContext) {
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
                            size(px(960.), px(400.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| Headers { old }),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            for crumb in ["neo-entity-crumb-0", "neo-entity-compact-crumb-0"] {
                let crumb = window.find(crumb);
                assert_eq!(crumb.role(), Some(Role::Button));
                assert_eq!(crumb.label(), Some("全部服务器"));
            }
            // Where it stands now leads nowhere, and is left as text.
            assert!(window.try_find("neo-entity-crumb-1").is_none());
            for dot in ["neo-entity-status-dot", "neo-entity-compact-status-dot"] {
                let dot = window.find(dot);
                assert_eq!(dot.role(), Some(Role::Image));
                assert_eq!(dot.label(), Some("运行中"));
            }
        })
        .expect("window is open");
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod keys {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui_kit::assets::IconName as Lucide;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, hsla, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{Breadcrumb, EntityHeader, EntityIcon};

    /// Both headers, each with a crumb back, counting the times it led back.
    struct Headers {
        back: Rc<Cell<usize>>,
    }

    impl Render for Headers {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let header = |compact: bool| {
                let back = self.back.clone();
                let icon = EntityIcon::icon(Lucide::Server, hsla(0.4, 0.6, 0.45, 1.));
                EntityHeader::new("构建服务器", icon)
                    .breadcrumb(
                        Breadcrumb::new("全部服务器")
                            .on_click(move |_, _| back.set(back.get() + 1)),
                    )
                    .breadcrumb(Breadcrumb::new("构建服务器"))
                    .compact(compact)
            };
            div()
                .w_full()
                .flex()
                .flex_col()
                .child(header(false))
                .child(header(true))
        }
    }

    async fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Rc<Cell<usize>>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let back = Rc::new(Cell::new(0));
        let count = back.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(960.), px(400.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| Headers { back: count }),
                )
            })
            .await
            .expect("open test window");
        (window, back)
    }

    #[gpui_kit::test]
    async fn tab_reaches_each_crumb_that_leads_back_and_enter_follows_it(cx: &mut TestAppContext) {
        let (window, back) = open(cx).await;
        for (crumb, key) in [
            ("neo-entity-crumb-0", "enter"),
            ("neo-entity-compact-crumb-0", "space"),
        ] {
            cx.update_window(window, |_, window, cx| {
                window.press("tab", cx);
                assert_eq!(
                    window.find(crumb).focused(),
                    Some(true),
                    "Tab reaches {crumb}"
                );
                window.press(key, cx);
            })
            .expect("window is open");
        }
        assert_eq!(back.get(), 2);
    }
}
