// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Picking a colour (`AccentColorPicker.tsx`, what its popover holds): a
//! plane to move across for how saturated and how bright, a strip for the
//! hue, a row of ready picks, and a field for the colour as it is written.
//! [`ColourPicker::with_alpha`] adds a strip for how opaque the colour is,
//! over a chequered ground, and a field for that in per cent; the colour's
//! field then takes eight digits too (`RRGGBBAA`).
//!
//! [`ColourPicker`] keeps where the knobs stand, which a colour alone
//! cannot say (a grey has no hue, black no saturation), and tells whoever
//! listens each time the colour changes. What goes round it (a title, a
//! line about the colour) is the page's to add.
//!
//! The plane and the strips take the keys as sliders do: on the plane, Left
//! and Right move how saturated by a hundredth, Up and Down how bright (a
//! tenth with Shift, or with Page Up and Page Down); on a strip, the arrows
//! move by one (a tenth with Shift), Page Up and Page Down by ten, Home and
//! End to the ends.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::base::input::{InputEvent, InputState};
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{
    CAPTION, CHECKER, COLOUR_PICKER_MIN, Hex, checker_inks, hue_stops, mark_on, picked, picker_inks, quick_picks,
    radius_lg,
};
use rust_i18n::t;

use crate::Input;
use crate::arrows::{Along, move_focus};
use crate::focus::{Ring, focus_ring};
use crate::{keyboard_focus, ui_text};

/// The colour was changed, to this.
pub struct ColourPicked(pub Hex);

/// How opaque the colour is was changed, to this, from 0 (not at all) to 1
/// (wholly): told by a picker [with a strip for it](ColourPicker::with_alpha).
pub struct AlphaPicked(pub f32);

/// Which of the three is being dragged.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Plane,
    Strip,
    Alpha,
}

/// The far end of the strip of hues: short of the full turn, so that its
/// knob stays at that end.
const HUE_END: f32 = 359.9;

