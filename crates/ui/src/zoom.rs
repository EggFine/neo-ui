// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The zoom at the right of a document window's status bar, as Word, Excel
//! and PowerPoint draw it: a minus, a slider with 100% in its middle, a plus
//! and the level, which drops the presets and the fits when it has any.
//!
//! The owner keeps the zoom: [`ZoomControl::new`] is told it on every frame
//! and [`ZoomControl::on_change`] hears what the user asks for. How the
//! slider is dragged is the kit's (`SliderState`, kept here under the
//! control's id); its two halves map onto the range on either side of the
//! centre ([`zoom_to_fraction`]), and a drag that ends near the middle
//! lands on the centre itself.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{
    LayoutDirection, LogicalStyledExt as _, SliderIndicator, SliderThumb, SliderTrack,
    TestSupportExt as _, ValueMapping,
};
use gpui_kit::component::slider::{SliderEvent, SliderState, SliderValue};
use gpui_kit::component::{ActiveTheme as _, ThemeStyled as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::ZOOM_SLIDER;

use crate::{Button, DropdownMenu as _, Menu, MenuItem, Tooltip, keyboard_focus, ui_text};

/// The least and the most zoom, in per cent, until told otherwise.
const LEAST: f32 = 10.;
const MOST: f32 = 500.;
/// The zoom at the slider's middle.
const CENTRE: f32 = 100.;
/// How far the minus and the plus move the zoom: to the next tenth.
const BUTTON_STEP: f32 = 10.;
/// How far an arrow key and Page Up or Page Down move the slider.
const KEY_STEP: f32 = 1.;
const PAGE_STEP: f32 = 10.;
/// How near the middle of the slider, as a part of its length, a drag lands
/// on the centre.
const SNAP: f32 = 0.03;

type ChangeHandler = Rc<dyn Fn(&f32, &mut Window, &mut App)>;
type FitHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// The keys bound to zooming in, zooming out and back to the centre, shown
/// in the buttons' tooltips.
struct Shortcuts {
    zoom_in: Rc<dyn Action>,
    zoom_out: Rc<dyn Action>,
    reset: Rc<dyn Action>,
}

/// One of the fits the level drops, or the fit button: what the owner calls
/// it, and what it says.
#[derive(Clone)]
struct Fit {
    id: SharedString,
    label: SharedString,
}

/// Zoom out, the slider, zoom in and the level, in a row.
///
/// The level drops the [presets](ZoomControl::presets) and the
/// [fits](ZoomControl::fit) when it has some, and otherwise goes back to the
/// [centre](ZoomControl::centred_on). A screen reader hears a group called
/// "Zoom" holding the slider, whose value it reads as "120%", and the three
/// buttons.
#[derive(IntoElement)]
pub struct ZoomControl {
    id: ElementId,
    percent: f32,
    least: f32,
    most: f32,
    centre: f32,
    step: f32,
    presets: Vec<f32>,
    fits: Vec<Fit>,
    fit_button: Option<Fit>,
    slider_shown: bool,
    shortcuts: Option<Shortcuts>,
    on_change: Option<ChangeHandler>,
    on_fit: Option<FitHandler>,
}

impl ZoomControl {
    /// The control for a zoom of `percent` per cent, kept by its owner.
    pub fn new(id: impl Into<ElementId>, percent: f32) -> Self {
        Self {
            id: id.into(),
            percent,
            least: LEAST,
            most: MOST,
            centre: CENTRE,
            step: BUTTON_STEP,
            presets: Vec::new(),
            fits: Vec::new(),
            fit_button: None,
            slider_shown: true,
            shortcuts: None,
            on_change: None,
            on_fit: None,
        }
    }

    /// The least and the most zoom, in per cent: 10 to 500 until told
    /// otherwise.
    pub fn range(mut self, least: f32, most: f32) -> Self {
        self.least = least.min(most);
        self.most = most.max(least);
        self
    }

    /// How far the minus and the plus move the zoom, to the next multiple of
    /// it: 10 until told otherwise.
    pub fn step(mut self, step: f32) -> Self {
        if step > 0. && step.is_finite() {
            self.step = step;
        }
        self
    }

    /// The zoom at the slider's middle, where a drag near it lands and where
    /// the level goes back to: 100 until told otherwise.
    pub fn centred_on(mut self, percent: f32) -> Self {
        self.centre = percent;
        self
    }

    /// The zooms the level drops, in per cent, in the order given.
    pub fn presets(mut self, presets: impl IntoIterator<Item = f32>) -> Self {
        self.presets = presets.into_iter().collect();
        self
    }

    /// A fit the level drops after its presets, such as "Page Width", called
    /// `id` in [`ZoomControl::on_fit`].
    pub fn fit(mut self, id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.fits.push(Fit {
            id: id.into(),
            label: label.into(),
        });
        self
    }

    /// A button after the level that fits the page to the window, as
    /// PowerPoint's does, called `id` in [`ZoomControl::on_fit`]; `label` is
    /// its tooltip and its name.
    pub fn fit_button(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        self.fit_button = Some(Fit {
            id: id.into(),
            label: label.into(),
        });
        self
    }

    /// Whether the slider is shown: it gives way when the window is narrow,
    /// leaving the buttons and the level.
    pub fn slider_shown(mut self, shown: bool) -> Self {
        self.slider_shown = shown;
        self
    }

    /// The actions bound to zooming in, out and back to the centre: their
    /// keys are shown in the buttons' tooltips, as the keymap has them.
    pub fn shortcuts(
        mut self,
        zoom_in: Box<dyn Action>,
        zoom_out: Box<dyn Action>,
        reset: Box<dyn Action>,
    ) -> Self {
        self.shortcuts = Some(Shortcuts {
            zoom_in: Rc::from(zoom_in),
            zoom_out: Rc::from(zoom_out),
            reset: Rc::from(reset),
        });
        self
    }

    /// Called with the zoom the user asks for, in per cent, inside the range.
    pub fn on_change(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with the id of the fit the user chose, from the level's menu
    /// or the fit button.
    pub fn on_fit(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_fit = Some(Rc::new(handler));
        self
    }
}

/// Where a zoom of `percent` sits along a slider from `least` to `most` with
/// `centre` in its middle: each half of the slider covers its side of the
/// range evenly, so `centre` is at `0.5`, `least` at `0` and `most` at `1`.
/// A centre outside the range leaves the slider even from end to end.
pub fn zoom_to_fraction(percent: f32, least: f32, centre: f32, most: f32) -> f32 {
    let spans = most > least;
    if !spans || !percent.is_finite() {
        return 0.;
    }
    let percent = percent.clamp(least, most);
    let fraction = if !(centre > least && centre < most) {
        (percent - least) / (most - least)
    } else if percent <= centre {
        0.5 * (percent - least) / (centre - least)
    } else {
        0.5 + 0.5 * (percent - centre) / (most - centre)
    };
    fraction.clamp(0., 1.)
}

/// The zoom at `fraction` along the slider: the inverse of
/// [`zoom_to_fraction`].
pub fn fraction_to_zoom(fraction: f32, least: f32, centre: f32, most: f32) -> f32 {
    let spans = most > least;
    if !spans {
        return least;
    }
    let fraction = if fraction.is_finite() {
        fraction.clamp(0., 1.)
    } else {
        0.
    };
    let percent = if !(centre > least && centre < most) {
        least + (most - least) * fraction
    } else if fraction <= 0.5 {
        least + (centre - least) * fraction / 0.5
    } else {
        centre + (most - centre) * (fraction - 0.5) / 0.5
    };
    percent.clamp(least, most)
}

/// The zoom a drag to `percent` lands on: the centre when it is within
/// [`SNAP`] of the slider's length of it, else where it was dropped.
fn snapped(percent: f32, least: f32, centre: f32, most: f32) -> f32 {
    if !(centre > least && centre < most) {
        return percent;
    }
    let from_middle = (zoom_to_fraction(percent, least, centre, most) - 0.5).abs();
    if from_middle <= SNAP { centre } else { percent }
}

/// The zoom the minus (`up` false) or the plus moves `percent` to: the next
/// multiple of `step` below or above it, inside the range.
fn stepped(percent: f32, step: f32, up: bool, least: f32, most: f32) -> f32 {
    // A zoom a hair off a multiple counts as on it.
    let at = percent / step;
    let near = at.round();
    let on = (at - near).abs() < 1e-3;
    let next = if up {
        if on { near + 1. } else { at.ceil() }
    } else if on {
        near - 1.
    } else {
        at.floor()
    };
    (next * step).clamp(least, most)
}

/// Where a key moves the slider from `percent`, if it is one that moves it:
/// an arrow by one, Page Up and Page Down by ten, Home and End to the ends.
fn keyed(key: &str, percent: f32, least: f32, most: f32, rtl: bool) -> Option<f32> {
    let percent = percent.round();
    let toward_most = if rtl { -KEY_STEP } else { KEY_STEP };
    let to = match key {
        "right" => percent + toward_most,
        "left" => percent - toward_most,
        "up" => percent + KEY_STEP,
        "down" => percent - KEY_STEP,
        "pageup" => percent + PAGE_STEP,
        "pagedown" => percent - PAGE_STEP,
        "home" => least,
        "end" => most,
        _ => return None,
    };
    Some(to.clamp(least, most))
}

/// What a zoom says: "120%".
fn said(percent: f32) -> SharedString {
    ui_text!("zoom.percent", percent = percent.round())
}

/// The slider kept under the control's id, and what to tell of a drag.
struct Slide {
    slider: Entity<SliderState>,
    /// The range and centre the slider was made for.
    made_for: (f32, f32, f32),
    /// The zoom last told to the owner, or last told by it.
    told: f32,
    on_change: Option<ChangeHandler>,
    _drags: Subscription,
}

impl Slide {
    fn new(
        percent: f32,
        made_for: (f32, f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let slider = cx.new(|_| slider_state(percent, made_for));
        let drags = cx.subscribe_in(
            &slider,
            window,
            |this: &mut Slide, slider, event, window, cx| {
                let SliderEvent::Change(SliderValue::Single(percent)) = event else {
                    return;
                };
                let (least, centre, most) = this.made_for;
                let landed = snapped(*percent, least, centre, most);
                if landed != *percent {
                    slider.update(cx, |slider, cx| slider.set_value(landed, window, cx));
                }
                if landed != this.told {
                    this.told = landed;
                    if let Some(on_change) = this.on_change.clone() {
                        on_change(&landed, window, cx);
                    }
                }
            },
        );
        Self {
            slider,
            made_for,
            told: percent,
            on_change: None,
            _drags: drags,
        }
    }
}

/// The kit's slider state for a zoom slider of `least`, `centre` and `most`.
fn slider_state(percent: f32, (least, centre, most): (f32, f32, f32)) -> SliderState {
    SliderState::new()
        .min(least)
        .max(most)
        .step(KEY_STEP)
        .mapping(ValueMapping::custom(
            move |percent| zoom_to_fraction(percent, least, centre, most),
            move |fraction| fraction_to_zoom(fraction, least, centre, most),
        ))
        .default_value(percent)
}

impl ZoomControl {
    /// Moves to `percent`, if that is another zoom, and says so.
    fn change(
        on_change: &Option<ChangeHandler>,
        from: f32,
        to: f32,
        window: &mut Window,
        cx: &mut App,
    ) {
        if to != from
            && let Some(on_change) = on_change
        {
            on_change(&to, window, cx);
        }
    }

    /// A button's tooltip: `label`, and the keys bound to `action`.
    fn tip(
        label: SharedString,
        action: Option<Rc<dyn Action>>,
    ) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        move |window, cx| {
            let tooltip = Tooltip::new(label.clone());
            match &action {
                Some(action) => tooltip.action(action.as_ref(), None),
                None => tooltip,
            }
            .build(window, cx)
        }
    }

    fn render_slider(
        &self,
        slide: &Entity<Slide>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let id: ElementId = (self.id.clone(), "zoom-slider").into();
        let (focus, ringed) = keyboard_focus(&id, window, cx);
        let slider = slide.read(cx).slider.clone();
        let fraction = slider.read(cx).percentage().end;
        let (percent, least, most) = (self.percent, self.least, self.most);
        let theme = cx.theme();
        let bar = theme.tokens.slider_bar;
        let thumb_fill = theme.tokens.slider_thumb;
        let ring = theme.ring;
        let on_key = self.on_change.clone();
        let on_increment = self.on_change.clone();
        let on_decrement = self.on_change.clone();
        let on_set = self.on_change.clone();
        let keyed_slider = slider.clone();
        let set_slider = slider.clone();

        div()
            .id(id)
            .test_support()
            .track_focus(&focus.tab_stop(true))
            .role(Role::Slider)
            .aria_label(ui_text!("zoom.slider"))
            .aria_value(said(percent))
            .aria_numeric_value(percent.round() as f64)
            .aria_min_numeric_value(least as f64)
            .aria_max_numeric_value(most as f64)
            .aria_numeric_value_step(KEY_STEP as f64)
            .aria_orientation(Orientation::Horizontal)
            .flex_shrink_0()
            .w(ZOOM_SLIDER)
            .flex()
            .items_center()
            .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                Self::change(
                    &on_increment,
                    percent,
                    (percent.round() + KEY_STEP).min(most),
                    window,
                    cx,
                );
            })
            .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                Self::change(
                    &on_decrement,
                    percent,
                    (percent.round() - KEY_STEP).max(least),
                    window,
                    cx,
                );
            })
            .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                let Some(accesskit::ActionData::NumericValue(to)) = data else {
                    return;
                };
                if !to.is_finite() {
                    return;
                }
                let to = (*to as f32).round().clamp(least, most);
                set_slider.update(cx, |slider, cx| slider.set_value(to, window, cx));
                Self::change(&on_set, percent, to, window, cx);
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let rtl = LayoutDirection::global(cx).is_rtl();
                let Some(to) = keyed(&event.keystroke.key, percent, least, most, rtl) else {
                    return;
                };
                cx.stop_propagation();
                keyed_slider.update(cx, |slider, cx| slider.set_value(to, window, cx));
                Self::change(&on_key, percent, to, window, cx);
            })
            .child(
                SliderTrack::new(&slider)
                    .flex()
                    .items_center()
                    .w_full()
                    .h(rems(1.5))
                    .child(
                        SliderIndicator::new(&slider)
                            .relative()
                            .w_full()
                            .h(rems(0.25))
                            .rounded_full_style(cx)
                            .bg(bar.opacity(0.2))
                            // The middle, where 100% is.
                            .child(
                                div()
                                    .absolute()
                                    .top(rems(-0.125))
                                    .inset_s(relative(0.5), cx)
                                    .w(px(1.))
                                    .h(rems(0.5))
                                    .bg(bar.opacity(0.45)),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .h_full()
                                    .inset_s(relative(0.), cx)
                                    .w(relative(fraction))
                                    .rounded_full_style(cx)
                                    .bg(bar),
                            )
                            .child(
                                SliderThumb::new(&slider)
                                    .absolute()
                                    .top(rems(-0.25))
                                    .inset_s(relative(fraction), cx)
                                    .ms(rems(-0.375), cx)
                                    .size(rems(0.75))
                                    .rounded_full_style(cx)
                                    .bg(thumb_fill)
                                    .border_2()
                                    .border_color(bar)
                                    .cursor_pointer()
                                    .when(ringed, |this| {
                                        this.shadow(vec![BoxShadow {
                                            color: ring.opacity(0.5),
                                            offset: point(px(0.), px(0.)),
                                            blur_radius: px(0.),
                                            spread_radius: px(3.),
                                            inset: false,
                                        }])
                                    }),
                            ),
                    ),
            )
    }
}

