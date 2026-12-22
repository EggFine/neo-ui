// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The split as it is drawn: its panes, the hairlines between them, and the
//! dividers over the hairlines that the pointer and the keyboard move.

use std::time::Instant;

use gpui_kit::base::{ElementExt as _, TestSupportExt as _};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{SPLIT_BAR, SPLIT_GRIP, SPLIT_STEP, SPLIT_STEP_LARGE};

use super::state::{SplitAxis, SplitEvent, SplitState};
use crate::focus::{Ring, focus_ring};
use crate::{keyboard_focus, ui_text};

/// The hairline a divider draws between two panes: it takes this much room.
pub(crate) const LINE: Pixels = px(1.);

/// The group a divider's band is, for its bar to answer the pointer.
const GRIP_GROUP: &str = "neo-split-divider";

/// What the drag of a divider carries: whose divider it is.
#[derive(Clone, Debug)]
struct DividerDrag {
    split: EntityId,
}

/// A divider's drag draws nothing under the pointer.
struct NoGhost;

impl Render for NoGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// The colours a divider is drawn in, in one state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DividerInks {
    /// Its hairline.
    pub(crate) line: Hsla,
    /// The bar over the hairline while the pointer holds it.
    pub(crate) bar: Option<Hsla>,
    /// The bar the pointer brings while over it.
    pub(crate) hover: Hsla,
    /// The focus ring round its band, when the keyboard brought the focus
    /// (the theme's, which [`focus_ring`](crate::focus::focus_ring) draws):
    /// the hairline shows inside it, so it reads apart from the bar.
    pub(crate) ring: Option<Hsla>,
}

impl DividerInks {
    /// A divider `held` by the pointer (pressed or dragged) or `ringed` (with
    /// the keyboard's focus).
    pub(crate) fn new(held: bool, ringed: bool, cx: &App) -> Self {
        let theme = cx.theme();
        Self {
            line: theme.border,
            bar: held.then_some(theme.primary),
            hover: crate::mixed(theme.primary, 0.55, theme.background),
            ring: ringed.then_some(theme.ring),
        }
    }
}

/// A view split into panes, side by side or one over another, with a
/// divider between each two that the pointer drags and the keyboard moves;
/// see the [module](super). The panes' sizes are kept by a [`SplitState`].
#[derive(IntoElement)]
pub struct Split {
    id: ElementId,
    state: Entity<SplitState>,
    panes: Vec<(Option<SharedString>, AnyElement)>,
    style: StyleRefinement,
}

impl Split {
    /// A split whose sizes `state` keeps. Add its panes in their order with
    /// [`pane`](Self::pane) or [`named_pane`](Self::named_pane), as many as
    /// the state has.
    pub fn new(id: impl Into<ElementId>, state: &Entity<SplitState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            panes: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The next pane, with what it shows.
    pub fn pane(mut self, child: impl IntoElement) -> Self {
        self.panes.push((None, child.into_any_element()));
        self
    }

    /// The next pane, called `name` for a screen reader: the pane is a
    /// region of that name, and the divider that resizes it is called after
    /// it ("Resize Slides").
    pub fn named_pane(mut self, name: impl Into<SharedString>, child: impl IntoElement) -> Self {
        self.panes
            .push((Some(name.into()), child.into_any_element()));
        self
    }

    /// The id of the divider `divider` (0 between the first two panes) of
    /// the split `id`, as a test finds it.
    pub fn divider_id(id: impl Into<ElementId>, divider: usize) -> ElementId {
        (id.into(), SharedString::from(format!("divider-{divider}"))).into()
    }
}

impl Styled for Split {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What one divider shows and says, worked out before it is built.
struct DividerPlan {
    divider: usize,
    horizontal: bool,
    /// Where its band starts along the split, from the split's start, how
    /// wide the band is, and how thick its bar.
    start: Pixels,
    grip: Pixels,
    bar: Pixels,
    name: SharedString,
    value: SharedString,
    percent: f64,
    least: f64,
    most: f64,
    held: bool,
}

impl RenderOnce for Split {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            state,
            panes,
            style,
        } = self;
        let count = panes.len();
        let rem = window.rem_size();
        let motion = neo_look::motion(cx);
        let (drawn, gliding) = state.update(cx, |split, _| {
            split.set_rem(rem);
            split.ensure(count);
            split.drawn(Instant::now(), motion)
        });
        if gliding {
            window.request_animation_frame();
        }
        let (grip, bar) = (SPLIT_GRIP.to_pixels(rem), SPLIT_BAR.to_pixels(rem));
        let split = state.read(cx);
        let horizontal = split.axis() == SplitAxis::Horizontal;
        let laid_out = split.is_laid_out();
        let names: Vec<Option<SharedString>> = panes.iter().map(|(name, _)| name.clone()).collect();

