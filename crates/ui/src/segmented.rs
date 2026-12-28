// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A choice of one out of a few, side by side (`Segmented` and `Choice`):
//! - `Apart` & `Joined` (`toggle-group.tsx`), with `FAST` (`120ms ease_out_quint`)
//!   hover, press, and selection color micro-transitions.
//! - `Trough` (`tabs.tsx`), with a smoothly gliding lifted pill (`BASE = 180ms ease_out_quint`)
//!   that slides between segments without mount flash or idle frames.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{
    ElementExt as _, MotionStatus, ReducedMotion, Toggle, Transition, TransitionState,
};
use gpui_kit::component::{ActiveTheme as _, Selectable};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{
    BASE, BODY, CONTROL, CONTROL_SM, FAST, Motion, ease_out_quint, radius_control_sm, radius_lg,
    radius_md,
};

use crate::arrows::{Along, move_focus};
use crate::focus::{Ring, focus_ring};
use crate::motion::transition_color;
use crate::{keyboard_focus, mixed, tooltip};

type ChooseHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;
type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Apart,
    Joined,
    Trough,
}

#[derive(Default)]
struct TroughBounds {
    origin_x: Pixels,
    items: Vec<Bounds<Pixels>>,
}

impl TroughBounds {
    fn ensure_len(&mut self, len: usize) {
        if self.items.len() != len {
            self.items.resize(len, Bounds::default());
        }
    }
}

#[derive(Clone, Default)]
struct TroughPillState {
    prev_chosen: Option<usize>,
    sliding: bool,
    left: TransitionState<Pixels>,
    width: TransitionState<Pixels>,
}

fn resolve_trough_pill_duration(
    prev_chosen: Option<usize>,
    next_chosen: Option<usize>,
    was_sliding: bool,
    motion_mode: Motion,
) -> (Duration, bool) {
    if motion_mode != Motion::Full || next_chosen.is_none() {
        return (Duration::ZERO, false);
    }
    let switched = prev_chosen.is_some() && prev_chosen != next_chosen;
    if switched || was_sliding {
        (BASE, true)
    } else {
        (Duration::ZERO, false)
    }
}

#[derive(Clone, Copy, Default)]
struct ChoiceInteraction {
    hovered: bool,
    pressed: bool,
}

/// One out of several choices side by side, in one of three looks, each
/// for one kind of choice.
///
/// Which look picks what:
///
/// - **Joined** ([`Segmented::joined`]): one short value picked from two to
///   five short options that fit on one row, such as light or dark, or a
///   size. This is the look of a setting's value.
/// - **Trough** ([`Segmented::trough`]): only for switching what is shown
///   under it, such as views or panes, as tabs switch; never for a setting.
/// - **Apart**, the default: separate buttons that wrap, as [`Choice`]s
///   are. For many options, or options that may not fit one row, such as
///   colors or a long list of names. A choice that needs a handler or a
///   popover of its own, such as "Custom" after preset colors, is a
///   [`Choice`] put [`after`](Segmented::after) them.
///
/// Neighboring settings follow the same rule, so that the same kind of
/// choice looks the same on every page. Tab stops at each choice, and the
/// arrow keys move between them; Enter or Space chooses.
#[derive(IntoElement)]
pub struct Segmented {
    id: ElementId,
    choices: Vec<SharedString>,
    marks: Vec<Option<AnyElement>>,
    descriptions: Vec<Option<SharedString>>,
    chosen: Option<usize>,
    after: Vec<AnyElement>,
    shape: Shape,
    small: bool,
    dotted: bool,
    disabled: bool,
    on_click: Option<ChooseHandler>,
    style: StyleRefinement,
}

impl Segmented {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            choices: Vec::new(),
            marks: Vec::new(),
            descriptions: Vec::new(),
            chosen: Some(0),
            after: Vec::new(),
            shape: Shape::Apart,
            small: false,
            dotted: false,
            disabled: false,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn child(mut self, choice: impl Into<SharedString>) -> Self {
        self.choices.push(choice.into());
        self.marks.push(None);
        self.descriptions.push(None);
        self
    }