impl RenderOnce for ZoomControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let made_for = (self.least, self.centre, self.most);
        let percent = self.percent.clamp(self.least, self.most);
        let slide = window.use_keyed_state((id.clone(), "zoom-slide"), cx, |window, cx| {
            Slide::new(percent, made_for, window, cx)
        });
        // Follow the owner: its zoom, its range and whom to tell.
        slide.update(cx, |slide, cx| {
            slide.on_change = self.on_change.clone();
            slide.told = percent;
            if slide.made_for != made_for {
                slide.made_for = made_for;
                slide
                    .slider
                    .update(cx, |slider, _| *slider = slider_state(percent, made_for));
            }
        });
        let slider = slide.read(cx).slider.clone();
        if slider.read(cx).value() != SliderValue::Single(percent) {
            slider.update(cx, |slider, cx| slider.set_value(percent, window, cx));
        }

        let menu_open = window.use_keyed_state((id.clone(), "zoom-menu-open"), cx, |_, _| false);
        let shortcuts = self.shortcuts.as_ref();
        let (zoom_in, zoom_out, reset) = (
            shortcuts.map(|keys| keys.zoom_in.clone()),
            shortcuts.map(|keys| keys.zoom_out.clone()),
            shortcuts.map(|keys| keys.reset.clone()),
        );
        let (least, most, centre, step) = (self.least, self.most, self.centre, self.step);

        let out_label = ui_text!("zoom.zoom_out");
        let on_out = self.on_change.clone();
        let minus = Button::new((id.clone(), "zoom-out"))
            .ghost()
            .xsmall()
            .icon(IconName::Minus)
            .accessibility_label(out_label.clone())
            .disabled(percent <= least)
            .on_click(move |_, window, cx| {
                let to = stepped(percent, step, false, least, most);
                Self::change(&on_out, percent, to, window, cx);
            });
        let minus = StatefulInteractiveElement::tooltip(minus, Self::tip(out_label, zoom_out));

        let in_label = ui_text!("zoom.zoom_in");
        let on_in = self.on_change.clone();
        let plus = Button::new((id.clone(), "zoom-in"))
            .ghost()
            .xsmall()
            .icon(IconName::Plus)
            .accessibility_label(in_label.clone())
            .disabled(percent >= most)
            .on_click(move |_, window, cx| {
                let to = stepped(percent, step, true, least, most);
                Self::change(&on_in, percent, to, window, cx);
            });
        let plus = StatefulInteractiveElement::tooltip(plus, Self::tip(in_label, zoom_in));

        let level = Button::new((id.clone(), "zoom-level"))
            .ghost()
            .xsmall()
            .min_w(rems(3.25))
            .label(said(percent))
            .accessibility_label(ui_text!("zoom.level"));
        let level = if self.presets.is_empty() && self.fits.is_empty() {
            let on_reset = self.on_change.clone();
            let level = level.on_click(move |_, window, cx| {
                Self::change(&on_reset, percent, centre, window, cx);
            });
            StatefulInteractiveElement::tooltip(
                level,
                Self::tip(ui_text!("zoom.reset", percent = centre.round()), reset),
            )
            .into_any_element()
        } else {
            let presets = self.presets.clone();
            let fits = self.fits.clone();
            let on_pick = self.on_change.clone();
            let on_fit = self.on_fit.clone();
            let open = *menu_open.read(cx);
            level
                .accessibility_expanded(open)
                // Over the level, lined up on its right: the status bar is at
                // the bottom right of the window.
                .dropdown_menu_with_anchor(Anchor::BottomRight, move |menu, _, _| {
                    level_menu(menu, percent, &presets, &fits, &on_pick, &on_fit)
                })
                .on_open_change(move |open, _, cx| {
                    menu_open.update(cx, |shown, cx| {
                        if *shown != *open {
                            *shown = *open;
                            cx.notify();
                        }
                    });
                })
                .into_any_element()
        };

        let fit_button = self.fit_button.clone().map(|fit| {
            let on_fit = self.on_fit.clone();
            let button = Button::new((id.clone(), "zoom-fit"))
                .ghost()
                .xsmall()
                .icon(IconName::Maximize)
                .accessibility_label(fit.label.clone())
                .on_click(move |_, window, cx| {
                    if let Some(on_fit) = &on_fit {
                        on_fit(&fit.id, window, cx);
                    }
                });
            StatefulInteractiveElement::tooltip(button, Self::tip(fit.label.clone(), None))
        });

        let slider_el = self
            .slider_shown
            .then(|| self.render_slider(&slide, window, cx));

        div()
            .id(id)
            .test_support()
            .role(Role::Group)
            .aria_label(ui_text!("zoom.group"))
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(rems(0.125))
            .child(minus)
            .children(slider_el)
            .child(plus)
            .child(level)
            .children(fit_button)
    }
}

