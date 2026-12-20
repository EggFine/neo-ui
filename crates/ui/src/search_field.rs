// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared toolbar and filter search field (`src/components/search-field.tsx`):
//! - Leading magnifying glass (or loading [`Spinner`])
//! - Optional item count (`"{total} items"` when idle, `"{shown} / {total}"` when filtered)
//! - Optional shortcut key cap (e.g. `"/"`, automatically hidden when focused or non-empty)
//! - Cleanable clear button (`X`) and `Escape` key handling using `InputState::clean`
//!   (never `set_value("")`, so `InputEvent::Change` subscribers always fire!).

use gpui_kit::assets::IconName;
use gpui_kit::base::input::InputState;
use gpui_kit::base::{Button as BaseButton, Input as BaseInput, InputBase};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, ThemeStyled as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{
    BODY, CONTROL, CONTROL_SM, FAST, TypeScale as _, radius_control_sm, radius_lg, radius_sm,
};
use rust_i18n::t;

use crate::kbd;
use crate::motion::transition_color;

/// Shared search box for toolbars, lists, and filter panels (`SearchField` in `src/components/search-field.tsx`).
#[derive(IntoElement)]
pub struct SearchField {
    state: Entity<InputState>,
    small: bool,
    loading: bool,
    total: Option<usize>,
    shown: Option<usize>,
    shortcut: Option<SharedString>,
    disabled: bool,
    style: StyleRefinement,
}

impl SearchField {
    /// Creates a toolbar-sized (`h-8`, `w-56 min-w-32` default) search field bound to `state`.
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            small: true,
            loading: false,
            total: None,
            shown: None,
            shortcut: None,
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    /// Toolbar size (`h-8`, the default).
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// Form size (`h-9`).
    pub fn medium(mut self) -> Self {
        self.small = false;
        self
    }

    /// Swaps the magnifying-glass icon for a spinner while results load.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Total items in the list (`"{total} 项" / "{total} items"` when unfiltered).
    pub fn total(mut self, total: usize) -> Self {
        self.total = Some(total);
        self
    }

    /// Filtered & total item counts (`"{shown} / {total}"` while searching or filtered,
    /// `"{total} 项" / "{total} items"` otherwise).
    pub fn counts(mut self, shown: usize, total: usize) -> Self {
        self.shown = Some(shown);
        self.total = Some(total);
        self
    }

    /// Shortcut key cap drawn when empty & unfocused (e.g. `"/"`).
    pub fn shortcut(mut self, key: impl Into<SharedString>) -> Self {
        self.shortcut = Some(key.into());
        self
    }

    /// Convenience for `.shortcut("/")`.
    pub fn slash_shortcut(self) -> Self {
        self.shortcut("/")
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for SearchField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SearchField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focused, value) = {
            let st = self.state.read(cx);
            (
                st.focus_handle(cx).is_focused(window),
                st.value().to_string(),
            )
        };
        let has_value = !value.is_empty();
        let show_clear = has_value && !self.disabled;
        let show_shortcut = self.shortcut.is_some() && !has_value && !focused && !self.disabled;

        let count_text = self.total.map(|total| {
            let is_filtered = self
                .shown
                .is_some_and(|shown| !value.trim().is_empty() || shown != total);
            match (is_filtered, self.shown) {
                (true, Some(shown)) => SharedString::from(format!("{shown} / {total}")),
                _ => SharedString::from(t!("search_field.items_total", total = total).into_owned()),
            }
        });

        let theme = cx.theme();
        let dark = theme.is_dark();
        let (quiet, foreground, wash, edge_rest, primary, bg_light) = (
            theme.muted_foreground,
            theme.foreground,
            theme.muted,
            theme.input,
            theme.primary,
            theme.background,
        );
        let entity_key = self.state.entity_id().as_u64();
        let field_id = ElementId::NamedInteger("search-field".into(), entity_key);

        let hovered_state =
            window.use_keyed_state((field_id.clone(), "hover"), cx, |_, _| false);
        let is_hovered = *hovered_state.read(cx);