    pub fn child_with(mut self, mark: impl IntoElement, choice: impl Into<SharedString>) -> Self {
        self.choices.push(choice.into());
        self.marks.push(Some(mark.into_any_element()));
        self.descriptions.push(None);
        self
    }

    /// A note on the choice added last, shown in a tooltip while the
    /// pointer rests on it and read by a screen reader after its name: what
    /// it stands for, such as the path of an interpreter version. Before any
    /// choice is added it does nothing.
    ///
    /// ```
    /// use neo_ui::Segmented;
    ///
    /// let interpreter = Segmented::new("interpreter")
    ///     .child("Python 3.11")
    ///     .description("/usr/bin/python3.11")
    ///     .child("Python 3.12")
    ///     .description("/usr/bin/python3.12");
    /// # let _ = interpreter;
    /// ```
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        if let Some(last) = self.descriptions.last_mut() {
            *last = Some(description.into());
        }
        self
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn dotted(mut self) -> Self {
        self.dotted = true;
        self
    }

    pub fn selected_index(mut self, chosen: usize) -> Self {
        self.chosen = Some(chosen);
        self
    }

    pub fn unselected(mut self) -> Self {
        self.chosen = None;
        self
    }

    pub fn after(mut self, element: impl IntoElement) -> Self {
        self.after.push(element.into_any_element());
        self
    }

    /// Its choices joined in one outlined row: for one short value out of
    /// two to five short options, as a setting is.
    pub fn joined(mut self) -> Self {
        self.shape = Shape::Joined;
        self
    }

