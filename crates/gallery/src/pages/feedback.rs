// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Feedback: toasts, dialogs, spinners and skeletons.

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{radius_lg, radius_sm};
use neo_ui::{
    Button, Dialog, DialogFooter, Input, Skeleton, SkeletonGroup, Spinner, Switch, Toast, field,
    fields,
};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::say;

impl Gallery {
    pub(super) fn toast_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "toast_kinds",
                include_str!("samples/toast_kinds.rs"),
                include!("samples/toast_kinds.rs"),
            ),
            Sample::new(
                "toast_action",
                include_str!("samples/toast_action.rs"),
                include!("samples/toast_action.rs"),
            ),
        ]
    }

    pub(super) fn dialog_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "dialog_form",
                include_str!("samples/dialog_form.rs"),
                include!("samples/dialog_form.rs"),
            ),
            Sample::new(
                "dialog_fields",
                include_str!("samples/dialog_fields.rs"),
                include!("samples/dialog_fields.rs"),
            ),
            Sample::new(
                "dialog_choice",
                include_str!("samples/dialog_choice.rs"),
                include!("samples/dialog_choice.rs"),
            ),
        ]
    }

    pub(super) fn spinner_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "spinner_sizes",
                include_str!("samples/spinner_sizes.rs"),
                include!("samples/spinner_sizes.rs"),
            ),
            Sample::new(
                "spinner_label",
                include_str!("samples/spinner_label.rs"),
                include!("samples/spinner_label.rs"),
            ),
        ]
    }

    pub(super) fn skeleton_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "skeleton_card",
                include_str!("samples/skeleton_card.rs"),
                include!("samples/skeleton_card.rs"),
            ),
            Sample::new(
                "skeleton_rows",
                include_str!("samples/skeleton_rows.rs"),
                include!("samples/skeleton_rows.rs"),
            ),
        ]
    }
}
