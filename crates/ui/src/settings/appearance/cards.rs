// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The Appearance page's theme cards and the miniature window each shows
//! ([`ThemeSketch`]), and the colour dots of its accent and tone pills.

use std::rc::Rc;
use std::sync::{Mutex, OnceLock};

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CONTROL, FOCUS_EDGE, Look, Roundness, Sketch, card, radius_xl, sketch};

use super::Picked;
use crate::focus::{Ring, focus_ring};

/// Told of a theme card chosen, by its preset's id.
pub(super) type ThemeSelect = Rc<dyn Fn(&Picked<SharedString>, &mut Window, &mut App)>;

/// Cached OKLab sketches for the built-in presets, computed once per process
/// (after the app installed its theme catalog).
pub(super) fn builtin_preset_sketches() -> &'static [Sketch] {
    static SKETCHES: OnceLock<Vec<Sketch>> = OnceLock::new();
    SKETCHES.get_or_init(|| {
        neo_look::builtin_theme_presets()
            .map(|preset| sketch(&preset.preview_look()))
            .collect()
    })
}

/// Returns the cached [`Sketch`] for `look`, avoiding per-frame OKLab recalculation
/// for both built-in presets and steady-state custom looks.
pub(super) fn cached_sketch_for_look(look: &Look) -> Sketch {
    let builtins = builtin_preset_sketches();
    for (preset, preset_sketch) in neo_look::builtin_theme_presets().zip(builtins) {
        if preset.matches_look(look) {
            return *preset_sketch;
        }
    }
    static LAST_CUSTOM: OnceLock<Mutex<Option<(Look, Sketch)>>> = OnceLock::new();
    let cache = LAST_CUSTOM.get_or_init(|| Mutex::new(None));
    let mut guard = cache.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((cached_look, cached_sketch)) = guard.as_ref()
        && cached_look == look
    {
        return *cached_sketch;
    }
    let computed = sketch(look);
    *guard = Some((look.clone(), computed));
    computed
}

/// The miniature window a theme card shows of a look, drawn from
/// [`neo_look::sketch`] (NCL's `theme_cards::picture`): a sidebar, a title,
/// lines of text and an accent button, in the look's colours and roundness.
#[derive(IntoElement)]
pub struct ThemeSketch {
    pub(super) sketch: Sketch,
    pub(super) roundness: Roundness,
    style: StyleRefinement,
}

impl ThemeSketch {
    /// The sketch of `look`.
    pub fn new(look: &Look) -> Self {
        Self {
            sketch: cached_sketch_for_look(look),
            roundness: look.roundness(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for ThemeSketch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ThemeSketch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut preview = render_theme_sketch_preview_from_sketch(&self.sketch, self.roundness);
        preview.style().refine(&self.style);
        preview
    }
}

pub(super) fn render_theme_sketch_preview_from_sketch(
    sketch: &Sketch,
    roundness: Roundness,
) -> Div {
    let corner = px(match roundness {
        Roundness::Sharp => 1.5,
        Roundness::Standard => 3.5,
        Roundness::Round => 6.,
    });
    let ink = |share: f32| sketch.text().opacity(share);
    let stroke = |colour: Hsla, width: f32| {
        div()
            .h(rems(0.125))
            .w(relative(width))
            .rounded_full()
            .bg(colour)
    };
    div()
        .flex()
        .w_full()
        .aspect_ratio(1.6)
        .overflow_hidden()
        .bg(sketch.page())
        .child(
            div()
                .flex()
                .flex_col()
                .w(relative(0.3))
                .gap_1()
                .p(rems(0.375))
                .bg(sketch.side())
                .border_r_1()
                .border_color(sketch.line())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .h(rems(0.625))
                        .px_1()
                        .rounded(corner)
                        .bg(sketch.accent().opacity(0.24))
                        .child(
                            div()
                                .size(rems(0.25))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(sketch.accent()),
                        )
                        .child(div().h(rems(0.125)).flex_1().rounded_full().bg(ink(0.7))),
                )
                .children([0.72, 0.54].map(|width| {
                    div()
                        .flex()
                        .items_center()
                        .h(rems(0.625))
                        .px_1()
                        .child(stroke(ink(0.32), width))
                })),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(rems(0.375))
                .p_2()
                .child(
                    div()
                        .h(rems(0.25))
                        .w(relative(0.4))
                        .rounded_full()
                        .bg(ink(0.78)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .justify_between()
                        .p(rems(0.375))
                        .bg(sketch.card())
                        .border_1()
                        .border_color(sketch.line())
                        .rounded(corner + px(1.5))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(stroke(ink(0.36), 0.8))
                                .child(stroke(ink(0.24), 0.6)),
                        )
                        .child(
                            div().flex().justify_end().child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .h(rems(0.625))
                                    .w(relative(0.4))
                                    .rounded(corner)
                                    .bg(sketch.accent())
                                    .child(stroke(sketch.accent_text(), 0.5)),
                            ),
                        ),
                ),
        )
}

/// Colour swatch dot inside Accent & Tone pills, matching NCL's `appearance::dot`.
pub(super) fn colour_dot(fill: impl Into<Fill>, chosen: bool, cx: &App) -> Div {
    let (room, across) = (0.625, if chosen { 0.78125 } else { 0.625 });
    let over = (across - room) / 2.;
    div().relative().size(rems(room)).flex_shrink_0().child(
        div()
            .absolute()
            .top(rems(-over))
            .left(rems(-over))
            .size(rems(across))
            .rounded_full()
            .border_1()
            .border_color(cx.theme().foreground.opacity(0.15))
            .bg(fill),
    )
}