    /// Its choices in a trough, the chosen one lifted out of it, as tabs
    /// are: only for switching what is shown under it.
    pub fn trough(mut self) -> Self {
        self.shape = Shape::Trough;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for Segmented {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

// GPUI Kit 1.2's ToggleGroup makes all descendant toggles one Tab stop.
// Segmented keeps each choice (including a custom one added with after)
// reachable by Tab and handles the arrow keys for the preset choices.
fn choice_group(id: ElementId, focuses: Vec<FocusHandle>) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Toolbar)
        .aria_orientation(Orientation::Horizontal)
        .on_key_down(move |event, window, cx| {
            move_focus(&focuses, Along::Row, event, window, cx);
        })
        .flex()
        .flex_shrink_0()
        .items_center()
}

impl Segmented {
    /// The trough and its smoothly sliding lifted selection pill.
    fn render_trough(self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let theme = cx.theme();
        let dark = theme.is_dark();
        let (foreground, background, trough) = (theme.foreground, theme.background, theme.muted);
        let quiet = if dark {
            theme.muted_foreground
        } else {
            foreground.opacity(0.65)
        };
        let (lifted, lifted_edge) = if dark {
            (theme.input.opacity(0.3), theme.input)
        } else {
            (background, gpui_kit::transparent_black())
        };
        let (outer, inner) = (radius_lg(cx), radius_md(cx));
        let clear = gpui_kit::transparent_black();

        let count = self.choices.len();
        let measured_rc: Rc<RefCell<TroughBounds>> = window
            .use_keyed_state((self.id.clone(), "trough-bounds"), cx, |_, _| {
                Rc::new(RefCell::new(TroughBounds::default()))
            })
            .read(cx)
            .clone();
        measured_rc.borrow_mut().ensure_len(count);

        let pill_state = window.use_keyed_state((self.id.clone(), "trough-pill"), cx, |_, _| {
            TroughPillState::default()
        });

        let chosen = self.chosen;
        let motion_mode = neo_look::motion(cx);

        let measured_pill = chosen.and_then(|ix| {
            let m = measured_rc.borrow();
            let b = m.items.get(ix).copied()?;
            if b.size.width <= px(0.) {
                return None;
            }
            Some((b.origin.x - m.origin_x, b.size.width))
        });

        let sliding_pill = measured_pill.map(|(to_left, to_width)| {
            let st = pill_state.read(cx).clone();
            let (dur, active_slide) =
                resolve_trough_pill_duration(st.prev_chosen, chosen, st.sliding, motion_mode);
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
            if st.prev_chosen != chosen || st.sliding != next_sliding {
                pill_state.update(cx, |s, _| {
                    s.prev_chosen = chosen;
                    s.sliding = next_sliding;
                });
            }
            div()
                .absolute()
                .top_1()
                .bottom_1()
                .left(left_sample.value)
                .w(width_sample.value)
                .rounded(inner)
                .border_1()
                .border_color(lifted_edge)
                .bg(lifted)
                .shadow_xs()
                .into_any_element()
        });
        let fallback_inline_pill = sliding_pill.is_none();

        let on_click = self.on_click;
        let disabled = self.disabled;
        let mut choices = Vec::with_capacity(count);
        let mut focuses = Vec::with_capacity(count);

        let described = self
            .choices
            .into_iter()
            .zip(self.marks)
            .zip(self.descriptions);
        for (place, ((choice, mark), description)) in described.enumerate() {
            let is_chosen = Some(place) == chosen;
            let on_click = on_click.clone();
            let id = segment_id(&self.id, place);
            let (focus, ringed) = keyboard_focus(&id, window, cx);
            focuses.push(focus.clone());
            let has_label = !choice.is_empty();
            let has_mark = mark.is_some();

            let hover_state = window.use_keyed_state((id.clone(), "hover"), cx, |_, _| false);
            let is_hovered = *hover_state.read(cx);

            let hover_wash_target = if !is_chosen && is_hovered && !disabled {
                background.opacity(0.5)
            } else if is_chosen && fallback_inline_pill {
                lifted
            } else {
                clear
            };
            let item_bg = transition_color((id.clone(), "bg"), hover_wash_target, FAST, window, cx);

            let fg_target = if is_chosen || (is_hovered && !disabled) {
                foreground
            } else {
                quiet
            };
            let item_fg = transition_color((id.clone(), "fg"), fg_target, FAST, window, cx);

            let measured_for_item = measured_rc.clone();
            let toggle_el = Toggle::new(id)
                .track_focus(&focus)
                .pressed(is_chosen)
                .disabled(disabled)
                .relative()
                .flex()
                .w_full()
                .h_full()
                .items_center()
                .justify_center()
                .when(has_mark && has_label, |t| t.gap(rems(0.375)))
                .px_3()
                .rounded(inner)
                .border_1()
                .border_color(if is_chosen && fallback_inline_pill {
                    lifted_edge
                } else {
                    clear
                })
                .bg(item_bg)
                .text_size(BODY)
                .line_height(relative(1.45))
                .font_weight(FontWeight::MEDIUM)
                .text_color(item_fg)
                .whitespace_nowrap()
                .map(|t| if disabled { t.opacity(0.5) } else { t.cursor_pointer() })
                .on_hover(move |hovered, _, cx| {
                    hover_state.update(cx, |h, cx| {
                        if *h != *hovered {
                            *h = *hovered;
                            if !disabled {
                                cx.notify();
                            }
                        }
                    });
                })
                .on_change(move |_, _, window, cx| {
                    if let Some(on_click) = &on_click {
                        on_click(&place, window, cx);
                    }
                })
                .when(has_label, |t| t.accessibility_label(choice.clone()))
                .map(|t| described_by(t, description))
                .children(mark)
                .when(has_label, |t| t.child(choice))
                // On the segment's own edge, where the sliding thumb's border
                // is, so that no faint border shows inside the ring.
                .when(ringed, |this| focus_ring(this, Ring::Edge, window, cx));

            choices.push(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .on_prepaint(move |bounds, _, _| {
                        if let Some(slot) = measured_for_item.borrow_mut().items.get_mut(place) {
                            *slot = bounds;
                        }
                    })
                    .child(toggle_el),
            );
        }

        let measured_for_group = measured_rc;
        let mut group = choice_group(self.id, focuses)
            .relative()
            .h(if self.small { CONTROL_SM } else { rems(2.375) })
            .p_1()
            .rounded(outer)
            .bg(trough)
            .on_prepaint(move |bounds, _, _| {
                measured_for_group.borrow_mut().origin_x = bounds.origin.x;
            })
            .children(sliding_pill)
            .children(choices)
            .children(self.after);
        group.style().refine(&self.style);
        group
    }
}

impl RenderOnce for Segmented {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.shape == Shape::Trough {
            return self.render_trough(window, cx);
        }
        let (small, disabled) = (self.small, self.disabled);
        let (apart, end) = (
            if small {
                radius_control_sm(cx)
            } else {
                radius_lg(cx)
            },
            radius_lg(cx),
        );
        let on_click = self.on_click;
        let (chosen, joined) = (self.chosen, self.shape == Shape::Joined);
        let fill_joined = joined && self.style.size.width.is_some();
        let last = self.choices.len().saturating_sub(1);
        let mut choices = Vec::with_capacity(self.choices.len());
        let mut focuses = Vec::with_capacity(self.choices.len());
        let described = self
            .choices
            .into_iter()
            .zip(self.marks)
            .zip(self.descriptions);
        for (place, ((choice, mark), description)) in described.enumerate() {
            let on_click = on_click.clone();
            let id = segment_id(&self.id, place);
            let (focus, ringed) = keyboard_focus(&id, window, cx);
            focuses.push(focus.clone());
            let has_label = !choice.is_empty();
            let has_mark = mark.is_some();
            let shape = Outline {
                radius: if joined { end } else { apart },
                round_left: !joined || place == 0,
                round_right: !joined || place == last,
                joined_after: joined && place > 0,
                fill: fill_joined,
                pad: match (joined, fill_joined, small || self.dotted) {
                    (true, true, true) => 0.375,
                    (true, _, _) => 0.5,
                    (false, _, true) => 0.625,
                    (false, _, false) => 0.75,
                },
            };
            choices.push(
                toggle(
                    ToggleSpec {
                        id,
                        chosen: Some(place) == chosen,
                        small,
                        disabled,
                        shape,
                        gapped: has_mark && has_label,
                        focus: &focus,
                    },
                    window,
                    cx,
                )
                .on_change(move |_, _, window, cx| {
                    if let Some(on_click) = &on_click {
                        on_click(&place, window, cx);
                    }
                })
                .when(has_label, |this| this.accessibility_label(choice.clone()))
                .map(|this| described_by(this, description))
                .children(mark)
                .when(has_label, |this| this.child(choice))
                .when(ringed, |this| focus_ring(this, Ring::Edge, window, cx)),
            );
        }
        let mut group = choice_group(self.id, focuses)
            .when(!joined, |this| this.flex_wrap().gap(rems(0.375)))
            .children(choices)
            .children(self.after);
        group.style().refine(&self.style);
        group
    }
}

