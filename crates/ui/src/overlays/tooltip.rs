// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A short note shown while the pointer rests on what it explains, with the
//! keys that do the same after it.
//!
//! When it shows and where is GPUI's own tooltip, which an element asks for
//! with `.tooltip(...)`. The note itself is drawn here: the kit's tooltip as
//! the launcher shows it, which now fades in and settles the last quarter
//! rem from below over `FAST`, and which a screen reader knows as a tooltip.

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, FAST, radius_lg};

use super::{RISE, entrance};
use crate::format_shortcut_chord;

type Draw = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// How far under the pointer a tooltip starts.
const UNDER_POINTER: Rems = Rems(1.625);

enum Content {
    Text(SharedString),
    Element(Draw),
}

/// A tooltip: a line of text, or something richer drawn by
/// [`Tooltip::element`], and the keys that do the same.
///
/// Give an element one with GPUI's `.tooltip(...)`:
/// `.tooltip(tooltip("Rename"))` for a line of text, or
/// `.tooltip(|window, cx| Tooltip::new("Save").shortcut("Ctrl+S").build(window, cx))`.
pub struct Tooltip {
    content: Content,
    shortcut: Option<SharedString>,
    action: Option<(Box<dyn Action>, Option<SharedString>)>,
    said: Option<SharedString>,
    style: StyleRefinement,
}

impl Tooltip {
    /// A tooltip saying `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self::with(Content::Text(text.into()))
    }

    /// A tooltip showing what `builder` draws: a few lines, a small table.
    pub fn element<E, F>(builder: F) -> Self
    where
        E: IntoElement,
        F: Fn(&mut Window, &mut App) -> E + 'static,
    {
        Self::with(Content::Element(Box::new(move |window, cx| {
            builder(window, cx).into_any_element()
        })))
    }

    fn with(content: Content) -> Self {
        Self {
            content,
            shortcut: None,
            action: None,
            said: None,
            style: StyleRefinement::default(),
        }
    }

    /// The keys that do the same, written as `"Ctrl+S"`; on a Mac they are
    /// shown with the Mac's own marks (`⌘S`).
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    /// Shows the keys bound to `action`, in `context` or anywhere, as the
    /// keymap has them when the tooltip shows; nothing when none are bound.
    pub fn action(mut self, action: &dyn Action, context: Option<&str>) -> Self {
        self.action = Some((action.boxed_clone(), context.map(SharedString::new)));
        self
    }

    /// What a screen reader reads of it. A tooltip of text is read as its
    /// text; give one to a tooltip drawn by [`Tooltip::element`].
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// The tooltip, as `.tooltip(...)` wants it.
    pub fn build(self, _: &mut Window, cx: &mut App) -> AnyView {
        cx.new(|_| self).into()
    }
}

/// What `.tooltip(...)` takes for a tooltip saying `text`.
pub fn tooltip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

impl Styled for Tooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let came = entrance("neo-tooltip-entrance", FAST, window, cx);
        let (content, said) = match &self.content {
            Content::Text(text) => (text.clone().into_any_element(), Some(text.clone())),
            Content::Element(builder) => (builder(window, cx), None),
        };
        let said = self.said.clone().or(said);
        let keys = match (&self.shortcut, &self.action) {
            (Some(keys), _) => Some(format_shortcut_chord(keys).into_any_element()),
            (None, Some((action, context))) => {
                Kbd::binding_for_action(action.as_ref(), context.as_deref(), window)
                    .map(|kbd| kbd.appearance(false).into_any_element())
            }
            (None, None) => None,
        };

        let theme = cx.theme();
        let ink = hsla(0., 0., 0., 0.1 * came.shadow());
        let mut note = div()
            .id("neo-tooltip")
            .role(Role::Tooltip)
            .when_some(said, |this, said| this.aria_label(said))
            .test_support()
            .relative()
            .top(rems(RISE.0 * came.to_go))
            .opacity(came.shown)
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            // Off the pointer, which GPUI puts the tooltip's corner on: below
            // it by about the height of the pointer's arrow, as the system's
            // own tooltips sit, so that one under a control's middle clears
            // the control instead of touching its lower edge.
            .mx_3()
            .mb_3()
            .mt(UNDER_POINTER)
            .py_0p5()
            .px_2()
            .font_family(theme.font_family.clone())
            .text_size(BODY)
            .line_height(relative(1.45))
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .border_1()
            .border_color(theme.border)
            .rounded(radius_lg(cx))
            .shadow(vec![
                BoxShadow::new(px(0.), px(4.), ink)
                    .blur_radius(px(6.))
                    .spread_radius(px(-1.)),
                BoxShadow::new(px(0.), px(2.), ink)
                    .blur_radius(px(4.))
                    .spread_radius(px(-2.)),
            ])
            .child(div().min_w_0().overflow_hidden().child(content))
            .when_some(keys, |this, keys| {
                this.child(
                    div()
                        .flex_shrink_0()
                        .text_size(CAPTION)
                        .text_color(theme.muted_foreground)
                        .child(keys),
                )
            });
        note.style().refine(&self.style);
        // In a wrapper, for the margin to keep it off the pointer.
        div().child(note)
    }
}
