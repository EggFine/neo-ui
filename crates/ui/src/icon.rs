// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The icons neo-ui's controls take: an [`Icon`], made from an [`IconName`]
//! of the Lucide set that the kit bundles (`Icon::new(IconName::Search)`,
//! or the name alone where a control takes `impl Into<Icon>`).

pub use gpui_kit::assets::IconName;
pub use gpui_kit::component::Icon;