/// `choice` with `description` in a tooltip and read after its name, when
/// it has one.
fn described_by(choice: Toggle, description: Option<SharedString>) -> Toggle {
    match description {
        Some(description) => choice
            .aria_description(description.clone())
            .tooltip(tooltip(description)),
        None => choice,
    }
}

fn segment_id(group_id: &ElementId, place: usize) -> ElementId {
    const SLOTS: [&str; 16] = [
        "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15",
    ];
    let slot: SharedString = match SLOTS.get(place) {
        Some(&s) => SharedString::new_static(s),
        None => place.to_string().into(),
    };
    ElementId::from((group_id.clone(), slot))
}

#[derive(Clone, Copy)]
struct Outline {
    radius: Pixels,
    round_left: bool,
    round_right: bool,
    joined_after: bool,
    fill: bool,
    pad: f32,
}

struct ToggleSpec<'a> {
    id: ElementId,
    chosen: bool,
    small: bool,
    disabled: bool,
    shape: Outline,
    gapped: bool,
    focus: &'a FocusHandle,
}

fn toggle(spec: ToggleSpec<'_>, window: &mut Window, cx: &mut App) -> Toggle {
    let ToggleSpec {
        id,
        chosen,
        small,
        disabled,
        shape,
        gapped,
        focus,
    } = spec;
    let ix_state = window.use_keyed_state((id.clone(), "ix"), cx, |_, _| ChoiceInteraction::default());
    let snap = *ix_state.read(cx);

    let theme = cx.theme();
    let (foreground, muted, quiet, edge) = (
        theme.foreground,
        theme.muted,
        theme.muted_foreground,
        theme.input,
    );
    let pressed_muted = mixed(foreground, 0.06, muted);
    let (primary, chosen_edge) = (theme.primary, theme.primary.opacity(0.4));
    let (chosen_fill, chosen_fill_hover) = (theme.primary.opacity(0.1), theme.primary.opacity(0.15));
    let clear = gpui_kit::transparent_black();

    let (bg_target, fg_target, ring_target) = if disabled {
        (
            if chosen { chosen_fill } else { clear },
            if chosen { primary } else { quiet },
            if chosen { chosen_edge } else { clear },
        )
    } else if chosen {
        (
            if snap.hovered { chosen_fill_hover } else { chosen_fill },
            primary,
            chosen_edge,
        )
    } else if snap.pressed {
        (pressed_muted, foreground, clear)
    } else if snap.hovered {
        (muted, foreground, clear)
    } else {
        (clear, quiet, clear)
    };

    let bg_col = transition_color((id.clone(), "bg"), bg_target, FAST, window, cx);
    let fg_col = transition_color((id.clone(), "fg"), fg_target, FAST, window, cx);
    let ring_col = transition_color((id.clone(), "ring"), ring_target, FAST, window, cx);

    let height = if small { CONTROL_SM } else { CONTROL };
    let Outline {
        radius,
        round_left,
        round_right,
        joined_after,
        fill,
        pad,
    } = shape;
    let within = (radius - px(1.)).max(px(0.));

    let ix_hover = ix_state.clone();
    let ix_down = ix_state.clone();
    let ix_up = ix_state;

    Toggle::new(id)
        .track_focus(focus)
        .pressed(chosen)
        .disabled(disabled)
        .relative()
        .h(height)
        .when(fill, |this| this.flex_1().min_w_0())
        .when(!fill, |this| this.min_w(height).flex_shrink_0())
        .px(rems(pad))
        .flex()
        .items_center()
        .justify_center()
        .when(gapped, |this| this.gap(rems(0.375)))
        .border_1()
        .when(joined_after, |this| this.border_l_0())
        .border_color(edge)
        .bg(bg_col)
        .when(round_left, |this| this.rounded_l(radius))
        .when(round_right, |this| this.rounded_r(radius))
        .text_size(BODY)
        .line_height(relative(1.45))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg_col)
        .whitespace_nowrap()
        .map(|this| if disabled { this.opacity(0.5) } else { this.cursor_pointer() })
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
        .when(!disabled, move |this| {
            this.on_mouse_down(MouseButton::Left, move |_, _, cx| {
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
        .when(Rgba::from(ring_col).a > 1e-3, |this| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .border_1()
                    .border_color(ring_col)
                    .when(round_left, |this| this.rounded_l(within))
                    .when(round_right, |this| this.rounded_r(within)),
            )
        })
}

/// One choice on its own, drawn as an apart [`Segmented`]'s are: separate
/// buttons that wrap, for many options or options that may not fit one row
/// (colors, a long list of names), or one choice with a handler or a
/// popover of its own, such as "Custom" after preset colors. It can open a
/// popover.
///
/// One short value out of two to five options is a joined [`Segmented`],
/// and switching what is shown under the choices is a trough one: see
/// [`Segmented`] for the rule.
#[derive(IntoElement)]
pub struct Choice {
    id: ElementId,
    label: SharedString,
    mark: Option<AnyElement>,
    description: Option<SharedString>,
    chosen: bool,
    small: bool,
    dotted: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl Choice {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            mark: None,
            description: None,
            chosen: false,
            small: false,
            dotted: false,
            disabled: false,
            on_click: None,
        }
    }

    /// Called when it is pressed, by the pointer or by `Enter` or `Space`
    /// while it has the focus, chosen already or not. A disabled choice is
    /// not pressed.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn mark(mut self, mark: impl IntoElement) -> Self {
        self.mark = Some(mark.into_any_element());
        self
    }

    pub fn dot(mut self, dot: impl IntoElement) -> Self {
        self.dotted = true;
        self.mark(dot)
    }

    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }

    /// A note shown in a tooltip while the pointer rests on it and read by
    /// a screen reader after its name: what it stands for, such as the path
    /// of an interpreter version.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for Choice {
    fn selected(self, _: bool) -> Self {
        self
    }

    fn is_selected(&self) -> bool {
        self.chosen
    }
}