        // Each pane: whether it takes the change of the room this frame, and
        // whether its content shows.
        let plans: Vec<(bool, bool)> = (0..count)
            .map(|pane| {
                let flexes = !split.is_collapsed(pane)
                    && (split.grows(pane) || (!laid_out && !split.has_size(pane)));
                (flexes, split.shows(pane, &drawn))
            })
            .collect();
        let room = split.room().max(1.);
        let mut along = 0.;
        let dividers: Vec<DividerPlan> = (0..count.saturating_sub(1))
            .map(|divider| {
                along += drawn.get(divider).copied().unwrap_or(0.);
                let centre = px(along) + LINE * divider as f32 + LINE / 2.;
                let primary = split.primary(divider);
                let size = f32::from(split.size(primary).unwrap_or_default());
                let percent = (size / room * 100.).round() as f64;
                let least = if split.collapsible(primary) {
                    0.
                } else {
                    (split.least(primary) / room * 100.).round().min(100.) as f64
                };
                let most = (split.most(primary).min(room) / room * 100.).round() as f64;
                let name = match names.get(primary).cloned().flatten() {
                    Some(pane) => ui_text!("split.resize", pane = pane),
                    None => ui_text!("split.divider"),
                };
                let value = if split.is_collapsed(primary) {
                    ui_text!("split.collapsed")
                } else {
                    format!("{percent}%").into()
                };
                DividerPlan {
                    divider,
                    horizontal,
                    start: centre - grip / 2.,
                    grip,
                    bar,
                    name,
                    value,
                    percent,
                    least,
                    most,
                    held: split.pressed() == Some(divider),
                }
            })
            .collect();
        let line = cx.theme().border;

        let mut children: Vec<AnyElement> = Vec::with_capacity(count * 2 + count);
        for (pane, ((name, child), (flexes, shows))) in panes.into_iter().zip(plans).enumerate() {
            let size = px(drawn.get(pane).copied().unwrap_or(0.));
            let body = div()
                .flex_shrink_0()
                .overflow_hidden()
                .tab_group()
                .tab_index(2 * pane as isize)
                .map(|this| {
                    if horizontal {
                        this.h_full().min_w_0()
                    } else {
                        this.w_full().min_h_0()
                    }
                })
                .map(|this| {
                    if flexes {
                        this.flex_grow(1.).flex_shrink(1.).flex_basis(size)
                    } else if horizontal {
                        this.flex_none().w(size)
                    } else {
                        this.flex_none().h(size)
                    }
                })
                .when(shows, |this| this.child(child));
            children.push(match name {
                Some(name) => body
                    .id((id.clone(), SharedString::from(format!("pane-{pane}"))))
                    .role(Role::Pane)
                    .aria_label(name)
                    .into_any_element(),
                None => body.into_any_element(),
            });
            if pane + 1 < count {
                children.push(
                    div()
                        .flex_none()
                        .bg(line)
                        .map(|this| {
                            if horizontal {
                                this.w(LINE).h_full()
                            } else {
                                this.h(LINE).w_full()
                            }
                        })
                        .into_any_element(),
                );
            }
        }
        for plan in dividers {
            children.push(divider(&id, &state, plan, window, cx));
        }

