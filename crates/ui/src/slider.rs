// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The slider (`slider.tsx`). Still the kit's own: how it is dragged, stepped
//! from the keyboard and drawn are all the kit's. Only the room it takes is
//! set here.

use gpui_kit::component::slider::{Slider, SliderState};
use gpui_kit::*;

/// The kit's slider, taking the room the web interface's takes: as tall as
/// its thumb (1rem). The kit lays its track out in a box half as tall again,
/// which would set whatever is over and under it further off than the same
/// gap sets it anywhere else on a form.
pub fn slider(state: &Entity<SliderState>) -> Slider {
    Slider::new(state).my(rems(-0.25))
}
