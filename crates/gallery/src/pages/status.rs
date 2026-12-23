// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Status and feedback: progress, tags and keys, empty and error states,
//! saving and confirming.

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_ui::{
    Button, ClearFiltersButton, Confirm, EmptyState, ErrorState, FEEDBACK_DEBOUNCE,
    InlineErrorAlert, Progress, Question, SaveBar, Switch, Tag, Toast, format_shortcut_chord, kbd,
};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::say;

impl Gallery {
    pub(super) fn progress_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "progress_value",
                include_str!("samples/progress_value.rs"),
                include!("samples/progress_value.rs"),
            ),
            Sample::new(
                "progress_kinds",
                include_str!("samples/progress_kinds.rs"),
                include!("samples/progress_kinds.rs"),
            ),
        ]
    }

    pub(super) fn tag_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "tag_kinds",
                include_str!("samples/tag_kinds.rs"),
                include!("samples/tag_kinds.rs"),
            ),
            Sample::new(
                "tag_small",
                include_str!("samples/tag_small.rs"),
                include!("samples/tag_small.rs"),
            ),
            Sample::new(
                "kbd_keys",
                include_str!("samples/kbd_keys.rs"),
                include!("samples/kbd_keys.rs"),
            ),
        ]
    }

    pub(super) fn state_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "empty_state",
                include_str!("samples/empty_state.rs"),
                include!("samples/empty_state.rs"),
            ),
            Sample::new(
                "empty_inline",
                include_str!("samples/empty_inline.rs"),
                include!("samples/empty_inline.rs"),
            ),
            Sample::new(
                "error_state",
                include_str!("samples/error_state.rs"),
                include!("samples/error_state.rs"),
            ),
            Sample::new(
                "inline_alert",
                include_str!("samples/inline_alert.rs"),
                include!("samples/inline_alert.rs"),
            ),
        ]
    }

    pub(super) fn saving_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "save_bar",
                include_str!("samples/save_bar.rs"),
                include!("samples/save_bar.rs"),
            ),
            Sample::new(
                "confirm_ask",
                include_str!("samples/confirm_ask.rs"),
                include!("samples/confirm_ask.rs"),
            ),
            Sample::new(
                "question_ask",
                include_str!("samples/question_ask.rs"),
                include!("samples/question_ask.rs"),
            ),
        ]
    }
}
