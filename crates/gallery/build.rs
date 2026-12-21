// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use neo_winres::{WinResConfig, emit_windows_resources};

fn main() {
    let config = WinResConfig::new(
        "neo-gallery",
        "EggFine.NeoUi.Gallery",
        "neo-ui Gallery",
        "neo-ui Gallery",
    )
    .with_company_name("EggFine")
    .with_legal_copyright("Copyright (C) 2026 EggFine")
    .with_icon_path("assets/icon.ico");

    emit_windows_resources(&config);
}
