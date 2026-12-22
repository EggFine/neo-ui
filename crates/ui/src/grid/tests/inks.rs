// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The grid's colours in every look: the selection must show on the paper,
//! white paper in a dark interface included, and a picked header must show
//! on the headers.

use gpui_kit::{Hsla, TestAppContext};
use neo_look::{Accent, Look, Mode, Tone};

use super::super::GridPaper;
use super::super::frame::Inks;
use crate::contrast::{MARK_CONTRAST, contrast};

/// A tint of `alpha` laid on `paper`.
fn laid(tint: Hsla, paper: Hsla) -> Hsla {
    crate::mixed(Hsla { a: 1., ..tint }, tint.a, paper)
}

#[gpui_kit::test]
fn the_selection_and_the_picked_headers_show_in_every_look(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        let mut least = (f32::MAX, String::new());
        for &mode in Mode::ALL {
            for &accent in Accent::ALL {
                for &tone in Tone::ALL {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    neo_look::choose(look, cx);
                    for paper in [GridPaper::Document, GridPaper::Theme] {
                        let inks = Inks::new(paper, cx);
                        let what = format!("{mode:?} {accent:?} {tone:?} {paper:?}");
                        let outline = contrast(inks.outline, inks.paper);
                        assert!(outline >= MARK_CONTRAST, "outline {outline:.2}:1, {what}");
                        let mark = contrast(inks.header_mark, inks.header);
                        assert!(mark >= MARK_CONTRAST, "header mark {mark:.2}:1, {what}");
                        for (name, fill) in
                            [("picked", inks.header_picked), ("whole", inks.header_whole)]
                        {
                            let text = contrast(inks.picked_text, fill);
                            assert!(text >= 4.5, "{name} header text {text:.2}:1, {what}");
                        }
                        let tint = contrast(laid(inks.tint, inks.paper), inks.paper);
                        if tint < least.0 {
                            least = (tint, what.clone());
                        }
                        assert!(tint >= 1.1, "selection tint {tint:.2}:1, {what}");
                    }
                }
            }
        }
        eprintln!("faintest selection tint {:.2}:1 in {}", least.0, least.1);
    });
}

#[gpui_kit::test]
fn white_paper_in_a_dark_look_takes_the_light_accent(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_mode(Mode::Dark), cx);
        let inks = Inks::new(GridPaper::Document, cx);
        let light = neo_look::light_primary(cx);
        assert_eq!(inks.outline, Hsla { a: 1., ..light });
        // The dark interface's own accent is near white: not on white paper.
        let theirs = gpui_kit::component::ActiveTheme::theme(cx).primary;
        assert!(contrast(theirs, inks.paper) < MARK_CONTRAST);
        // On the theme's own paper, the theme's accent stays.
        let on_theme = Inks::new(GridPaper::Theme, cx);
        assert_eq!(on_theme.outline, Hsla { a: 1., ..theirs });
    });
}

#[gpui_kit::test]
fn a_cells_button_shows_on_the_paper_in_every_look(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for &mode in Mode::ALL {
            for &accent in Accent::ALL {
                for &tone in Tone::ALL {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    neo_look::choose(look, cx);
                    for paper in [GridPaper::Document, GridPaper::Theme] {
                        let inks = Inks::new(paper, cx);
                        let what = format!("{mode:?} {accent:?} {tone:?} {paper:?}");
                        let edge = contrast(inks.button_edge, inks.paper);
                        assert!(edge >= MARK_CONTRAST, "button edge {edge:.2}:1, {what}");
                        let glyph = contrast(inks.button_glyph, inks.button_face);
                        assert!(glyph >= 4.5, "button glyph {glyph:.2}:1, {what}");
                    }
                }
            }
        }
    });
}

#[gpui_kit::test]
fn a_formulas_references_read_on_the_cell_and_on_the_bar_in_every_look(cx: &mut TestAppContext) {
    use super::super::point::reference_ink;
    use crate::contrast::TEXT_CONTRAST;
    cx.update(|cx| {
        gpui_kit::init(cx);
        for &mode in Mode::ALL {
            for &accent in Accent::ALL {
                for &tone in Tone::ALL {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    neo_look::choose(look, cx);
                    let theme = gpui_kit::component::ActiveTheme::theme(cx);
                    let bar = (theme.background, theme.foreground);
                    for paper in [GridPaper::Document, GridPaper::Theme] {
                        let inks = Inks::new(paper, cx);
                        for (on, ink, place) in
                            [(inks.paper, inks.ink, "cell"), (bar.0, bar.1, "bar")]
                        {
                            for ix in 0..7 {
                                let colour = reference_ink(ix, on, ink);
                                let read = contrast(colour, on);
                                assert!(
                                    read >= TEXT_CONTRAST,
                                    "reference {ix} in the {place} {read:.2}:1, \
                                     {mode:?} {accent:?} {tone:?} {paper:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
        // On white paper they are Excel's own, and differ one from another.
        let white = Hsla::from(gpui_kit::rgb(0xffffff));
        let black = Hsla::from(gpui_kit::rgb(0x000000));
        let blue = reference_ink(0, white, black);
        assert_eq!(blue, Hsla::from(gpui_kit::rgb(0x1f6fd1)));
        assert_ne!(reference_ink(1, white, black), blue);
    });
}

#[gpui_kit::test]
fn the_numbers_of_filtered_rows_read_on_the_headers_in_every_look(cx: &mut TestAppContext) {
    use crate::contrast::TEXT_CONTRAST;
    cx.update(|cx| {
        gpui_kit::init(cx);
        for &mode in Mode::ALL {
            for &accent in Accent::ALL {
                for &tone in Tone::ALL {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    neo_look::choose(look, cx);
                    let inks = Inks::new(GridPaper::Document, cx);
                    let what = format!("{mode:?} {accent:?} {tone:?}");
                    let plain = contrast(inks.filtered_text, inks.header);
                    assert!(plain >= TEXT_CONTRAST, "filtered {plain:.2}:1, {what}");
                    for (name, under) in
                        [("picked", inks.header_picked), ("whole", inks.header_whole)]
                    {
                        let read = contrast(inks.filtered_picked, under);
                        assert!(read >= TEXT_CONTRAST, "filtered {name} {read:.2}:1, {what}");
                    }
                }
            }
        }
    });
}