impl RenderOnce for Choice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focus, ringed) = keyboard_focus(&self.id, window, cx);
        let shape = Outline {
            radius: if self.small {
                radius_control_sm(cx)
            } else {
                radius_lg(cx)
            },
            round_left: true,
            round_right: true,
            joined_after: false,
            fill: false,
            pad: if self.small || self.dotted { 0.625 } else { 0.75 },
        };
        let has_label = !self.label.is_empty();
        let has_mark = self.mark.is_some();
        toggle(
            ToggleSpec {
                id: self.id,
                chosen: self.chosen,
                small: self.small,
                disabled: self.disabled,
                shape,
                gapped: has_mark && has_label,
                focus: &focus,
            },
            window,
            cx,
        )
        .when_some(self.on_click, |this, on_click| {
            this.on_change(move |_, event, window, cx| on_click(event, window, cx))
        })
        .when(has_label, |this| this.accessibility_label(self.label.clone()))
        .map(|this| described_by(this, self.description))
        .children(self.mark)
        .when(has_label, |this| this.child(self.label))
        .when(ringed, |this| focus_ring(this, Ring::Edge, window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[::core::prelude::v1::test]
    fn segment_id_is_distinct_across_icon_only_indices() {
        let group = ElementId::from("browse-view-modes");
        let ids: Vec<ElementId> = (0..4).map(|place| segment_id(&group, place)).collect();
        let unique: HashSet<&ElementId> = ids.iter().collect();
        assert_eq!(unique.len(), 4, "icon-only segments at 0..4 must not collide");

        let other_group = ElementId::from("browse-paging-modes");
        assert_ne!(
            segment_id(&group, 0),
            segment_id(&other_group, 0),
            "segments in different groups must have distinct ElementIds"
        );
        assert_eq!(
            segment_id(&group, 2),
            segment_id(&group, 2),
            "segment_id must be deterministic across frames"
        );
    }

    #[::core::prelude::v1::test]
    fn trough_pill_duration_persists_until_settled_and_retargets_smoothly() {
        assert_eq!(
            resolve_trough_pill_duration(None, Some(0), false, Motion::Full),
            (Duration::ZERO, false)
        );
        assert_eq!(
            resolve_trough_pill_duration(Some(0), Some(1), false, Motion::Full),
            (BASE, true)
        );
        assert_eq!(
            resolve_trough_pill_duration(Some(1), Some(1), true, Motion::Full),
            (BASE, true)
        );
        assert_eq!(
            resolve_trough_pill_duration(Some(1), Some(1), false, Motion::Full),
            (Duration::ZERO, false)
        );
        assert_eq!(
            resolve_trough_pill_duration(Some(0), Some(1), true, Motion::Reduced),
            (Duration::ZERO, false)
        );
    }
}

// Kept apart from `tests`: its glob import brings in GPUI's `test` attribute,
// so the `#[test]` that `#[gpui_kit::test]` expands to would expand again.
#[cfg(test)]
mod names {
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Bounds, Context, ElementId, IntoElement, ParentElement, Render, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{Choice, Segmented, segment_id};

    struct Choices;

    impl Render for Choices {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    Segmented::new("orientation")
                        .child("纵向")
                        .child("横向")
                        .selected_index(0),
                )
                .child(
                    Segmented::new("view")
                        .trough()
                        .child("列表")
                        .child("网格")
                        .selected_index(1),
                )
                .child(Choice::new("density", "紧凑"))
        }
    }

    #[gpui_kit::test]
    async fn every_choice_is_named_by_its_text(cx: &mut TestAppContext) {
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
                            size(px(640.), px(320.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Choices),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            for (group, place, said) in [
                ("orientation", 0, "纵向"),
                ("orientation", 1, "横向"),
                ("view", 0, "列表"),
                ("view", 1, "网格"),
            ] {
                let segment = window.find_by_label(said);
                assert_eq!(
                    segment.path().last(),
                    Some(&segment_id(&ElementId::from(group), place)),
                    "{said} names segment {place} of {group}"
                );
            }
            assert_eq!(window.find("density").label(), Some("紧凑"));
        })
        .expect("window is open");
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod keys {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, ElementId, IntoElement, ParentElement,
        Render, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{Segmented, segment_id};

    /// Both shapes, and the choices made in them.
    struct Choices {
        chose: Rc<RefCell<Vec<(&'static str, usize)>>>,
    }

    impl Render for Choices {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (apart, trough) = (self.chose.clone(), self.chose.clone());
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    Segmented::new("orientation")
                        .child("纵向")
                        .child("横向")
                        .child("自动")
                        .on_click(move |place, _, _| {
                            apart.borrow_mut().push(("orientation", *place))
                        }),
                )
                .child(
                    Segmented::new("view")
                        .trough()
                        .child("列表")
                        .child("网格")
                        .on_click(move |place, _, _| trough.borrow_mut().push(("view", *place))),
                )
        }
    }

    fn focused(
        group: &'static str,
        place: usize,
        window: AnyWindowHandle,
        cx: &mut TestAppContext,
    ) -> bool {
        let id = segment_id(&ElementId::from(group), place);
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.find(id).focused() == Some(true)
        })
        .expect("window is open")
    }

    fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .expect("window is open");
        cx.run_until_parked();
    }

    #[gpui_kit::test]
    async fn the_arrow_keys_move_between_the_choices(cx: &mut TestAppContext) {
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
                            size(px(640.), px(320.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| Choices { chose: log }),
                )
            })
            .await
            .expect("open test window");
        press("tab", window, cx);
        assert!(focused("orientation", 0, window, cx));
        press("right", window, cx);
        assert!(focused("orientation", 1, window, cx));
        press("left", window, cx);
        press("left", window, cx);
        assert!(
            focused("orientation", 2, window, cx),
            "round from the start"
        );
        assert!(chose.borrow().is_empty(), "moving chooses nothing");
        press("space", window, cx);
        press("home", window, cx);
        assert!(focused("orientation", 0, window, cx));
        // Each choice is still a stop for Tab, and the trough moves the same.
        for place in 1..3 {
            press("tab", window, cx);
            assert!(focused("orientation", place, window, cx));
        }
        press("tab", window, cx);
        assert!(focused("view", 0, window, cx));
        press("tab", window, cx);
        assert!(focused("view", 1, window, cx));
        press("shift-tab", window, cx);
        assert!(focused("view", 0, window, cx));
        press("end", window, cx);
        assert!(focused("view", 1, window, cx));
        // In the trough the ring is on the segment's own edge, where the
        // sliding thumb's border is, not off it with that border inside.
        let segment = cx
            .update_window(window, |_, window, _| {
                window.find(segment_id(&ElementId::from("view"), 1)).bounds()
            })
            .expect("window is open");
        let ring = gpui_kit::VisualTestContext::from_window(window, cx)
            .debug_bounds("neo-focus-ring")
            .expect("the segment wears the ring");
        let near = |a: gpui_kit::Pixels, b: gpui_kit::Pixels| (a - b).abs() < px(0.5);
        assert!(
            near(ring.left(), segment.left())
                && near(ring.top(), segment.top())
                && near(ring.right(), segment.right())
                && near(ring.bottom(), segment.bottom()),
            "the ring {ring:?} is on the segment's edge {segment:?}"
        );
        press("enter", window, cx);
        assert_eq!(*chose.borrow(), [("orientation", 2), ("view", 1)]);
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod described {
    use std::time::Duration;

    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, ElementId, IntoElement, ParentElement,
        Render, Role, Styled, TestAppContext, VisualTestContext, Window, WindowBounds,
        WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{Choice, Segmented, segment_id};

    const PYTHON_311: &str = "/usr/bin/python3.11";
    const PYTHON_312: &str = "/usr/bin/python3.12";

    /// A joined choice with a note on each but the last, a trough with a
    /// note on its second, and a choice of its own with one and without.
    struct Described;

    impl Render for Described {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .p_4()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    Segmented::new("interpreter")
                        .joined()
                        .description("before any choice, nothing")
                        .child("Python 3.11")
                        .description(PYTHON_311)
                        .child("Python 3.12")
                        .description(PYTHON_312)
                        .child("自动"),
                )
                .child(
                    Segmented::new("pane")
                        .trough()
                        .child("文件")
                        .child("日志")
                        .description("最近 100 行"),
                )
                .child(Choice::new("system-python", "系统").description("/usr/bin/python3"))
                .child(Choice::new("plain", "默认"))
        }
    }

    async fn open(cx: &mut TestAppContext) -> AnyWindowHandle {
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
                            size(px(640.), px(320.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Described),
                )
            })
            .await
            .expect("open test window");
        window
    }

    fn segment(group: &'static str, place: usize) -> ElementId {
        segment_id(&ElementId::from(group), place)
    }

    #[gpui_kit::test]
    async fn a_choice_is_described_by_its_note_and_one_without_is_not(cx: &mut TestAppContext) {
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let said = |id: ElementId| {
                let found = window.find(id);
                (
                    found.label().map(str::to_owned),
                    found.description().map(str::to_owned),
                )
            };
            let note = |text: &str| Some(text.to_owned());
            assert_eq!(
                said(segment("interpreter", 0)),
                (note("Python 3.11"), note(PYTHON_311))
            );
            assert_eq!(
                said(segment("interpreter", 1)),
                (note("Python 3.12"), note(PYTHON_312))
            );
            assert_eq!(said(segment("interpreter", 2)), (note("自动"), None));
            assert_eq!(said(segment("pane", 0)), (note("文件"), None));
            assert_eq!(
                said(segment("pane", 1)),
                (note("日志"), note("最近 100 行"))
            );
            assert_eq!(
                said("system-python".into()),
                (note("系统"), note("/usr/bin/python3"))
            );
            assert_eq!(said("plain".into()), (note("默认"), None));
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn a_screen_reader_hears_the_note_after_the_name(cx: &mut TestAppContext) {
        let window = open(cx).await;
        let mut reader = VisualTestContext::from_window(window, cx);
        reader.simulate_accessibility_activation();
        for _ in 0..3 {
            reader.update(|window, cx| window.draw(cx).clear(cx));
            reader.run_until_parked();
        }
        let tree = reader
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("accessibility tree");
        let button = |said: &str| {
            tree.split("\"aria\"")
                .find(|node| {
                    node.contains("\"role\": \"Button\"")
                        && node.contains(&format!("\"label\": \"{said}\""))
                })
                .unwrap_or_else(|| panic!("{said} is in the tree: {tree}"))
                .to_owned()
        };
        assert!(
            button("Python 3.11").contains(&format!("\"description\": \"{PYTHON_311}\"")),
            "{tree}"
        );
        assert!(
            button("日志").contains("\"description\": \"最近 100 行\""),
            "{tree}"
        );
        assert!(
            !button("自动").contains("\"description\""),
            "a choice without a note has no description: {tree}"
        );
        assert!(!button("默认").contains("\"description\""), "{tree}");
    }

    #[gpui_kit::test]
    async fn the_note_shows_in_neo_uis_tooltip_on_hover(cx: &mut TestAppContext) {
        let window = open(cx).await;
        for (target, said) in [
            (segment("interpreter", 1), Some(PYTHON_312)),
            ("system-python".into(), Some("/usr/bin/python3")),
            ("plain".into(), None),
        ] {
            cx.update_window(window, |_, window, cx| {
                window.render_frame(cx);
                window.hover(target.clone(), cx);
            })
            .expect("window is open");
            cx.executor().advance_clock(Duration::from_millis(600));
            for _ in 0..3 {
                cx.update_window(window, |_, window, cx| window.render_frame(cx))
                    .expect("window is open");
                cx.run_until_parked();
            }
            cx.update_window(window, |_, window, _| match said {
                Some(said) => {
                    let note = window.find("neo-tooltip");
                    assert_eq!(note.role(), Some(Role::Tooltip));
                    assert_eq!(note.label(), Some(said));
                }
                None => assert!(
                    window.try_find("neo-tooltip").is_none(),
                    "no tooltip on {target:?}"
                ),
            })
            .expect("window is open");
        }
    }
}
