// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The focus a control keeps, and whether it wears the focus ring
//! ([`keyboard_focus`]): only when the keyboard moved the focus there.
//!
//! Every focus is one line of the accent, [`FOCUS_EDGE`] thick: a field's
//! own edge, grown inward ([`field_focus`]), and for any other control the
//! ring [`focus_ring`] draws, on its edge or [`FOCUS_GAP`] outside it.

pub use crate::keyboard_focus;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AbsoluteLength, App, BoxShadow, Corners, Edges, Hsla, InteractiveElement as _, ParentElement,
    Pixels, Styled, Window, div, point, px,
};
use neo_look::{FAST, FOCUS_EDGE, FOCUS_GAP};

use crate::motion::{TransitionId, transition_color};

/// Where a control draws the ring it wears while the keyboard holds its
/// focus ([`focus_ring`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ring {
    /// On the control's own edge, grown inward as a field's is: for a control
    /// with a border of its own (an outline button, a card), and for a row of
    /// a list or a tab of a bar, which touch their neighbours.
    Edge,
    /// A line [`FOCUS_GAP`] outside the control's edge: for a control with no
    /// border of its own (a ghost or filled button, a switch, a ticked check
    /// box), so that the line is told apart from its fill.
    Outside,
    /// A line just outside the control's edge, touching it: for a control
    /// whose own rim already parts the line from its fill, such as a colour
    /// picker's white-rimmed thumb, which sits on any colour at all.
    Beside,
}

/// The one ring a control wears while the keyboard holds its focus: a line of
/// the accent [`FOCUS_EDGE`] thick, round its corners, `ring` saying where.
/// Nothing else changes, its border's own colour least of all, so that the
/// focus never shows as two lines or a line and a pale band beside it (the
/// kit's `focus_ring_style`).
///
/// Call it once the control's corners and border are set, and last among its
/// children, so that the line is drawn over what the control holds. It takes
/// no room: nothing moves when it comes and goes. The [`Ring::Outside`] line
/// stands past the control's bounds, so an ancestor that clips its content
/// must leave it the room.
pub(crate) fn focus_ring<E: Styled + ParentElement>(
    mut control: E,
    ring: Ring,
    window: &Window,
    cx: &App,
) -> E {
    let rem = window.rem_size();
    let style = control.style();
    let length = |length: Option<AbsoluteLength>| {
        length
            .map(|length| length.to_pixels(rem))
            .unwrap_or_default()
    };
    let border = Edges {
        top: length(style.border_widths.top),
        right: length(style.border_widths.right),
        bottom: length(style.border_widths.bottom),
        left: length(style.border_widths.left),
    };
    let radii = &style.corner_radii;
    let reach = match ring {
        Ring::Edge => px(0.),
        Ring::Outside => FOCUS_GAP + FOCUS_EDGE,
        Ring::Beside => FOCUS_EDGE,
    };
    // Round the same centre as the control's own corners, a corner it
    // squares (a joined segment's) staying square.
    let corner = |radius: Option<AbsoluteLength>| {
        let radius = length(radius);
        if radius > px(0.) {
            radius + reach
        } else {
            radius
        }
    };
    let corners = Corners {
        top_left: corner(radii.top_left),
        top_right: corner(radii.top_right),
        bottom_right: corner(radii.bottom_right),
        bottom_left: corner(radii.bottom_left),
    };
    control.child(ring_line(border, reach, corners, cx.theme().ring))
}

/// The ring itself: a line over the control's border box, or `reach` outside
/// it. An absolute child is placed from inside its parent's border, hence
/// the border in each offset.
fn ring_line(
    border: Edges<Pixels>,
    reach: Pixels,
    corners: Corners<Pixels>,
    colour: Hsla,
) -> gpui_kit::Div {
    div()
        .when(cfg!(test), |this| {
            this.debug_selector(|| "neo-focus-ring".into())
        })
        .flex_none()
        .absolute()
        .top(-(border.top + reach))
        .right(-(border.right + reach))
        .bottom(-(border.bottom + reach))
        .left(-(border.left + reach))
        .rounded_tl(corners.top_left)
        .rounded_tr(corners.top_right)
        .rounded_br(corners.bottom_right)
        .rounded_bl(corners.bottom_left)
        .border(FOCUS_EDGE)
        .border_color(colour)
}