        let (measured, dragged) = (state.clone(), state.clone());
        let lines = LINE * count.saturating_sub(1) as f32;
        let mut root = div()
            .id(id)
            .relative()
            .flex()
            .map(|this| {
                if horizontal {
                    this.flex_row()
                } else {
                    this.flex_col()
                }
            })
            .size_full()
            .overflow_hidden()
            .tab_group()
            .on_prepaint(move |bounds, _, cx| {
                let length = if horizontal {
                    bounds.size.width
                } else {
                    bounds.size.height
                };
                measured.update(cx, |split, cx| {
                    if split.lay_out(length - lines) {
                        cx.notify();
                    }
                });
            })
            .on_drag_move::<DividerDrag>(move |event, _, cx| {
                let ours = event
                    .dragged_item()
                    .downcast_ref::<DividerDrag>()
                    .is_some_and(|drag| drag.split == dragged.entity_id());
                if !ours {
                    return;
                }
                let at = if horizontal {
                    event.event.position.x
                } else {
                    event.event.position.y
                };
                dragged.update(cx, |split, cx| {
                    let said = split.drag_to(at);
                    if !said.is_empty() {
                        for event in said {
                            cx.emit(event);
                        }
                        cx.notify();
                    }
                });
            })
            .children(children);
        root.style().refine(&style);
        root
    }
}