/// The level's menu: the presets, the current one checked, then the fits.
fn level_menu(
    mut menu: Menu,
    percent: f32,
    presets: &[f32],
    fits: &[Fit],
    on_pick: &Option<ChangeHandler>,
    on_fit: &Option<FitHandler>,
) -> Menu {
    menu = menu
        .accessibility_label(ui_text!("zoom.level"))
        .check_side(gpui_kit::component::Side::Right);
    for &preset in presets {
        let on_pick = on_pick.clone();
        menu = menu.item(
            MenuItem::new(said(preset))
                .checked((preset - percent).abs() < 0.5)
                .on_click(move |_, window, cx| {
                    ZoomControl::change(&on_pick, percent, preset, window, cx);
                }),
        );
    }
    if !presets.is_empty() && !fits.is_empty() {
        menu = menu.separator();
    }
    for fit in fits {
        let on_fit = on_fit.clone();
        let id = fit.id.clone();
        menu = menu.item(
            MenuItem::new(fit.label.clone()).on_click(move |_, window, cx| {
                if let Some(on_fit) = &on_fit {
                    on_fit(&id, window, cx);
                }
            }),
        );
    }
    menu
}

#[cfg(test)]
mod tests {
    use super::{fraction_to_zoom, keyed, snapped, stepped, zoom_to_fraction};