        let border_target = if focused {
            primary
        } else if is_hovered && !self.disabled {
            foreground.opacity(if dark { 0.28 } else { 0.22 })
        } else {
            edge_rest
        };
        let border_col = transition_color(
            (field_id.clone(), "border"),
            border_target,
            FAST,
            window,
            cx,
        );

        let leading = if self.loading {
            Spinner::new().xsmall().color(quiet).into_any_element()
        } else {
            Icon::new(IconName::Search)
                .size(rems(0.9375))
                .text_color(quiet)
                .into_any_element()
        };

        let clear_btn = show_clear.then(|| {
            let state = self.state.clone();
            let clear_id = ElementId::NamedInteger("search-field-clear".into(), entity_key);
            let clear_tip = SharedString::from(t!("search_field.clear").into_owned());
            BaseButton::new(clear_id)
                .focusable(false)
                .size(rems(1.25))
                .flex_shrink_0()
                .rounded(radius_sm(cx))
                .text_color(quiet)
                .cursor_pointer()
                .hover(move |s| s.bg(wash).text_color(foreground))
                .tooltip(move |w, cx| Tooltip::new(clear_tip.clone()).build(w, cx))
                .child(Icon::new(IconName::X).size(rems(0.875)))
                .on_click(move |_, window, cx| {
                    state.update(cx, |st, cx| {
                        st.clean(window, cx);
                        st.focus(window, cx);
                    });
                })
        });

        let shortcut_cap = show_shortcut
            .then(|| self.shortcut.map(|key| kbd(key, cx)))
            .flatten();

        let count_el = count_text.map(|txt| {
            div()
                .flex_shrink_0()
                .whitespace_nowrap()
                .text_caption()
                .text_color(quiet)
                .child(txt)
        });

        let has_trailing = count_el.is_some() || shortcut_cap.is_some() || clear_btn.is_some();
        let trailing = has_trailing.then(|| {
            h_flex()
                .flex_shrink_0()
                .items_center()
                .gap(rems(0.375))
                .children(count_el)
                .children(shortcut_cap)
                .children(clear_btn)
        });

        let height = if self.small { CONTROL_SM } else { CONTROL };
        let radius = if self.small {
            radius_control_sm(cx)
        } else {
            radius_lg(cx)
        };
        let pad_x = if self.small { rems(0.625) } else { rems(0.75) };

        let state_for_esc = self.state.clone();
        let state_for_lead = self.state.clone();
        let disabled = self.disabled;

        let mut root = InputBase::new(field_id)
            .focused(focused)
            .disabled(disabled)
            .when(disabled, |d| {
                d.capture_any_mouse_down(|_, _, cx| cx.stop_propagation())
            })
            .w(rems(14.))
            .min_w(rems(8.))
            .h(height)
            .px(pad_x)
            .flex()
            .items_center()
            .gap_2()
            .rounded(radius)
            .border_1()
            .border_color(border_col)
            .when(dark, |d| d.bg(edge_rest.opacity(0.3)))
            .when(!dark, |d| d.bg(bg_light))
            .text_size(BODY)
            .line_height(relative(1.45))
            .text_color(foreground)
            .when(disabled, |d| d.opacity(0.5))
            .on_hover(move |hovered, _, cx| {
                hovered_state.update(cx, |h, cx| {
                    if *h != *hovered {
                        *h = *hovered;
                        if !disabled {
                            cx.notify();
                        }
                    }
                });
            })
            .when(!disabled, move |d| {
                d.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if ev.keystroke.key == "escape" && !ev.keystroke.modifiers.modified() {
                        let non_empty = !state_for_esc.read(cx).value().is_empty();
                        if non_empty {
                            cx.stop_propagation();
                            state_for_esc.update(cx, |st, cx| {
                                st.clean(window, cx);
                            });
                        } else {
                            window.blur(cx);
                        }
                    }
                })
            })
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .when(!disabled, move |d| {
                        d.cursor_text()
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                state_for_lead.update(cx, |s, cx| s.focus(window, cx));
                            })
                    })
                    .child(leading),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .child(BaseInput::new(&self.state)),
            )
            .children(trailing);

        root.style().refine(&self.style);
        root.when(focused && !disabled, |d| d.focus_ring_style(window, cx))
    }
}
