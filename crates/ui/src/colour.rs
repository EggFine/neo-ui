// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Picking a colour (`AccentColorPicker.tsx`, what its popover holds): a
//! plane to move across for how saturated and how bright, a strip for the
//! hue, a row of ready picks, and a field for the colour as it is written.
//!
//! [`ColourPicker`] keeps where the two knobs stand, which a colour alone
//! cannot say (a grey has no hue, black no saturation), and tells whoever
//! listens each time the colour changes. What goes round it (a title, a
//! line about the colour) is the page's to add.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::base::input::{InputEvent, InputState};
use gpui_kit::component::{ActiveTheme as _, Icon, ThemeStyled as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, Hex, hue_stops, mark_on, picked, picker_inks, quick_picks, radius_lg};
use rust_i18n::t;

use crate::Input;
use crate::arrows::{Along, move_focus};
use crate::keyboard_focus;

/// The colour was changed, to this.
pub struct ColourPicked(pub Hex);

/// Which of the two is being dragged.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Plane,
    Strip,
}

pub struct ColourPicker {
    /// Where the knobs stand: the hue in degrees, and how saturated and how
    /// bright, each from 0 to 1.
    hue: f32,
    saturation: f32,
    value: f32,
    colour: Hex,
    /// The colour as it is written, without its `#`.
    written: Entity<InputState>,
    /// What the pointer has hold of, from its press to its release. Shared
    /// with the handlers, which are made anew with every frame.
    held: Rc<Cell<Option<Part>>>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<ColourPicked> for ColourPicker {}

/// The id a ready pick goes by.
fn pick_id(pick: Hex) -> ElementId {
    ElementId::Name(format!("pick-{}", pick.text()).into())
}

fn digits(colour: Hex) -> String {
    colour.text().trim_start_matches('#').to_uppercase()
}

/// Ensures picking a hue from white, black, or neutral grey yields a visible
/// chromatic colour instead of remaining grey or turning `#000000` into `#d9d9d9`.
fn hue_strip_sv(saturation: f32, value: f32) -> (f32, f32) {
    let saturation = if saturation <= 0.01 { 0.75 } else { saturation };
    let value = if value <= 0.01 { 0.85 } else { value };
    (saturation, value)
}

impl ColourPicker {
    pub fn new(colour: Hex, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (hue, saturation, value) = colour.hsv();
        let written = cx.new(|cx| {
            let mut written = InputState::new(window, cx);
            written.set_value(digits(colour), window, cx);
            written
        });
        let subscriptions = vec![cx.subscribe_in(&written, window, |this, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => this.typed(window, cx),
            // Left half-written, it goes back to the colour there is.
            InputEvent::PressEnter { .. } | InputEvent::Blur => this.write_out(window, cx),
            _ => {}
        })];
        Self {
            hue,
            saturation,
            value,
            colour,
            written,
            held: Rc::new(Cell::new(None)),
            _subscriptions: subscriptions,
        }
    }

    pub fn colour(&self) -> Hex {
        self.colour
    }

    /// Shows another colour, one that was not picked here. Nobody is told.
    pub fn show(&mut self, colour: Hex, window: &mut Window, cx: &mut Context<Self>) {
        if colour == self.colour {
            return;
        }
        (self.hue, self.saturation, self.value) = colour.hsv();
        self.colour = colour;
        self.write_out(window, cx);
        cx.notify();
    }

    /// Puts the colour there is into the field.
    fn write_out(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = digits(self.colour);
        self.written.update(cx, |written, cx| {
            if written.value().as_ref() != text {
                written.set_value(text, window, cx);
            }
        });
    }

    /// The knobs moved.
    fn moved(&mut self, hue: f32, saturation: f32, value: f32, window: &mut Window, cx: &mut Context<Self>) {
        (self.hue, self.saturation, self.value) = (hue, saturation, value);
        let colour = Hex::from_hsv(hue, saturation, value);
        if colour != self.colour {
            self.colour = colour;
            self.write_out(window, cx);
            cx.emit(ColourPicked(colour));
        }
        cx.notify();
    }

    /// A colour picked whole: a ready one, or one written out.
    fn pick(&mut self, colour: Hex, window: &mut Window, cx: &mut Context<Self>) {
        let (hue, saturation, value) = colour.hsv();
        self.moved(hue, saturation, value, window, cx);
    }

