// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The 0.1 path of [`crate::settings`], under the 0.1 names, for one
//! release. Each renamed item says what took its place; the items that kept
//! their names are re-exports, which warn nothing.

#![allow(deprecated)]

pub use crate::settings::about::{
    NeoAboutActionCallback, NeoAboutActions, NeoAboutChannelStyle, NeoAboutCopyObserver,
    NeoAboutIcon, NeoAboutLink, NeoAboutProduct, NeoAboutSectionWrapper, NeoContact,
    fallback_os_summary, render_neo_about,
};
pub use crate::settings::appearance::compat::{
    NEO_SETTINGS_WIDE_REMS, NEO_THEME_CUSTOM_ID, NeoAccentSelectCallback,
    NeoAppearanceActionCallback, NeoAppearanceCallbacks, NeoAppearanceGroupWrapper,
    NeoAppearanceState, NeoBackdropKindCallback, NeoLocaleSelectCallback, NeoModeSelectCallback,
    NeoMotionSelectCallback, NeoScaleSelectCallback, NeoThemePreset, NeoThemeSelectCallback,
    NeoToggleCallback, NeoToneSelectCallback, active_neo_theme_preset_id, click_reveal_origin,
    find_neo_theme_preset, neo_available_backdrop_kinds, neo_theme_grid_columns,
    neo_theme_preset_label, neo_theme_presets, neo_theme_presets_slice, pointer_reveal_origin,
    render_neo_appearance, render_theme_sketch_preview,
};
pub use crate::settings::row::{neo_setting_named, neo_setting_row, neo_setting_stacked};
pub use crate::settings::sidebar::{
    NEO_SETTINGS_SIDEBAR_WIDTH, NeoClickCallback, NeoNavSelectCallback, NeoSettingsHeader,
    NeoSettingsNavItem, NeoSettingsSidebar, neo_chrome_row, neo_chrome_row_state,
    render_settings_header, render_settings_sidebar, settings_search_placeholder,
};

use gpui_kit::SharedString;

/// What the About page's website button says when the app names nothing
/// else: the site `url` opens, without scheme, `www.` or path.
#[deprecated(
    since = "0.2.0",
    note = "neo-ui's own helper: it leaves the API in 0.3"
)]
pub fn website_host(url: &str) -> SharedString {
    crate::settings::about::website_host(url)
}

/// The 0.1 path of the About page.
pub mod about {
    pub use super::website_host;
    pub use crate::settings::about::{
        NeoAboutActionCallback, NeoAboutActions, NeoAboutChannelStyle, NeoAboutCopyObserver,
        NeoAboutIcon, NeoAboutLink, NeoAboutProduct, NeoAboutSectionWrapper, NeoContact,
        fallback_os_summary, render_neo_about,
    };
}

/// The 0.1 path of the Appearance page.
pub mod appearance {
    pub use crate::settings::appearance::compat::{
        NEO_SETTINGS_WIDE_REMS, NEO_THEME_CUSTOM_ID, NeoAccentSelectCallback,
        NeoAppearanceActionCallback, NeoAppearanceCallbacks, NeoAppearanceGroupWrapper,
        NeoAppearanceState, NeoBackdropKindCallback, NeoLocaleSelectCallback,
        NeoModeSelectCallback, NeoMotionSelectCallback, NeoScaleSelectCallback, NeoThemePreset,
        NeoThemeSelectCallback, NeoToggleCallback, NeoToneSelectCallback,
        active_neo_theme_preset_id, click_reveal_origin, find_neo_theme_preset,
        neo_available_backdrop_kinds, neo_theme_grid_columns, neo_theme_preset_label,
        neo_theme_presets, neo_theme_presets_slice, pointer_reveal_origin, render_neo_appearance,
        render_theme_sketch_preview,
    };
}

/// The 0.1 path of the settings sidebar and header.
pub mod chrome {
    pub use crate::settings::sidebar::{
        NEO_SETTINGS_SIDEBAR_WIDTH, NeoClickCallback, NeoNavSelectCallback, NeoSettingsHeader,
        NeoSettingsNavItem, NeoSettingsSidebar, neo_chrome_row, neo_chrome_row_state,
        render_settings_header, render_settings_sidebar, settings_search_placeholder,
    };
}
