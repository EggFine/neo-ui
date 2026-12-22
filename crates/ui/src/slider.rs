// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The slider (`slider.tsx`) of one value, kept by its owner: [`Slider`].
//!
//! How it is dragged and stepped from the keyboard are the kit's slider's
//! own, whose state is kept here under the slider's id. It is drawn here, in
//! the kit's slider's shapes and colours, so that its thumb wears the one
//! focus ring every control does, and only when the keyboard put it there.
//!
//! A screen reader hears where it stands, never what it sets: give each
//! slider `.accessibility_label(...)`, usually the label beside it.

use std::rc::Rc;

use gpui_kit::base::{
    LogicalStyledExt as _, Slider as BaseSlider, SliderIndicator, SliderThumb, SliderTrack,
};
use gpui_kit::component::slider::{Slider as KitSlider, SliderEvent, SliderState, SliderValue};
use gpui_kit::component::{ActiveTheme as _, ThemeStyled as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::focus::{Ring, focus_ring};
use crate::keyboard_focus;

type ChangeHandler = Rc<dyn Fn(&f32, &mut Window, &mut App)>;

/// A slider of one value, from the least to the most.
///
/// Its owner keeps the value: [`Slider::new`] is told it on every frame and
/// [`Slider::on_change`] hears where the user moves it, by dragging, by a
/// click on the track, or by the arrow keys, Page Up, Page Down, Home and
/// End. Until the owner takes the new value, the slider goes back to the
/// one it is told.
///
/// It is as tall as its thumb, one rem, and as wide as it is told.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    least: f32,
    most: f32,
    step: f32,
    disabled: bool,
    said: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl Slider {
    /// A slider standing at `value`, from 0 to 100 in steps of 1 until told
    /// otherwise.
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value,
            least: 0.,
            most: 100.,
            step: 1.,
            disabled: false,
            said: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The least and the most value, at its two ends.
    pub fn range(mut self, least: f32, most: f32) -> Self {
        if least.is_finite() && most.is_finite() {
            self.least = least.min(most);
            self.most = most.max(least);
        }
        self
    }

    /// How far it moves at a time, by the pointer or an arrow key.
    pub fn step(mut self, step: f32) -> Self {
        if step > 0. && step.is_finite() {
            self.step = step;
        }
        self
    }

    /// Greyed out: it stands at its value and cannot be moved.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The name a screen reader gives it: what it sets, usually the label
    /// beside it. Where it stands is its value.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// Called with the value the user moves it to, each time it is another.
    pub fn on_change(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl crate::FieldControl for Slider {
    fn label_from_field(mut self, label: SharedString) -> Self {
        self.said.get_or_insert(label);
        self
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The kit's slider state kept under a slider's id, and whom to tell of a
/// move.
struct Held {
    slider: Entity<SliderState>,
    /// The value last told to the owner, or last told by it.
    told: f32,
    on_change: Option<ChangeHandler>,
    _moves: Subscription,
}

impl Held {
    fn new(state: SliderState, value: f32, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let slider = cx.new(|_| state);
        let moves = cx.subscribe_in(&slider, window, |this: &mut Held, _, event, window, cx| {
            let (SliderEvent::Change(SliderValue::Single(value))
            | SliderEvent::Release(SliderValue::Single(value))) = event
            else {
                return;
            };
            if *value != this.told {
                this.told = *value;
                if let Some(on_change) = this.on_change.clone() {
                    on_change(value, window, cx);
                }
            }
        });
        Self {
            slider,
            told: value,
            on_change: None,
            _moves: moves,
        }
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (least, most, step) = (self.least, self.most, self.step);
        let value = self.value.clamp(least, most);
        let held = window.use_keyed_state((self.id.clone(), "slider"), cx, |window, cx| {
            let state = SliderState::new()
                .min(least)
                .max(most)
                .step(step)
                .default_value(value);
            Held::new(state, value, window, cx)
        });
        // Follow the owner: its range, its value and whom to tell.
        let slider = held.update(cx, |held, _| {
            held.on_change = self.on_change.clone();
            held.told = value;
            held.slider.clone()
        });
        slider.update(cx, |slider, cx| {
            if slider.min_value() != least {
                slider.set_min(least, window, cx);
            }
            if slider.max_value() != most {
                slider.set_max(most, window, cx);
            }
            if slider.step_value() != step {
                slider.set_step(step, window, cx);
            }
            if slider.value() != SliderValue::Single(value) {
                slider.set_value(value, window, cx);
            }
        });

        let (focus, ringed) = keyboard_focus(&self.id, window, cx);
        let disabled = self.disabled;
        let fraction = slider.read(cx).percentage().end;
        let theme = cx.theme();
        let (bar, thumb_fill) = (theme.tokens.slider_bar, theme.tokens.slider_thumb);
        // The one track a value moves along, a progress bar's too; a little
        // more of the text's colour while it is pressed.
        let (track, pressed) = (crate::track(cx), theme.foreground.opacity(0.26));
        let thumb = SliderThumb::new(&slider)
            .disabled(disabled)
            .absolute()
            // Centred on the bar and on its value, in rems as the bar is.
            .top(rems(-0.3125))
            .inset_s(relative(fraction), cx)
            .ms(rems(-0.5), cx)
            .size_4()
            .flex()
            .flex_shrink_0()
            .rounded_full_style(cx)
            .bg(bar.opacity(0.5))
            .p(px(1.))
            .cursor_pointer()
            .child(
                div()
                    .size_full()
                    .rounded_full_style(cx)
                    .bg(thumb_fill),
            )
            .when(ringed, |this| focus_ring(this, Ring::Outside, window, cx));
        let mut drawn = BaseSlider::new(&slider)
            .disabled(disabled)
            // Keep the focus while disabled, so that Tab still leaves it either way.
            .when(!disabled || focus.is_focused(window), |this| {
                this.track_focus(&focus.clone().tab_stop(!disabled))
            })
            .when_some(self.said, |this, said| this.accessibility_label(said))
            .flex()
            .flex_1()
            .items_center()
            .justify_center()
            .w_full()
            // As tall as its thumb (1rem): the kit lays its track out in a box
            // half as tall again, which would set whatever is over and under
            // it further off than the same gap sets it anywhere else on a form.
            .my(rems(-0.25))
            .child(
                SliderTrack::new(&slider)
                    .disabled(disabled)
                    .flex()
                    .items_center()
                    .h_6()
                    .w_full()
                    .flex_shrink_0()
                    .child(
                        SliderIndicator::new(&slider)
                            .relative()
                            .w_full()
                            .h_1p5()
                            .rounded_full_style(cx)
                            .bg(track)
                            .active(move |style| style.bg(pressed))
                            .child(
                                div()
                                    .absolute()
                                    .h_full()
                                    .inset_s(relative(0.), cx)
                                    .w(relative(fraction))
                                    .rounded_full_style(cx)
                                    .bg(bar),
                            )
                            .child(thumb),
                    ),
            );
        drawn.style().refine(&self.style);
        drawn
    }
}

/// The kit's slider over a state of the caller's, taking the room
/// [`Slider`] takes.
#[deprecated(since = "0.2.0", note = "use neo_ui::Slider::new(id, value)")]
pub fn slider(state: &Entity<SliderState>) -> KitSlider {
    KitSlider::new(state).my(rems(-0.25))
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::slider::SliderState;
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render,
        Role, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::Slider;

    /// A view keeping a volume, and the moves it was told of.
    struct Volume {
        volume: f32,
        told: Vec<f32>,
        /// Whether it takes the value it is told.
        takes: bool,
        disabled: bool,
    }

    impl Render for Volume {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().p_4().w(px(240.)).child(
                Slider::new("volume", self.volume)
                    .range(0., 50.)
                    .step(5.)
                    .disabled(self.disabled)
                    .accessibility_label("音量")
                    .on_change(cx.listener(|this, value: &f32, _, cx| {
                        this.told.push(*value);
                        if this.takes {
                            this.volume = *value;
                        }
                        cx.notify();
                    })),
            )
        }
    }

    async fn open(takes: bool, cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Volume>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let view = cx.new(|_| Volume {
            volume: 20.,
            told: Vec::new(),
            takes,
            disabled: false,
        });
        let shown = view.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(360.), px(160.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, _| shown,
                )
            })
            .await
            .expect("open test window");
        settle(window, cx);
        (window, view)
    }

    fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..3 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
    }

    fn standing(window: AnyWindowHandle, cx: &mut TestAppContext) -> Option<f64> {
        cx.update_window(window, |_, window, _| {
            window.find_by_label("音量").numeric_value()
        })
        .expect("window is open")
    }

    /// Moves the focus to the slider, the one stop in the window, then
    /// presses `key`.
    fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| {
            if window.focused(cx).is_none() {
                window.press("tab", cx);
            }
            window.press(key, cx);
        })
        .expect("window is open");
        settle(window, cx);
    }

    #[gpui_kit::test]
    async fn a_slider_is_named_and_stands_where_it_is_told(cx: &mut TestAppContext) {
        let (window, view) = open(true, cx).await;
        cx.update_window(window, |_, window, _| {
            assert_eq!(window.find_by_label("音量").role(), Some(Role::Slider));
        })
        .expect("window is open");
        assert_eq!(standing(window, cx), Some(20.));
        // The owner moves it.
        cx.update(|cx| {
            view.update(cx, |view, cx| {
                view.volume = 35.;
                cx.notify();
            })
        });
        settle(window, cx);
        assert_eq!(standing(window, cx), Some(35.));
        cx.update(|cx| assert!(view.read(cx).told.is_empty(), "nothing told back"));
    }

    #[gpui_kit::test]
    async fn the_keys_move_it_by_its_step_and_the_owner_hears(cx: &mut TestAppContext) {
        let (window, view) = open(true, cx).await;
        press("right", window, cx);
        cx.update(|cx| assert_eq!(view.read(cx).told, [25.]));
        assert_eq!(standing(window, cx), Some(25.));
        press("end", window, cx);
        cx.update(|cx| assert_eq!(view.read(cx).told, [25., 50.]));
        assert_eq!(standing(window, cx), Some(50.));
    }

    #[gpui_kit::test]
    async fn a_move_the_owner_does_not_take_goes_back(cx: &mut TestAppContext) {
        let (window, view) = open(false, cx).await;
        press("right", window, cx);
        cx.update(|cx| assert_eq!(view.read(cx).told, [25.]));
        assert_eq!(standing(window, cx), Some(20.), "back where it is told");
    }

    #[gpui_kit::test]
    async fn a_disabled_slider_does_not_move(cx: &mut TestAppContext) {
        let (window, view) = open(true, cx).await;
        cx.update(|cx| {
            view.update(cx, |view, cx| {
                view.disabled = true;
                cx.notify();
            })
        });
        settle(window, cx);
        press("right", window, cx);
        cx.update(|cx| assert!(view.read(cx).told.is_empty()));
        assert_eq!(standing(window, cx), Some(20.));
    }

    struct Deprecated {
        volume: Entity<SliderState>,
    }

    impl Render for Deprecated {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            #[allow(deprecated)]
            let slider = super::slider(&self.volume);
            div().w(px(240.)).child(slider.accessibility_label("音量"))
        }
    }

    /// The deprecated `slider` still draws the kit's slider over the state
    /// it is given.
    #[gpui_kit::test]
    async fn the_deprecated_slider_draws_the_state_it_is_given(cx: &mut TestAppContext) {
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
                            size(px(360.), px(160.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|cx| Deprecated {
                            volume: cx
                                .new(|_| SliderState::new().min(0.).max(100.).default_value(40.)),
                        })
                    },
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let volume = window.find_by_label("音量");
            assert_eq!(volume.role(), Some(Role::Slider));
            assert_eq!(volume.numeric_value(), Some(40.));
        })
        .expect("window is open");
    }
}