    #[::core::prelude::v1::test]
    fn the_centre_is_the_middle_and_the_ends_are_the_ends() {
        assert_eq!(zoom_to_fraction(100., 10., 100., 500.), 0.5);
        assert_eq!(zoom_to_fraction(10., 10., 100., 500.), 0.);
        assert_eq!(zoom_to_fraction(500., 10., 100., 500.), 1.);
        // Beyond the range, the ends.
        assert_eq!(zoom_to_fraction(5., 10., 100., 500.), 0.);
        assert_eq!(zoom_to_fraction(900., 10., 100., 500.), 1.);
        assert_eq!(zoom_to_fraction(f32::NAN, 10., 100., 500.), 0.);
        // Each half is even: 55% is halfway from 10% to 100%.
        assert!((zoom_to_fraction(55., 10., 100., 500.) - 0.25).abs() < 1e-6);
        assert!((zoom_to_fraction(300., 10., 100., 500.) - 0.75).abs() < 1e-6);
        assert!(zoom_to_fraction(60., 10., 100., 500.) < zoom_to_fraction(90., 10., 100., 500.));
    }

    #[::core::prelude::v1::test]
    fn a_zoom_comes_back_from_its_place_on_the_slider() {
        for (least, centre, most) in [(10., 100., 500.), (10., 100., 400.), (25., 100., 300.)] {
            let mut last = -1.;
            for percent in [least, 25., 33., 50., 75., 99., 100., 101., 150., 250., most] {
                if percent < least || percent > most {
                    continue;
                }
                let fraction = zoom_to_fraction(percent, least, centre, most);
                assert!(fraction >= last, "{percent} keeps the order");
                last = fraction;
                let back = fraction_to_zoom(fraction, least, centre, most);
                assert!(
                    (back - percent).abs() < 0.01,
                    "{percent} came back as {back}"
                );
            }
        }
        assert_eq!(fraction_to_zoom(0.5, 10., 100., 500.), 100.);
        assert_eq!(fraction_to_zoom(-1., 10., 100., 500.), 10.);
        assert_eq!(fraction_to_zoom(f32::INFINITY, 10., 100., 500.), 10.);
    }

