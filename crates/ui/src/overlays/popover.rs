// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A panel of controls that opens from the button or the badge it belongs
//! to (`popover.tsx`), and closes on a click outside it or on Escape.
//!
//! The kit's unstyled popover (`gpui_kit::base::Popover`) owns opening and
//! closing, Escape, the click outside and where the focus goes and comes
//! back to. The panel is drawn here as the kit's styled popover draws it,
//! and comes in as the launcher's own panels did: over `BASE`, fading in
//! while it rises the last quarter rem into place.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::{Popover as BasePopover, PopoverState, Selectable, TestSupportExt as _};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BASE, BODY};

use super::{RISE, entrance, surface};

type Content = Box<dyn FnOnce(&PopoverPanel, &mut Window, &mut App) -> AnyElement>;
type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A panel that opens from its trigger: a button, a badge, anything that can
/// show it is open.
///
/// Its children, or what [`Popover::content`] draws, go in the panel, one
/// under the other, and `Styled` sizes and pads the panel (`.w(...)`,
/// `.p_1()`); it is padded by three quarters of a rem until told otherwise.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    trigger: Option<Box<dyn FnOnce(BasePopover) -> BasePopover>>,
    content: Option<Content>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
    trigger_style: Option<StyleRefinement>,
    anchor: Anchor,
    offset: Option<Pixels>,
    default_open: bool,
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
    overlay_closable: bool,
    mouse_button: MouseButton,
    focus: Option<FocusHandle>,
    title: Option<SharedString>,
    said: Option<SharedString>,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            content: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
            trigger_style: None,
            anchor: Anchor::TopLeft,
            offset: None,
            default_open: false,
            open: None,
            on_open_change: None,
            overlay_closable: true,
            mouse_button: MouseButton::Left,
            focus: None,
            title: None,
            said: None,
        }
    }

    /// What opens it. It is shown as selected while the panel is open.
    pub fn trigger<T>(mut self, trigger: T) -> Self
    where
        T: Selectable + IntoElement + 'static,
    {
        self.trigger = Some(Box::new(move |popover| popover.trigger(trigger)));
        self
    }

    /// What the panel holds, drawn each time it is shown: for what reads the
    /// state of the moment, or closes the panel, which it is handed
    /// ([`PopoverPanel::dismiss`]).
    ///
    /// ```ignore
    /// Popover::new("colours")
    ///     .trigger(Button::new("colours-trigger").label("颜色"))
    ///     .content(|panel, _, _| {
    ///         let panel = panel.clone();
    ///         Button::new("red").label("红").on_click(move |_, window, cx| {
    ///             // Pick red, then close.
    ///             panel.dismiss(window, cx);
    ///         })
    ///     })
    /// ```
    pub fn content<E, F>(mut self, content: F) -> Self
    where
        E: IntoElement,
        F: FnOnce(&PopoverPanel, &mut Window, &mut App) -> E + 'static,
    {
        self.content = Some(Box::new(move |state, window, cx| {
            content(state, window, cx).into_any_element()
        }));
        self
    }

    /// A line over what the panel holds, saying what it is for. A screen
    /// reader calls the panel by it, unless given
    /// [`Popover::accessibility_label`].
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Which of the panel's corners meets the trigger: `TopLeft`, the
    /// default, opens it under the trigger, lined up on its left;
    /// `BottomRight` over it, lined up on its right.
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = anchor.into();
        self
    }

    /// How far the panel stands off its trigger; a quarter of a rem until
    /// told otherwise.
    pub fn offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.offset = Some(offset.into());
        self
    }

    /// Styles what holds the trigger, the box the panel is placed against:
    /// where `w_full` goes for a trigger that fills its row.
    pub fn trigger_style(mut self, style: StyleRefinement) -> Self {
        self.trigger_style = Some(style);
        self
    }

    /// Opens it as it is first drawn.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Whether it is open, for a popover whose owner keeps that: give it
    /// [`Popover::on_open_change`] too, to hear when the panel would open or
    /// close.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Called with whether it is now open, each time it opens or closes.
    pub fn on_open_change(
        mut self,
        callback: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(callback));
        self
    }

    /// Whether a click outside the panel closes it, which it does until told
    /// otherwise: turned off while what the panel started is under way.
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    /// The mouse button that opens it, the left one until told otherwise.
    pub fn mouse_button(mut self, button: MouseButton) -> Self {
        self.mouse_button = button;
        self
    }

    /// Where the focus goes when it opens, such as the panel's first field;
    /// the panel itself until told otherwise.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    /// What a screen reader calls the panel as the focus goes into it:
    /// usually what its trigger says, when it has no [`Popover::title`] or
    /// the title does not say enough.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }
}

