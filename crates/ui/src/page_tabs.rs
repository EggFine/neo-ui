// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared page and panel tab bar (`src/components/page-tabs.tsx`):
//! - `Default` (`h-12` = `3rem`) for top-level pages (such as `discover` or `install`)
//! - `Compact` (`h-11` = `2.75rem`) for in-page tabs (`instance`, `detail`)
//! - Built on `gpui_kit::base::{Tabs, Tab}` for full roving-tabindex keyboard navigation
//! - Smoothly gliding bottom primary indicator bar (`240ms ease_out_quint`, `0` mount flash, `0` idle frames)
//! - Inset rounded hover/active/focus-visible pill on tabs (`120ms ease_out_quint`)
//! - Sideways mouse-wheel scrolling via `ScrollableMask::vertical_wheel` + trailing `actions` slot.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{
    ElementExt as _, MotionStatus, ReducedMotion, ScrollableMask, Tab as BaseTab, Tabs as BaseTabs,
    Transition, TransitionState,
};
use gpui_kit::component::{ActiveTheme as _, Icon, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, FAST, Motion, TypeScale as _, ease_out_quint, radius_md};

use crate::motion::transition_color;
use crate::{keyboard_focus, mixed};

const INDICATOR_DURATION: Duration = Duration::from_millis(240);

/// Visual density tier of [`PageTabs`], matching `PageTabsVariant` in `src/components/page-tabs.tsx`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PageTabsVariant {
    /// `h-12` (`3.0rem`), used at the top of first-level pages.
    #[default]
    Default,
    /// `h-11` (`2.75rem`), used for in-page or inspector tabs.
    Compact,
}

/// One tab item inside [`PageTabs`].
pub struct PageTab {
    id: ElementId,
    label: SharedString,
    icon: Option<Icon>,
    count: Option<usize>,
    badge: Option<AnyElement>,
    disabled: bool,
    hidden: bool,
}

impl PageTab {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            count: None,
            badge: None,
            disabled: false,
            hidden: false,
        }
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Plain muted tabular count shown after the label (no brackets), matching `page-tabs.tsx`.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    pub fn count_opt(mut self, count: Option<usize>) -> Self {
        self.count = count;
        self
    }

    /// Custom trailing badge element (e.g. `Tag::primary().small()` or live status dot).
    pub fn badge(mut self, badge: impl IntoElement) -> Self {
        self.badge = Some(badge.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }
}

fn should_show_icons(icons_wide_only: bool, bar_width: Pixels, rem: Pixels) -> bool {
    !icons_wide_only || bar_width <= px(0.) || bar_width >= rem * 64.0
}

#[derive(Default)]
struct StripMeasurement {
    bar_width: Pixels,
    strip_origin_x: Pixels,
    tabs: Vec<Bounds<Pixels>>,
}

impl StripMeasurement {
    fn ensure_len(&mut self, len: usize) {
        if self.tabs.len() != len {
            self.tabs.resize(len, Bounds::default());
        }
    }
}

#[derive(Clone, Default)]
struct StripIndicatorState {
    prev_selected_vis: Option<usize>,
    sliding: bool,
    left: TransitionState<Pixels>,
    width: TransitionState<Pixels>,
}

/// Computes `(effective_duration, next_sliding)` for the sliding tab indicator so:
/// - Initial mount (`prev_selected.is_none()`) snaps with `0` flash.
/// - Tab switch starts sliding over `anim_duration` under `Motion::Full`.
/// - Subsequent frames while `was_sliding` KEEP `anim_duration` (instead of dropping
///   to `Duration::ZERO` on Frame 2, which would abort the transition!).
/// - Once settled (`!was_sliding`), window resizes / badge count changes track at
///   `Duration::ZERO` with zero lag.
fn resolve_indicator_duration(
    prev_selected: Option<usize>,
    next_selected: Option<usize>,
    was_sliding: bool,
    motion_mode: Motion,
    anim_duration: Duration,
) -> (Duration, bool) {
    if motion_mode != Motion::Full || next_selected.is_none() {
        return (Duration::ZERO, false);
    }
    let switched = prev_selected.is_some() && prev_selected != next_selected;
    if switched || was_sliding {
        (anim_duration, true)
    } else {
        (Duration::ZERO, false)
    }
}