    #[::core::prelude::v1::test]
    fn a_centre_outside_the_range_leaves_the_slider_even() {
        assert!((zoom_to_fraction(50., 0., 500., 100.) - 0.5).abs() < 1e-6);
        assert!((fraction_to_zoom(0.25, 0., 0., 100.) - 25.).abs() < 1e-6);
        // A range of one zoom has nowhere to go.
        assert_eq!(zoom_to_fraction(100., 100., 100., 100.), 0.);
        assert_eq!(fraction_to_zoom(0.7, 100., 100., 100.), 100.);
    }

    #[::core::prelude::v1::test]
    fn a_drag_near_the_middle_lands_on_the_centre() {
        // 3% of the slider either side of the middle: from 94.6% to 124%
        // on a slider from 10% to 500%.
        assert_eq!(snapped(103., 10., 100., 500.), 100.);
        assert_eq!(snapped(124., 10., 100., 500.), 100.);
        assert_eq!(snapped(95., 10., 100., 500.), 100.);
        assert_eq!(snapped(94., 10., 100., 500.), 94.);
        assert_eq!(snapped(125., 10., 100., 500.), 125.);
        assert_eq!(snapped(300., 10., 100., 500.), 300.);
        // With no middle to keep, nothing snaps.
        assert_eq!(snapped(101., 100., 100., 500.), 101.);
    }

