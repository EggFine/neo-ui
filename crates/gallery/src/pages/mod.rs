// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The pages. A sample is one file under `samples/`: the page runs it with
//! `include!` and shows it with `include_str!`, so the code on screen is the
//! code that drew what is above it.

pub(crate) mod ai_sidebar;
pub(crate) mod chat;
pub(crate) mod chat_list;
mod feedback;
pub(crate) mod grid;
pub(crate) mod grid_board;

mod input;
mod layout;
pub(crate) mod markdown;
mod motion;
pub(crate) mod office;
mod overlay;
pub(crate) mod prompt;
mod ribbon;
mod shell;
mod start;
mod status;
mod text;

use gpui_kit::component::v_flex;
use gpui_kit::*;

use crate::gallery::Gallery;
use crate::nav::Page;

/// The body of `page`, under its title.
pub fn render(
    gallery: &mut Gallery,
    page: Page,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let samples = match page {
        Page::Home => return gallery.home(cx),
        Page::Appearance => return gallery.appearance(window, cx),
        Page::Tokens => gallery.token_samples(cx),
        Page::Motion => return gallery.motion(window, cx),
        Page::Button => gallery.button_samples(cx),
        Page::Toggles => gallery.toggle_samples(cx),
        Page::Segmented => gallery.segmented_samples(cx),
        Page::Slider => gallery.slider_samples(cx),
        Page::Zoom => gallery.zoom_samples(cx),
        Page::Colour => gallery.colour_samples(cx),
        Page::Input => gallery.input_samples(cx),
        Page::Search => gallery.search_samples(cx),
        Page::Markdown => gallery.markdown_samples(cx),
        Page::Chat => gallery.chat_samples(cx),
        Page::ChatList => gallery.chat_list_samples(cx),
        Page::Prompt => gallery.prompt_samples(cx),
        Page::AiSidebar => gallery.ai_sidebar_samples(cx),
        Page::Select => gallery.select_samples(cx),
        Page::Combobox => gallery.combobox_samples(cx),
        Page::Tabs => gallery.tab_samples(cx),
        Page::Menu => gallery.menu_samples(cx),
        Page::Tooltip => gallery.tooltip_samples(cx),
        Page::Popover => gallery.popover_samples(cx),
        Page::Progress => gallery.progress_samples(cx),
        Page::Tags => gallery.tag_samples(cx),
        Page::States => gallery.state_samples(cx),
        Page::Saving => gallery.saving_samples(cx),
        Page::Form => gallery.form_samples(cx),
        Page::Containers => gallery.container_samples(window, cx),
        Page::Split => gallery.split_samples(cx),
        Page::Headers => gallery.header_samples(cx),
        Page::Ribbon => gallery.ribbon_samples(cx),
        Page::SheetTabs => gallery.sheet_tab_samples(cx),
        Page::Grid => gallery.grid_samples(cx),
        Page::Thumbnails => gallery.thumbnail_samples(cx),
        Page::Metrics => gallery.metric_samples(cx),
        Page::About => gallery.about_samples(),

        Page::Toast => gallery.toast_samples(cx),
        Page::Dialog => gallery.dialog_samples(cx),
        Page::Spinner => gallery.spinner_samples(cx),
        Page::Skeleton => gallery.skeleton_samples(cx),
    };
    v_flex()
        .w_full()
        .gap_10()
        .children(samples.into_iter().map(|sample| sample.render(cx)))
        .into_any_element()
}
