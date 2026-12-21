// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The slider (`slider.tsx`). Still the kit's own: how it is dragged, stepped
//! from the keyboard and drawn are all the kit's. Only the room it takes is
//! set here.
//!
//! A screen reader hears where it stands, never what it sets: give each
//! slider `.accessibility_label(...)`, usually the label beside it.

use gpui_kit::component::slider::{Slider, SliderState};
use gpui_kit::*;

/// The kit's slider, taking the room the web interface's takes: as tall as
/// its thumb (1rem). The kit lays its track out in a box half as tall again,
/// which would set whatever is over and under it further off than the same
/// gap sets it anywhere else on a form.
pub fn slider(state: &Entity<SliderState>) -> Slider {
    Slider::new(state).my(rems(-0.25))
}

#[cfg(test)]
mod names {
    use gpui_kit::component::slider::SliderState;
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render, Role, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::slider;

    struct Volume {
        volume: Entity<SliderState>,
    }

    impl Render for Volume {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(240.))
                .child(slider(&self.volume).accessibility_label("音量"))
        }
    }

    #[gpui_kit::test]
    async fn a_slider_is_named_by_what_it_is_given(cx: &mut TestAppContext) {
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
                        cx.new(|cx| Volume {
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