    #[::core::prelude::v1::test]
    fn the_buttons_go_to_the_next_tenth() {
        assert_eq!(stepped(100., 10., true, 10., 500.), 110.);
        assert_eq!(stepped(100., 10., false, 10., 500.), 90.);
        assert_eq!(stepped(105., 10., true, 10., 500.), 110.);
        assert_eq!(stepped(105., 10., false, 10., 500.), 100.);
        // A hair off a tenth counts as on it.
        assert_eq!(stepped(109.9999, 10., true, 10., 500.), 120.);
        assert_eq!(stepped(15., 10., false, 10., 500.), 10.);
        assert_eq!(stepped(10., 10., false, 10., 500.), 10.);
        assert_eq!(stepped(495., 10., true, 10., 500.), 500.);
        assert_eq!(stepped(500., 10., true, 10., 500.), 500.);
    }

    #[::core::prelude::v1::test]
    fn the_keys_move_by_one_by_ten_and_to_the_ends() {
        assert_eq!(keyed("right", 120., 10., 500., false), Some(121.));
        assert_eq!(keyed("up", 120., 10., 500., false), Some(121.));
        assert_eq!(keyed("left", 120., 10., 500., false), Some(119.));
        assert_eq!(keyed("down", 120.4, 10., 500., false), Some(119.));
        assert_eq!(keyed("pageup", 120., 10., 500., false), Some(130.));
        assert_eq!(keyed("pagedown", 120., 10., 500., false), Some(110.));
        assert_eq!(keyed("home", 120., 10., 500., false), Some(10.));
        assert_eq!(keyed("end", 120., 10., 500., false), Some(500.));
        assert_eq!(keyed("pageup", 495., 10., 500., false), Some(500.));
        assert_eq!(keyed("a", 120., 10., 500., false), None);
        // Right to left, the slider grows to the left.
        assert_eq!(keyed("right", 120., 10., 500., true), Some(119.));
        assert_eq!(keyed("left", 120., 10., 500., true), Some(121.));
    }
}