    /// Something was typed: only what a colour is written with stays, and
    /// once it is all there, that is the colour.
    fn typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.written.read(cx).value();
        let clean: String = typed
            .chars()
            .filter(char::is_ascii_hexdigit)
            .take(6)
            .collect::<String>()
            .to_uppercase();
        if clean != typed.as_ref() {
            let kept = clean.clone();
            self.written.update(cx, |written, cx| written.set_value(kept, window, cx));
        }
        if clean.len() == 6
            && let Some(colour) = Hex::written(&clean)
        {
            self.pick(colour, window, cx);
        }
    }

    /// The pointer is at `at` over the plane, which lies in `bounds`.
    fn over_plane(&mut self, bounds: Bounds<Pixels>, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return;
        }
        let across = ((at.x - bounds.origin.x) / bounds.size.width).clamp(0., 1.);
        let down = ((at.y - bounds.origin.y) / bounds.size.height).clamp(0., 1.);
        self.moved(self.hue, across, 1. - down, window, cx);
    }

    /// The pointer is at `at` over the strip of hues.
    fn over_strip(&mut self, bounds: Bounds<Pixels>, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        if bounds.size.width <= px(0.) {
            return;
        }
        let across = ((at.x - bounds.origin.x) / bounds.size.width).clamp(0., 1.);
        // Short of the full turn, so the knob stays at the far end there.
        let hue = if across >= 1. { 359.9 } else { across * 360. };
        // A hue shows nothing on white, black, or neutral grey: lift saturation
        // and brightness so dragging the strip always yields a chromatic colour.
        let (saturation, value) = hue_strip_sv(self.saturation, self.value);
        self.moved(hue, saturation, value, window, cx);
    }

    /// What follows the pointer over one of the two, from a press inside it
    /// until the button is let go, wherever the pointer goes meanwhile.
    fn follows(&self, part: Part, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (picker, held) = (cx.weak_entity(), self.held.clone());
        canvas(
            |bounds, _, _| bounds,
            move |_, bounds: Bounds<Pixels>, window, _| {
                let to = move |picker: &WeakEntity<Self>, at: Point<Pixels>, window: &mut Window, cx: &mut App| {
                    picker
                        .update(cx, |this, cx| match part {
                            Part::Plane => this.over_plane(bounds, at, window, cx),
                            Part::Strip => this.over_strip(bounds, at, window, cx),
                        })
                        .ok();
                };
                window.on_mouse_event({
                    let (picker, held) = (picker.clone(), held.clone());
                    move |event: &MouseDownEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble
                            && event.button == MouseButton::Left
                            && bounds.contains(&event.position)
                        {
                            held.set(Some(part));
                            to(&picker, event.position, window, cx);
                            cx.stop_propagation();
                        }
                    }
                });
                window.on_mouse_event({
                    let (picker, held) = (picker.clone(), held.clone());
                    move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble && held.get() == Some(part) {
                            if event.pressed_button == Some(MouseButton::Left) {
                                to(&picker, event.position, window, cx);
                            } else {
                                // Let go where no release could be heard.
                                held.set(None);
                            }
                        }
                    }
                });
                window.on_mouse_event({
                    let held = held.clone();
                    move |event: &MouseUpEvent, _, _, _| {
                        if event.button == MouseButton::Left && held.get() == Some(part) {
                            held.set(None);
                        }
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

/// The knob that stands where the colour is.
fn knob(fill: Hsla, across: f32, down: f32) -> Div {
    let (white, black) = picker_inks();
    div()
        .absolute()
        .left(relative(across))
        .top(relative(down))
        .size_4()
        .ml(rems(-0.5))
        .mt(rems(-0.5))
        .rounded_full()
        .border_2()
        .border_color(white)
        .shadow_md()
        .bg(fill)
        // A hair of dark round the white, so it shows on a pale colour too.
        .child(
            div()
                .absolute()
                .top(px(-3.))
                .left(px(-3.))
                .right(px(-3.))
                .bottom(px(-3.))
                .rounded_full()
                .border_1()
                .border_color(black.opacity(0.3)),
        )
}

impl Render for ColourPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (edge, strong, mono) = (
            theme.foreground.opacity(0.12),
            theme.foreground,
            theme.mono_font_family.clone(),
        );
        let (white, black) = picker_inks();
        let pure = picked(Hex::from_hsv(self.hue, 1., 1.));
        let now = picked(self.colour);

        // The plane: the hue itself, white coming in from the left and black
        // from the foot.
        let plane = div()
            .relative()
            .h(rems(9.))
            .w_full()
            .flex_shrink_0()
            .cursor_crosshair()
            .child(
                div()
                    .size_full()
                    .rounded(radius_lg(cx))
                    .overflow_hidden()
                    .bg(pure)
                    .child(div().absolute().top_0().left_0().size_full().bg(linear_gradient(
                        90.,
                        linear_color_stop(white, 0.),
                        linear_color_stop(white.opacity(0.), 1.),
                    )))
                    .child(div().absolute().top_0().left_0().size_full().bg(linear_gradient(
                        0.,
                        linear_color_stop(black, 0.),
                        linear_color_stop(black.opacity(0.), 1.),
                    )))
                    // The edge is drawn over the colours, not round them: a
                    // border of its own would let the bare hue show through.
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .rounded(radius_lg(cx))
                            .border_1()
                            .border_color(edge),
                    ),
            )
            .child(knob(now, self.saturation, 1. - self.value))
            .child(self.follows(Part::Plane, cx));

        // The strip: once round the wheel. A gradient has two ends, so the
        // six stretches between the seven colours are laid side by side.
        let stops = hue_stops();
        let strip = div()
            .relative()
            .h(rems(0.875))
            .w_full()
            .flex_shrink_0()
            .cursor_pointer()
            .child(
                div()
                    .flex()
                    .size_full()
                    .rounded_full()
                    .overflow_hidden()
                    .border_1()
                    .border_color(edge)
                    .children(stops.windows(2).map(|pair| {
                        div().flex_1().h_full().bg(linear_gradient(
                            90.,
                            linear_color_stop(pair[0], 0.),
                            linear_color_stop(pair[1], 1.),
                        ))
                    })),
            )
            .child(knob(pure, self.hue / 360., 0.5))
            .child(self.follows(Part::Strip, cx));

        let colour = self.colour;
        let picks = quick_picks();
        let count = picks.len();
        // The ready picks are one stop for Tab, entered on the colour there
        // is, or else on the first; the arrow keys move between them, and
        // Enter or Space picks one.
        let pick_focus: Vec<(FocusHandle, bool)> = picks
            .iter()
            .map(|pick| keyboard_focus(&pick_id(*pick), window, cx))
            .collect();
        let stop = pick_focus
            .iter()
            .position(|(focus, _)| focus.is_focused(window))
            .or_else(|| picks.iter().position(|pick| *pick == colour))
            .unwrap_or(0);
        let handles: Vec<FocusHandle> = pick_focus.iter().map(|(focus, _)| focus.clone()).collect();
        let ready = div()
            .id("quick-picks")
            .role(Role::RadioGroup)
            .aria_label(SharedString::from(t!("a11y.quick_colours").into_owned()))
            .on_key_down(move |event, window, cx| {
                move_focus(&handles, Along::Both, event, window, cx);
            })
            .grid()
            .grid_cols(10)
            .gap(rems(0.375))
            .pt(rems(0.125))
            .children(picks.into_iter().enumerate().map(|(place, pick)| {
                let chosen = pick == colour;
                let (focus, ringed) = &pick_focus[place];
                div()
                    .id(pick_id(pick))
                    // One of a set, the chosen one said both ways, as the
                    // kit's own swatches are: readers read one or the other.
                    .role(Role::RadioButton)
                    .aria_label(pick.text().to_uppercase())
                    .aria_toggled(if chosen { Toggled::True } else { Toggled::False })
                    .aria_selected(chosen)
                    .aria_position_in_set(place + 1)
                    .aria_size_of_set(count)
                    .test_support()
                    .track_focus(&focus.clone().tab_stop(place == stop))
                    .when(*ringed, |this| this.focus_ring_style(window, cx))
                    .aspect_square()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .bg(picked(pick))
                    .map(|this| {
                        if chosen {
                            this.border_2().border_color(strong)
                        } else {
                            this.border_1().border_color(strong.opacity(0.15))
                        }
                    })
                    .when(chosen, |this| {
                        this.child(Icon::new(gpui_kit::assets::IconName::Check).size_3().text_color(mark_on(pick)))
                    })
                    .on_click(cx.listener(move |this, _, window, cx| this.pick(pick, window, cx)))
            }));

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(plane)
            .child(strip)
            .child(ready)
            .child(
                Input::new(&self.written)
                    .accessibility_label(SharedString::from(t!("a11y.colour_hex").into_owned()))
                    .prefix(div().font_family(mono.clone()).text_size(CAPTION).child("#"))
                    .font_family(mono)
                    .text_size(CAPTION),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn hue_strip_restores_saturation_and_value_from_black_grey_and_white() {
        // Pure black (#000000): s=0, v=0 -> chromatic colour instead of #d9d9d9 grey
        let (s_black, v_black) = hue_strip_sv(0.0, 0.0);
        assert!(s_black >= 0.7, "black must lift saturation: {s_black}");
        assert!(v_black >= 0.8, "black must lift value: {v_black}");
        let from_black = Hex::from_hsv(210.0, s_black, v_black);
        let (_, out_s, out_v) = from_black.hsv();
        assert!(out_s > 0.5 && out_v > 0.5, "got achromatic {from_black:?}");

        // Mid-grey (#808080): s=0, v=0.502 -> lifts saturation while preserving brightness
        let (s_grey, v_grey) = hue_strip_sv(0.0, 0.502);
        assert!(s_grey >= 0.7, "mid-grey must lift saturation: {s_grey}");
        assert!((v_grey - 0.502).abs() < 1e-4, "mid-grey keeps value: {v_grey}");
        let from_grey = Hex::from_hsv(120.0, s_grey, v_grey);
        assert_ne!(from_grey.text(), "#808080");

        // Pure white (#ffffff): s=0, v=1 -> lifts saturation, keeps value 1.0
        let (s_white, v_white) = hue_strip_sv(0.0, 1.0);
        assert!(s_white >= 0.7);
        assert!((v_white - 1.0).abs() < 1e-4);

        // Near-black / near-grey within epsilon 0.01
        let (s_near, v_near) = hue_strip_sv(0.005, 0.008);
        assert!(s_near >= 0.7 && v_near >= 0.8);

        // Existing chromatic colour preserves its saturation and value untouched
        let (s_chroma, v_chroma) = hue_strip_sv(0.62, 0.88);
        assert!((s_chroma - 0.62).abs() < 1e-6);
        assert!((v_chroma - 0.88).abs() < 1e-6);
    }
}

// Kept apart from `tests`: its glob import brings in GPUI's `test` attribute,
// so the `#[test]` that `#[gpui_kit::test]` expands to would expand again.
#[cfg(test)]
mod names {
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Bounds, ElementId, Role, TestAppContext, WindowBounds, WindowOptions, px, size,
    };
    use neo_look::{Look, Motion, quick_picks};

    use super::ColourPicker;

    #[gpui_kit::test]
    async fn the_ready_colours_are_one_choice_and_the_field_is_named(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let chosen = quick_picks()[3];
        let (window, picker) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(360.), px(520.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |window, cx| cx.new(|cx| ColourPicker::new(chosen, window, cx)),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let swatches = window.find_all_by_role(Role::RadioButton);
            assert_eq!(swatches.len(), quick_picks().len());
            for pick in quick_picks() {
                let swatch = window.find(ElementId::Name(format!("pick-{}", pick.text()).into()));
                let said = pick.text().to_uppercase();
                assert_eq!(swatch.label(), Some(said.as_str()));
                assert_eq!(swatch.selected(), Some(pick == chosen), "{said}");
            }
            let field = window.find_by_label(rust_i18n::t!("a11y.colour_hex").as_ref());
            let written = picker.read(cx).written.read(cx).value();
            assert_eq!(field.value(), Some(written.as_ref()));
            assert_eq!(
                written.as_ref(),
                chosen.text().trim_start_matches('#').to_uppercase()
            );
        })
        .expect("window is open");
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod keys {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{AppContext, Bounds, TestAppContext, WindowBounds, WindowOptions, px, size};
    use neo_look::{Look, Motion, quick_picks};

    use super::{ColourPicker, pick_id};

    #[gpui_kit::test]
    async fn a_ready_colour_is_picked_from_the_keyboard(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let picks = quick_picks();
        let (window, picker) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(360.), px(520.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |window, cx| cx.new(|cx| ColourPicker::new(picks[3], window, cx)),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.press("tab", cx);
            assert_eq!(
                window.find(pick_id(picks[3])).focused(),
                Some(true),
                "Tab starts on the colour there is"
            );
            window.press("right", cx);
            assert_eq!(window.find(pick_id(picks[4])).focused(), Some(true));
            assert_eq!(picker.read(cx).colour(), picks[3], "moving picks nothing");
            window.press("enter", cx);
            assert_eq!(picker.read(cx).colour(), picks[4]);
        })
        .expect("window is open");
    }
}