/// The edge a field wears while it has the focus, by mouse or by keyboard: a
/// band inside its border in the colour the border takes then (the focus
/// line's, the accent as it stands out on every surface, or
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
    let accent = edge.unwrap_or(cx.theme().ring);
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
        AnyWindowHandle, AppContext as _, Bounds, BoxShadow, Context, Hsla, IntoElement,
        ParentElement as _, Pixels, Render, Rgba, Styled as _, TestAppContext, VisualTestContext,
        Window, WindowBounds, WindowOptions, div, point, px, size,
    };
    use neo_look::{Accent, FOCUS_EDGE, FOCUS_GAP, Look, Mode, Motion, Tone};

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
            let (accent, wrong) = (cx.theme().ring, cx.theme().danger);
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

    /// Lays `top` over `under` at its own strength, as the screen does.
    fn over(top: Hsla, under: Hsla) -> Hsla {
        let (a, b) = (Rgba::from(top), Rgba::from(under));
        let mix = |x: f32, y: f32| x * a.a + y * (1. - a.a);
        Hsla::from(Rgba {
            r: mix(a.r, b.r),
            g: mix(a.g, b.g),
            b: mix(a.b, b.b),
            a: 1.,
        })
    }

    /// The focus line, a field's edge or the ring any other control wears,
    /// is all that shows the focus: it must stand out at 3:1, as WCAG asks of
    /// a focus indicator, from whatever the control sits on (the page, a card,
    /// a popover, the sidebar and title bar, a tinted panel; on both sides of
    /// a ring off the edge, the gap being that surface too), and from an
    /// outline button's own fill for the line on its edge, in every look. A
    /// filled control, a primary button, keeps the gap between its fill and
    /// the line.
    #[gpui_kit::test]
    fn the_focus_line_shows_on_every_surface_in_every_look(cx: &mut TestAppContext) {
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
                        let ring = theme.ring;
                        let page = theme.background;
                        let outline_fill = if theme.is_dark() {
                            over(theme.input.opacity(0.3), page)
                        } else {
                            page
                        };
                        for (surface, under) in [
                            ("page", page),
                            ("card", neo_look::card(cx)),
                            ("popover", theme.popover),
                            ("sidebar", theme.sidebar),
                            ("title bar", theme.title_bar),
                            ("muted panel", over(theme.muted, page)),
                            ("outline button", outline_fill),
                        ] {
                            let ratio = contrast(ring, under);
                            let what = format!("{mode:?} {accent:?} {tone:?} on the {surface}");
                            if ratio < least.0 {
                                least = (ratio, what.clone());
                            }
                            assert!(ratio >= 3., "focus line {ratio:.2}:1, {what}");
                        }
                    }
                }
            }
            eprintln!("faintest focus line {:.2}:1 {}", least.0, least.1);
        });
    }

    /// Six controls, each of a kind of ring: an outline button, an empty
    /// check box and a group of toggles with borders of their own (on the
    /// edge), and a primary button, a switch and a ticked check box, filled
    /// (off the edge).
    struct Controls;

    impl Render for Controls {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .p_8()
                .flex()
                .gap_8()
                .items_center()
                .child(crate::Button::new("outline").outline().label("导出"))
                .child(crate::Button::new("primary").primary().label("保存"))
                .child(crate::Switch::new("switch").checked(true).label("通知"))
                .child(crate::Checkbox::new("check").label("记住"))
                .child(crate::Checkbox::new("ticked").checked(true).label("同步"))
                .child(crate::Choice::new("toggle", "粗体"))
        }
    }

    async fn controls(cx: &mut TestAppContext) -> AnyWindowHandle {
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
                            size(px(900.), px(200.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Controls),
                )
            })
            .await
            .expect("open test window");
        window
    }

    fn draw(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..2 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("draw");
            cx.run_until_parked();
        }
    }

    /// Where the ring was drawn in the last frame, if anywhere.
    fn ring(window: AnyWindowHandle, cx: &mut TestAppContext) -> Option<Bounds<Pixels>> {
        VisualTestContext::from_window(window, cx).debug_bounds("neo-focus-ring")
    }

    /// The keyboard's focus shows as one line, the width of a field's edge:
    /// on the edge of a control with a border of its own, a gap off the edge
    /// of one without. A click shows none.
    #[gpui_kit::test]
    async fn a_control_the_keyboard_focuses_wears_one_ring(cx: &mut TestAppContext) {
        let window = controls(cx).await;
        draw(window, cx);
        assert_eq!(ring(window, cx), None, "nothing has the focus");
        let off = FOCUS_GAP + FOCUS_EDGE;
        for (id, reach) in [
            ("outline", px(0.)),
            ("primary", off),
            ("switch", off),
            ("check", px(0.)),
            ("ticked", off),
            ("toggle", px(0.)),
        ] {
            cx.update_window(window, |_, window, cx| window.press("tab", cx))
                .expect("press tab");
            draw(window, cx);
            let control = cx
                .update_window(window, |_, window, _| {
                    let found = window.find(id);
                    assert_eq!(found.focused(), Some(true), "Tab reaches {id}");
                    found.bounds()
                })
                .expect("find");
            let drawn = ring(window, cx).unwrap_or_else(|| panic!("{id} wears no ring"));
            let grown = Bounds::from_corners(
                point(control.left() - reach, control.top() - reach),
                point(control.right() + reach, control.bottom() + reach),
            );
            let near = |a: Pixels, b: Pixels| (a - b).abs() < px(0.5);
            if matches!(id, "check" | "ticked") {
                // Round the box, on its border or off it, not the label: the
                // box is a rem square at the start of the row.
                let side = cx
                    .update_window(window, |_, window, _| window.rem_size())
                    .expect("rem");
                assert!(
                    near(drawn.left(), control.left() - reach)
                        && near(drawn.size.width, side + reach * 2.)
                        && near(drawn.size.height, side + reach * 2.),
                    "{id}'s ring {drawn:?} is {reach:?} out from its box in {control:?}"
                );
            } else if id == "switch" {
                // Round the track or the box, not the label beside it.
                assert!(
                    drawn.left() >= grown.left() - px(0.5)
                        && drawn.top() >= grown.top() - px(0.5)
                        && drawn.bottom() <= grown.bottom() + px(0.5)
                        && drawn.size.width < control.size.width,
                    "{id}'s ring {drawn:?} goes round its track in {control:?}"
                );
            } else {
                assert!(
                    near(drawn.left(), grown.left())
                        && near(drawn.top(), grown.top())
                        && near(drawn.right(), grown.right())
                        && near(drawn.bottom(), grown.bottom()),
                    "{id}'s ring {drawn:?} is {reach:?} out from {control:?}"
                );
            }
        }

        // A click moves the focus without a ring.
        cx.update_window(window, |_, window, cx| window.click("primary", cx))
            .expect("click");
        draw(window, cx);
        let focused = cx
            .update_window(window, |_, window, _| window.find("primary").focused())
            .expect("find");
        assert_eq!(focused, Some(true), "the click took the focus");
        assert_eq!(ring(window, cx), None, "a click wears no ring");
    }
}