/// Scrolls the bar sideways by as little as brings `tab`, as it was last
/// drawn, wholly into view.
fn scroll_into_view(scroll: &ScrollHandle, tab: Bounds<Pixels>) {
    let (view, mut offset) = (scroll.bounds(), scroll.offset());
    if tab.left() < view.left() {
        offset.x += view.left() - tab.left();
    } else if tab.right() > view.right() {
        offset.x -= tab.right() - view.right();
    }
    offset.x = offset.x.clamp(-scroll.max_offset().x, px(0.));
    scroll.set_offset(offset);
}

#[derive(Clone, Copy, Default)]
struct TabHoverState {
    hovered: bool,
    pressed: bool,
}

type SelectCallback = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// Unified horizontal page tab bar replicating `src/components/page-tabs.tsx`.
#[derive(IntoElement)]
pub struct PageTabs {
    id: ElementId,
    variant: PageTabsVariant,
    icons_wide_only: bool,
    selected_index: usize,
    tabs: Vec<PageTab>,
    actions: Option<AnyElement>,
    on_select: Option<SelectCallback>,
    style: StyleRefinement,
}

impl PageTabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: PageTabsVariant::Default,
            icons_wide_only: false,
            selected_index: 0,
            tabs: Vec::new(),
            actions: None,
            on_select: None,
            style: StyleRefinement::default(),
        }
    }

    /// Shorter `h-11` (`2.75rem`) variant for tabs inside a page or panel.
    pub fn compact(mut self) -> Self {
        self.variant = PageTabsVariant::Compact;
        self
    }

    /// How tall it is and where it stands ([`PageTabsVariant`]).
    pub fn variant(mut self, variant: PageTabsVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The same as [`Self::variant`].
    #[deprecated(since = "0.2.0", note = "use `PageTabs::variant`")]
    pub fn with_variant(self, variant: PageTabsVariant) -> Self {
        self.variant(variant)
    }

    /// When `true` (`icons="wide"` in `page-tabs.tsx`), shows tab icons only while
    /// the bar is at least `64rem` wide.
    pub fn icons_wide_only(mut self, wide_only: bool) -> Self {
        self.icons_wide_only = wide_only;
        self
    }

    /// Active tab index (matching the index in the tabs added via `.tab(...)` / `.tabs(...)`).
    pub fn selected_index(mut self, ix: usize) -> Self {
        self.selected_index = ix;
        self
    }

    pub fn tab(mut self, tab: PageTab) -> Self {
        self.tabs.push(tab);
        self
    }

    pub fn tabs(mut self, tabs: impl IntoIterator<Item = PageTab>) -> Self {
        self.tabs.extend(tabs);
        self
    }

    /// Convenience builder adding a plain text tab without constructing [`PageTab`].
    pub fn child_label(self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        self.tab(PageTab::new(id, label))
    }

    /// Right-aligned `h-8` controls slot (`actions` in `page-tabs.tsx`).
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Called with the chosen tab's index when it is activated by the
    /// pointer or the keyboard (`Enter`/`Space`).
    pub fn on_click(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// [`Self::on_click`], handed the index by value.
    #[deprecated(
        since = "0.2.0",
        note = "use `PageTabs::on_click(|ix: &usize, window, cx| ..)`"
    )]
    pub fn on_select(self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click(move |ix, window, cx| handler(*ix, window, cx))
    }
}

