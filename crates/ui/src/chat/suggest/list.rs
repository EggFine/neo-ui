// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The list of suggestions as it is drawn over the window, and a mention's
//! chip as it is drawn in the words.

use gpui_kit::base::input::InlineTokenContext;
use gpui_kit::base::{
    Align, POPUP_PRIORITY, Placement, Positioner, TestSupportExt as _, layer_priority,
};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, CONTROL_XS, FAST, PROMPT_SUGGESTIONS_WIDTH, radius_md, radius_sm};

use super::super::prompt::{PromptInputState, part};
use super::matched;
use crate::overlays::{entrance, surface};
use crate::{SmoothUniformListExt as _, Spinner, ui_text};

/// How far the list stands off the line it opens under.
const OFFSET: Pixels = px(4.);

/// How a chip of a mention is drawn in the words: its text on a tint of
/// the accent, stronger while it is selected.
pub(in crate::chat) fn mention_chip(
    token: &InlineTokenContext,
    _: &mut Window,
    cx: &mut App,
) -> Div {
    let theme = cx.theme();
    let ink = theme.primary;
    let tint = if token.is_selected() { 0.28 } else { 0.12 };
    div().h(token.line_height()).flex().items_center().child(
        div()
            .px_1()
            .rounded(radius_sm(cx))
            .bg(ink.opacity(tint))
            .text_color(ink)
            .child(token.token().text().clone()),
    )
}

