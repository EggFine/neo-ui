// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The checkbox (`checkbox.tsx`): unchecked, checked, or indeterminate, with
//! smooth `FAST` (`120ms ease_out_quint`) box fill & border transitions.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{Checkbox as BaseCheckbox, CheckboxIndicator};
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, FAST, radius_sm};

pub use gpui_kit::base::CheckboxState;

use crate::focus::{Ring, focus_ring};
use crate::keyboard_focus;
use crate::motion::transition_color;

const BOX_SIZE: Rems = Rems(1.0);
const MARK_SIZE: Rems = Rems(0.875);

type BoolHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type StateHandler = Rc<dyn Fn(CheckboxState, &ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    state: CheckboxState,
    disabled: bool,
    bubbles: bool,
    label: Option<SharedString>,
    said: Option<SharedString>,
    on_click: Option<BoolHandler>,
    on_change: Option<StateHandler>,
    style: StyleRefinement,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            state: CheckboxState::Unchecked,
            disabled: false,
            bubbles: false,
            label: None,
            said: None,
            on_click: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn state(mut self, state: CheckboxState) -> Self {
        self.state = state;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.state = if checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        };
        self
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        if indeterminate {
            self.state = CheckboxState::Indeterminate;
        } else if self.state == CheckboxState::Indeterminate {
            self.state = CheckboxState::Unchecked;
        }
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The name a screen reader gives the checkbox. Without it the checkbox
    /// is named by its label: give one when it has none, or when the text
    /// beside it is drawn by the caller.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// Lets the click continue to a parent row/card; by default activation stops propagation.
    pub fn bubbles(mut self) -> Self {
        self.bubbles = true;
        self
    }

    /// Convenience handler receiving `&true` when activated to `Checked` and `&false` otherwise.
    pub fn on_click(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Full handler receiving the next [`CheckboxState`] and activating [`ClickEvent`] (for Shift-range modifiers).
    pub fn on_change(
        mut self,
        handler: impl Fn(CheckboxState, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl crate::FieldControl for Checkbox {
    fn label_from_field(mut self, label: SharedString) -> Self {
        self.said.get_or_insert(label);
        self
    }
}

impl Styled for Checkbox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focus, ringed) = keyboard_focus(&self.id, window, cx);
        let hovered_state = window.use_keyed_state((self.id.clone(), "hover"), cx, |_, _| false);
        let is_hovered = *hovered_state.read(cx);

        let theme = cx.theme();
        let dark = theme.is_dark();
        let corner = if radius_sm(cx) == px(0.) {
            px(0.)
        } else {
            window.rem_size() * 0.25
        };

        let border_off = theme.input;
        let border_hover = theme.foreground.opacity(if dark { 0.35 } else { 0.28 });
        let bg_off = if dark {
            theme.input.opacity(0.3)
        } else {
            gpui_kit::transparent_black()
        };
        let (bg_on, fg_on, fg_text) = (theme.primary, theme.primary_foreground, theme.foreground);

        let state = self.state;
        let disabled = self.disabled;
        let active_mark = matches!(state, CheckboxState::Checked | CheckboxState::Indeterminate);

        let (target_bg, target_border) = match (active_mark, is_hovered && !disabled) {
            (true, true) => (theme.primary_hover, theme.primary_hover),
            (true, false) => (bg_on, bg_on),
            (false, true) => (bg_off, border_hover),
            (false, false) => (bg_off, border_off),
        };

        let box_bg = transition_color((self.id.clone(), "box-bg"), target_bg, FAST, window, cx);
        let box_bd = transition_color((self.id.clone(), "box-bd"), target_border, FAST, window, cx);

        let bubbles = self.bubbles;
        let on_click = self.on_click;
        let on_change = self.on_change;
        let has_handler = on_click.is_some() || on_change.is_some();

        let mark = match state {
            CheckboxState::Unchecked => None,
            CheckboxState::Checked => Some(Icon::new(IconName::Check).size(MARK_SIZE)),
            CheckboxState::Indeterminate => Some(Icon::new(IconName::Minus).size(MARK_SIZE)),
        };

        let said = self.said.or_else(|| self.label.clone());
        let mut root = BaseCheckbox::new(self.id)
            .track_focus(&focus)
            .when_some(said, |this, said| this.accessibility_label(said))
            .state(state)
            .disabled(disabled)
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .text_size(BODY)
            .font_weight(FontWeight::MEDIUM)
            .text_color(fg_text)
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
            .styles(|styles| styles.disabled(|style| style.opacity(0.5).cursor_default()))
            .when(has_handler, move |this| {
                this.on_change(move |next, event, window, cx| {
                    if !bubbles {
                        cx.stop_propagation();
                    }
                    if let Some(ref handler) = on_change {
                        handler(next, event, window, cx);
                    }
                    if let Some(ref handler) = on_click {
                        let checked = next == CheckboxState::Checked;
                        handler(&checked, window, cx);
                    }
                })
            })
            .child(
                CheckboxIndicator::new()
                    .state(state)
                    .disabled(disabled)
                    .size(BOX_SIZE)
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(corner)
                    .border_1()
                    .border_color(box_bd)
                    .bg(box_bg)
                    .text_color(fg_on)
                    .children(mark)
                    // Empty, the box's own border is where the ring goes, as
                    // an outline button's is; ticked, the box is filled, and
                    // the ring stands off it, as round a primary button.
                    .when(ringed, |this| {
                        let ring = if active_mark { Ring::Outside } else { Ring::Edge };
                        focus_ring(this, ring, window, cx)
                    }),
            )
            .children(self.label);
        root.style().refine(&self.style);
        root
    }
}

#[cfg(test)]
mod names {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled, TestAppContext,
        Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::Checkbox;

    struct Boxes;

    impl Render for Boxes {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(Checkbox::new("verbose").label("记录详细日志").checked(true))
                .child(Checkbox::new("all").accessibility_label("全选"))
                .child(
                    Checkbox::new("both")
                        .label("同意")
                        .accessibility_label("同意服务条款"),
                )
                .child(Checkbox::new("bare"))
        }
    }

    #[gpui_kit::test]
    async fn a_checkbox_is_named_by_its_label(cx: &mut TestAppContext) {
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
                            size(px(480.), px(240.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Boxes),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let verbose = window.find("verbose");
            assert_eq!(verbose.label(), Some("记录详细日志"));
            assert_eq!(verbose.checked(), Some(true));
            // A name given outright, with no label or over one.
            assert_eq!(window.find("all").label(), Some("全选"));
            assert_eq!(window.find("both").label(), Some("同意服务条款"));
            assert_eq!(window.find("bare").label(), None);
        })
        .expect("window is open");
    }
}