impl Styled for PageTabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for PageTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let dark = theme.is_dark();
        let rem = window.rem_size();
        let (foreground, muted_fg, muted, primary, border) = (
            theme.foreground,
            theme.muted_foreground,
            theme.muted,
            theme.primary,
            theme.border,
        );
        let pill_radius = radius_md(cx);
        let pill_hover_bg = if dark { muted.opacity(0.5) } else { muted };
        let pill_active_bg = if dark {
            muted.opacity(0.7)
        } else {
            mixed(foreground, 0.06, muted)
        };

        let (bar_h, scroller_pl, trigger_px, pill_ix, pill_iy, indicator_inset, actions_pr) =
            match self.variant {
                PageTabsVariant::Default => (
                    rems(3.0),
                    rems(0.25),
                    rems(0.75),
                    rems(0.25),
                    rems(0.5),
                    rem * 0.5,
                    rems(1.0),
                ),
                PageTabsVariant::Compact => (
                    rems(2.75),
                    rems(0.375),
                    rems(0.625),
                    rems(0.125),
                    rems(0.375),
                    rem * 0.25,
                    rems(0.5),
                ),
            };

        let visible: Vec<(usize, PageTab)> = self
            .tabs
            .into_iter()
            .enumerate()
            .filter(|(_, item)| !item.hidden)
            .collect();
        let vis_count = visible.len();
        let selected_vis_ix = visible
            .iter()
            .position(|(orig_ix, _)| *orig_ix == self.selected_index);

        let measured_rc: Rc<RefCell<StripMeasurement>> = window
            .use_keyed_state((self.id.clone(), "measured"), cx, |_, _| {
                Rc::new(RefCell::new(StripMeasurement::default()))
            })
            .read(cx)
            .clone();
        measured_rc.borrow_mut().ensure_len(vis_count);

        let scroll_handle = window
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();

        let indicator_state = window
            .use_keyed_state((self.id.clone(), "indicator"), cx, |_, _| {
                StripIndicatorState::default()
            });

        let bar_width = measured_rc.borrow().bar_width;
        let show_icons = should_show_icons(self.icons_wide_only, bar_width, rem);

        // Resolve sliding indicator target from measured bounds when available.
        let measured_target = selected_vis_ix.and_then(|vis_ix| {
            let m = measured_rc.borrow();
            let b = m.tabs.get(vis_ix).copied()?;
            if b.size.width <= px(0.) {
                return None;
            }
            let raw_left = b.origin.x - m.strip_origin_x + indicator_inset;
            let raw_width = (b.size.width - indicator_inset * 2.0).max(px(4.));
            Some((raw_left, raw_width))
        });

        let motion_mode = neo_look::motion(cx);
        let indicator_overlay = measured_target.map(|(to_left, to_width)| {
            let st = indicator_state.read(cx).clone();
            let (dur, active_slide) = resolve_indicator_duration(
                st.prev_selected_vis,
                selected_vis_ix,
                st.sliding,
                motion_mode,
                INDICATOR_DURATION,
            );
            let policy = Transition::new(dur)
                .ease(ease_out_quint)
                .reduced_motion(ReducedMotion::Finish);
            let left_sample = st.left.sample(to_left, policy.clone(), window, cx);
            let width_sample = st.width.sample(to_width, policy, window, cx);
            let still_running = matches!(
                left_sample.status,
                MotionStatus::Running | MotionStatus::Delayed
            ) || matches!(
                width_sample.status,
                MotionStatus::Running | MotionStatus::Delayed
            );
            let next_sliding = active_slide && still_running;
            if st.prev_selected_vis != selected_vis_ix || st.sliding != next_sliding {
                indicator_state.update(cx, |s, _| {
                    s.prev_selected_vis = selected_vis_ix;
                    s.sliding = next_sliding;
                });
            }
            div()
                .absolute()
                .bottom_0()
                .left(left_sample.value)
                .w(width_sample.value)
                .h(px(2.))
                .rounded_full()
                .bg(primary)
                .into_any_element()
        });
        let use_fallback_inline_indicator = indicator_overlay.is_none();

        let ring = cx.theme().ring;
        let on_select = self.on_select;
        let mut rendered_tabs = Vec::with_capacity(vis_count);

        // Each tab sits in a slot whose focus holds the tab's, so that a tab
        // the keyboard moves to, past the edge of a bar too narrow for every
        // tab, can be told and scrolled into view.
        let slots: Vec<FocusHandle> = visible
            .iter()
            .map(|(_, item)| {
                let tab =
                    ElementId::from((self.id.clone(), SharedString::from(item.id.to_string())));
                keyboard_focus(&ElementId::from((tab, "slot")), window, cx)
                    .0
                    .tab_stop(false)
            })
            .collect();
        let reached = slots
            .iter()
            .position(|slot| slot.contains_focused(window, cx));
        let shown = window.use_keyed_state((self.id.clone(), "reached"), cx, |_, _| None);
        if *shown.read(cx) != reached {
            shown.update(cx, |shown, _| *shown = reached);
            let tab = reached.and_then(|ix| measured_rc.borrow().tabs.get(ix).copied());
            if let Some(tab) = tab.filter(|_| window.last_input_was_keyboard()) {
                scroll_into_view(&scroll_handle, tab);
            }
        }

        for (vis_ix, ((orig_ix, item), slot)) in visible.into_iter().zip(slots).enumerate() {
            let is_selected = Some(vis_ix) == selected_vis_ix;
            let disabled = item.disabled;
            let tab_id = ElementId::from((self.id.clone(), SharedString::from(item.id.to_string())));

            let ix_state = window.use_keyed_state((tab_id.clone(), "hover"), cx, |_, _| {
                TabHoverState::default()
            });
            let snap = *ix_state.read(cx);

            let pill_target = if disabled || is_selected {
                gpui_kit::transparent_black()
            } else if snap.pressed {
                pill_active_bg
            } else if snap.hovered {
                pill_hover_bg
            } else {
                gpui_kit::transparent_black()
            };
            let pill_bg = transition_color((tab_id.clone(), "pill-bg"), pill_target, FAST, window, cx);

            let text_target = if is_selected || (snap.hovered && !disabled) {
                foreground
            } else {
                muted_fg
            };
            let text_col = transition_color((tab_id.clone(), "fg"), text_target, FAST, window, cx);

            let on_select = on_select.clone();
            let measured_for_tab = measured_rc.clone();

            let pill = div()
                .absolute()
                .left(pill_ix)
                .right(pill_ix)
                .top(pill_iy)
                .bottom(pill_iy)
                .rounded(pill_radius)
                .bg(pill_bg);

            let inline_indicator = (is_selected && use_fallback_inline_indicator).then(|| {
                div()
                    .absolute()
                    .bottom_0()
                    .left(indicator_inset)
                    .right(indicator_inset)
                    .h(px(2.))
                    .rounded_full()
                    .bg(primary)
            });

            let icon_el = if show_icons {
                item.icon.map(|ic| ic.size(rems(1.0)).flex_shrink_0().into_any_element())
            } else {
                None
            };

            let count_el = item.count.map(|n| {
                div()
                    .text_caption()
                    .text_size(CAPTION)
                    .font_weight(FontWeight::NORMAL)
                    .text_color(muted_fg)
                    .child(n.to_string())
            });

            let ix_hover = ix_state.clone();
            let ix_down = ix_state.clone();
            let ix_up = ix_state;

            let tab_el = BaseTab::new(tab_id)
                .accessibility_label(item.label.clone())
                .selected(is_selected)
                .disabled(disabled)
                .set_position(vis_ix + 1, vis_count)
                .relative()
                .h_full()
                .px(trigger_px)
                .gap(rems(0.375))
                .flex_shrink_0()
                .whitespace_nowrap()
                .text_size(BODY)
                .line_height(relative(1.45))
                .font_weight(FontWeight::MEDIUM)
                .text_color(text_col)
                .map(|t| if disabled { t.opacity(0.5) } else { t.cursor_pointer() })
                .on_hover(move |hovered, _, cx| {
                    ix_hover.update(cx, |s, cx| {
                        let next = *hovered;
                        let changed = s.hovered != next || (!next && s.pressed);
                        s.hovered = next;
                        if !next {
                            s.pressed = false;
                        }
                        if changed && !disabled {
                            cx.notify();
                        }
                    });
                })
                .when(!disabled, move |t| {
                    t.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                        cx.stop_propagation();
                        ix_down.update(cx, |s, cx| {
                            if !s.pressed {
                                s.pressed = true;
                                cx.notify();
                            }
                        });
                    })
                    .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                        ix_up.update(cx, |s, cx| {
                            if s.pressed {
                                s.pressed = false;
                                cx.notify();
                            }
                        });
                    })
                })
                .when_some(on_select, move |t, cb| {
                    t.on_click(move |_, window, cx| cb(&orig_ix, window, cx))
                })
                .child(pill)
                .children(icon_el)
                .child(div().relative().child(item.label))
                .children(count_el)
                .children(item.badge)
                .children(inline_indicator)
                .focus_visible(move |style| {
                    style.shadow(vec![BoxShadow {
                        color: ring,
                        offset: point(px(0.), px(0.)),
                        blur_radius: px(0.),
                        spread_radius: px(2.),
                        inset: true,
                    }])
                });

            rendered_tabs.push(
                div()
                    .h_full()
                    .flex_shrink_0()
                    .track_focus(&slot)
                    .on_prepaint(move |bounds, _, _| {
                        if let Some(slot) = measured_for_tab.borrow_mut().tabs.get_mut(vis_ix) {
                            *slot = bounds;
                        }
                    })
                    .child(tab_el),
            );
        }

        let measured_for_strip = measured_rc.clone();
        let measured_for_bar = measured_rc;
        let has_actions = self.actions.is_some();

        let strip = div()
            .relative()
            .h_full()
            .flex()
            .flex_shrink_0()
            .items_center()
            .on_prepaint(move |bounds, _, _| {
                measured_for_strip.borrow_mut().strip_origin_x = bounds.origin.x;
            })
            .child(
                BaseTabs::new((self.id.clone(), "tablist"))
                    .h_full()
                    .flex()
                    .items_center()
                    .gap_0()
                    .children(rendered_tabs),
            )
            .children(indicator_overlay);

        let scroller = div()
            .relative()
            .h_full()
            .when(!has_actions, |d| d.flex_1())
            .min_w_0()
            .overflow_x_hidden()
            .child(
                h_flex()
                    .id((self.id.clone(), "scroller"))
                    .h_full()
                    .min_w_0()
                    .pl(scroller_pl)
                    .pr_1()
                    .overflow_x_scroll()
                    .restrict_scroll_to_axis()
                    .track_scroll(&scroll_handle)
                    .child(strip),
            )
            .child(ScrollableMask::vertical_wheel(&scroll_handle));

        let icons_wide_only = self.icons_wide_only;
        let mut bar = h_flex()
            .id(self.id)
            .w_full()
            .min_w_0()
            .h(bar_h)
            .flex_shrink_0()
            .gap_2()
            .border_b_1()
            .border_color(border)
            .on_prepaint(move |bounds, window, _| {
                let mut measured = measured_for_bar.borrow_mut();
                let prev_width = measured.bar_width;
                let next_width = bounds.size.width;
                measured.bar_width = next_width;
                if icons_wide_only {
                    let rem = window.rem_size();
                    if should_show_icons(true, prev_width, rem)
                        != should_show_icons(true, next_width, rem)
                    {
                        window.refresh();
                    }
                }
            })
            .child(scroller)
            .when_some(self.actions, |d, actions| {
                d.child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .justify_end()
                        .items_center()
                        .gap_2()
                        .pr(actions_pr)
                        .child(actions),
                )
            });

        bar.style().refine(&self.style);
        bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    #[allow(deprecated)]
    fn the_0_1_with_variant_sets_the_variant() {
        let tabs = PageTabs::new("tabs").with_variant(PageTabsVariant::Compact);
        assert_eq!(tabs.variant, PageTabsVariant::Compact);
        assert_eq!(
            PageTabs::new("tabs")
                .variant(PageTabsVariant::Compact)
                .variant,
            PageTabsVariant::Compact
        );
    }

    #[::core::prelude::v1::test]
    fn indicator_duration_keeps_sliding_across_frames_and_snaps_on_mount_or_resize() {
        // Initial mount: snap immediately without mount flash.
        assert_eq!(
            resolve_indicator_duration(None, Some(0), false, Motion::Full, INDICATOR_DURATION),
            (Duration::ZERO, false)
        );
        // Tab switch (Frame 1): starts sliding over INDICATOR_DURATION.
        assert_eq!(
            resolve_indicator_duration(Some(0), Some(2), false, Motion::Full, INDICATOR_DURATION),
            (INDICATOR_DURATION, true)
        );
        // Frame 2 while sliding (selected unchanged): MUST keep INDICATOR_DURATION so it glides!
        assert_eq!(
            resolve_indicator_duration(Some(2), Some(2), true, Motion::Full, INDICATOR_DURATION),
            (INDICATOR_DURATION, true)
        );
        // Rapid mid-flight retarget (2 -> 1 while sliding): stays sliding smoothly.
        assert_eq!(
            resolve_indicator_duration(Some(2), Some(1), true, Motion::Full, INDICATOR_DURATION),
            (INDICATOR_DURATION, true)
        );
        // Settled at rest (layout resize): Duration::ZERO so indicator never lags resize.
        assert_eq!(
            resolve_indicator_duration(Some(1), Some(1), false, Motion::Full, INDICATOR_DURATION),
            (Duration::ZERO, false)
        );
        // Reduced / Off motion: always instant.
        assert_eq!(
            resolve_indicator_duration(Some(0), Some(1), true, Motion::Reduced, INDICATOR_DURATION),
            (Duration::ZERO, false)
        );
        assert_eq!(
            resolve_indicator_duration(Some(0), Some(1), false, Motion::Off, INDICATOR_DURATION),
            (Duration::ZERO, false)
        );
    }

    #[::core::prelude::v1::test]
    fn icons_wide_only_crosses_64rem_threshold_cleanly() {
        let rem = px(16.0);
        // Non-wide-only always shows icons regardless of measured width.
        assert!(should_show_icons(false, px(0.0), rem));
        assert!(should_show_icons(false, px(400.0), rem));

        // Initial unmeasured width (0px) defaults to showing icons, so a narrow
        // first prepaint (< 64rem = 1024px) changes the result and triggers refresh.
        assert!(should_show_icons(true, px(0.0), rem));
        assert!(!should_show_icons(true, px(1023.0), rem));
        assert!(should_show_icons(true, px(1024.0), rem));
    }
}

