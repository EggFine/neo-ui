// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The switch (`switch.tsx`): on or off, with spring thumb motion and smooth
//! `FAST` (`120ms ease_out_quint`) track/thumb color micro-transitions.

use std::rc::Rc;

use gpui_kit::base::{Switch as BaseSwitch, SwitchThumb, SwitchTrack, spring};
use gpui_kit::component::{ActiveTheme as _, ThemeStyled as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, FAST, Motion};

use crate::motion::transition_color;
use crate::{keyboard_focus, mixed};

/// How wide and tall the track is, the room around the thumb, and the thumb.
const TRACK: (Rems, Rems) = (Rems(2.25), Rems(1.25));
const INSET: Rems = Rems(0.125);
const THUMB: Rems = Rems(1.);

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    disabled: bool,
    label: Option<SharedString>,
    said: Option<SharedString>,
    on_click: Option<ChangeHandler>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            disabled: false,
            label: None,
            said: None,
            on_click: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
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

    /// What it turns on, for a reader that cannot see what stands beside it.
    /// Without it the switch is named by its label: give one when it has none,
    /// as when it sits at the end of a row whose text says what it is.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// The one size there is: said so that a page written for the kit's
    /// switch reads the same.
    pub fn small(self) -> Self {
        self
    }

    /// Called with what the switch would become.
    pub fn on_click(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl crate::FieldControl for Switch {
    fn label_from_field(mut self, label: SharedString) -> Self {
        self.said.get_or_insert(label);
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focus, ringed) = keyboard_focus(&self.id, window, cx);
        let hovered_state = window.use_keyed_state((self.id.clone(), "hover"), cx, |_, _| false);
        let is_hovered = *hovered_state.read(cx);

        let theme = cx.theme();
        let dark = theme.is_dark();
        let rem = window.rem_size();
        let (off_rest, on_rest) = (
            if dark { theme.input.opacity(0.8) } else { theme.input },
            theme.primary,
        );
        let off_hover = mixed(theme.foreground, 0.08, off_rest);
        let on_hover = theme.primary_hover;
        let (thumb_off, thumb_on) = (
            if dark { theme.foreground } else { theme.background },
            theme.primary_foreground,
        );

        let (checked, disabled) = (self.checked, self.disabled);
        let track_target = match (checked, is_hovered && !disabled) {
            (true, true) => on_hover,
            (true, false) => on_rest,
            (false, true) => off_hover,
            (false, false) => off_rest,
        };
        let thumb_target = if checked { thumb_on } else { thumb_off };

        let track_bg = transition_color((self.id.clone(), "track-bg"), track_target, FAST, window, cx);
        let thumb_bg = transition_color((self.id.clone(), "thumb-bg"), thumb_target, FAST, window, cx);

        let travel = rem * (TRACK.0.0 - THUMB.0 - INSET.0 * 2.);
        let spring_move = cx
            .theme()
            .motion_tokens()
            .spring_move
            .with_travel(neo_look::motion(cx) == Motion::Full);
        let thumb_x = spring(
            (self.id.clone(), "thumb"),
            if checked { travel } else { px(0.) },
            spring_move,
            window,
            cx,
        );
        let on_click = self.on_click;
        let said = self.said.or_else(|| self.label.clone());
        BaseSwitch::new(self.id.clone())
            .track_focus(&focus)
            .when_some(said, |this, said| this.accessibility_label(said))
            .checked(checked)
            .disabled(disabled)
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .text_size(BODY)
            .font_weight(FontWeight::MEDIUM)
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
            .when_some(on_click, |this, on_click| {
                this.on_change(move |next, _, window, cx| on_click(&next, window, cx))
            })
            .child(
                SwitchTrack::new((self.id, "track"))
                    .checked(checked)
                    .disabled(disabled)
                    .relative()
                    .w(TRACK.0)
                    .h(TRACK.1)
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(track_bg)
                    .when(ringed, |this| this.focus_ring_style(window, cx))
                    .child(
                        SwitchThumb::new(checked)
                            .absolute()
                            .top(INSET)
                            .left(rem * INSET.0 + thumb_x)
                            .size(THUMB)
                            .rounded_full()
                            .bg(thumb_bg)
                            .shadow_xs(),
                    ),
            )
            .children(self.label)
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

    use super::Switch;

    struct Switches;

    impl Render for Switches {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(Switch::new("wifi").label("无线网络").checked(true))
                // At the end of a row whose text names it.
                .child(Switch::new("auto-update").accessibility_label("自动检查更新"))
                .child(Switch::new("bare"))
        }
    }

    #[gpui_kit::test]
    async fn a_switch_is_named_by_its_label(cx: &mut TestAppContext) {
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
                    |_, cx| cx.new(|_| Switches),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let wifi = window.find("wifi");
            assert_eq!(wifi.label(), Some("无线网络"));
            assert_eq!(wifi.checked(), Some(true));
            assert_eq!(window.find("auto-update").label(), Some("自动检查更新"));
            assert_eq!(window.find("bare").label(), None);
        })
        .expect("window is open");
    }
}
