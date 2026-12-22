// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The settings pages every app built on neo-ui shares, built on top of
//! `neo-i18n` and `neo-look`: the settings [`Sidebar`] and [`Header`], the
//! open-editorial [`About`] page, and the complete [`Appearance`] page
//! (theme preview cards, Light/Dark/Black mode, Follow System, Accent
//! swatches, Surface Tone pills, the OS-gated window background with its
//! tone-blend caption, Scale, Language and Motion), with the setting rows
//! ([`SettingRow`]) they are made of.

pub(crate) mod about;
pub(crate) mod appearance;
pub(crate) mod row;
pub(crate) mod sidebar;

pub use crate::copy::Copied;
pub use about::{About, AboutIcon, AboutLink, ChannelStyle, Contact, os_summary};
pub use appearance::{Appearance, Picked, ThemeSketch, WIDE_REMS, backdrop_kinds, theme_label};
pub use row::SettingRow;
pub use sidebar::{Header, NavItem, SIDEBAR_WIDTH, Sidebar, nav_row, search_placeholder};
