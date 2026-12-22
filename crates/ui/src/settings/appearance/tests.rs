// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The Appearance page's tests: its catalog and sizes, the keyboard, the
//! backdrop's sliders, and the 0.1 names it keeps for a release.

mod unit {
    use gpui_kit::px;
    use neo_look::{Accent, BackdropKind, Look, Mode, Motion, Scale, Tone, sketch};

    use super::super::cards::{builtin_preset_sketches, cached_sketch_for_look};
    use super::super::{Appearance, ThemeSketch, backdrop_kinds, theme_grid_columns, theme_label};

    #[::core::prelude::v1::test]
    fn the_theme_presets_expose_all_eight_cards_with_valid_i18n_and_matching() {
        let locale = crate::test_locale("en");

        let presets = neo_look::theme_presets().to_vec();
        assert_eq!(
            presets.iter().map(|p| p.id).collect::<Vec<_>>(),
            vec![
                "neo-dawn",
                "neo-night",
                "graphite",
                "parchment",
                "night-flight",
                "custom"
            ]
        );
        assert!(!presets[0].is_custom);
        assert!(presets[presets.len() - 1].is_custom);

        for code in ["zh-CN", "en"] {
            locale.set(code);
            for preset in &presets {
                let label = theme_label(preset);
                assert!(!label.is_empty() && label.as_ref() != preset.i18n_key);
                assert!(!label.contains('\u{00B7}'));
            }
        }

        // Applying any built-in preset preserves non-theme look fields and resolves active id.
        let base = Look::default()
            .with_scale(Scale::Large)
            .with_motion(Motion::Reduced);
        for preset in presets.iter().filter(|p| !p.is_custom) {
            let applied = preset.apply_to(base.clone());
            assert_eq!(applied.scale(), Scale::Large);
            assert_eq!(applied.motion(), Motion::Reduced);
            assert_eq!(neo_look::active_theme_preset_id(&applied), preset.id);
        }

        // Unmatched combination falls back cleanly to "custom".
        let custom = Look::default()
            .with_mode(Mode::Black)
            .with_accent(Accent::Rose);
        assert_eq!(
            neo_look::active_theme_preset_id(&custom),
            neo_look::THEME_PRESET_CUSTOM
        );
    }

    #[::core::prelude::v1::test]
    fn available_backdrop_kinds_respect_os_and_picture_capabilities() {
        assert_eq!(
            backdrop_kinds(false, false, false),
            vec![BackdropKind::None]
        );
        assert_eq!(
            backdrop_kinds(false, false, true),
            vec![BackdropKind::None, BackdropKind::Image]
        );
        assert_eq!(
            backdrop_kinds(true, false, false),
            vec![BackdropKind::None, BackdropKind::Mica]
        );
        assert_eq!(
            backdrop_kinds(true, true, false),
            vec![
                BackdropKind::None,
                BackdropKind::Mica,
                BackdropKind::MicaAlt,
                BackdropKind::Acrylic,
            ]
        );
        assert_eq!(
            backdrop_kinds(true, true, true),
            vec![
                BackdropKind::None,
                BackdropKind::Mica,
                BackdropKind::MicaAlt,
                BackdropKind::Acrylic,
                BackdropKind::Image,
            ]
        );
    }

    #[::core::prelude::v1::test]
    fn theme_grid_columns_scale_responsively() {
        let rem = px(16.);
        assert_eq!(theme_grid_columns(px(64. * 16.), rem), 5);
        assert_eq!(theme_grid_columns(px(32. * 16.), rem), 3);
        assert_eq!(theme_grid_columns(px(10. * 16.), rem), 1);
    }

    #[::core::prelude::v1::test]
    fn cached_builtin_and_custom_sketches_match_direct_oklab_computation() {
        let cached = builtin_preset_sketches();
        for (idx, preset) in neo_look::builtin_theme_presets().enumerate() {
            let direct = sketch(&preset.preview_look());
            assert_eq!(
                cached[idx], direct,
                "cached sketch mismatch for {}",
                preset.id
            );
            assert_eq!(cached_sketch_for_look(&preset.preview_look()), direct);
        }

        let custom = Look::default()
            .with_mode(Mode::Black)
            .with_accent(Accent::Rose)
            .with_tone(Tone::Warm);
        let direct_custom = sketch(&custom);
        assert_eq!(cached_sketch_for_look(&custom), direct_custom);
        assert_eq!(cached_sketch_for_look(&custom), direct_custom);
    }

