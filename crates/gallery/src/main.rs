// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! neo-ui Gallery: every control and shell piece of neo-ui, live, beside the
//! code that draws it.
//!
//!   neo-gallery [--lang=zh-CN|en] [--dark|--light] [--page=<id>]

// A desktop app: no console window beside it on Windows.
#![windows_subsystem = "windows"]
#![forbid(unsafe_code)]

rust_i18n::i18n!("locales", fallback = "en");
neo_i18n::define_crate_text_macro!(ui_text);

mod code;
mod gallery;
mod nav;
mod pages;
mod sample;
mod sample_text;
mod search;
mod shown;

pub(crate) use sample_text::say;

use std::sync::Arc;

use gpui_kit::*;
use neo_look::{Look, Mode};
use neo_ui::chrome::{titlebar_options, window_options};

use crate::gallery::Gallery;
use crate::nav::Page;

/// The window's least size: the sidebar, a page and its samples side by side.
const MIN_WIDTH: f32 = 860.;
const MIN_HEIGHT: f32 = 560.;

/// The gallery's own mark, for the title bar and the About page.
pub(crate) fn app_icon() -> Arc<Image> {
    static ICON: std::sync::OnceLock<Arc<Image>> = std::sync::OnceLock::new();
    ICON.get_or_init(|| {
        Arc::new(Image::from_bytes(
            ImageFormat::Png,
            include_bytes!("../assets/icon.png").to_vec(),
        ))
    })
    .clone()
}

/// What the command line asks for; anything it does not name stays as the
/// system has it.
struct Args {
    locale: Option<String>,
    mode: Option<Mode>,
    page: Option<Page>,
}

impl Args {
    fn from_env() -> Self {
        let mut args = Args {
            locale: None,
            mode: None,
            page: None,
        };
        for arg in std::env::args().skip(1) {
            if let Some(lang) = arg.strip_prefix("--lang=") {
                args.locale = Some(lang.to_string());
            } else if arg == "--dark" {
                args.mode = Some(Mode::Dark);
            } else if arg == "--light" {
                args.mode = Some(Mode::Light);
            } else if let Some(id) = arg.strip_prefix("--page=") {
                args.page = Page::from_id(id);
            }
        }
        args
    }
}

fn main() {
    let args = Args::from_env();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            neo_i18n::set_locale(args.locale.as_deref().unwrap_or("zh-CN"));

            let system_dark = matches!(
                cx.window_appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            );
            let mode = args
                .mode
                .unwrap_or(if system_dark { Mode::Dark } else { Mode::Light });
            neo_look::choose(Look::default().with_mode(mode), cx);
            gallery::bind_keys(cx);

            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(1280.), px(840.)), cx)),
                window_min_size: Some(size(px(MIN_WIDTH), px(MIN_HEIGHT))),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("neo-ui Gallery")),
                    ..titlebar_options()
                }),
                ..window_options()
            };
            let first_page = args.page.unwrap_or(Page::Home);
            // The window opens asynchronously; dropping this task would cancel it.
            let opening = gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| Gallery::new(first_page, window, cx))
            });
            cx.spawn(async move |cx| {
                if let Err(err) = opening.await {
                    eprintln!("neo-gallery: could not open the window: {err:#}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
}
