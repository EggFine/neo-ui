// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The focus a control keeps, and whether it wears the focus ring
//! ([`keyboard_focus`]): only when the keyboard moved the focus there.

pub use crate::keyboard_focus;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{App, BoxShadow, Hsla, Styled, Window, point, px};
use neo_look::{FAST, FOCUS_EDGE};

use crate::motion::{TransitionId, transition_color};

/// The edge a field wears while it has the focus, by mouse or by keyboard: a
/// band inside its border in the colour the border takes then (the accent, or
/// `edge` when the app gave the border its own, such as the danger colour of a
/// field that says it is wrong), so that the edge is [`FOCUS_EDGE`] thick. It
/// fades in and out with the border and takes no room, so nothing inside the
/// field moves. A field draws its focus so instead of with the kit's ring
/// outside its border, which made a second edge round the first.
pub(crate) fn field_focus<E: Styled>(
    field: E,
    key: impl Into<TransitionId>,
    focused: bool,
    edge: Option<Hsla>,
    window: &mut Window,
    cx: &mut App,
) -> E {
    let accent = edge.unwrap_or(cx.theme().primary);
    let target = if focused { accent } else { accent.opacity(0.) };
    let band = transition_color(key, target, FAST, window, cx);
    if band.a <= 0. {
        return field;
    }
    field.shadow(vec![BoxShadow {
        color: band,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: FOCUS_EDGE,
        inset: true,
    }])
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::component::ActiveTheme as _;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{
        AppContext as _, Bounds, BoxShadow, Context, Hsla, IntoElement, Render, Rgba, Styled as _,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Accent, FOCUS_EDGE, Look, Mode, Motion, Tone};

    use super::field_focus;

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

    /// Draws three fields' edges as it renders and keeps what each wore.
    #[derive(Default)]
    struct Probe {
        worn: Rc<RefCell<Vec<Vec<BoxShadow>>>>,
    }

    impl Render for Probe {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let wrong = cx.theme().danger;
            let mut worn = Vec::new();
            for (key, focused, edge) in [
                ("focused", true, None),
                ("erred", true, Some(wrong)),
                ("idle", false, None),
            ] {
                let mut field = field_focus(div(), key, focused, edge, window, cx);
                worn.push(field.style().box_shadow.clone().unwrap_or_default());
            }
            *self.worn.borrow_mut() = worn;
            div()
        }
    }

    #[gpui_kit::test]
    async fn a_focused_field_wears_one_edge_inside_its_border(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let worn = Rc::new(RefCell::new(Vec::new()));
        let kept = worn.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(200.), px(120.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| Probe { worn: kept }),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let (accent, wrong) = (cx.theme().primary, cx.theme().danger);
            let worn = worn.borrow();
            let [focused, erred, idle] = &worn[..] else {
                panic!("three fields drawn, not {}", worn.len());
            };
            assert_eq!(focused.len(), 1, "one band and nothing else");
            let band = &focused[0];
            assert!(
                band.inset,
                "the band is inside the border, not a ring outside it"
            );
            assert_eq!(band.spread_radius, FOCUS_EDGE);
            assert_eq!(band.blur_radius, px(0.));
            assert_eq!(band.color, accent);
            // A border the app coloured, such as a field's error, keeps it.
            assert_eq!(erred.first().map(|band| band.color), Some(wrong));
            assert!(idle.is_empty(), "a field without the focus wears nothing");
        })
        .expect("draw");
    }

    /// With the ring outside gone, the accent edge is all that shows the
    /// focus: it must stand out from what a field sits on, the page, a card
    /// or a popover, at 3:1 as WCAG asks of a focus indicator, in every look.
    #[gpui_kit::test]
    fn the_focus_edge_shows_on_every_surface_in_every_look(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let mut least = (f32::MAX, String::new());
            for &mode in Mode::ALL {
                for &accent in Accent::ALL {
                    for &tone in Tone::ALL {
                        let look = Look::default()
                            .with_mode(mode)
                            .with_accent(accent)
                            .with_tone(tone);
                        neo_look::choose(look, cx);
                        let theme = cx.theme();
                        let edge = theme.primary;
                        for (surface, under) in [
                            ("page", theme.background),
                            ("card", neo_look::card(cx)),
                            ("popover", theme.popover),
                        ] {
                            let ratio = contrast(edge, under);
                            let what = format!("{mode:?} {accent:?} {tone:?} on the {surface}");
                            if ratio < least.0 {
                                least = (ratio, what.clone());
                            }
                            assert!(ratio >= 3., "focus edge {ratio:.2}:1, {what}");
                        }
                    }
                }
            }
            eprintln!("faintest focus edge {:.2}:1 {}", least.0, least.1);
        });
    }
}