/// Four-colour wheel dot for an inactive Custom swatch, matching NCL's `any_dot`.
pub(super) fn any_colour_dot(cx: &App) -> Div {
    div()
        .size(rems(0.625))
        .flex_shrink_0()
        .rounded_full()
        .overflow_hidden()
        .border_1()
        .border_color(cx.theme().foreground.opacity(0.15))
        .grid()
        .grid_cols(2)
        .children(neo_look::any_colour().map(|colour| div().h(rems(0.3125)).bg(colour)))
}

#[derive(Clone, Copy)]
pub(super) struct ThemeCardPreview<'a> {
    pub(super) sketch: &'a Sketch,
    pub(super) roundness: Roundness,
}

/// How the keyboard reaches a theme card: the focus its picture takes, and
/// its place among the cards, which are one set of choices.
pub(super) struct ThemeCardFocus {
    pub(super) focus: FocusHandle,
    pub(super) ringed: bool,
    pub(super) place: usize,
    pub(super) count: usize,
}

/// One theme card as [`render_theme_card`] draws it.
pub(super) struct ThemeCard<'a> {
    pub(super) preset_id: &'static str,
    pub(super) label: SharedString,
    pub(super) preview: ThemeCardPreview<'a>,
    pub(super) chosen: bool,
    pub(super) dashed: bool,
    pub(super) on_select: Option<ThemeSelect>,
    pub(super) keys: ThemeCardFocus,
}

/// The id a theme card's picture goes by, which takes the focus.
pub(super) fn theme_card_id(preset_id: &str) -> ElementId {
    ElementId::Name(format!("neo-theme-{preset_id}").into())
}

pub(super) fn render_theme_card(card_shown: ThemeCard<'_>, window: &Window, cx: &App) -> Div {
    let ThemeCard {
        preset_id,
        label,
        preview,
        chosen,
        dashed,
        on_select,
        keys,
    } = card_shown;
    let theme = cx.theme();
    let (primary, on_primary, strong, quiet, edge) = (
        theme.primary,
        theme.primary_foreground,
        theme.foreground,
        theme.muted_foreground,
        theme.border,
    );
    let radius = radius_xl(cx);

    let on_preview = on_select.clone();
    let on_caption = on_select;

    let shown = div()
        .relative()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .rounded(radius)
        .border_1()
        .when(dashed, |this| this.border_dashed())
        .bg(card(cx))
        .map(|this| {
            if chosen && !keys.ringed {
                this.border_color(primary)
            } else if dashed {
                this.border_color(strong.opacity(0.25))
                    .hover(move |style| style.border_color(strong.opacity(0.4)))
            } else {
                this.border_color(edge)
                    .hover(move |style| style.border_color(strong.opacity(0.25)))
            }
        })
        .child(
            div()
                .id(theme_card_id(preset_id))
                // One of the set, the chosen one said both ways, as the
                // colour picker's swatches are.
                .role(Role::RadioButton)
                .aria_label(label.clone())
                .aria_toggled(if chosen {
                    Toggled::True
                } else {
                    Toggled::False
                })
                .aria_selected(chosen)
                .aria_position_in_set(keys.place + 1)
                .aria_size_of_set(keys.count)
                .test_support()
                .track_focus(&keys.focus)
                .w_full()
                .cursor_pointer()
                .child(render_theme_sketch_preview_from_sketch(
                    preview.sketch,
                    preview.roundness,
                ))
                .on_click(move |click: &ClickEvent, window, cx| {
                    if let Some(cb) = &on_preview {
                        cb(&Picked::from_click(preset_id, click), window, cx);
                    }
                }),
        )
        .when(chosen, |this| {
            this.child(
                div()
                    .absolute()
                    .top(rems(0.375))
                    .right(rems(0.375))
                    .size(rems(1.125))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(primary)
                    .shadow_sm()
                    .child(Icon::new(Lucide::Check).size_3().text_color(on_primary)),
            )
        })
        .child(
            h_flex()
                .h(CONTROL)
                .gap_1()
                .pl(rems(0.625))
                .pr_1()
                .border_t_1()
                .map(|this| {
                    if dashed {
                        this.border_dashed().border_color(strong.opacity(0.25))
                    } else {
                        this.border_color(edge)
                    }
                })
                .child(
                    div()
                        .id(ElementId::Name(format!("neo-theme-label-{preset_id}").into()))
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .cursor_pointer()
                        .text_size(BODY)
                        .font_medium()
                        .when(dashed && !chosen, |this| this.text_color(quiet))
                        .on_click(move |click: &ClickEvent, window, cx| {
                            if let Some(cb) = &on_caption {
                                cb(&Picked::from_click(preset_id, click), window, cx);
                            }
                        })
                        .child(label),
                ),
        )
        // Chosen, its edge is one line of the accent as thick as a field's
        // focused edge, not a pale band inside a thin one. While the keyboard
        // has it, the focus ring alone is drawn, the check mark in the corner
        // saying it is the chosen one: never two lines of the accent.
        .when(chosen && !keys.ringed, |this| {
            this.child(
                div()
                    .when(cfg!(test), |this| {
                        this.debug_selector(|| "neo-theme-chosen-edge".into())
                    })
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(radius - px(1.))
                    .border(FOCUS_EDGE - px(1.))
                    .border_color(primary),
            )
        });
    // The ring goes round the card, off its edge, so that it is told apart
    // from the chosen card's edge: the card itself cuts off what it holds,
    // its picture (which has the focus) and a ring alike.
    div()
        .w_full()
        .min_w_0()
        .rounded(radius)
        .child(shown)
        .when(keys.ringed, |this| {
            focus_ring(this, Ring::Outside, window, cx)
        })
}
