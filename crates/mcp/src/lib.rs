// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! neo-ui for AI coding assistants.
//!
//! The generator ([`generate`]) reads the workspace's public API with `syn`
//! ([`scan`]), the gallery's samples ([`gallery`]), neo-look's tokens, the
//! guides ([`guides`]) and CHANGELOG's migration table ([`changelog`]) into
//! one catalog ([`catalog`]), and writes it out as `ai/catalog.json`, the
//! Agent Skill under `skills/neo-ui/` and `llms.txt`.

#![forbid(unsafe_code)]

pub mod catalog;
pub mod changelog;
pub mod gallery;
pub mod generate;
pub mod guides;
pub mod render;
pub mod scan;