pub struct ColourPicker {
    /// Where the knobs stand: the hue in degrees, and how saturated and how
    /// bright, each from 0 to 1.
    hue: f32,
    saturation: f32,
    value: f32,
    colour: Hex,
    /// How opaque, from 0 to 1, when the picker shows a strip for it.
    alpha: Option<f32>,
    /// The colour as it is written, without its `#`.
    written: Entity<InputState>,
    /// How opaque, as it is written, in per cent.
    alpha_written: Entity<InputState>,
    /// Whether the fields are to be written afresh as the picker is next
    /// drawn: told to show its opacity before there was a window to write
    /// with.
    rewrite: bool,
    /// The focus the plane and the two strips take, for their keys.
    plane_focus: FocusHandle,
    hue_focus: FocusHandle,
    alpha_focus: FocusHandle,
    /// What the pointer has hold of, from its press to its release. Shared
    /// with the handlers, which are made anew with every frame.
    held: Rc<Cell<Option<Part>>>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<ColourPicked> for ColourPicker {}
impl EventEmitter<AlphaPicked> for ColourPicker {}

/// The id a ready pick goes by.
fn pick_id(pick: Hex) -> ElementId {
    ElementId::Name(format!("pick-{}", pick.text()).into())
}

fn digits(colour: Hex) -> String {
    colour.text().trim_start_matches('#').to_uppercase()
}

/// An opacity kept between 0 and 1; one that is not a number is wholly
/// opaque.
fn clean_alpha(alpha: f32) -> f32 {
    if alpha.is_nan() {
        1.
    } else {
        alpha.clamp(0., 1.)
    }
}

/// How opaque, as the last two digits of a colour written with eight.
fn alpha_byte(alpha: f32) -> u8 {
    (clean_alpha(alpha) * 255.).round() as u8
}

/// A colour written with six digits, or with eight, the last two for how
/// opaque it is (`RRGGBBAA`): the `#` optional, in either case.
pub(crate) fn read_rgba(text: &str) -> Option<(Hex, Option<f32>)> {
    let digits = text.trim().trim_start_matches('#');
    if !digits.chars().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    match digits.len() {
        6 => Some((Hex::written(digits)?, None)),
        8 => {
            let colour = Hex::written(&digits[..6])?;
            let alpha = u8::from_str_radix(&digits[6..], 16).ok()?;
            Some((colour, Some(f32::from(alpha) / 255.)))
        }
        _ => None,
    }
}

/// A colour as its field writes it: six digits, and two more for how opaque
/// when the picker shows that and it is not wholly so.
pub(crate) fn write_rgba(colour: Hex, alpha: Option<f32>) -> String {
    match alpha.map(alpha_byte) {
        Some(byte) if byte < u8::MAX => format!("{}{byte:02X}", digits(colour)),
        _ => digits(colour),
    }
}

/// A part from 0 to 1 moved by `by` hundredths, kept on whole hundredths and
/// inside the range.
fn by_percent(part: f32, by: f32) -> f32 {
    (((part * 100.).round() + by) / 100.).clamp(0., 1.)
}

/// How far an arrow moves a knob, in hundredths or degrees: one, or ten
/// with Shift.
fn arrow_step(shift: bool) -> f32 {
    if shift { 10. } else { 1. }
}

/// Where a key moves the plane's knob from `saturation` and `value`, if it
/// is one that moves it: Left and Right for how saturated, Up and Down for
/// how bright, Page Up and Page Down by a tenth of that.
fn plane_keyed(key: &str, shift: bool, saturation: f32, value: f32) -> Option<(f32, f32)> {
    let step = arrow_step(shift);
    Some(match key {
        "left" => (by_percent(saturation, -step), value),
        "right" => (by_percent(saturation, step), value),
        "up" => (saturation, by_percent(value, step)),
        "down" => (saturation, by_percent(value, -step)),
        "pageup" => (saturation, by_percent(value, 10.)),
        "pagedown" => (saturation, by_percent(value, -10.)),
        _ => return None,
    })
}

/// Where a key moves the hue's knob from `hue`, in degrees, if it is one
/// that moves it.
fn hue_keyed(key: &str, shift: bool, hue: f32) -> Option<f32> {
    let step = arrow_step(shift);
    let hue = hue.round();
    let to = match key {
        "right" | "up" => hue + step,
        "left" | "down" => hue - step,
        "pageup" => hue + 10.,
        "pagedown" => hue - 10.,
        "home" => 0.,
        "end" => HUE_END,
        _ => return None,
    };
    Some(to.clamp(0., HUE_END))
}

/// Where a key moves the opacity's knob from `alpha`, if it is one that
/// moves it.
fn alpha_keyed(key: &str, shift: bool, alpha: f32) -> Option<f32> {
    let step = arrow_step(shift);
    Some(match key {
        "right" | "up" => by_percent(alpha, step),
        "left" | "down" => by_percent(alpha, -step),
        "pageup" => by_percent(alpha, 10.),
        "pagedown" => by_percent(alpha, -10.),
        "home" => 0.,
        "end" => 1.,
        _ => return None,
    })
}

/// A part from 0 to 1 in whole hundredths, as said and written.
fn hundredths(part: f32) -> f32 {
    (part * 100.).round()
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
        let alpha_written = cx.new(|cx| InputState::new(window, cx));
        let mut subscriptions = vec![cx.subscribe_in(&written, window, |this, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => this.typed(window, cx),
            // Left half-written, it goes back to the colour there is.
            InputEvent::PressEnter { .. } | InputEvent::Blur => this.write_out(window, cx),
            _ => {}
        })];
        subscriptions.push(cx.subscribe_in(
            &alpha_written,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => this.alpha_typed(window, cx),
                InputEvent::PressEnter { .. } | InputEvent::Blur => this.write_out(window, cx),
                _ => {}
            },
        ));
        Self {
            hue,
            saturation,
            value,
            colour,
            alpha: None,
            written,
            alpha_written,
            rewrite: false,
            plane_focus: cx.focus_handle().tab_stop(true),
            hue_focus: cx.focus_handle().tab_stop(true),
            alpha_focus: cx.focus_handle().tab_stop(true),
            held: Rc::new(Cell::new(None)),
            _subscriptions: subscriptions,
        }
    }

    /// Shows a strip for how opaque the colour is, from `alpha` (0, not at
    /// all, to 1, wholly), and a field for it in per cent; the colour's
    /// field then takes eight digits too. A change to it is told with
    /// [`AlphaPicked`].
    pub fn with_alpha(mut self, alpha: f32) -> Self {
        self.alpha = Some(clean_alpha(alpha));
        self.rewrite = true;
        self
    }

    /// How opaque the colour is, from 0 to 1, when the picker shows that.
    pub fn alpha(&self) -> Option<f32> {
        self.alpha
    }

    /// Shows another opacity, one that was not picked here, and the strip
    /// for it if it was not shown yet. Nobody is told.
    pub fn show_alpha(&mut self, alpha: f32, window: &mut Window, cx: &mut Context<Self>) {
        let alpha = clean_alpha(alpha);
        if self.alpha == Some(alpha) {
            return;
        }
        self.alpha = Some(alpha);
        self.write_out(window, cx);
        cx.notify();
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

    /// Puts the colour there is into the fields.
    fn write_out(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.write_colour(window, cx);
        self.write_alpha(window, cx);
    }

    /// Puts the colour there is, and how opaque, into the colour's field.
    fn write_colour(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = write_rgba(self.colour, self.alpha);
        self.written.update(cx, |written, cx| {
            if written.value().as_ref() != text {
                written.set_value(text, window, cx);
            }
        });
    }

    /// Puts how opaque the colour is into its field, in per cent.
    fn write_alpha(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(alpha) = self.alpha else {
            return;
        };
        let text = hundredths(alpha).to_string();
        self.alpha_written.update(cx, |written, cx| {
            if written.value().as_ref() != text {
                written.set_value(text, window, cx);
            }
        });
    }

    /// The colour was typed whole: the knobs go to it, and whoever listens
    /// is told, but the field is left as it was typed.
    fn typed_to(&mut self, colour: Hex, cx: &mut Context<Self>) {
        (self.hue, self.saturation, self.value) = colour.hsv();
        if colour != self.colour {
            self.colour = colour;
            cx.emit(ColourPicked(colour));
        }
        cx.notify();
    }

    /// How opaque moved, to `alpha`: whoever listens is told. Says whether
    /// it moved, for the caller to write the fields it did not type in.
    fn alpha_to(&mut self, alpha: f32, cx: &mut Context<Self>) -> bool {
        let alpha = clean_alpha(alpha);
        if self.alpha.is_none() || self.alpha == Some(alpha) {
            return false;
        }
        self.alpha = Some(alpha);
        cx.emit(AlphaPicked(alpha));
        cx.notify();
        true
    }

    /// How opaque moved, from its strip or its keys.
    fn alpha_moved(&mut self, alpha: f32, window: &mut Window, cx: &mut Context<Self>) {
        if self.alpha_to(alpha, cx) {
            self.write_out(window, cx);
        }
    }

    /// Something was typed in the field for how opaque: only digits stay,
    /// and a number of them is the opacity in per cent, up to a hundred.
    fn alpha_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.alpha_written.read(cx).value();
        let clean: String = typed.chars().filter(char::is_ascii_digit).take(3).collect();
        if clean != typed.as_ref() {
            let kept = clean.clone();
            self.alpha_written
                .update(cx, |written, cx| written.set_value(kept, window, cx));
        }
        let Ok(percent) = clean.parse::<u16>() else {
            return;
        };
        let percent = f32::from(percent.min(100));
        // The opacity there is, said in whole per cents, is no change.
        if self.alpha.map(hundredths) == Some(percent) {
            return;
        }
        if self.alpha_to(percent / 100., cx) {
            self.write_colour(window, cx);
        }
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
        let most = if self.alpha.is_some() { 8 } else { 6 };
        let clean: String = typed
            .chars()
            .filter(char::is_ascii_hexdigit)
            .take(most)
            .collect::<String>()
            .to_uppercase();
        if clean != typed.as_ref() {
            let kept = clean.clone();
            self.written.update(cx, |written, cx| written.set_value(kept, window, cx));
        }
        // Six digits are a colour, eight a colour and how opaque. What was
        // typed stays as it is until Enter, or until the focus leaves.
        if let Some((colour, alpha)) = read_rgba(&clean) {
            self.typed_to(colour, cx);
            if let Some(alpha) = alpha
                && self.alpha.map(alpha_byte) != Some(alpha_byte(alpha))
                && self.alpha_to(alpha, cx)
            {
                self.write_alpha(window, cx);
            }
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

    /// The pointer is at `at` over the strip of opacities.
    fn over_alpha(
        &mut self,
        bounds: Bounds<Pixels>,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if bounds.size.width <= px(0.) {
            return;
        }
        let across = ((at.x - bounds.origin.x) / bounds.size.width).clamp(0., 1.);
        self.alpha_moved(across, window, cx);
    }

    /// A key pressed on the plane, a strip of hues or of opacities.
    fn keyed(
        &mut self,
        part: Part,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let modifiers = event.keystroke.modifiers;
        if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
            return;
        }
        let (key, shift) = (event.keystroke.key.as_str(), modifiers.shift);
        let moved = match part {
            Part::Plane => plane_keyed(key, shift, self.saturation, self.value)
                .map(|(saturation, value)| self.moved(self.hue, saturation, value, window, cx)),
            Part::Strip => hue_keyed(key, shift, self.hue).map(|hue| {
                // As for a drag: a hue shows nothing on a grey.
                let (saturation, value) = hue_strip_sv(self.saturation, self.value);
                self.moved(hue, saturation, value, window, cx);
            }),
            Part::Alpha => self
                .alpha
                .and_then(|alpha| alpha_keyed(key, shift, alpha))
                .map(|alpha| self.alpha_moved(alpha, window, cx)),
        };
        if moved.is_some() {
            cx.stop_propagation();
        }
    }

    /// A step a screen reader asks of a strip (Increment, Decrement), taken
    /// as Up or Down is.
    fn nudged(&mut self, part: Part, up: bool, window: &mut Window, cx: &mut Context<Self>) {
        let key = if up { "up" } else { "down" };
        match part {
            Part::Plane => {}
            Part::Strip => {
                if let Some(hue) = hue_keyed(key, false, self.hue) {
                    let (saturation, value) = hue_strip_sv(self.saturation, self.value);
                    self.moved(hue, saturation, value, window, cx);
                }
            }
            Part::Alpha => {
                if let Some(alpha) = self.alpha.and_then(|alpha| alpha_keyed(key, false, alpha)) {
                    self.alpha_moved(alpha, window, cx);
                }
            }
        }
    }

    /// The focus one of the three takes.
    fn focus_of(&self, part: Part) -> &FocusHandle {
        match part {
            Part::Plane => &self.plane_focus,
            Part::Strip => &self.hue_focus,
            Part::Alpha => &self.alpha_focus,
        }
    }

    /// What follows the pointer over one of the three, from a press inside
    /// it until the button is let go, wherever the pointer goes meanwhile.
    /// The press gives it the focus, for its keys.
    fn follows(&self, part: Part, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (picker, held) = (cx.weak_entity(), self.held.clone());
        let focus = self.focus_of(part).clone();
        canvas(
            |bounds, _, _| bounds,
            move |_, bounds: Bounds<Pixels>, window, _| {
                let to = move |picker: &WeakEntity<Self>, at: Point<Pixels>, window: &mut Window, cx: &mut App| {
                    picker
                        .update(cx, |this, cx| match part {
                            Part::Plane => this.over_plane(bounds, at, window, cx),
                            Part::Strip => this.over_strip(bounds, at, window, cx),
                            Part::Alpha => this.over_alpha(bounds, at, window, cx),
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
                            window.focus(&focus, cx);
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

impl ColourPicker {
    /// The strip of opacities: the colour from none of it to all of it, over
    /// a chequered ground that shows through.
    fn alpha_strip(
        &self,
        alpha: f32,
        now: Hsla,
        edge: Hsla,
        ringed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (light, _) = checker_inks();
        div()
            .id("colour-alpha")
            .test_support()
            .track_focus(&self.alpha_focus)
            .role(Role::Slider)
            .aria_label(ui_text!("colour.alpha"))
            .aria_value(ui_text!("colour.alpha_value", percent = hundredths(alpha)))
            .aria_numeric_value(f64::from(hundredths(alpha)))
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .aria_orientation(Orientation::Horizontal)
            .on_key_down(
                cx.listener(|this, event, window, cx| this.keyed(Part::Alpha, event, window, cx)),
            )
            .on_a11y_action(AccessibleAction::Increment, nudge(Part::Alpha, true, cx))
            .on_a11y_action(AccessibleAction::Decrement, nudge(Part::Alpha, false, cx))
            .relative()
            .h(rems(0.875))
            .w_full()
            .flex_shrink_0()
            .cursor_pointer()
            .child(
                div()
                    .relative()
                    .size_full()
                    .rounded_full()
                    .bg(light)
                    .child(checkered())
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .rounded_full()
                            .border_1()
                            .border_color(edge)
                            .bg(linear_gradient(
                                90.,
                                linear_color_stop(now.opacity(0.), 0.),
                                linear_color_stop(now, 1.),
                            )),
                    ),
            )
            .child(knob(
                "alpha",
                now.opacity(alpha),
                (alpha, 0.5),
                ringed,
                window,
                cx,
            ))
            .child(self.follows(Part::Alpha, cx))
    }
}

/// What a screen reader's Increment (`up`) or Decrement does on a strip.
fn nudge(
    part: Part,
    up: bool,
    cx: &mut Context<ColourPicker>,
) -> impl FnMut(Option<&accesskit::ActionData>, &mut Window, &mut App) + 'static {
    let picker = cx.weak_entity();
    move |_, window, cx| {
        picker
            .update(cx, |this, cx| this.nudged(part, up, window, cx))
            .ok();
    }
}

/// The chequered ground of the strip of opacities: dark squares on the
/// strip's light ground, kept clear of its round ends.
fn checkered() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let square = CHECKER.to_pixels(window.rem_size());
            if square <= px(0.) {
                return;
            }
            let (_, dark) = checker_inks();
            let end = bounds.size.height / 2.;
            let (left, right) = (bounds.left() + end, bounds.right() - end);
            let mut top = bounds.top();
            let mut row = 0;
            while top < bounds.bottom() {
                let tall = square.min(bounds.bottom() - top);
                let mut x = left + if row % 2 == 0 { px(0.) } else { square };
                while x < right {
                    let wide = square.min(right - x);
                    window.paint_quad(fill(Bounds::new(point(x, top), size(wide, tall)), dark));
                    x += square * 2.;
                }
                top += square;
                row += 1;
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The knob that stands where the colour is.
/// A thumb on the plane or a strip (`part`, which tests find its hair by).
fn knob(
    part: &'static str,
    fill: Hsla,
    (across, down): (f32, f32),
    ringed: bool,
    window: &Window,
    cx: &App,
) -> Div {
    let (white, black) = picker_inks();
    let knob = div()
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
        .bg(fill);
    if ringed {
        // The keyboard's focus takes the place of the hair: the white rim
        // and one line round it, not a third ring outside both.
        focus_ring(knob, Ring::Beside, window, cx)
    } else {
        // A hair of dark round the white, so it shows on a pale colour too.
        knob.child(
            div()
                .when(cfg!(test), |this| {
                    this.debug_selector(|| format!("colour-knob-hair-{part}"))
                })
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
}

impl Render for ColourPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.rewrite {
            self.rewrite = false;
            self.write_out(window, cx);
        }
        let ringed =
            |focus: &FocusHandle| focus.is_focused(window) && window.last_input_was_keyboard();
        let (plane_ringed, hue_ringed, alpha_ringed) = (
            ringed(&self.plane_focus),
            ringed(&self.hue_focus),
            ringed(&self.alpha_focus),
        );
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
            .id("colour-plane")
            .test_support()
            .track_focus(&self.plane_focus)
            .role(Role::Slider)
            .aria_label(ui_text!("colour.plane"))
            .aria_value(ui_text!(
                "colour.plane_value",
                saturation = hundredths(self.saturation),
                brightness = hundredths(self.value)
            ))
            .on_key_down(
                cx.listener(|this, event, window, cx| this.keyed(Part::Plane, event, window, cx)),
            )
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
            .child(knob(
                "plane",
                now,
                (self.saturation, 1. - self.value),
                plane_ringed,
                window,
                cx,
            ))
            .child(self.follows(Part::Plane, cx));

        // The strip: once round the wheel. A gradient has two ends, so the
        // six stretches between the seven colours are laid side by side.
        let stops = hue_stops();
        let strip = div()
            .id("colour-hue")
            .test_support()
            .track_focus(&self.hue_focus)
            .role(Role::Slider)
            .aria_label(ui_text!("colour.hue"))
            .aria_value(ui_text!("colour.hue_value", degrees = self.hue.round()))
            .aria_numeric_value(f64::from(self.hue.round()))
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(360.)
            .aria_orientation(Orientation::Horizontal)
            .on_key_down(
                cx.listener(|this, event, window, cx| this.keyed(Part::Strip, event, window, cx)),
            )
            .on_a11y_action(AccessibleAction::Increment, nudge(Part::Strip, true, cx))
            .on_a11y_action(AccessibleAction::Decrement, nudge(Part::Strip, false, cx))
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
            .child(knob(
                "hue",
                pure,
                (self.hue / 360., 0.5),
                hue_ringed,
                window,
                cx,
            ))
            .child(self.follows(Part::Strip, cx));

        let alpha_strip = self
            .alpha
            .map(|alpha| self.alpha_strip(alpha, now, edge, alpha_ringed, window, cx));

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
                    .when(*ringed, |this| focus_ring(this, Ring::Outside, window, cx))
            }));

        let shown_alpha = self.alpha.is_some();
        let alpha_field = shown_alpha.then(|| {
            div().w(rems(4.5)).flex_shrink_0().child(
                Input::new(&self.alpha_written)
                    .accessibility_label(ui_text!("colour.alpha_field"))
                    .suffix(div().text_size(CAPTION).child("%"))
                    .font_family(mono.clone())
                    .text_size(CAPTION),
            )
        });

        div()
            .flex()
            .flex_col()
            .gap_3()
            // In a row that gives it no width it would shrink to its
            // content, a sliver with its fields cut off.
            .min_w(COLOUR_PICKER_MIN)
            .child(plane)
            .child(strip)
            .children(alpha_strip)
            .child(ready)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div().flex_1().min_w_0().child(
                            Input::new(&self.written)
                                .accessibility_label(SharedString::from(
                                    t!("a11y.colour_hex").into_owned(),
                                ))
                                .prefix(div().font_family(mono.clone()).text_size(CAPTION).child("#"))
                                .font_family(mono)
                                .text_size(CAPTION),
                        ),
                    )
                    .children(alpha_field),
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

#[cfg(test)]
mod written {
    use neo_look::Hex;

    use super::{alpha_keyed, hue_keyed, plane_keyed, read_rgba, write_rgba};

    #[::core::prelude::v1::test]
    fn eight_digits_come_back_as_they_were_written() {
        for text in ["FF000080", "3DD5FF00", "12345678", "ABCDEF01"] {
            let (colour, alpha) = read_rgba(text).expect("eight digits");
            assert_eq!(write_rgba(colour, alpha), text);
        }
        let (colour, alpha) = read_rgba("#ff000080").expect("with a #, in lower case");
        assert_eq!(colour, Hex::new(0xff, 0, 0));
        assert_eq!(alpha, Some(128. / 255.));
        // Six digits are a colour alone, written so again.
        assert_eq!(
            read_rgba("3DD5FF"),
            Some((Hex::new(0x3d, 0xd5, 0xff), None))
        );
        assert_eq!(write_rgba(Hex::new(0x3d, 0xd5, 0xff), None), "3DD5FF");
        // Wholly opaque, or with no opacity shown: six.
        assert_eq!(write_rgba(Hex::new(0x3d, 0xd5, 0xff), Some(1.)), "3DD5FF");
        assert_eq!(write_rgba(Hex::new(0x3d, 0xd5, 0xff), Some(0.)), "3DD5FF00");
        for text in [
            "",
            "FFF",
            "FF00008",
            "FF0000800",
            "GG000080",
            "+F000080",
            "FF00 080",
        ] {
            assert_eq!(read_rgba(text), None, "{text:?}");
        }
    }

    #[::core::prelude::v1::test]
    fn the_plane_moves_by_a_hundredth_and_a_tenth_with_shift() {
        let (saturation, value) = plane_keyed("right", false, 0.5, 0.5).expect("moves");
        assert!((saturation - 0.51).abs() < 1e-6 && (value - 0.5).abs() < 1e-6);
        let (saturation, value) = plane_keyed("up", true, 0.5, 0.5).expect("moves");
        assert!((saturation - 0.5).abs() < 1e-6 && (value - 0.6).abs() < 1e-6);
        let (_, value) = plane_keyed("pagedown", false, 0.5, 0.5).expect("moves");
        assert!((value - 0.4).abs() < 1e-6);
        // On whole hundredths, and inside the plane.
        let (saturation, _) = plane_keyed("left", false, 0.623, 0.5).expect("moves");
        assert!((saturation - 0.61).abs() < 1e-6);
        assert_eq!(plane_keyed("left", true, 0.03, 0.5), Some((0., 0.5)));
        assert_eq!(plane_keyed("up", false, 0.5, 1.), Some((0.5, 1.)));
        assert_eq!(plane_keyed("home", false, 0.5, 0.5), None);
    }

    #[::core::prelude::v1::test]
    fn the_strips_move_by_one_by_ten_and_to_the_ends() {
        assert_eq!(hue_keyed("right", false, 210.), Some(211.));
        assert_eq!(hue_keyed("left", true, 210.), Some(200.));
        assert_eq!(hue_keyed("pageup", false, 210.4), Some(220.));
        assert_eq!(hue_keyed("home", false, 210.), Some(0.));
        assert_eq!(hue_keyed("end", false, 210.), Some(359.9));
        assert_eq!(hue_keyed("right", false, 359.9), Some(359.9));
        assert_eq!(hue_keyed("down", false, 0.), Some(0.));
        assert_eq!(hue_keyed("a", false, 0.), None);
        assert_eq!(alpha_keyed("left", false, 0.5), Some(0.49));
        assert_eq!(alpha_keyed("pageup", false, 0.95), Some(1.));
        assert_eq!(alpha_keyed("home", false, 0.5), Some(0.));
        assert_eq!(alpha_keyed("end", false, 0.5), Some(1.));
        assert_eq!(alpha_keyed("tab", false, 0.5), None);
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
mod room {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{COLOUR_PICKER_MIN, Look, Motion, quick_picks};

    use super::ColourPicker;

    /// A picker in a row that gives it no width, beside what it picked, as
    /// the gallery's first sample has it.
    struct Row {
        picker: Entity<ColourPicker>,
    }

    impl Render for Row {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .items_start()
                .gap_6()
                .child(self.picker.clone())
                .child(div().child("#3dd5ff"))
        }
    }

    #[gpui_kit::test]
    async fn a_picker_given_no_width_keeps_its_shape(cx: &mut TestAppContext) {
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
                            size(px(640.), px(520.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| {
                        cx.new(|cx| Row {
                            picker: cx.new(|cx| ColourPicker::new(quick_picks()[0], window, cx)),
                        })
                    },
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let least = COLOUR_PICKER_MIN.to_pixels(window.rem_size());
            let plane = window.find("colour-plane").bounds();
            assert!(
                plane.size.width >= least,
                "the plane is {:?} wide, under {least:?}",
                plane.size.width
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
            // Past the plane and the strip of hues, which take the keys too.
            for _ in 0..3 {
                window.press("tab", cx);
            }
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
