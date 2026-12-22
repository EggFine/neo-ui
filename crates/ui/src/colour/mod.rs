// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Choosing a colour: [`ColourPicker`], a plane, strips and a field for any
//! colour; [`ColourSwatches`], a grid of ready ones; and [`ColourMenu`],
//! what an Office colour button drops: automatic, the theme's colours, the
//! standard ones, those used lately, none, and more in a picker.

mod menu;
mod picker;
mod swatches;

#[cfg(test)]
mod tests;

pub use menu::{ColourMenu, ColourPick, ColourSource, theme_shades};
pub use picker::{AlphaPicked, ColourPicked, ColourPicker};
pub use swatches::ColourSwatches;