/// The panel of an open [`Popover`], handed to [`Popover::content`]: kept
/// by what the panel holds to close it.
#[derive(Clone)]
pub struct PopoverPanel {
    state: WeakEntity<PopoverState>,
}

impl PopoverPanel {
    /// Closes the panel, as Escape does: the focus goes back to where it was
    /// before it opened, and [`Popover::on_open_change`] hears it. For a
    /// handler, such as a button's in the panel, not while the panel is
    /// drawn; nothing happens once it has closed.
    pub fn dismiss(&self, window: &mut Window, cx: &mut App) {
        if let Some(state) = self.state.upgrade() {
            state.update(cx, |state, cx| state.dismiss(window, cx));
        }
    }
}

impl ParentElement for Popover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Popover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The panel takes the focus as it opens, so that a screen reader
        // reads its name, unless the owner sends the focus further in.
        let panel_focus = window
            .use_keyed_state((self.id.clone(), "neo-popover-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let focus = self.focus.clone().unwrap_or_else(|| panel_focus.clone());
        let offset = self.offset.unwrap_or_else(|| window.rem_size() * 0.25);
        let id = self.id.clone();
        let said = self.said.or_else(|| self.title.clone());
        let title = self.title;
        let style = self.style;
        let content = self.content;
        // The panel is drawn at most once a frame, and only while open.
        let children = Cell::new(Some(self.children));

        let mut popover = BasePopover::new(self.id)
            .anchor(self.anchor)
            .offset(offset)
            .default_open(self.default_open)
            .overlay_closable(self.overlay_closable)
            .mouse_button(self.mouse_button)
            .track_focus(&focus)
            .when_some(self.open, |this, open| this.open(open))
            .when_some(self.on_open_change, |this, callback| {
                this.on_open_change(move |open, window, cx| callback(open, window, cx))
            })
            .content(move |_, window, cx| {
                let came = entrance((id.clone(), "neo-popover-entrance"), BASE, window, cx);
                let inner = content.map(|content| {
                    let panel = PopoverPanel {
                        state: cx.entity().downgrade(),
                    };
                    content(&panel, window, cx)
                });
                let mut panel = surface(came.shadow(), cx)
                    .id((id.clone(), "neo-popover-panel"))
                    .when_some(said, |this, said| this.role(Role::Group).aria_label(said))
                    .test_support()
                    .track_focus(&panel_focus)
                    .relative()
                    .top(rems(RISE.0 * came.to_go))
                    .opacity(came.shown)
                    .flex()
                    .flex_col()
                    .p_3()
                    .when_some(title, |this, title| {
                        this.child(
                            div()
                                .mb_2()
                                .text_size(BODY)
                                .font_weight(FontWeight::MEDIUM)
                                .child(title),
                        )
                    })
                    .children(inner)
                    .children(children.take().unwrap_or_default());
                panel.style().refine(&style);
                v_flex().child(panel)
            });
        if let Some(trigger_style) = self.trigger_style {
            popover.style().refine(&trigger_style);
        }
        match self.trigger {
            Some(trigger) => trigger(popover),
            None => popover,
        }
    }
}