// Kept apart from `tests`: its glob import brings in GPUI's `test` attribute,
// so the `#[test]` that `#[gpui_kit::test]` expands to would expand again.
#[cfg(test)]
mod names {
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, ParentElement, Render, Role, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{PageTab, PageTabs};

    struct Tabs;

    impl Render for Tabs {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w_full().child(
                PageTabs::new("tabs")
                    .tab(PageTab::new("overview", "概览"))
                    .tab(PageTab::new("content", "内容").count(12))
                    .tab(PageTab::new("logs", "日志").disabled(true))
                    .selected_index(1),
            )
        }
    }

    #[gpui_kit::test]
    async fn every_tab_is_named_by_its_label_and_says_if_it_is_chosen(cx: &mut TestAppContext) {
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
                            size(px(800.), px(200.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Tabs),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let tabs = window.find_all_by_role(Role::Tab);
            let said: Vec<_> = tabs
                .iter()
                .map(|tab| (tab.label().map(str::to_owned), tab.selected()))
                .collect();
            assert_eq!(
                said,
                vec![
                    (Some("概览".to_owned()), Some(false)),
                    (Some("内容".to_owned()), Some(true)),
                    (Some("日志".to_owned()), Some(false)),
                ]
            );
            assert_eq!(tabs[2].disabled(), Some(true));
        })
        .expect("window is open");
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod keys {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, ElementId, IntoElement, ParentElement,
        Render, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{PageTab, PageTabs};

    /// More tabs than a narrow window has room for.
    struct Tabs;

    impl Render for Tabs {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w_full().child(
                PageTabs::new("tabs")
                    .tab(PageTab::new("overview", "概览"))
                    .tab(PageTab::new("content", "内容"))
                    .tab(PageTab::new("players", "玩家"))
                    .tab(PageTab::new("backups", "备份"))
                    .tab(PageTab::new("logs", "日志")),
            )
        }
    }

    fn tab(id: &'static str) -> ElementId {
        ElementId::from((ElementId::from("tabs"), gpui_kit::SharedString::from(id)))
    }

    fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .expect("window is open");
        for _ in 0..2 {
            cx.run_until_parked();
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
        }
    }

    #[gpui_kit::test]
    async fn the_arrow_keys_move_between_tabs_and_bring_them_into_view(cx: &mut TestAppContext) {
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
                            size(px(180.), px(200.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Tabs),
                )
            })
            .await
            .expect("open test window");
        let in_view = |id: &'static str, window: &Window| {
            let bounds = window.find(tab(id)).bounds();
            bounds.left() >= px(-0.5) && bounds.right() <= window.viewport_size().width + px(0.5)
        };
        press("tab", window, cx);
        cx.update_window(window, |_, window, _| {
            assert_eq!(window.find(tab("overview")).focused(), Some(true));
            assert!(
                !in_view("logs", window),
                "the bar is too narrow for every tab"
            );
        })
        .expect("window is open");
        press("right", window, cx);
        cx.update_window(window, |_, window, _| {
            assert_eq!(window.find(tab("content")).focused(), Some(true));
        })
        .expect("window is open");
        press("end", window, cx);
        cx.update_window(window, |_, window, _| {
            assert_eq!(window.find(tab("logs")).focused(), Some(true));
            assert!(in_view("logs", window), "the last tab came into view");
        })
        .expect("window is open");
        press("home", window, cx);
        cx.update_window(window, |_, window, _| {
            assert!(in_view("overview", window), "and the first came back");
        })
        .expect("window is open");
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod clicks {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AppContext, Bounds, Context, ElementId, IntoElement, ParentElement, Render, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{PageTab, PageTabs};

    /// Two bars of tabs, the second told through the 0.1 `on_select`.
    struct Tabs {
        chose: Rc<RefCell<Vec<String>>>,
    }

    impl Render for Tabs {
        #[allow(deprecated)]
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (new, old) = (self.chose.clone(), self.chose.clone());
            let bar = |id: &'static str| {
                PageTabs::new(id)
                    .tab(PageTab::new("overview", "概览"))
                    .tab(PageTab::new("content", "内容"))
            };
            div()
                .w_full()
                .child(
                    bar("new").on_click(move |ix: &usize, _, _| {
                        new.borrow_mut().push(format!("new {ix}"))
                    }),
                )
                .child(
                    bar("old").on_select(move |ix: usize, _, _| {
                        old.borrow_mut().push(format!("old {ix}"))
                    }),
                )
        }
    }

    fn tab(bar: &'static str, id: &'static str) -> ElementId {
        ElementId::from((ElementId::from(bar), gpui_kit::SharedString::from(id)))
    }

    #[gpui_kit::test]
    async fn a_click_tells_its_index_to_on_click_and_to_the_0_1_on_select(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let chose = Rc::new(RefCell::new(Vec::new()));
        let log = chose.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(800.), px(300.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| Tabs { chose: log }),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click(tab("new", "content"), cx);
            window.click(tab("old", "content"), cx);
        })
        .expect("window is open");
        assert_eq!(*chose.borrow(), ["new 1", "old 1"]);
    }
}
