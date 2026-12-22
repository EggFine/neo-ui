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
use gpui_kit::base::input::{InputAccessibility, InputState};
use gpui_kit::base::{Button as BaseButton, Input as BaseInput, InputBase, RoleOverride};
use gpui_kit::component::{ActiveTheme as _, Icon, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{
    BODY, CONTROL, CONTROL_SM, FAST, FIELD_ICON, TypeScale as _, radius_control_sm, radius_lg,
    radius_sm,
};
use rust_i18n::t;

use crate::focus::field_focus;
use crate::input::field_accessibility;
use crate::kbd;
use crate::motion::transition_color;
use crate::{Spinner, Tooltip};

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
    /// What assistive technology calls it, when not its placeholder.
    said: Option<SharedString>,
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
            said: None,
            style: StyleRefinement::default(),
        }
    }

    /// The name a screen reader gives the field. Without it the field is
    /// named by its placeholder, or, with none, "Search": give one that says
    /// what is searched, such as "Search documents".
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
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

impl crate::FieldControl for SearchField {
    fn label_from_field(mut self, label: SharedString) -> Self {
        self.said.get_or_insert(label);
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
        let said = self.said.clone();
        let turned_off = self.disabled;
        let name = self.state.update(cx, |state, _| {
            let presentation = state.presentation();
            let fallback = presentation
                .placeholder()
                .is_empty()
                .then(|| SharedString::from(t!("search_field.placeholder").into_owned()));
            let accessibility =
                field_accessibility(&presentation, Role::SearchInput, said.or(fallback));
            let name = accessibility.label().cloned();
            // Turned off, the text in it is out of reach: the frame alone is
            // reported, and reported as turned off.
            state.set_accessibility(if turned_off {
                InputAccessibility::new(None)
            } else {
                accessibility
            });
            name
        });
        let has_value = !value.is_empty();
        let show_clear = has_value && !self.disabled;
        let show_shortcut = self.shortcut.is_some() && !has_value && !focused && !self.disabled;

        let count_text = self.total.map(|total| {
            let is_filtered = self
                .shown
                .is_some_and(|shown| !value.trim().is_empty() || shown != total);
            count_text(total, self.shown.filter(|_| is_filtered))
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
            Spinner::new((field_id.clone(), "spinner"))
                .xsmall()
                .color(quiet)
                .into_any_element()
        } else {
            Icon::new(IconName::Search)
                .size(FIELD_ICON)
                .text_color(quiet)
                .into_any_element()
        };

        let clear_btn = show_clear.then(|| {
            let state = self.state.clone();
            let clear_id = ElementId::NamedInteger("search-field-clear".into(), entity_key);
            let clear_tip = crate::with_shortcut(t!("search_field.clear"), "Esc");
            BaseButton::new(clear_id)
                .accessibility_label(SharedString::from(t!("a11y.clear_search").into_owned()))
                .aria_keyshortcuts("Escape")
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

        let focus_key = (field_id.clone(), "focus");
        let mut root = InputBase::new(field_id)
            .map(|frame| {
                if disabled {
                    frame
                        .role(Role::SearchInput)
                        .when_some(name, |frame, name| frame.accessibility_label(name))
                } else {
                    // The text inside speaks for the field; the frame says
                    // nothing of its own.
                    frame.role(RoleOverride::Presentational)
                }
            })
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

        // A border the app coloured keeps its colour with the focus.
        let edge = self.style.border_color;
        root.style().refine(&self.style);
        field_focus(root, focus_key, focused && !disabled, edge, window, cx)
    }
}

/// What the field says of the list: `"1 item"`, `"12,345 items"`, or
/// `"3 / 1,200"` while a search or filter shows only some.
fn count_text(total: usize, shown: Option<usize>) -> SharedString {
    let thousands = |count: usize| crate::format::format_thousands(count as u64);
    match shown {
        Some(shown) => SharedString::from(format!("{} / {}", thousands(shown), thousands(total))),
        None if total == 1 => SharedString::from(t!("search_field.items_one").into_owned()),
        None => SharedString::from(
            t!("search_field.items_total", total = thousands(total)).into_owned(),
        ),
    }
}

#[cfg(test)]
mod count {
    use super::count_text;

    #[::core::prelude::v1::test]
    fn the_count_reads_naturally_for_one_and_for_thousands() {
        let locale = crate::test_locale("en");
        assert_eq!(count_text(1, None).as_ref(), "1 item");
        assert_eq!(count_text(12_345, None).as_ref(), "12,345 items");
        assert_eq!(count_text(1_200, Some(3)).as_ref(), "3 / 1,200");
        locale.set("zh-CN");
        assert_eq!(count_text(1, None).as_ref(), "1 项");
        assert_eq!(count_text(12_345, None).as_ref(), "12,345 项");
    }
}

#[cfg(test)]
mod names {
    use gpui_kit::base::input::InputState;
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Bounds, Context, ElementId, Entity, IntoElement, ParentElement, Render, Role,
        Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::SearchField;

    struct Searches {
        hinted: Entity<InputState>,
        bare: Entity<InputState>,
        named: Entity<InputState>,
        off: Entity<InputState>,
    }

    impl Searches {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            Self {
                hinted: cx.new(|cx| InputState::new(window, cx).placeholder("搜索组件")),
                bare: cx.new(|cx| InputState::new(window, cx).default_value("按钮")),
                named: cx.new(|cx| InputState::new(window, cx)),
                off: cx.new(|cx| InputState::new(window, cx).placeholder("搜索日志")),
            }
        }
    }

    impl Render for Searches {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(SearchField::new(&self.hinted).counts(8, 24))
                .child(SearchField::new(&self.bare))
                .child(
                    SearchField::new(&self.named)
                        .accessibility_label("搜索文档")
                        .loading(true),
                )
                .child(SearchField::new(&self.off).disabled(true))
        }
    }

    fn frame(state: &Entity<InputState>) -> ElementId {
        ElementId::NamedInteger("search-field".into(), state.entity_id().as_u64())
    }

    #[gpui_kit::test]
    async fn a_search_field_says_what_it_searches(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let (window, searches) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(480.), px(320.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| cx.new(|cx| Searches::new(window, cx)),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let (hinted, bare, named, off) = {
                let searches = searches.read(cx);
                (
                    searches.hinted.clone(),
                    searches.bare.clone(),
                    searches.named.clone(),
                    searches.off.clone(),
                )
            };

            let hinted_field = window.find_by_label("搜索组件");
            assert_eq!(hinted_field.role(), Some(Role::SearchInput));
            assert_eq!(window.find(frame(&hinted)).role(), None);

            // With nothing to go by it is still a search, and says so.
            let bare_field =
                window.find_by_label(rust_i18n::t!("search_field.placeholder").as_ref());
            assert_eq!(bare_field.role(), Some(Role::SearchInput));
            assert_eq!(bare_field.value(), Some("按钮"));
            let clear = window.find(ElementId::NamedInteger(
                "search-field-clear".into(),
                bare.entity_id().as_u64(),
            ));
            assert_eq!(
                clear.label(),
                Some(rust_i18n::t!("a11y.clear_search").as_ref())
            );

            assert_eq!(
                window.find_by_label("搜索文档").role(),
                Some(Role::SearchInput)
            );
            // Searching, it turns neo-ui's spinner in place of its icon.
            let spinner = window.find(ElementId::from((frame(&named), "spinner")));
            assert_eq!(spinner.role(), Some(Role::ProgressIndicator));

            // Turned off, the frame is the field: still named, and said to be
            // turned off.
            let off_field = window.find(frame(&off));
            assert_eq!(off_field.role(), Some(Role::SearchInput));
            assert_eq!(off_field.label(), Some("搜索日志"));
            assert_eq!(off_field.disabled(), Some(true));
            assert_eq!(window.find_all_by_label("搜索日志").len(), 1);
        })
        .expect("window is open");
    }
}