    #[::core::prelude::v1::test]
    fn a_theme_sketch_draws_the_looks_cached_sketch() {
        let look = Look::default()
            .with_mode(Mode::Dark)
            .with_accent(Accent::Sky);
        let drawn = ThemeSketch::new(&look);
        assert_eq!(drawn.sketch, sketch(&look));
        assert_eq!(drawn.roundness, look.roundness());
        #[allow(deprecated)]
        let _old = super::super::compat::render_theme_sketch_preview(&look);
    }

    #[::core::prelude::v1::test]
    #[allow(deprecated)]
    fn the_0_1_state_and_callbacks_carry_over_to_the_element() {
        use super::super::compat::{NeoAppearanceCallbacks, NeoAppearanceState};

        let state = NeoAppearanceState::new(Look::default())
            .follow_system(true)
            .locale("en")
            .active_theme_id("graphite")
            .backdrop(BackdropKind::Mica, 70)
            .backdrop_image_state(true, true, 12)
            .os_capabilities(true, false)
            .supports_picture_backdrop(true)
            .content_width(px(640.))
            .extra_slot(gpui_kit::div());
        let callbacks = NeoAppearanceCallbacks::new()
            .on_select_theme(|_, _, _, _| {})
            .on_select_locale(|_, _, _| {})
            .wrap_group(|_, content, _| content);
        let page = Appearance::from_parts(state, callbacks);
        assert!(page.follow_system);
        assert_eq!(page.locale.as_ref(), "en");
        assert_eq!(page.active_theme_id.as_deref(), Some("graphite"));
        assert_eq!(page.backdrop_kind, BackdropKind::Mica);
        assert_eq!(page.backdrop_strength, 70);
        assert!(page.backdrop_has_image && page.backdrop_image_broken);
        assert_eq!(page.backdrop_blur, 12);
        assert!(page.mica_supported && !page.win11_22h2_supported);
        assert!(page.supports_picture_backdrop);
        assert_eq!(page.content_width, Some(px(640.)));
        assert_eq!(page.extra_slots.len(), 1);
        assert!(page.on_select_theme.is_some() && page.on_select_locale.is_some());
        assert!(page.on_select_mode.is_none() && page.wrap_section.is_some());
        assert!(page.kit_strength_slider.is_none());
    }

    #[::core::prelude::v1::test]
    #[allow(deprecated)]
    fn the_0_1_catalog_names_forward_to_neo_look() {
        use super::super::compat::*;

        let _locale = crate::test_locale("en");
        assert_eq!(neo_theme_presets(), neo_look::theme_presets());
        assert_eq!(neo_theme_presets_slice(), neo_look::theme_presets());
        assert_eq!(NEO_THEME_CUSTOM_ID, neo_look::THEME_PRESET_CUSTOM);
        assert_eq!(NEO_SETTINGS_WIDE_REMS, super::super::WIDE_REMS);
        let first: NeoThemePreset = neo_look::theme_presets()[0];
        assert_eq!(find_neo_theme_preset(first.id), Some(first));
        assert_eq!(neo_theme_preset_label(&first), theme_label(&first));
        let look = Look::default();
        assert_eq!(
            active_neo_theme_preset_id(&look),
            neo_look::active_theme_preset_id(&look)
        );
        assert_eq!(
            neo_available_backdrop_kinds(true, true, true),
            backdrop_kinds(true, true, true)
        );
        assert_eq!(neo_theme_grid_columns(px(512.), px(16.)), 3);
    }
}

// Kept apart from `unit`, which names GPUI's `test` attribute nowhere but
// keeps the `#[gpui_kit::test]` modules on their own.
mod reveal {
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, Modifiers, Render, Styled, TestAppContext,
        VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size,
    };

    use crate::RevealOrigin;

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full()
        }
    }

    #[gpui_kit::test]
    async fn a_change_from_the_keyboard_is_revealed_from_no_pointer_spot(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(400.), px(300.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Page),
                )
            })
            .await
            .expect("open test window");
        let mut visual = VisualTestContext::from_window(window, cx);
        let spot = point(px(120.), px(80.));
        visual.simulate_mouse_move(spot, None, Modifiers::default());
        visual.update(|window, _| {
            assert_eq!(RevealOrigin::from_pointer(window), RevealOrigin::From(spot));
            #[allow(deprecated)]
            let old = super::super::compat::pointer_reveal_origin(window);
            assert_eq!(old, Some(spot));
        });
        visual.simulate_keystrokes("tab");
        visual.update(|window, _| {
            assert_eq!(RevealOrigin::from_pointer(window), RevealOrigin::FromCorner);
            #[allow(deprecated)]
            let old = super::super::compat::pointer_reveal_origin(window);
            assert_eq!(old, None);
        });
    }
}

