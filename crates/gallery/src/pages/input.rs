// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Basic input: buttons, switches and checkboxes, segmented choices, sliders,
//! the zoom control, and the colour picker, swatches and menu.

use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::{Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_ui::{
    Button, Checkbox, Choice, CopyButton, DropdownMenu as _, MenuItem, Segmented, Slider, Switch,
    ZoomControl,
};
use neo_ui::{ColourMenu, ColourSource, ColourSwatches, Popover, theme_shades};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::say;

impl Gallery {
    pub(super) fn button_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "button_variants",
                include_str!("samples/button_variants.rs"),
                include!("samples/button_variants.rs"),
            ),
            Sample::new(
                "button_sizes",
                include_str!("samples/button_sizes.rs"),
                include!("samples/button_sizes.rs"),
            ),
            Sample::new(
                "button_icons",
                include_str!("samples/button_icons.rs"),
                include!("samples/button_icons.rs"),
            ),
            Sample::new(
                "button_states",
                include_str!("samples/button_states.rs"),
                include!("samples/button_states.rs"),
            ),
            Sample::new(
                "button_click",
                include_str!("samples/button_click.rs"),
                include!("samples/button_click.rs"),
            ),
            Sample::new(
                "button_caret_copy",
                include_str!("samples/button_caret_copy.rs"),
                include!("samples/button_caret_copy.rs"),
            ),
        ]
    }

    pub(super) fn toggle_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "switch_basic",
                include_str!("samples/switch_basic.rs"),
                include!("samples/switch_basic.rs"),
            ),
            Sample::new(
                "switch_rows",
                include_str!("samples/switch_rows.rs"),
                include!("samples/switch_rows.rs"),
            ),
            Sample::new(
                "checkbox_basic",
                include_str!("samples/checkbox_basic.rs"),
                include!("samples/checkbox_basic.rs"),
            ),
            Sample::new(
                "checkbox_all",
                include_str!("samples/checkbox_all.rs"),
                include!("samples/checkbox_all.rs"),
            ),
        ]
    }

    pub(super) fn segmented_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "segmented_basic",
                include_str!("samples/segmented_basic.rs"),
                include!("samples/segmented_basic.rs"),
            ),
            Sample::new(
                "segmented_marks",
                include_str!("samples/segmented_marks.rs"),
                include!("samples/segmented_marks.rs"),
            ),
            Sample::new(
                "segmented_kinds",
                include_str!("samples/segmented_kinds.rs"),
                include!("samples/segmented_kinds.rs"),
            ),
            Sample::new(
                "segmented_rule",
                include_str!("samples/segmented_rule.rs"),
                include!("samples/segmented_rule.rs"),
            ),
            Sample::new(
                "segmented_described",
                include_str!("samples/segmented_described.rs"),
                include!("samples/segmented_described.rs"),
            ),
        ]
    }

    pub(super) fn slider_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "slider_basic",
                include_str!("samples/slider_basic.rs"),
                include!("samples/slider_basic.rs"),
            ),
            Sample::new(
                "slider_steps",
                include_str!("samples/slider_steps.rs"),
                include!("samples/slider_steps.rs"),
            ),
        ]
    }

    pub(super) fn zoom_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "zoom_document",
                include_str!("samples/zoom_document.rs"),
                include!("samples/zoom_document.rs"),
            ),
            Sample::new(
                "zoom_slides",
                include_str!("samples/zoom_slides.rs"),
                include!("samples/zoom_slides.rs"),
            ),
        ]
    }

    pub(super) fn colour_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "colour_picker",
                include_str!("samples/colour_picker.rs"),
                include!("samples/colour_picker.rs"),
            ),
            Sample::new(
                "colour_alpha",
                include_str!("samples/colour_alpha.rs"),
                include!("samples/colour_alpha.rs"),
            ),
            Sample::new(
                "colour_swatches",
                include_str!("samples/colour_swatches.rs"),
                include!("samples/colour_swatches.rs"),
            ),
            Sample::new(
                "colour_menu",
                include_str!("samples/colour_menu.rs"),
                include!("samples/colour_menu.rs"),
            ),
        ]
    }
}
