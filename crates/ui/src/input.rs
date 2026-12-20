// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The text field of one line (`input.tsx`, and `input-group.tsx` when it
//! has something before or after the text) and of several (`textarea.tsx`),
//! with smooth `FAST` (`120ms ease_out_quint`) hover & focus border transitions.

use gpui_kit::assets::IconName;
use gpui_kit::base::input::{InputState, TextareaState};
use gpui_kit::base::{Button as BaseButton, Input as BaseInput, InputBase, Textarea as BaseTextarea};
use gpui_kit::component::{ActiveTheme as _, Icon, ThemeStyled as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CONTROL, CONTROL_SM, FAST, radius_control_sm, radius_lg, radius_sm};

use crate::motion::transition_color;

/// The frame both fields share: a rounded outline that smoothly transitions
/// its border between rest, hover, and focus.
fn frame(id: ElementId, focused: bool, window: &mut Window, cx: &mut App) -> InputBase {
    let hovered_state = window.use_keyed_state((id.clone(), "hover"), cx, |_, _| false);
    let is_hovered = *hovered_state.read(cx);

    let theme = cx.theme();
    let dark = theme.is_dark();
    let (foreground, input_edge, primary) = (theme.foreground, theme.input, theme.primary);

    let border_target = if focused {
        primary
    } else if is_hovered {
        foreground.opacity(if dark { 0.28 } else { 0.22 })
    } else {
        input_edge
    };
    let border_col = transition_color((id.clone(), "border"), border_target, FAST, window, cx);

    InputBase::new(id)
        .focused(focused)
        .w_full()
        .min_w_0()
        .flex()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(border_col)
        .when(dark, |this| this.bg(input_edge.opacity(0.3)))
        .px_3()
        .text_size(BODY)
        .line_height(relative(1.45))
        .text_color(foreground)
        .on_hover(move |hovered, _, cx| {
            hovered_state.update(cx, |h, cx| {
                if *h != *hovered {
                    *h = *hovered;
                    cx.notify();
                }
            });
        })
}

/// A field for one line of text.
#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    small: bool,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    cleanable: bool,
    style: StyleRefinement,
}

impl Input {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            small: false,
            prefix: None,
            suffix: None,
            cleanable: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// Something before the text, in the quiet colour: the glass of a search field.
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    /// Something after the text.
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    /// A cross at the end, while there is text, that takes it all away.
    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }
}

impl Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focused, filled) = {
            let state = self.state.read(cx);
            (
                state.focus_handle(cx).is_focused(window),
                !state.value().is_empty(),
            )
        };
        let theme = cx.theme();
        let (quiet, foreground, wash) = (theme.muted_foreground, theme.foreground, theme.muted);
        let entity = self.state.entity_id().as_u64();
        let clear = (self.cleanable && filled).then(|| {
            let state = self.state.clone();
            BaseButton::new(ElementId::NamedInteger("clear-field".into(), entity))
                .focusable(false)
                .size(rems(1.25))
                .flex_shrink_0()
                .rounded(radius_sm(cx))
                .text_color(quiet)
                .cursor_pointer()
                .hover(move |style| style.bg(wash).text_color(foreground))
                .child(Icon::new(IconName::X).size(rems(0.875)))
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, cx| {
                        state.clean(window, cx);
                        state.focus(window, cx);
                    });
                })
        });
        let small_radius = radius_control_sm(cx);
        let state_for_prefix = self.state.clone();
        let mut field = frame(
            ElementId::NamedInteger("field".into(), entity),
            focused,
            window,
            cx,
        )
        .h(if self.small { CONTROL_SM } else { CONTROL })
        .when(self.small, |this| this.rounded(small_radius).px(rems(0.625)))
        .items_center()
        .gap_2()
        .children(self.prefix.map(move |prefix| {
            div()
                .flex()
                .flex_shrink_0()
                .cursor_text()
                .text_color(quiet)
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    state_for_prefix.update(cx, |s, cx| s.focus(window, cx));
                })
                .child(prefix)
        }))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .items_center()
                .child(BaseInput::new(&self.state)),
        )
        .children(clear)
        .children(self.suffix);
        field.style().refine(&self.style);
        field.when(focused, |this| this.focus_ring_style(window, cx))
    }
}

/// A field for several lines of text.
#[derive(IntoElement)]
pub struct Textarea {
    state: Entity<TextareaState>,
    style: StyleRefinement,
}

impl Textarea {
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            state: state.clone(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for Textarea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let id = ElementId::NamedInteger("lines".into(), self.state.entity_id().as_u64());
        let mut field = frame(id, focused, window, cx)
            .min_h(rems(5.))
            .py_2()
            .child(BaseTextarea::new(&self.state));
        field.style().refine(&self.style);
        field.when(focused, |this| this.focus_ring_style(window, cx))
    }
}