mod keys {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Role,
        SharedString, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Accent, Look, Motion, Tone};

    use super::super::{Appearance, Picked};

    /// The Appearance page, and what its choices were asked to do; drawn by
    /// the 0.1 `render_neo_appearance` when `old`.
    struct Page {
        chose: Rc<RefCell<Vec<String>>>,
        old: bool,
    }

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            if self.old {
                return div().w_full().child(self.old_page(window, cx));
            }
            let (theme, accent, tone) =
                (self.chose.clone(), self.chose.clone(), self.chose.clone());
            let page = Appearance::new(Look::default().with_motion(Motion::Off))
                .content_width(px(900.))
                .on_select_theme(move |picked: &Picked<SharedString>, _, _| {
                    theme
                        .borrow_mut()
                        .push(format!("theme {} {:?}", picked.value, picked.origin))
                })
                .on_select_accent(move |picked: &Picked<Accent>, _, _| {
                    accent
                        .borrow_mut()
                        .push(format!("accent {:?} {:?}", picked.value, picked.origin))
                })
                .on_select_tone(move |picked: &Picked<Tone>, _, _| {
                    tone.borrow_mut()
                        .push(format!("tone {:?} {:?}", picked.value, picked.origin))
                });
            div().w_full().child(page)
        }
    }

    impl Page {
        #[allow(deprecated)]
        fn old_page(&self, window: &mut Window, cx: &mut Context<Self>) -> gpui_kit::Div {
            use super::super::compat::{
                NeoAppearanceCallbacks, NeoAppearanceState, render_neo_appearance,
            };

            let (theme, accent, tone) =
                (self.chose.clone(), self.chose.clone(), self.chose.clone());
            let callbacks = NeoAppearanceCallbacks::new()
                .on_select_theme(move |id, origin, _, _| {
                    theme.borrow_mut().push(format!("theme {id} {origin:?}"))
                })
                .on_select_accent(move |accent_chosen, origin, _, _| {
                    accent
                        .borrow_mut()
                        .push(format!("accent {accent_chosen:?} {origin:?}"))
                })
                .on_select_tone(move |tone_chosen, origin, _, _| {
                    tone.borrow_mut()
                        .push(format!("tone {tone_chosen:?} {origin:?}"))
                });
            let state = NeoAppearanceState::new(Look::default().with_motion(Motion::Off))
                .content_width(px(900.));
            render_neo_appearance(state, callbacks, window, cx)
        }
    }

    async fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Rc<RefCell<Vec<String>>>) {
        open_page(false, cx).await
    }

    async fn open_page(
        old: bool,
        cx: &mut TestAppContext,
    ) -> (AnyWindowHandle, Rc<RefCell<Vec<String>>>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let chose = Rc::new(RefCell::new(Vec::new()));
        let log = chose.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(960.), px(2400.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| Page { chose: log, old }),
                )
            })
            .await
            .expect("open test window");
        (window, chose)
    }

    fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .expect("window is open");
        cx.run_until_parked();
    }

    fn focused(id: &str, window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
        let id = gpui_kit::ElementId::Name(id.to_owned().into());
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.find(id).focused() == Some(true)
        })
        .expect("window is open")
    }

    /// Presses Tab until `id` has the focus, as someone at the keyboard does.
    fn tab_to(id: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..60 {
            if focused(id, window, cx) {
                return;
            }
            press("tab", window, cx);
        }
        panic!("Tab never reached {id}");
    }

    #[gpui_kit::test]
    async fn the_theme_cards_are_one_stop_the_arrows_move_through(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let (window, chose) = open(cx).await;
        let ids: Vec<&'static str> = neo_look::builtin_theme_presets()
            .map(|preset| preset.id)
            .collect();
        let chosen = neo_look::active_theme_preset_id(&Look::default());
        let at = ids
            .iter()
            .position(|id| *id == chosen)
            .expect("the default look's theme is built in");
        press("tab", window, cx);
        assert!(
            focused(&format!("neo-theme-{chosen}"), window, cx),
            "Tab starts on the chosen theme"
        );
        cx.update_window(window, |_, window, _| {
            let card = window.find(gpui_kit::ElementId::Name(
                format!("neo-theme-{chosen}").into(),
            ));
            assert_eq!(card.role(), Some(Role::RadioButton));
            assert_eq!(card.selected(), Some(true));
            assert!(card.label().is_some_and(|label| !label.is_empty()));
        })
        .expect("window is open");
        let next = ids[(at + 1) % ids.len()];
        press("right", window, cx);
        assert!(focused(&format!("neo-theme-{next}"), window, cx));
        assert!(chose.borrow().is_empty(), "moving chooses nothing");
        press("enter", window, cx);
        assert_eq!(*chose.borrow(), [format!("theme {next} FromCorner")]);
        // The custom card is the last of them.
        press("end", window, cx);
        assert!(focused("neo-theme-custom", window, cx));
        // Tab leaves the set at once.
        press("tab", window, cx);
        assert!(
            !ids.iter()
                .any(|id| focused(&format!("neo-theme-{id}"), window, cx))
        );
    }

    /// The chosen theme with the keyboard's focus shows one line of the
    /// accent, the focus ring; its own accent edge comes back once the focus
    /// leaves, and the check mark says it is chosen all along.
    #[gpui_kit::test]
    async fn a_chosen_theme_card_with_the_keyboards_focus_shows_one_line(cx: &mut TestAppContext) {
        let (window, _) = open(cx).await;
        let drawn = |selector: &'static str, cx: &mut TestAppContext| {
            gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector)
        };
        let chosen = neo_look::active_theme_preset_id(&Look::default());
        let card = format!("neo-theme-{chosen}");
        assert!(
            drawn("neo-theme-chosen-edge", cx).is_some(),
            "chosen, unfocused"
        );
        assert_eq!(drawn("neo-focus-ring", cx), None);
        press("tab", window, cx);
        assert!(focused(&card, window, cx), "Tab starts on the chosen theme");
        let ring = drawn("neo-focus-ring", cx).expect("the focused card wears the ring");
        assert_eq!(
            drawn("neo-theme-chosen-edge", cx),
            None,
            "no accent edge inside the ring {ring:?}"
        );
        press("tab", window, cx);
        assert!(!focused(&card, window, cx));
        assert!(drawn("neo-theme-chosen-edge", cx).is_some(), "chosen again");
    }

    #[gpui_kit::test]
    async fn the_own_accent_and_tone_are_pressed_from_the_keyboard(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let (window, chose) = open(cx).await;
        tab_to("neo-own-accent-choice", window, cx);
        press("space", window, cx);
        tab_to("neo-own-tone-choice", window, cx);
        press("enter", window, cx);
        assert_eq!(
            *chose.borrow(),
            ["accent Custom FromCorner", "tone Custom FromCorner"]
        );
    }

    /// The 0.1 page is the element, its callbacks handed the 0.1 payloads.
    #[gpui_kit::test]
    async fn the_0_1_render_fn_draws_the_element_and_forwards_its_choices(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let (window, chose) = open_page(true, cx).await;
        let chosen = neo_look::active_theme_preset_id(&Look::default());
        press("tab", window, cx);
        assert!(focused(&format!("neo-theme-{chosen}"), window, cx));
        press("enter", window, cx);
        tab_to("neo-own-accent-choice", window, cx);
        press("space", window, cx);
        tab_to("neo-own-tone-choice", window, cx);
        press("enter", window, cx);
        assert_eq!(
            *chose.borrow(),
            [
                format!("theme {chosen} None"),
                "accent Custom None".to_owned(),
                "tone Custom None".to_owned()
            ]
        );
    }
}