/// The divider `plan.divider`: a band wider than its hairline, laid over it,
/// that the pointer drags and the keyboard moves.
fn divider(
    split_id: &ElementId,
    state: &Entity<SplitState>,
    plan: DividerPlan,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (divider, horizontal, grip, bar) = (plan.divider, plan.horizontal, plan.grip, plan.bar);
    let id = Split::divider_id(split_id.clone(), divider);
    let (focus, ringed) = keyboard_focus(&id, window, cx);
    let inks = DividerInks::new(plan.held, ringed, cx);
    let radius = neo_look::radius_sm(cx);
    let (pressed, released, released_out, keyed) =
        (state.clone(), state.clone(), state.clone(), state.clone());
    let (increment, decrement, set) = (state.clone(), state.clone(), state.clone());
    let split = state.entity_id();
    let along = move |at: Point<Pixels>| if horizontal { at.x } else { at.y };
    let release = move |state: &Entity<SplitState>, cx: &mut App| {
        state.update(cx, |split, cx| {
            if split.pressed() == Some(divider) {
                for event in split.release() {
                    cx.emit(event);
                }
                cx.notify();
            }
        });
    };
    let step = move |window: &Window, large: bool| {
        if large { SPLIT_STEP_LARGE } else { SPLIT_STEP }.to_pixels(window.rem_size())
    };

    div()
        .id(id)
        .test_support()
        .track_focus(&focus.tab_index(2 * divider as isize + 1).tab_stop(true))
        .role(Role::Splitter)
        .aria_label(plan.name)
        .aria_orientation(if horizontal {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        })
        .aria_value(plan.value)
        .aria_numeric_value(plan.percent)
        .aria_min_numeric_value(plan.least)
        .aria_max_numeric_value(plan.most)
        .absolute()
        .occlude()
        .group(GRIP_GROUP)
        .rounded(radius)
        .map(|this| {
            if horizontal {
                this.top_0()
                    .bottom_0()
                    .left(plan.start)
                    .w(grip)
                    .cursor_col_resize()
            } else {
                this.left_0()
                    .right_0()
                    .top(plan.start)
                    .h(grip)
                    .cursor_row_resize()
            }
        })
        .child(
            div()
                .absolute()
                .rounded_full()
                .map(|this| {
                    if horizontal {
                        this.top_0().bottom_0().left((grip - bar) / 2.).w(bar)
                    } else {
                        this.left_0().right_0().top((grip - bar) / 2.).h(bar)
                    }
                })
                .map(|this| match inks.bar {
                    Some(colour) => this.bg(colour),
                    None => this.group_hover(GRIP_GROUP, move |style| style.bg(inks.hover)),
                }),
        )
        // A press on a divider leaves the focus where it was.
        .capture_any_mouse_down(|_, window, _| window.prevent_default())
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            cx.stop_propagation();
            if event.click_count >= 2 {
                let motion = neo_look::motion(cx);
                pressed.update(cx, |split, cx| {
                    split.release();
                    if let Some(pane) = split.toggle(divider, motion) {
                        let collapsed = split.is_collapsed(pane);
                        cx.emit(SplitEvent::Collapsed { pane, collapsed });
                        cx.emit(SplitEvent::Resized { divider });
                    }
                    cx.notify();
                });
                window.refresh();
            } else {
                let at = along(event.position);
                pressed.update(cx, |split, cx| {
                    split.press(divider, at);
                    cx.notify();
                });
            }
        })
        .on_drag(DividerDrag { split }, |_, _, _, cx| cx.new(|_| NoGhost))
        .on_mouse_up(MouseButton::Left, move |_, _, cx| release(&released, cx))
        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
            release(&released_out, cx)
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let keystroke = &event.keystroke;
            let modifiers = keystroke.modifiers;
            if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
                return;
            }
            let (back, on) = if horizontal {
                ("left", "right")
            } else {
                ("up", "down")
            };
            let by = step(window, modifiers.shift);
            let key = keystroke.key.as_str();
            let motion = neo_look::motion(cx);
            let handled = keyed.update(cx, |split, cx| {
                let moved = match key {
                    _ if key == back => split.step(divider, -f32::from(by)),
                    _ if key == on => split.step(divider, f32::from(by)),
                    "home" if !modifiers.shift => split.move_to_limit(divider, false),
                    "end" if !modifiers.shift => split.move_to_limit(divider, true),
                    "enter" if !modifiers.shift => {
                        if let Some(pane) = split.toggle(divider, motion) {
                            let collapsed = split.is_collapsed(pane);
                            cx.emit(SplitEvent::Collapsed { pane, collapsed });
                            true
                        } else {
                            false
                        }
                    }
                    _ => return false,
                };
                if moved {
                    cx.emit(SplitEvent::Resized { divider });
                    cx.notify();
                }
                true
            });
            if handled {
                cx.stop_propagation();
            }
        })
        .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
            let by = f32::from(step(window, false));
            nudge(&increment, divider, by, cx);
        })
        .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
            let by = f32::from(step(window, false));
            nudge(&decrement, divider, -by, cx);
        })
        .on_a11y_action(AccessibleAction::SetValue, move |data, _, cx| {
            let Some(accesskit::ActionData::NumericValue(to)) = data else {
                return;
            };
            let to = *to as f32;
            set.update(cx, |split, cx| {
                let was = split.is_collapsed(split.primary(divider));
                if split.set_percent(divider, to) {
                    let pane = split.primary(divider);
                    if split.is_collapsed(pane) != was {
                        let collapsed = !was;
                        cx.emit(SplitEvent::Collapsed { pane, collapsed });
                    }
                    cx.emit(SplitEvent::Resized { divider });
                    cx.notify();
                }
            });
        })
        // The one focus ring, on the band's edge, the hairline showing inside
        // it; drawn last, over the bar.
        .when(inks.ring.is_some(), |this| focus_ring(this, Ring::Edge, window, cx))
        .into_any_element()
}

/// A screen reader's Increment and Decrement: the divider's primary pane
/// grows or shrinks by `by`.
fn nudge(state: &Entity<SplitState>, divider: usize, by: f32, cx: &mut App) {
    state.update(cx, |split, cx| {
        let by = if split.primary(divider) == divider {
            by
        } else {
            -by
        };
        if split.step(divider, by) {
            cx.emit(SplitEvent::Resized { divider });
            cx.notify();
        }
    });
}