// Kept apart from `tests`, which may glob-import GPUI's `test` attribute.
#[cfg(test)]
mod window_tests {
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, ElementId, Entity, IntoElement,
        ParentElement, Render, Role, SharedString, Styled, TestAppContext, Window, WindowBounds,
        WindowOptions, div, point, px, size,
    };
    use neo_look::{Look, Motion};

    use super::ZoomControl;

    /// A status bar's zoom, kept here as an owner keeps it.
    struct Harness {
        percent: f32,
        told: Vec<f32>,
        fitted: Vec<SharedString>,
        menu: bool,
        slider: bool,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let mut zoom = ZoomControl::new("zoom", self.percent)
                .slider_shown(self.slider)
                .on_change(cx.listener(|this, percent: &f32, _, cx| {
                    this.told.push(*percent);
                    this.percent = *percent;
                    cx.notify();
                }))
                .on_fit(cx.listener(|this, id: &SharedString, _, cx| {
                    this.fitted.push(id.clone());
                    cx.notify();
                }))
                .fit_button("fit-window", "适应窗口大小");
            if self.menu {
                zoom = zoom
                    .presets([50., 100., 200.])
                    .fit("page-width", "页宽")
                    .fit("whole-page", "整页");
            }
            div().size_full().p_4().flex().items_end().child(zoom)
        }
    }

    async fn open(
        percent: f32,
        menu: bool,
        cx: &mut TestAppContext,
    ) -> (AnyWindowHandle, Entity<Harness>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let harness = cx.new(|_| Harness {
            percent,
            told: Vec::new(),
            fitted: Vec::new(),
            menu,
            slider: true,
        });
        let view = harness.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(560.), px(320.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, _| view,
                )
            })
            .await
            .expect("open test window");
        settle(window, cx);
        (window, harness)
    }

    fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..3 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
    }

    fn part(name: &'static str) -> ElementId {
        (ElementId::from("zoom"), name).into()
    }

    fn told(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<f32> {
        cx.update(|cx| harness.read(cx).told.clone())
    }

    /// Moves the focus as Tab does until it is on the slider.
    fn focus_slider(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..8 {
            let on = cx
                .update_window(window, |_, window, cx| {
                    window.render_frame(cx);
                    if window.find(part("zoom-slider")).focused() == Some(true) {
                        return true;
                    }
                    window.focus_next(cx);
                    false
                })
                .expect("window is open");
            if on {
                return;
            }
        }
        panic!("Tab never reached the slider");
    }

    fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .expect("window is open");
        settle(window, cx);
    }

    #[gpui_kit::test]
    async fn every_part_is_named_and_the_slider_says_the_zoom(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("zh-CN");
        let (window, _) = open(120., true, cx).await;
        cx.update_window(window, |_, window, _| {
            let group = window.find("zoom");
            assert_eq!(group.role(), Some(Role::Group));
            assert_eq!(group.label(), Some("缩放"));
            let slider = window.find(part("zoom-slider"));
            assert_eq!(slider.role(), Some(Role::Slider));
            assert_eq!(slider.label(), Some("缩放"));
            assert_eq!(slider.value(), Some("120%"));
            assert_eq!(slider.numeric_value(), Some(120.));
            assert_eq!(window.find(part("zoom-out")).label(), Some("缩小"));
            assert_eq!(window.find(part("zoom-in")).label(), Some("放大"));
            let level = window.find(part("zoom-level"));
            assert_eq!(level.label(), Some("缩放级别"));
            assert_eq!(level.expanded(), Some(false), "it drops a menu");
            assert_eq!(window.find(part("zoom-fit")).label(), Some("适应窗口大小"));
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn the_buttons_move_to_the_next_tenth_and_stop_at_the_ends(cx: &mut TestAppContext) {
        let (window, harness) = open(125., false, cx).await;
        cx.update_window(window, |_, window, cx| window.click(part("zoom-in"), cx))
            .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| window.click(part("zoom-out"), cx))
            .expect("window is open");
        settle(window, cx);
        assert_eq!(told(&harness, cx), [130., 120.]);

        cx.update(|cx| {
            harness.update(cx, |this, cx| {
                this.percent = 10.;
                cx.notify();
            })
        });
        settle(window, cx);
        cx.update_window(window, |_, window, _| {
            assert_eq!(window.find(part("zoom-out")).disabled(), Some(true));
            assert_ne!(window.find(part("zoom-in")).disabled(), Some(true));
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn the_slider_keys_move_by_one_by_ten_and_to_the_ends(cx: &mut TestAppContext) {
        let (window, harness) = open(120., false, cx).await;
        focus_slider(window, cx);
        for key in ["right", "pageup", "left", "pagedown", "home", "end"] {
            press(key, window, cx);
        }
        assert_eq!(told(&harness, cx), [121., 131., 130., 120., 10., 500.]);
    }

    #[gpui_kit::test]
    async fn the_slider_follows_the_owner(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let (window, harness) = open(120., false, cx).await;
        cx.update(|cx| {
            harness.update(cx, |this, cx| {
                this.percent = 250.;
                cx.notify();
            })
        });
        settle(window, cx);
        cx.update_window(window, |_, window, _| {
            let slider = window.find(part("zoom-slider"));
            assert_eq!(slider.numeric_value(), Some(250.));
            assert_eq!(slider.value(), Some("250%"));
        })
        .expect("window is open");
        assert!(
            told(&harness, cx).is_empty(),
            "the owner's own change is not told back"
        );
    }

    #[gpui_kit::test]
    async fn a_press_near_the_middle_lands_on_the_centre(cx: &mut TestAppContext) {
        let (window, harness) = open(300., false, cx).await;
        let bounds = cx
            .update_window(window, |_, window, _| {
                window.find(part("zoom-slider")).bounds()
            })
            .expect("window is open");
        let (width, height) = (bounds.size.width, bounds.size.height);
        // Two pixels right of the middle is 117%, which lands on 100%.
        cx.update_window(window, |_, window, cx| {
            window.click_at(
                part("zoom-slider"),
                point(width * 0.5 + px(2.), height * 0.5),
                cx,
            )
        })
        .expect("window is open");
        settle(window, cx);
        assert_eq!(told(&harness, cx), [100.]);
        // Three quarters of the way along is 300%, well off the middle.
        cx.update_window(window, |_, window, cx| {
            window.click_at(part("zoom-slider"), point(width * 0.75, height * 0.5), cx)
        })
        .expect("window is open");
        settle(window, cx);
        assert_eq!(told(&harness, cx), [100., 300.]);
    }

    #[gpui_kit::test]
    async fn the_level_drops_the_presets_and_the_fits(cx: &mut TestAppContext) {
        let (window, harness) = open(120., true, cx).await;
        cx.update_window(window, |_, window, cx| window.click(part("zoom-level"), cx))
            .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| {
            assert_eq!(window.find(part("zoom-level")).expanded(), Some(true));
            let menus = window.find_all_by_role(Role::Menu);
            assert_eq!(menus.len(), 1, "the level's menu is open");
            // 50%, 100%, 200%, a separator, Page Width, Whole Page.
            window.within("popup-menu").click(2usize, cx);
        })
        .expect("window is open");
        settle(window, cx);
        assert_eq!(told(&harness, cx), [200.]);

        cx.update_window(window, |_, window, cx| window.click(part("zoom-level"), cx))
            .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| {
            window.within("popup-menu").click(4usize, cx)
        })
        .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| window.click(part("zoom-fit"), cx))
            .expect("window is open");
        settle(window, cx);
        cx.update(|cx| {
            let fitted: Vec<&str> = harness
                .read(cx)
                .fitted
                .iter()
                .map(|id| id.as_ref())
                .collect();
            assert_eq!(fitted, ["page-width", "fit-window"]);
        });
    }

    #[gpui_kit::test]
    async fn without_presets_the_level_goes_back_to_the_centre(cx: &mut TestAppContext) {
        let (window, harness) = open(160., false, cx).await;
        cx.update_window(window, |_, window, cx| {
            assert_eq!(window.find(part("zoom-level")).expanded(), None);
            window.click(part("zoom-level"), cx);
        })
        .expect("window is open");
        settle(window, cx);
        assert_eq!(told(&harness, cx), [100.]);
    }

    #[gpui_kit::test]
    async fn the_slider_gives_way_when_told(cx: &mut TestAppContext) {
        let (window, harness) = open(100., false, cx).await;
        cx.update(|cx| {
            harness.update(cx, |this, cx| {
                this.slider = false;
                cx.notify();
            })
        });
        settle(window, cx);
        cx.update_window(window, |_, window, _| {
            assert!(window.try_find(part("zoom-slider")).is_none());
            assert!(window.try_find(part("zoom-in")).is_some());
            assert!(window.try_find(part("zoom-level")).is_some());
        })
        .expect("window is open");
    }
}