mod backdrop {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::component::slider::SliderState;
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render,
        Role, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{BackdropKind, Look, Motion};

    use super::super::Appearance;

    /// The Appearance page with a picture behind it, its sliders given as
    /// callbacks or, deprecated, as the kit's slider states.
    struct Page {
        moved: Rc<RefCell<Vec<String>>>,
        kit: Option<(Entity<SliderState>, Entity<SliderState>)>,
    }

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let look = Look::default().with_motion(Motion::Off);
            if let Some((strength, blur)) = &self.kit {
                return div()
                    .w_full()
                    .child(old_page(look, strength, blur, window, cx));
            }
            let (strength, blur) = (self.moved.clone(), self.moved.clone());
            let page = Appearance::new(look)
                .supports_picture_backdrop(true)
                .backdrop(BackdropKind::Image, 60)
                .backdrop_image_state(true, false, 8)
                .content_width(px(900.))
                .on_backdrop_strength_change(move |value, _, _| {
                    strength.borrow_mut().push(format!("strength {value}"))
                })
                .on_backdrop_blur_change(move |value, _, _| {
                    blur.borrow_mut().push(format!("blur {value}"))
                });
            div().w_full().child(page)
        }
    }

    /// The 0.1 page over the kit's slider states, drawn by
    /// `render_neo_appearance`.
    #[allow(deprecated)]
    fn old_page(
        look: Look,
        strength: &Entity<SliderState>,
        blur: &Entity<SliderState>,
        window: &mut Window,
        cx: &mut Context<Page>,
    ) -> gpui_kit::Div {
        use super::super::compat::{
            NeoAppearanceCallbacks, NeoAppearanceState, render_neo_appearance,
        };

        let state = NeoAppearanceState::new(look)
            .supports_picture_backdrop(true)
            .backdrop(BackdropKind::Image, 60)
            .backdrop_image_state(true, false, 8)
            .content_width(px(900.))
            .backdrop_strength_slider(strength)
            .backdrop_blur_slider(blur);
        render_neo_appearance(state, NeoAppearanceCallbacks::new(), window, cx)
    }

    async fn open(
        kit: bool,
        cx: &mut TestAppContext,
    ) -> (AnyWindowHandle, Rc<RefCell<Vec<String>>>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let moved = Rc::new(RefCell::new(Vec::new()));
        let log = moved.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(960.), px(2400.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| {
                        let kit = kit.then(|| {
                            (
                                cx.new(|_| SliderState::new().min(10.).max(80.).default_value(30.)),
                                cx.new(|_| SliderState::new().min(0.).max(32.).default_value(4.)),
                            )
                        });
                        cx.new(|_| Page { moved: log, kit })
                    },
                )
            })
            .await
            .expect("open test window");
        for _ in 0..3 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
        (window, moved)
    }

    /// Where the slider named `said` stands.
    fn standing(said: &str, window: AnyWindowHandle, cx: &mut TestAppContext) -> Option<f64> {
        cx.update_window(window, |_, window, _| {
            let slider = window.find_by_label(said);
            assert_eq!(slider.role(), Some(Role::Slider), "{said}");
            slider.numeric_value()
        })
        .expect("window is open")
    }

    /// Presses Tab until the slider named `said` has the focus, then `key`.
    fn press_on(said: &str, key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..80 {
            let reached = cx
                .update_window(window, |_, window, cx| {
                    window.render_frame(cx);
                    window.find_by_label(said).focused() == Some(true)
                })
                .expect("window is open");
            if reached {
                cx.update_window(window, |_, window, cx| window.press(key, cx))
                    .expect("window is open");
                cx.run_until_parked();
                return;
            }
            cx.update_window(window, |_, window, cx| window.press("tab", cx))
                .expect("window is open");
            cx.run_until_parked();
        }
        panic!("Tab never reached {said}");
    }

    #[gpui_kit::test]
    async fn the_backdrop_sliders_stand_at_the_state_and_tell_their_moves(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("zh-CN");
        let strength = neo_i18n::text("common.appearance.backdrop.strength");
        let blur = neo_i18n::text("common.appearance.backdrop.blur");
        let (window, moved) = open(false, cx).await;
        assert_eq!(standing(&strength, window, cx), Some(60.));
        assert_eq!(standing(&blur, window, cx), Some(8.));
        press_on(&strength, "right", window, cx);
        press_on(&blur, "left", window, cx);
        assert_eq!(*moved.borrow(), ["strength 61", "blur 7"]);
    }

    /// The deprecated setters still draw the kit's slider over the app's own
    /// states, through the 0.1 page.
    #[gpui_kit::test]
    async fn the_deprecated_slider_states_still_draw(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("zh-CN");
        let strength = neo_i18n::text("common.appearance.backdrop.strength");
        let blur = neo_i18n::text("common.appearance.backdrop.blur");
        let (window, moved) = open(true, cx).await;
        assert_eq!(standing(&strength, window, cx), Some(30.));
        assert_eq!(standing(&blur, window, cx), Some(4.));
        assert!(moved.borrow().is_empty());
    }
}

