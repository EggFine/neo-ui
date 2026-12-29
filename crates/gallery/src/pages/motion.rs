// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Motion: page and content entrances, colour transitions, the sidebar fold,
//! the circular theme reveal, and how much moves.

use std::time::Instant;

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::*;
use neo_look::{Motion, SLOW, radius_lg};
use neo_ui::{Button, MotionDirection, MotionStage, RevealOrigin, Segmented, transition_color};

use crate::code::code_block;
use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::say;
use crate::ui_text;

impl Gallery {
    pub(super) fn motion(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let samples = vec![
            Sample::new(
                "motion_stage",
                include_str!("samples/motion_stage.rs"),
                include!("samples/motion_stage.rs"),
            ),
            Sample::new(
                "colour_transition",
                include_str!("samples/colour_transition.rs"),
                include!("samples/colour_transition.rs"),
            ),
            Sample::new(
                "sidebar_fold",
                include_str!("samples/sidebar_fold.rs"),
                include!("samples/sidebar_fold.rs"),
            ),
            Sample::new(
                "theme_reveal",
                include_str!("samples/theme_reveal.rs"),
                include!("samples/theme_reveal.rs"),
            ),
            Sample::new(
                "motion_levels",
                include_str!("samples/motion_levels.rs"),
                include!("samples/motion_levels.rs"),
            ),
        ];
        let theme = cx.theme();
        let how = v_flex()
            .gap_2()
            .child(
                div()
                    .font_semibold()
                    .text_color(theme.foreground)
                    .child(ui_text!("motion.how.title")),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(ui_text!("motion.how.body")),
            )
            .child(code_block(
                "motion-change-look",
                include_str!("../snippets/change_look.rs"),
                cx,
            ));
        v_flex()
            .w_full()
            .gap_10()
            .children(samples.into_iter().map(|sample| sample.render(cx)))
            .child(how)
            .into_any_element()
    }
}
