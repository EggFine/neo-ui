// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The switch (`switch.tsx`): on or off, with spring thumb motion and smooth
//! `FAST` (`120ms ease_out_quint`) track/thumb color micro-transitions.

use std::rc::Rc;

use gpui_kit::base::{Switch as BaseSwitch, SwitchThumb, SwitchTrack, spring};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, FAST, Motion};

use crate::focus::{Ring, focus_ring};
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
        // Off, the track stands at 3:1 against what it sits on, as the
        // look makes `switch`.
        let (off_rest, on_rest) = (theme.switch, theme.primary);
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
                    .child(
                        SwitchThumb::new(checked)
                            .absolute()
                            .top(INSET)
                            .left(rem * INSET.0 + thumb_x)
                            .size(THUMB)
                            .rounded_full()
                            .bg(thumb_bg)
                            .shadow_xs(),
                    )
                    .when(ringed, |this| focus_ring(this, Ring::Outside, window, cx)),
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

/// The track of a switch that is off, a skeleton and a progress bar's track
/// in every look: the track stands at 3:1 against whatever a switch sits
/// on, and the quiet shapes read at a glance on the page and a card.
#[cfg(test)]
mod contrast {
    use gpui_kit::component::ActiveTheme as _;
    use gpui_kit::{Hsla, Rgba, TestAppContext};
    use neo_look::{Accent, Look, Mode, Tone};

    /// WCAG's contrast between two colours, from 1 to 21.
    fn contrast(one: Hsla, other: Hsla) -> f32 {
        let luminance = |colour: Hsla| {
            let rgb = Rgba::from(colour);
            let lit = |part: f32| {
                if part <= 0.040_45 {
                    part / 12.92
                } else {
                    ((part + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * lit(rgb.r) + 0.7152 * lit(rgb.g) + 0.0722 * lit(rgb.b)
        };
        let (a, b) = (luminance(one), luminance(other));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// `tint`, with its alpha, laid on `surface`.
    fn laid(tint: Hsla, surface: Hsla) -> Hsla {
        crate::mixed(Hsla { a: 1., ..tint }, tint.a, surface)
    }

    #[gpui_kit::test]
    fn an_off_switch_and_the_quiet_shapes_read_in_every_look(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let mut least = [(f32::MAX, String::new()), (f32::MAX, String::new())];
            for &mode in Mode::ALL {
                for &accent in Accent::ALL {
                    for &tone in Tone::ALL {
                        let look = Look::default()
                            .with_mode(mode)
                            .with_accent(accent)
                            .with_tone(tone);
                        neo_look::choose(look, cx);
                        let theme = cx.theme();
                        let what = format!("{mode:?} {accent:?} {tone:?}");
                        let surfaces = [
                            ("page", theme.background),
                            ("card", theme.group_box),
                            ("popover", theme.popover),
                            ("sidebar", theme.sidebar),
                            ("tint", theme.muted),
                        ];
                        for (name, surface) in surfaces {
                            let edge = contrast(theme.switch, surface);
                            if edge < least[0].0 {
                                least[0] = (edge, format!("on the {name}, {what}"));
                            }
                            assert!(
                                edge >= 3.,
                                "an off switch {edge:.2}:1 on the {name}, {what}"
                            );
                        }
                        for (name, surface) in &surfaces[..2] {
                            let shape = contrast(laid(theme.skeleton, *surface), *surface);
                            if shape < least[1].0 {
                                least[1] = (shape, format!("on the {name}, {what}"));
                            }
                            assert!(
                                shape >= 1.4,
                                "a skeleton {shape:.2}:1 on the {name}, {what}"
                            );
                        }
                    }
                }
            }
            eprintln!("faintest off switch {:.2}:1 {}", least[0].0, least[0].1);
            eprintln!("faintest skeleton {:.2}:1 {}", least[1].0, least[1].1);
        });
    }
}