/// A setting of a few short choices has them at the right of its name, as
/// every setting row's control is, on a page wide enough, and under it on a
/// narrow one; the accent's and the tone's are under their names at any
/// width. A backdrop with nothing else to choose is no row at all.
mod rows {
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::super::Appearance;

    struct Page {
        picture: bool,
        width: f32,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let page = Appearance::new(Look::default().with_motion(Motion::Off))
                .supports_picture_backdrop(self.picture)
                .content_width(px(self.width));
            div().w(px(self.width)).child(page)
        }
    }

    async fn open(picture: bool, cx: &mut TestAppContext) -> AnyWindowHandle {
        open_at(picture, 900., cx).await
    }

    async fn open_at(picture: bool, width: f32, cx: &mut TestAppContext) -> AnyWindowHandle {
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
                            size(px(960.), px(2400.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| Page { picture, width }),
                )
            })
            .await
            .expect("open test window");
        for _ in 0..3 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
        window
    }

    /// Where the choice named by `key` is drawn, if it is: its left and
    /// right edges.
    fn edges(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) -> Option<(f32, f32)> {
        let said = neo_i18n::text(key);
        cx.update_window(window, |_, window, _| {
            window.try_find_by_label(&said).map(|choice| {
                let bounds = choice.bounds();
                (f32::from(bounds.left()), f32::from(bounds.right()))
            })
        })
        .expect("window is open")
    }

    /// Where the choice named by `key` starts, if it is drawn.
    fn left(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) -> Option<f32> {
        edges(key, window, cx).map(|(left, _)| left)
    }

    /// The first choice of each setting of short choices, and its last.
    const SHORT: [(&str, &str); 5] = [
        (
            "common.appearance.mode.light",
            "common.appearance.mode.black",
        ),
        (
            "common.appearance.backdrop.none",
            "common.appearance.backdrop.image",
        ),
        (
            "common.appearance.scale.compact",
            "common.appearance.scale.large",
        ),
        (
            "common.appearance.language.zh_cn",
            "common.appearance.language.en",
        ),
        (
            "common.appearance.motion.full",
            "common.appearance.motion.off",
        ),
    ];
    /// The first choices of the accent and the tone, under their names.
    const LONG: [&str; 2] = [
        "common.appearance.accent.neo",
        "common.appearance.tone.auto",
    ];

    fn drawn(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) -> (f32, f32) {
        edges(key, window, cx).unwrap_or_else(|| panic!("{key} is drawn"))
    }

    fn alike(edges: &[f32]) -> bool {
        edges.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.5)
    }

    #[gpui_kit::test]
    async fn short_choices_stand_at_the_right_of_their_names_on_a_wide_page(
        cx: &mut TestAppContext,
    ) {
        let _locale = crate::test_locale("en");
        let window = open(true, cx).await;
        let ends: Vec<f32> = SHORT
            .iter()
            .map(|(_, last)| drawn(last, window, cx).1)
            .collect();
        assert!(alike(&ends), "the short choices end at one edge: {ends:?}");
        let under: Vec<f32> = LONG.iter().map(|key| drawn(key, window, cx).0).collect();
        assert!(
            alike(&under),
            "the accent and the tone start at one edge: {under:?}"
        );
        for (first, _) in SHORT {
            assert!(
                drawn(first, window, cx).0 > under[0] + 100.,
                "{first} is at the right of its name, not under it"
            );
        }
    }

    #[gpui_kit::test]
    async fn on_a_narrow_page_every_setting_has_its_choices_under_its_name(
        cx: &mut TestAppContext,
    ) {
        let _locale = crate::test_locale("en");
        let window = open_at(true, 480., cx).await;
        let starts: Vec<f32> = SHORT
            .iter()
            .map(|(first, _)| *first)
            .chain(LONG)
            .map(|key| drawn(key, window, cx).0)
            .collect();
        assert!(
            alike(&starts),
            "each row's first choice starts at one edge: {starts:?}"
        );
    }

    #[gpui_kit::test]
    async fn a_backdrop_with_nothing_else_to_choose_is_no_row(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        // Plain colour only: no Windows material and no picture.
        let window = open(false, cx).await;
        assert_eq!(left("common.appearance.backdrop.title", window, cx), None);
        assert_eq!(left("common.appearance.backdrop.none", window, cx), None);
        assert!(left("common.appearance.motion.full", window, cx).is_some());
    }
}