/// The list over the window, under the trigger that opened it (or over
/// `frame`, the box, when there is no room below), if one is open and the
/// words have the focus.
pub(in crate::chat) fn popup(
    state: &Entity<PromptInputState>,
    frame: Bounds<Pixels>,
    focused: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let entity = state.entity_id();
    let (rows, highlighted, waiting, start, label, max_rows, query, scroll) = {
        let read = state.read(cx);
        let suggest = read.suggest();
        let shown = suggest.shown.as_ref().filter(|_| focused)?;
        let trigger = &suggest.triggers[shown.trigger];
        (
            shown.rows.clone(),
            shown.highlighted,
            shown.waiting,
            shown.start,
            trigger.list_label(),
            trigger.rows,
            shown.query.clone(),
            suggest.scroll.clone(),
        )
    };
    let caret = state
        .read(cx)
        .field_ref(cx)
        .range_to_bounds(&(start..start))?;
    // Under the trigger's line, or over the whole box: never over the
    // lines of the box above the caret.
    let top = if frame.size.height > px(0.) {
        frame.top().min(caret.top())
    } else {
        caret.top()
    };
    let rem = window.rem_size();
    let width = PROMPT_SUGGESTIONS_WIDTH
        .to_pixels(rem)
        .min(frame.size.width.max(rem * 12.));
    // From the trigger, but no further right than the box's own edge, as
    // in a narrow box, where the list is as wide as the box.
    let left = if frame.size.width > px(0.) {
        caret.left().min(frame.right() - width).max(frame.left())
    } else {
        caret.left()
    };
    let anchor = Bounds::from_corners(point(left, top), point(left + px(1.), caret.bottom()));

    let list_id = part("neo-prompt-suggestions", entity);
    let came = entrance((list_id.clone(), "entrance"), FAST, window, cx);
    let count = rows.len();
    let theme = cx.theme();
    let (accent, accent_text, quiet, ink) = (
        theme.accent,
        theme.accent_foreground,
        theme.muted_foreground,
        theme.primary,
    );
    let radius = radius_md(cx);

    let body = if count == 0 {
        let words = if waiting {
            None
        } else {
            Some(ui_text!("prompt.no_matches"))
        };
        words.map(|words| {
            div()
                .id(part("neo-prompt-no-matches", entity))
                .test_support()
                .px_2()
                .h(CONTROL_XS)
                .flex()
                .items_center()
                .text_size(BODY)
                .text_color(quiet)
                .child(words)
                .into_any_element()
        })
    } else {
        let tall = CONTROL_XS * count.min(max_rows) as f32;
        let picker = state.downgrade();
        let hoverer = state.downgrade();
        let row_list = list_id.clone();
        let list = uniform_list((list_id.clone(), "rows"), count, move |range, _, _| {
            range
                .map(|at| {
                    let item = &rows[at];
                    let lit = highlighted == Some(at);
                    let (picker, hoverer) = (picker.clone(), hoverer.clone());
                    let shown_label = match matched(&item.label, &query) {
                        Some(found) => StyledText::new(item.label.clone()).with_highlights([(
                            found,
                            // In the accent's ink too, as a font may have no
                            // heavier weight to show.
                            HighlightStyle {
                                font_weight: Some(FontWeight::SEMIBOLD),
                                color: Some(ink),
                                ..Default::default()
                            },
                        )]),
                        None => StyledText::new(item.label.clone()),
                    };
                    div()
                        .id((
                            row_list.clone(),
                            SharedString::from(format!("option-{at}")),
                        ))
                        .test_support()
                        .role(Role::ListBoxOption)
                        .aria_label(item.said())
                        .aria_selected(lit)
                        .aria_position_in_set(at + 1)
                        .aria_size_of_set(count)
                        .when(lit, |this| this.aria_active_descendant())
                        .w_full()
                        .h(CONTROL_XS)
                        .px_2()
                        .flex()
                        .items_center()
                        .gap_2()
                        .rounded(radius)
                        .text_size(BODY)
                        .line_height(relative(1.45))
                        .cursor_pointer()
                        .when(lit, |this| this.bg(accent).text_color(accent_text))
                        // The press keeps the focus in the words.
                        .on_mouse_down(MouseButton::Left, |_, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                        })
                        .on_hover(move |hovered, _, cx| {
                            if *hovered {
                                hoverer
                                    .update(cx, |state, cx| state.hover_row(at, cx))
                                    .ok();
                            }
                        })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            picker
                                .update(cx, |state, cx| state.take(at, window, cx))
                                .ok();
                        })
                        .when_some(item.icon.clone(), |this, icon| {
                            this.child(
                                icon.size(rems(0.875))
                                    .flex_shrink_0()
                                    .when(!lit, |icon| icon.text_color(quiet)),
                            )
                        })
                        .child(div().min_w_0().truncate().child(shown_label))
                        .when_some(item.description.clone(), |this, description| {
                            this.child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(CAPTION)
                                    .when(!lit, |this| this.text_color(quiet))
                                    .child(description),
                            )
                        })
                })
                .collect::<Vec<_>>()
        })
        .h(tall)
        .smooth_scrollbar((list_id.clone(), "scroll"), &scroll);
        Some(list.into_any_element())
    };

    let loading = waiting.then(|| {
        div().px_2().h(CONTROL_XS).flex().items_center().child(
            Spinner::new(part("neo-prompt-suggestions-loading", entity))
                .xsmall()
                .label(ui_text!("prompt.loading_suggestions")),
        )
    });

    let dismisser = state.downgrade();
    let panel = surface(came.shadow(), cx)
        .id((list_id.clone(), "panel"))
        .relative()
        .top(OFFSET * (2. * came.to_go))
        .opacity(came.shown)
        .w(width)
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(
            div()
                .id(list_id)
                .test_support()
                .role(Role::ListBox)
                .aria_label(label)
                .p_1()
                .children(body)
                .children(loading),
        )
        // A press outside the list and the box closes it; one in the box
        // moves the caret, and the list follows.
        .on_mouse_down_out(move |event, _, cx| {
            if !frame.contains(&event.position) {
                dismisser.update(cx, |state, cx| state.dismiss(cx)).ok();
            }
        });

    Some(
        deferred(
            Positioner::side(anchor)
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(OFFSET)
                .margin(px(8.))
                .occlude()
                .child(panel),
        )
        .with_priority(layer_priority(POPUP_PRIORITY))
        .into_any_element(),
    )
}
