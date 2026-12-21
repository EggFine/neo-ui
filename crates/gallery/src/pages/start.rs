// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The first pages: how to start, the look, and the design tokens.

use gpui_kit::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::*;
use neo_look::{
    BASE, BODY, CAPTION, CONTROL, CONTROL_LG, CONTROL_SM, CONTROL_XS, FAST, HEADING, Look, SLOW,
    SLOWER, card, radius_lg, radius_md, radius_sm, radius_xl,
};
use neo_ui::RevealOrigin;
use neo_ui::neo_settings::{
    NEO_THEME_CUSTOM_ID, NeoAppearanceCallbacks, NeoAppearanceState, active_neo_theme_preset_id,
    find_neo_theme_preset, render_neo_appearance,
};

use crate::code::code_block;
use crate::gallery::Gallery;
use crate::nav::{GROUPS, Page};
use crate::sample::Sample;
use crate::ui_text;

const CARGO: &str = r#"[dependencies]
gpui-kit = { version = "1.0.0", default-features = false, features = ["gpui-fast", "component", "assets"] }
neo-ui = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
neo-look = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
neo-i18n = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }

[patch.crates-io]
# Until gpui-fast 0.1.24: windows stop redrawing after three frames without it.
gpui-fast-windows = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }"#;

const MAIN: &str = r#"use gpui_kit::*;
use neo_look::{Look, Mode};
use neo_ui::Button;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p_6().child(Button::new("hello").primary().label("你好"))
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            neo_i18n::set_locale("zh-CN");
            neo_look::choose(Look::default().with_mode(Mode::Light), cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Hello))
                .detach();
        });
}"#;

const LOOK: &str = r#"// Everything the controls draw follows the chosen look:
let look = neo_look::chosen(cx)
    .with_mode(Mode::Dark)
    .with_accent(Accent::Sky);
neo_look::choose(look, cx);"#;

impl Gallery {
    pub(super) fn home(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let (fg, muted, border) = (theme.foreground, theme.muted_foreground, theme.border);
        let step = |n: usize, code: &'static str, cx: &App| {
            v_flex()
                .gap_2()
                .child(
                    div()
                        .text_size(BODY)
                        .font_semibold()
                        .text_color(fg)
                        .child(ui_text!(&format!("home.step{n}.title"))),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(ui_text!(&format!("home.step{n}.body"))),
                )
                .child(code_block(&format!("home-step-{n}"), code, cx))
        };

        let mut cards = Vec::new();
        for group in GROUPS {
            for page in group
                .pages
                .iter()
                .copied()
                .filter(|page| *page != Page::Home)
            {
                cards.push(
                    v_flex()
                        .id(ElementId::Name(format!("home-card-{}", page.id()).into()))
                        .w(rems(16.))
                        .gap_1()
                        .p_4()
                        .rounded(radius_xl(cx))
                        .border_1()
                        .border_color(border)
                        .bg(card(cx))
                        .cursor_pointer()
                        .hover(|s| s.border_color(cx.theme().primary.opacity(0.5)))
                        .child(
                            Icon::new(page.icon())
                                .size(rems(1.25))
                                .text_color(cx.theme().primary),
                        )
                        .child(
                            div()
                                .pt_1()
                                .text_sm()
                                .font_semibold()
                                .text_color(fg)
                                .child(page.title()),
                        )
                        .child(div().text_xs().text_color(muted).child(page.summary()))
                        .on_click(cx.listener(move |this, _, _, cx| this.open(page, cx))),
                );
            }
        }

        v_flex()
            .gap_8()
            .child(
                div()
                    .text_size(BODY)
                    .text_color(fg)
                    .child(ui_text!("home.intro")),
            )
            .child(step(1, CARGO, cx))
            .child(step(2, MAIN, cx))
            .child(step(3, LOOK, cx))
            .child(
                v_flex()
                    .gap_3()
                    .child(
                        div()
                            .text_size(BODY)
                            .font_semibold()
                            .text_color(fg)
                            .child(ui_text!("home.all")),
                    )
                    .child(div().flex().flex_row().flex_wrap().gap_3().children(cards)),
            )
            .into_any_element()
    }

    pub(super) fn appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let look = neo_look::chosen(cx);
        let state = NeoAppearanceState::new(look.clone())
            .active_theme_id(active_neo_theme_preset_id(&look))
            .locale(neo_i18n::current_locale())
            .os_capabilities(false, false)
            .supports_picture_backdrop(false);
        // A change of theme opens in a circle from where it was clicked; one of
        // size or motion shows at once.
        let gallery = cx.weak_entity();
        let put_on = move |look: Look, origin: RevealOrigin, window: &mut Window, cx: &mut App| {
            let _ = gallery.update(cx, |this, cx| this.change_look(look, origin, window, cx));
        };
        let locale = cx.weak_entity();
        let (theme, mode, accent, tone, scale, motion) = (
            put_on.clone(),
            put_on.clone(),
            put_on.clone(),
            put_on.clone(),
            put_on.clone(),
            put_on,
        );
        let callbacks = NeoAppearanceCallbacks::new()
            .on_select_theme(move |id, at, window, cx| {
                if id == NEO_THEME_CUSTOM_ID {
                    return;
                }
                if let Some(preset) = find_neo_theme_preset(id) {
                    theme(
                        preset.apply_to(neo_look::chosen(cx)),
                        RevealOrigin::from_point(at),
                        window,
                        cx,
                    );
                }
            })
            .on_select_mode(move |choice, at, window, cx| {
                mode(
                    neo_look::chosen(cx).with_mode(choice),
                    RevealOrigin::from_point(at),
                    window,
                    cx,
                )
            })
            .on_select_accent(move |choice, at, window, cx| {
                accent(
                    neo_look::chosen(cx).with_accent(choice),
                    RevealOrigin::from_point(at),
                    window,
                    cx,
                )
            })
            .on_select_tone(move |choice, at, window, cx| {
                tone(
                    neo_look::chosen(cx).with_tone(choice),
                    RevealOrigin::from_point(at),
                    window,
                    cx,
                )
            })
            .on_select_scale(move |choice, window, cx| {
                scale(
                    neo_look::chosen(cx).with_scale(choice),
                    RevealOrigin::None,
                    window,
                    cx,
                )
            })
            .on_select_motion(move |choice, window, cx| {
                motion(
                    neo_look::chosen(cx).with_motion(choice),
                    RevealOrigin::None,
                    window,
                    cx,
                )
            })
            .on_select_locale(move |id, window, cx| {
                let _ = locale.update(cx, |this, cx| this.set_locale(id, window, cx));
            });

        v_flex()
            .gap_6()
            .child(code_block("appearance-code", LOOK, cx))
            .child(render_neo_appearance(state, callbacks, window, cx))
            .into_any_element()
    }

    pub(super) fn token_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "tokens_colours",
                include_str!("samples/tokens_colours.rs"),
                include!("samples/tokens_colours.rs"),
            ),
            Sample::new(
                "tokens_radii",
                include_str!("samples/tokens_radii.rs"),
                include!("samples/tokens_radii.rs"),
            ),
            Sample::new(
                "tokens_type",
                include_str!("samples/tokens_type.rs"),
                include!("samples/tokens_type.rs"),
            ),
            Sample::new(
                "tokens_controls",
                include_str!("samples/tokens_controls.rs"),
                include!("samples/tokens_controls.rs"),
            ),
            Sample::new(
                "tokens_motion",
                include_str!("samples/tokens_motion.rs"),
                include!("samples/tokens_motion.rs"),
            ),
        ]
    }
}
