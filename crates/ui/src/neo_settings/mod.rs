// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared Neo Settings UI Kit (`chrome`, `about`, `appearance`) built on top of
//! `neo-i18n` and `neo-look`.
//!
//! Provides pixel-identical Settings navigation chrome, open editorial About
//! pages, and the complete Appearance page (8 visual theme preview cards,
//! Light/Dark/Black mode, Follow System, Accent swatches, Surface Tone pills,
//! OS-gated Window Background with Tone-blend harmony caption, Scale, Language,
//! and Motion) for both `NeoCraft Launcher` (`NCL`) and `NeoServer Launcher`
//! (`NSL`).

pub mod about;
pub mod appearance;
pub mod chrome;

pub use about::{
    NeoAboutActionCallback, NeoAboutActions, NeoAboutChannelStyle, NeoAboutCopyObserver,
    NeoAboutIcon, NeoAboutLink, NeoAboutProduct, NeoAboutSectionWrapper, NeoContact,
    fallback_os_summary, render_neo_about, website_host,
};
pub use appearance::{
    NEO_SETTINGS_WIDE_REMS, NEO_THEME_CUSTOM_ID, NeoAccentSelectCallback,
    NeoAppearanceActionCallback, NeoAppearanceCallbacks, NeoAppearanceGroupWrapper,
    NeoAppearanceState, NeoBackdropKindCallback, NeoLocaleSelectCallback, NeoModeSelectCallback,
    NeoMotionSelectCallback, NeoScaleSelectCallback, NeoThemePreset, NeoThemeSelectCallback,
    NeoToggleCallback, NeoToneSelectCallback, active_neo_theme_preset_id, click_reveal_origin,
    find_neo_theme_preset, neo_available_backdrop_kinds, neo_theme_grid_columns,
    neo_theme_preset_label, neo_theme_presets, neo_theme_presets_slice, pointer_reveal_origin,
    render_neo_appearance, render_theme_sketch_preview,
};
pub use chrome::{
    NEO_SETTINGS_SIDEBAR_WIDTH, NeoClickCallback, NeoNavSelectCallback, NeoSettingsHeader,
    NeoSettingsNavItem, NeoSettingsSidebar, neo_chrome_row, neo_chrome_row_state, render_settings_header,
    render_settings_sidebar, settings_search_placeholder,
};

use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::*;
use neo_look::{BODY, CAPTION, CONTROL};

/// Setting title and optional explanatory line underneath, matching NCL's
/// `crates/settings/src/appearance/mod.rs::named`.
pub fn neo_setting_named(label: SharedString, note: Option<SharedString>, cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    v_flex()
        .min_w_0()
        .gap(rems(0.125))
        .child(
            div()
                .text_size(BODY)
                .font_weight(FontWeight::MEDIUM)
                .child(label),
        )
        .children(note.map(|note| {
            div()
                .text_size(CAPTION)
                .line_height(relative(1.625))
                .text_color(quiet)
                .child(note)
        }))
}

/// Responsive one-line setting row: label on the left aligned with the control
/// on the right when `wide` is `true`, stacked vertically on narrow layouts.
pub fn neo_setting_row(
    label: SharedString,
    note: Option<SharedString>,
    control: impl IntoElement,
    wide: bool,
    cx: &App,
) -> Div {
    let said = neo_setting_named(label, note, cx);
    if wide {
        h_flex()
            .w_full()
            .items_start()
            .gap_3()
            .child(said.flex_1().min_h(CONTROL).justify_center())
            .child(div().flex_shrink_0().child(control))
    } else {
        v_flex().w_full().items_start().gap_3().child(said).child(control)
    }
}

/// Setting whose choices always stack cleanly underneath its title.
pub fn neo_setting_stacked(
    label: SharedString,
    note: Option<SharedString>,
    control: impl IntoElement,
    cx: &App,
) -> Div {
    v_flex()
        .w_full()
        .gap_3()
        .child(neo_setting_named(label, note, cx))
        .child(control)
}
