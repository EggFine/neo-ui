// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The parts of a spreadsheet's and a presentation's window: the sheet tabs
//! and the list of slide thumbnails, with the deck of slides it shows.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use neo_look::Hex;
use neo_ui::{MenuItem, SheetTab, SheetTabs, ThumbnailDelegate, ThumbnailEvent, ThumbnailList};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::say;

/// The gallery's deck: each slide's key, title and colour, and which are
/// hidden.
pub(crate) struct Deck {
    pub(crate) slides: Vec<(u64, SharedString, Hex)>,
    pub(crate) hidden: Vec<u64>,
    pub(crate) made: u64,
}

impl Deck {
    pub(crate) fn new() -> Self {
        let colours = neo_look::theme_colours();
        let slides = [
            say!("sample_text.thumbnails_slides.cover"),
            say!("sample_text.thumbnails_slides.contents"),
            say!("sample_text.thumbnails_slides.last_year"),
            say!("sample_text.thumbnails_slides.goals"),
            say!("sample_text.thumbnails_slides.budget"),
            say!("sample_text.thumbnails_slides.schedule"),
            say!("sample_text.thumbnails_slides.summary"),
        ]
        .into_iter()
        .enumerate()
        .map(|(ix, title)| (ix as u64 + 1, title.into(), colours[4 + ix % 6]))
        .collect();
        Self {
            slides,
            hidden: vec![3],
            made: 7,
        }
    }

    /// Does what the list asks: the slides move, go or come.
    pub(crate) fn heard(
        list: &mut ThumbnailList<Deck>,
        event: &ThumbnailEvent,
        cx: &mut Context<ThumbnailList<Deck>>,
    ) {
        let deck = list.delegate_mut();
        match event {
            ThumbnailEvent::Reorder { keys, before } => {
                let mut moved = Vec::new();
                deck.slides.retain(|slide| {
                    let goes = keys.contains(&slide.0);
                    if goes {
                        moved.push(slide.clone());
                    }
                    !goes
                });
                let to = before
                    .and_then(|before| deck.slides.iter().position(|slide| slide.0 == before))
                    .unwrap_or(deck.slides.len());
                deck.slides.splice(to..to, moved);
            }
            ThumbnailEvent::Delete(keys) if deck.slides.len() > keys.len() => {
                deck.slides.retain(|slide| !keys.contains(&slide.0));
            }
            ThumbnailEvent::Insert { after } => {
                deck.made += 1;
                let key = deck.made;
                let at = after
                    .and_then(|after| deck.slides.iter().position(|slide| slide.0 == after))
                    .map_or(0, |at| at + 1);
                let colour = neo_look::theme_colours()[4 + key as usize % 6];
                let title = say!("sample_text.thumbnails_slides.new_slide", key = key);
                deck.slides.insert(at, (key, title.into(), colour));
                list.refresh(cx);
                list.set_selection([key], Some(key), cx);
                return;
            }
            _ => return,
        }
        list.refresh(cx);
    }
}

impl ThumbnailDelegate for Deck {
    fn count(&self, _: &App) -> usize {
        self.slides.len()
    }

    fn key(&self, ix: usize, _: &App) -> u64 {
        self.slides[ix].0
    }

    fn aspect_ratio(&self, _: &App) -> f32 {
        16. / 9.
    }

    fn render(&self, ix: usize, size: Size<Pixels>, _: &mut Window, _: &mut App) -> AnyElement {
        let (_, title, colour) = &self.slides[ix];
        // A slide is paper, white in a dark theme too.
        let (paper, ink) = neo_look::picker_inks();
        v_flex()
            .size_full()
            .bg(paper)
            .p(size.height * 0.1)
            .gap(size.height * 0.06)
            .child(
                div()
                    .text_size(size.height * 0.14)
                    .text_color(ink)
                    .child(title.clone()),
            )
            .child(
                div()
                    .w(size.width * 0.5)
                    .h(size.height * 0.08)
                    .bg(neo_look::picked(*colour)),
            )
            .into_any_element()
    }

    fn label(&self, ix: usize, _: &App) -> SharedString {
        say!(
            "sample_text.thumbnails_slides.slide_label",
            number = ix + 1,
            title = self.slides[ix].1
        )
        .into()
    }

    fn dimmed(&self, ix: usize, _: &App) -> bool {
        self.hidden.contains(&self.slides[ix].0)
    }
}

impl Gallery {
    pub(super) fn sheet_tab_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "sheet_tabs_workbook",
                include_str!("samples/sheet_tabs_workbook.rs"),
                include!("samples/sheet_tabs_workbook.rs"),
            ),
            Sample::new(
                "sheet_tabs_many",
                include_str!("samples/sheet_tabs_many.rs"),
                include!("samples/sheet_tabs_many.rs"),
            ),
        ]
    }

    pub(super) fn thumbnail_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "thumbnails_slides",
                include_str!("samples/thumbnails_slides.rs"),
                include!("samples/thumbnails_slides.rs"),
            ),
            Sample::new(
                "thumbnails_strip",
                include_str!("samples/thumbnails_strip.rs"),
                include!("samples/thumbnails_strip.rs"),
            ),
        ]
    }
}
