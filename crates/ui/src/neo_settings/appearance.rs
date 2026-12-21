// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared Neo Settings Appearance UI (`render_neo_appearance`), so every app
//! built on neo-ui renders identical Appearance controls:
//! 1. **主题**: A preview card per theme of the installed catalog
//!    (`neo_look::theme_presets`), drawn via `neo_look::Sketch`
//! 2. **明暗**: 3-way segmented control (`浅色` / `深色` / `纯黑`)
//! 3. **跟随系统**: Switch + NCL subtitle
//! 4. **强调色**: NCL pill swatches + optional custom colour slot
//! 5. **底色**: NCL tone pills + optional custom tone slot
//! 6. **窗口背景**: OS-gated segmented control (`纯色`, `云母`, `高彩云母`,
//!    `亚克力`, optional `图片`) + Strength/Blur sliders + `tone_blend_note`
//!    caption when `backdrop_tone_conflict_hint` is active
//! 7. **界面大小**, **语言**, **动效**, plus optional `extra_slots`

use std::rc::Rc;
use std::sync::{Mutex, OnceLock};

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::slider::SliderState;
use gpui_kit::component::{
    ActiveTheme as _, Icon, StyledExt as _, ThemeStyled as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_i18n::{LOCALE_EN, LOCALE_ZH_CN, current_locale, normalize_locale};
use neo_look::{
    Accent, BACKDROP_BLUR_MAX, BACKDROP_BLUR_MIN, BACKDROP_STRENGTH_MAX, BACKDROP_STRENGTH_MIN,
    BODY, BackdropKind, CAPTION, CONTROL, HEADING, Look, Mode, Motion, Roundness, Scale, Sketch,
    Tone, backdrop_tone_conflict_hint, card, radius_xl, sketch,
};

use super::{neo_setting_named, neo_setting_row, neo_setting_stacked};
use crate::arrows::{Along, move_focus};
use crate::{
    Button, Choice, CollapsibleSection, RevealOrigin, Segmented, Slider, Switch, fields,
    keyboard_focus, separator,
};

/// Minimum measured content width (in rems) where setting labels and controls
/// share a horizontal row, matching NCL's `appearance::ONE_LINE_FROM`.
pub const NEO_SETTINGS_WIDE_REMS: f32 = 48.5;

/// Canonical id of the 8th "Custom" theme card (re-exported from `neo-look`).
pub use neo_look::THEME_PRESET_CUSTOM as NEO_THEME_CUSTOM_ID;

/// Minimum card width and grid gap in rems, matching NCL's `theme_cards.rs`.
const THEME_CARD_MIN_REMS: f32 = 7.75;
const THEME_CARD_GAP_REMS: f32 = 0.75;

/// One theme card of the installed catalog (re-exported from `neo-look`).
pub use neo_look::ThemePreset as NeoThemePreset;

/// Localized display label for a [`NeoThemePreset`]: the installed catalog's own
/// name when it brought one, otherwise its `i18n_key` in the shared dictionary.
pub fn neo_theme_preset_label(preset: &NeoThemePreset) -> SharedString {
    neo_look::installed_theme_label(preset)
        .unwrap_or_else(|| neo_i18n::text(preset.i18n_key))
}

/// Every theme card of the installed catalog in display order, ending with `"custom"`.
pub fn neo_theme_presets() -> Vec<NeoThemePreset> {
    neo_look::theme_presets().to_vec()
}

/// Zero-allocation slice view of the installed theme catalog.
pub fn neo_theme_presets_slice() -> &'static [NeoThemePreset] {
    neo_look::theme_presets()
}

/// Finds a canonical [`NeoThemePreset`] by `id`.
pub fn find_neo_theme_preset(id: &str) -> Option<NeoThemePreset> {
    neo_look::find_theme_preset(id).copied()
}

/// Resolves which preset id of the installed catalog matches `look`, falling back
/// to [`NEO_THEME_CUSTOM_ID`] (`"custom"`).
pub fn active_neo_theme_preset_id(look: &Look) -> &'static str {
    neo_look::active_theme_preset_id(look)
}

/// Cached OKLab sketches for the built-in presets, computed once per process
/// (after the app installed its theme catalog).
fn builtin_preset_sketches() -> &'static [Sketch] {
    static SKETCHES: OnceLock<Vec<Sketch>> = OnceLock::new();
    SKETCHES.get_or_init(|| {
        neo_look::builtin_theme_presets()
            .map(|preset| sketch(&preset.preview_look()))
            .collect()
    })
}

/// Returns the cached [`Sketch`] for `look`, avoiding per-frame OKLab recalculation
/// for both built-in presets and steady-state custom looks.
fn cached_sketch_for_look(look: &Look) -> Sketch {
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

/// Responsive theme card grid column count for a measured content width,
/// matching NCL's `theme_cards::theme_grid_columns`.
pub fn neo_theme_grid_columns(content_width: Pixels, rem: Pixels) -> u16 {
    let rem_px = f32::from(rem).max(1.0);
    let across = f32::from(content_width) / rem_px;
    let room = (across.min(48.) - 3.).max(0.);
    (((room + THEME_CARD_GAP_REMS) / (THEME_CARD_MIN_REMS + THEME_CARD_GAP_REMS)).floor() as u16)
        .max(1)
}

/// Returns the ordered backdrop kinds available for the host OS and product.
pub fn neo_available_backdrop_kinds(
    mica_supported: bool,
    win11_22h2_supported: bool,
    supports_picture_backdrop: bool,
) -> Vec<BackdropKind> {
    let mut kinds = Vec::with_capacity(5);
    kinds.push(BackdropKind::None);
    if mica_supported {
        kinds.push(BackdropKind::Mica);
        if win11_22h2_supported {
            kinds.push(BackdropKind::MicaAlt);
            kinds.push(BackdropKind::Acrylic);
        }
    }
    if supports_picture_backdrop {
        kinds.push(BackdropKind::Image);
    }
    kinds
}

/// Extracts the circular theme reveal origin from a [`ClickEvent`]. Returns
/// `None` for keyboard activations so callers fall back to their default origin.
/// [`RevealOrigin::from_click`] gives the origin itself.
pub fn click_reveal_origin(click: &ClickEvent) -> Option<Point<Pixels>> {
    RevealOrigin::from_click(click).point()
}

/// Resolves the circular theme reveal origin from the current pointer position
/// when inside the window viewport, or `None` for keyboard activations.
/// [`RevealOrigin::from_pointer`] gives the origin itself.
pub fn pointer_reveal_origin(window: &Window) -> Option<Point<Pixels>> {
    RevealOrigin::from_pointer(window).point()
}

/// Draws the miniature window preview of `look` using [`neo_look::sketch`],
/// matching NCL's `theme_cards::picture` pixel-for-pixel.
pub fn render_theme_sketch_preview(look: &Look) -> Div {
    let preview_sketch = cached_sketch_for_look(look);
    render_theme_sketch_preview_from_sketch(&preview_sketch, look.roundness())
}

fn render_theme_sketch_preview_from_sketch(sketch: &Sketch, roundness: Roundness) -> Div {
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
                        .child(
                            div()
                                .h(rems(0.125))
                                .flex_1()
                                .rounded_full()
                                .bg(ink(0.7)),
                        ),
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
fn colour_dot(fill: impl Into<Fill>, chosen: bool, cx: &App) -> Div {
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
fn any_colour_dot(cx: &App) -> Div {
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

fn place_of<T: PartialEq>(all: &[T], chosen: T) -> Option<usize> {
    all.iter().position(|item| *item == chosen)
}

fn backdrop_kind_label(kind: BackdropKind) -> SharedString {
    match kind {
        BackdropKind::None => neo_i18n::text("common.appearance.backdrop.none"),
        BackdropKind::Mica => neo_i18n::text("common.appearance.backdrop.mica"),
        BackdropKind::MicaAlt => neo_i18n::text("common.appearance.backdrop.mica_alt"),
        BackdropKind::Acrylic => neo_i18n::text("common.appearance.backdrop.acrylic"),
        BackdropKind::Image => neo_i18n::text("common.appearance.backdrop.image"),
    }
}

fn backdrop_kind_supported(kind: BackdropKind, mica_ok: bool, win11_22h2_ok: bool) -> bool {
    match kind {
        BackdropKind::None | BackdropKind::Image => true,
        BackdropKind::Mica => mica_ok,
        BackdropKind::MicaAlt | BackdropKind::Acrylic => mica_ok && win11_22h2_ok,
    }
}

/// Current Appearance state and optional extension slots rendered by
/// [`render_neo_appearance`].
pub struct NeoAppearanceState<'a> {
    pub look: Look,
    pub follow_system: bool,
    pub locale: SharedString,
    pub active_theme_id: Option<SharedString>,
    pub custom_theme_preview: Option<Look>,
    pub extra_theme_cards: Vec<AnyElement>,
    pub themes_header_actions: Vec<AnyElement>,
    pub custom_accent_slot: Option<AnyElement>,
    pub custom_tone_slot: Option<AnyElement>,
    pub backdrop_kind: BackdropKind,
    pub backdrop_strength: u8,
    pub backdrop_blur: u8,
    pub backdrop_has_image: bool,
    pub backdrop_image_broken: bool,
    pub mica_supported: bool,
    pub win11_22h2_supported: bool,
    pub supports_picture_backdrop: bool,
    #[deprecated(
        since = "0.2.0",
        note = "use NeoAppearanceCallbacks::on_backdrop_strength_change"
    )]
    pub backdrop_strength_slider: Option<&'a Entity<SliderState>>,
    #[deprecated(
        since = "0.2.0",
        note = "use NeoAppearanceCallbacks::on_backdrop_blur_change"
    )]
    pub backdrop_blur_slider: Option<&'a Entity<SliderState>>,
    pub backdrop_picture_slot: Option<AnyElement>,
    pub content_width: Option<Pixels>,
    pub extra_slots: Vec<AnyElement>,
}

impl<'a> NeoAppearanceState<'a> {
    #[allow(deprecated)]
    pub fn new(look: Look) -> Self {
        let backdrop_kind = look.backdrop_kind();
        let backdrop_strength = look
            .backdrop_strength()
            .clamp(BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX);
        let backdrop_blur = look.backdrop_blur().clamp(BACKDROP_BLUR_MIN, BACKDROP_BLUR_MAX);
        let backdrop_has_image = !look.backdrop_path().is_empty();
        Self {
            look,
            follow_system: false,
            locale: SharedString::from(current_locale()),
            active_theme_id: None,
            custom_theme_preview: None,
            extra_theme_cards: Vec::new(),
            themes_header_actions: Vec::new(),
            custom_accent_slot: None,
            custom_tone_slot: None,
            backdrop_kind,
            backdrop_strength,
            backdrop_blur,
            backdrop_has_image,
            backdrop_image_broken: false,
            mica_supported: false,
            win11_22h2_supported: false,
            supports_picture_backdrop: false,
            backdrop_strength_slider: None,
            backdrop_blur_slider: None,
            backdrop_picture_slot: None,
            content_width: None,
            extra_slots: Vec::new(),
        }
    }

    pub fn follow_system(mut self, follow: bool) -> Self {
        self.follow_system = follow;
        self
    }

    pub fn locale(mut self, locale: impl Into<SharedString>) -> Self {
        self.locale = locale.into();
        self
    }

    pub fn active_theme_id(mut self, id: impl Into<SharedString>) -> Self {
        self.active_theme_id = Some(id.into());
        self
    }

    pub fn custom_theme_preview(mut self, look: Look) -> Self {
        self.custom_theme_preview = Some(look);
        self
    }

    pub fn extra_theme_cards(mut self, cards: Vec<AnyElement>) -> Self {
        self.extra_theme_cards = cards;
        self
    }

    pub fn themes_header_action(mut self, action: impl IntoElement) -> Self {
        self.themes_header_actions.push(action.into_any_element());
        self
    }

    pub fn custom_accent_slot(mut self, slot: impl IntoElement) -> Self {
        self.custom_accent_slot = Some(slot.into_any_element());
        self
    }

    pub fn custom_tone_slot(mut self, slot: impl IntoElement) -> Self {
        self.custom_tone_slot = Some(slot.into_any_element());
        self
    }

    pub fn backdrop(mut self, kind: BackdropKind, strength: u8) -> Self {
        self.backdrop_kind = kind;
        self.backdrop_strength = strength.clamp(BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX);
        self
    }

    pub fn backdrop_image_state(mut self, has_image: bool, broken: bool, blur: u8) -> Self {
        self.backdrop_has_image = has_image;
        self.backdrop_image_broken = broken;
        self.backdrop_blur = blur.clamp(BACKDROP_BLUR_MIN, BACKDROP_BLUR_MAX);
        self
    }

    pub fn os_capabilities(mut self, mica_supported: bool, win11_22h2_supported: bool) -> Self {
        self.mica_supported = mica_supported;
        self.win11_22h2_supported = win11_22h2_supported;
        self
    }

    pub fn supports_picture_backdrop(mut self, supported: bool) -> Self {
        self.supports_picture_backdrop = supported;
        self
    }

    /// The kit's slider over `state` for the backdrop's strength.
    #[deprecated(
        since = "0.2.0",
        note = "use NeoAppearanceCallbacks::on_backdrop_strength_change; the slider stands at `backdrop`'s strength"
    )]
    #[allow(deprecated)]
    pub fn backdrop_strength_slider(mut self, state: &'a Entity<SliderState>) -> Self {
        self.backdrop_strength_slider = Some(state);
        self
    }

    /// The kit's slider over `state` for the backdrop picture's blur.
    #[deprecated(
        since = "0.2.0",
        note = "use NeoAppearanceCallbacks::on_backdrop_blur_change; the slider stands at `backdrop_image_state`'s blur"
    )]
    #[allow(deprecated)]
    pub fn backdrop_blur_slider(mut self, state: &'a Entity<SliderState>) -> Self {
        self.backdrop_blur_slider = Some(state);
        self
    }

    pub fn backdrop_picture_slot(mut self, slot: impl IntoElement) -> Self {
        self.backdrop_picture_slot = Some(slot.into_any_element());
        self
    }

    pub fn content_width(mut self, width: Pixels) -> Self {
        self.content_width = Some(width);
        self
    }

    pub fn extra_slot(mut self, slot: impl IntoElement) -> Self {
        self.extra_slots.push(slot.into_any_element());
        self
    }
}

/// Callback for selecting a theme preset by id with optional circular-reveal click origin.
pub type NeoThemeSelectCallback = Rc<dyn Fn(&str, Option<Point<Pixels>>, &mut Window, &mut App)>;
/// Callback for an action button inside Appearance (e.g. Import Theme).
pub type NeoAppearanceActionCallback = Rc<dyn Fn(&mut Window, &mut App)>;
/// Callback for selecting [`Mode`] with optional circular-reveal click origin.
pub type NeoModeSelectCallback = Rc<dyn Fn(Mode, Option<Point<Pixels>>, &mut Window, &mut App)>;
/// Callback for toggling Follow System Theme.
pub type NeoToggleCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;
/// Callback for selecting [`Accent`] with optional circular-reveal click origin.
pub type NeoAccentSelectCallback = Rc<dyn Fn(Accent, Option<Point<Pixels>>, &mut Window, &mut App)>;
/// Callback for selecting [`Tone`] with optional circular-reveal click origin.
pub type NeoToneSelectCallback = Rc<dyn Fn(Tone, Option<Point<Pixels>>, &mut Window, &mut App)>;
/// Callback for selecting [`BackdropKind`].
pub type NeoBackdropKindCallback = Rc<dyn Fn(BackdropKind, &mut Window, &mut App)>;
/// Callback for selecting [`Scale`].
pub type NeoScaleSelectCallback = Rc<dyn Fn(Scale, &mut Window, &mut App)>;
/// Callback for selecting a canonical locale tag (`"zh-CN"` / `"en"`).
pub type NeoLocaleSelectCallback = Rc<dyn Fn(&'static str, &mut Window, &mut App)>;
/// Callback for selecting [`Motion`].
pub type NeoMotionSelectCallback = Rc<dyn Fn(Motion, &mut Window, &mut App)>;

/// Callback for a backdrop slider moved to a value: a strength in per cent,
/// a blur in pixels.
type BackdropAmountCallback = Rc<dyn Fn(&u8, &mut Window, &mut App)>;

/// Optional wrapper for named Appearance groups (`"themes"`, `"mode"`,
/// `"accent"`, `"tone"`, `"backdrop"`, `"scale"`, `"language"`, `"motion"`).
pub type NeoAppearanceGroupWrapper = Rc<dyn Fn(&'static str, Div, &App) -> Div>;

/// Ergonomic callback bundle for [`render_neo_appearance`].
#[derive(Default)]
pub struct NeoAppearanceCallbacks {
    pub on_select_theme: Option<NeoThemeSelectCallback>,
    pub on_import_theme: Option<NeoAppearanceActionCallback>,
    pub on_select_mode: Option<NeoModeSelectCallback>,
    pub on_toggle_follow_system: Option<NeoToggleCallback>,
    pub on_select_accent: Option<NeoAccentSelectCallback>,
    pub on_select_tone: Option<NeoToneSelectCallback>,
    pub on_select_backdrop_kind: Option<NeoBackdropKindCallback>,
    pub on_select_scale: Option<NeoScaleSelectCallback>,
    pub on_select_locale: Option<NeoLocaleSelectCallback>,
    pub on_select_motion: Option<NeoMotionSelectCallback>,
    pub on_backdrop_strength_change: Option<BackdropAmountCallback>,
    pub on_backdrop_blur_change: Option<BackdropAmountCallback>,
    pub wrap_group: Option<NeoAppearanceGroupWrapper>,
}

impl NeoAppearanceCallbacks {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_select_theme(
        mut self,
        f: impl Fn(&str, Option<Point<Pixels>>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_theme = Some(Rc::new(f));
        self
    }

    pub fn on_import_theme(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_import_theme = Some(Rc::new(f));
        self
    }

    pub fn on_select_mode(
        mut self,
        f: impl Fn(Mode, Option<Point<Pixels>>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_mode = Some(Rc::new(f));
        self
    }

    pub fn on_toggle_follow_system(
        mut self,
        f: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_follow_system = Some(Rc::new(f));
        self
    }

    pub fn on_select_accent(
        mut self,
        f: impl Fn(Accent, Option<Point<Pixels>>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_accent = Some(Rc::new(f));
        self
    }

    pub fn on_select_tone(
        mut self,
        f: impl Fn(Tone, Option<Point<Pixels>>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_tone = Some(Rc::new(f));
        self
    }

    pub fn on_select_backdrop_kind(
        mut self,
        f: impl Fn(BackdropKind, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_backdrop_kind = Some(Rc::new(f));
        self
    }

    pub fn on_select_scale(mut self, f: impl Fn(Scale, &mut Window, &mut App) + 'static) -> Self {
        self.on_select_scale = Some(Rc::new(f));
        self
    }

    pub fn on_select_locale(
        mut self,
        f: impl Fn(&'static str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_locale = Some(Rc::new(f));
        self
    }

    pub fn on_select_motion(mut self, f: impl Fn(Motion, &mut Window, &mut App) + 'static) -> Self {
        self.on_select_motion = Some(Rc::new(f));
        self
    }

    /// Shows the backdrop's strength slider, standing at the strength given
    /// to [`NeoAppearanceState::backdrop`], and is called with the strength,
    /// in per cent, it is moved to.
    pub fn on_backdrop_strength_change(
        mut self,
        f: impl Fn(&u8, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_backdrop_strength_change = Some(Rc::new(f));
        self
    }

    /// Shows the backdrop picture's blur slider beside the strength's,
    /// standing at the blur given to
    /// [`NeoAppearanceState::backdrop_image_state`], and is called with the
    /// blur, in pixels, it is moved to.
    pub fn on_backdrop_blur_change(
        mut self,
        f: impl Fn(&u8, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_backdrop_blur_change = Some(Rc::new(f));
        self
    }

    pub fn wrap_group(mut self, f: impl Fn(&'static str, Div, &App) -> Div + 'static) -> Self {
        self.wrap_group = Some(Rc::new(f));
        self
    }
}

/// A backdrop slider standing at `value` within `range`, telling `on_change`
/// where it is moved, or else the kit's slider over the app's `kit_state`;
/// none when neither is given.
fn backdrop_slider(
    id: &'static str,
    value: u8,
    (least, most): (u8, u8),
    on_change: Option<BackdropAmountCallback>,
    kit_state: Option<&Entity<SliderState>>,
    said: SharedString,
) -> Option<AnyElement> {
    if let Some(on_change) = on_change {
        let slider = Slider::new(id, f32::from(value.clamp(least, most)))
            .range(f32::from(least), f32::from(most))
            .accessibility_label(said)
            .on_change(move |value, window, cx| {
                let value = value.round().clamp(f32::from(least), f32::from(most)) as u8;
                on_change(&value, window, cx);
            });
        return Some(slider.into_any_element());
    }
    #[allow(deprecated)]
    let kit = kit_state.map(|state| crate::slider(state).accessibility_label(said));
    kit.map(IntoElement::into_any_element)
}

#[derive(Clone, Copy)]
struct ThemeCardPreview<'a> {
    sketch: &'a Sketch,
    roundness: Roundness,
}

/// How the keyboard reaches a theme card: the focus its picture takes, and
/// its place among the cards, which are one set of choices.
struct ThemeCardFocus {
    focus: FocusHandle,
    ringed: bool,
    place: usize,
    count: usize,
}

/// One theme card as [`render_theme_card`] draws it.
struct ThemeCard<'a> {
    preset_id: &'static str,
    label: SharedString,
    preview: ThemeCardPreview<'a>,
    chosen: bool,
    dashed: bool,
    on_select: Option<NeoThemeSelectCallback>,
    keys: ThemeCardFocus,
}

/// The id a theme card's picture goes by, which takes the focus.
fn theme_card_id(preset_id: &str) -> ElementId {
    ElementId::Name(format!("neo-theme-{preset_id}").into())
}

fn render_theme_card(card_shown: ThemeCard<'_>, window: &Window, cx: &App) -> Div {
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

    div()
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
            if chosen {
                this.border_color(primary)
            } else if dashed {
                this.border_color(strong.opacity(0.25))
                    .hover(move |style| style.border_color(strong.opacity(0.4)))
            } else {
                this.border_color(edge)
                    .hover(move |style| style.border_color(strong.opacity(0.25)))
            }
        })
        // The card wears the ring, round its whole edge: its picture, which
        // has the focus, is cut off by the card's rounded corners.
        .when(keys.ringed, |this| this.focus_ring_style(window, cx))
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
                        cb(preset_id, click_reveal_origin(click), window, cx);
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
                                cb(preset_id, click_reveal_origin(click), window, cx);
                            }
                        })
                        .child(label),
                ),
        )
        .when(chosen, |this| {
            this.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(radius - px(1.))
                    .border_2()
                    .border_color(primary.opacity(0.25)),
            )
        })
}

/// Renders the shared Neo Settings Appearance page.
pub fn render_neo_appearance(
    state: NeoAppearanceState<'_>,
    callbacks: NeoAppearanceCallbacks,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let rem = window.rem_size();
    let rem_px = f32::from(rem).max(1.0);
    let content_width = state.content_width.unwrap_or_else(|| {
        let vp = window.viewport_size().width;
        let sidebar_est = px(16.0 * rem_px);
        if vp > sidebar_est + px(240.0) {
            vp - sidebar_est
        } else {
            vp
        }
    });
    let wide = (f32::from(content_width) / rem_px) >= NEO_SETTINGS_WIDE_REMS;
    let theme_cols = neo_theme_grid_columns(content_width, rem);

    let theme = cx.theme();
    let (strong, quiet) = (theme.foreground, theme.muted_foreground);

    // The built-in cards and the custom one are one stop for `Tab`, entered
    // on the chosen card, or else on the first; the arrow keys move between
    // them, and `Enter` or `Space` chooses one.
    let active_theme = state
        .active_theme_id
        .as_deref()
        .unwrap_or_else(|| active_neo_theme_preset_id(&state.look));
    let custom_preset = neo_look::custom_theme_preset();
    let card_ids: Vec<&'static str> = neo_look::builtin_theme_presets()
        .map(|preset| preset.id)
        .chain([custom_preset.id])
        .collect();
    let card_focus: Vec<(FocusHandle, bool)> = card_ids
        .iter()
        .map(|id| keyboard_focus(&theme_card_id(id), window, cx))
        .collect();
    let card_stop = card_focus
        .iter()
        .position(|(focus, _)| focus.is_focused(window))
        .or_else(|| card_ids.iter().position(|id| *id == active_theme))
        .unwrap_or(0);
    let card_count = card_ids.len();
    let card_keys = |place: usize| ThemeCardFocus {
        focus: card_focus[place].0.clone().tab_stop(place == card_stop),
        ringed: card_focus[place].1,
        place,
        count: card_count,
    };
    let card_handles: Vec<FocusHandle> =
        card_focus.iter().map(|(focus, _)| focus.clone()).collect();

    let wrap = |group: &'static str, content: Div| -> Div {
        match &callbacks.wrap_group {
            Some(wrapper) => wrapper(group, content, cx),
            None => content,
        }
    };

    // 1. Themes (a preview card per built-in preset, the user's cards, the custom card & Import)
    let builtin_sketches = builtin_preset_sketches();
    let mut cards_grid = div()
        .id("neo-theme-cards")
        .role(Role::RadioGroup)
        .aria_label(neo_i18n::text("common.appearance.themes.title"))
        .grid()
        .grid_cols(theme_cols)
        .gap_3()
        .on_key_down(move |event, window, cx| {
            move_focus(&card_handles, Along::Both, event, window, cx);
        });
    for (place, (preset, preset_sketch)) in neo_look::builtin_theme_presets()
        .zip(builtin_sketches)
        .enumerate()
    {
        let shown = ThemeCard {
            preset_id: preset.id,
            label: neo_theme_preset_label(preset),
            preview: ThemeCardPreview {
                sketch: preset_sketch,
                roundness: preset.roundness,
            },
            chosen: active_theme == preset.id,
            dashed: false,
            on_select: callbacks.on_select_theme.clone(),
            keys: card_keys(place),
        };
        cards_grid = cards_grid.child(render_theme_card(shown, window, cx));
    }
    for extra_card in state.extra_theme_cards {
        cards_grid = cards_grid.child(extra_card);
    }
    let custom_chosen = active_theme == NEO_THEME_CUSTOM_ID;
    let custom_preview = if custom_chosen {
        &state.look
    } else {
        state.custom_theme_preview.as_ref().unwrap_or(&state.look)
    };
    let custom_sketch = cached_sketch_for_look(custom_preview);
    let custom_card = ThemeCard {
        preset_id: custom_preset.id,
        label: neo_theme_preset_label(custom_preset),
        preview: ThemeCardPreview {
            sketch: &custom_sketch,
            roundness: custom_preview.roundness(),
        },
        chosen: custom_chosen,
        dashed: true,
        on_select: callbacks.on_select_theme.clone(),
        keys: card_keys(card_count - 1),
    };
    cards_grid = cards_grid.child(render_theme_card(custom_card, window, cx));

    let import_btn = callbacks.on_import_theme.map(|cb| {
        Button::new("neo-import-theme")
            .ghost()
            .small()
            .mr(rems(-0.5))
            .text_color(quiet)
            .icon(Lucide::FileUp)
            .label(neo_i18n::text("common.appearance.themes.import"))
            .on_click(move |_, window, cx| cb(window, cx))
    });

    let themes_section = wrap(
        "themes",
        v_flex()
            .min_w_0()
            .gap_3()
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(HEADING)
                            .line_height(rems(1.5))
                            .font_semibold()
                            .child(neo_i18n::text("common.appearance.themes.title")),
                    )
                    .children(state.themes_header_actions)
                    .children(import_btn),
            )
            .child(cards_grid),
    );

    // 2. Mode (Light / Dark / Black) & Follow System
    let mode_icon = |icon: Lucide| Icon::new(icon).size(rems(1.));
    let on_mode = callbacks.on_select_mode;
    let mode_seg = Segmented::new("neo-look-mode")
        .selected_index(place_of(Mode::ALL, state.look.mode()).unwrap_or(0))
        .child_with(mode_icon(Lucide::Sun), neo_i18n::text("common.appearance.mode.light"))
        .child_with(mode_icon(Lucide::Moon), neo_i18n::text("common.appearance.mode.dark"))
        .child_with(
            mode_icon(Lucide::MoonStar),
            neo_i18n::text("common.appearance.mode.black"),
        )
        .on_click(move |place: &usize, window, cx| {
            if let (Some(&mode), Some(cb)) = (Mode::ALL.get(*place), &on_mode) {
                cb(mode, pointer_reveal_origin(window), window, cx);
            }
        });

    let on_follow = callbacks.on_toggle_follow_system;
    let follow_switch = Switch::new("neo-follow-system")
        .checked(state.follow_system)
        .accessibility_label(neo_i18n::text("common.appearance.follow_system.title"))
        .on_click(move |checked: &bool, window, cx| {
            if let Some(cb) = &on_follow {
                cb(*checked, window, cx);
            }
        });

    let mode_and_follow = wrap(
        "mode",
        fields()
            .child(neo_setting_row(
                neo_i18n::text("common.appearance.mode.title"),
                None,
                mode_seg,
                wide,
                cx,
            ))
            .child(
                h_flex()
                    .w_full()
                    .gap_3()
                    .child(
                        neo_setting_named(
                            neo_i18n::text("common.appearance.follow_system.title"),
                            Some(neo_i18n::text("common.appearance.follow_system.note")),
                            cx,
                        )
                        .flex_1(),
                    )
                    .child(follow_switch),
            ),
    );

    // 3. Accent swatches
    let own_accent = state.look.accent() == Accent::Custom;
    let mut accent_seg = Segmented::new("neo-look-accent").dotted();
    accent_seg = match place_of(Accent::PRESETS, state.look.accent()) {
        Some(place) => accent_seg.selected_index(place),
        None => accent_seg.unselected(),
    };
    for &choice in Accent::PRESETS {
        let label = match choice {
            Accent::Neo => neo_i18n::text("common.appearance.accent.neo"),
            Accent::Mono => neo_i18n::text("common.appearance.accent.mono"),
            Accent::Emerald => neo_i18n::text("common.appearance.accent.emerald"),
            Accent::Sky => neo_i18n::text("common.appearance.accent.sky"),
            Accent::Violet => neo_i18n::text("common.appearance.accent.violet"),
            Accent::Amber => neo_i18n::text("common.appearance.accent.amber"),
            Accent::Rose | Accent::Custom => neo_i18n::text("common.appearance.accent.rose"),
        };
        let mark = colour_dot(neo_look::accent_dot(choice, cx), choice == state.look.accent(), cx);
        accent_seg = accent_seg.child_with(mark, label);
    }
    let on_accent = callbacks.on_select_accent;
    let on_accent_custom = on_accent.clone();
    let custom_accent_el: AnyElement = match state.custom_accent_slot {
        Some(slot) => slot,
        None => {
            let (shown, _) = neo_look::fitted_accent(state.look.custom_accent(), cx);
            let mark = if own_accent {
                colour_dot(shown, true, cx)
            } else {
                any_colour_dot(cx)
            };
            div()
                .id("neo-own-accent-btn")
                .child(
                    Choice::new(
                        "neo-own-accent-choice",
                        neo_i18n::text("common.appearance.accent.custom"),
                    )
                    .dot(mark)
                    .chosen(own_accent)
                    // On the choice, which has the focus, so that `Enter`
                    // and `Space` press it as a click does.
                    .on_click(move |click, window, cx| {
                        if let Some(cb) = &on_accent_custom {
                            cb(Accent::Custom, click_reveal_origin(click), window, cx);
                        }
                    }),
                )
                .into_any_element()
        }
    };
    let accent_seg = accent_seg
        .on_click(move |place: &usize, window, cx| {
            if let (Some(&accent), Some(cb)) = (Accent::PRESETS.get(*place), &on_accent) {
                cb(accent, pointer_reveal_origin(window), window, cx);
            }
        })
        .after(custom_accent_el);

    let accent_section = wrap(
        "accent",
        neo_setting_stacked(
            neo_i18n::text("common.appearance.accent.title"),
            None,
            accent_seg.w_full(),
            cx,
        ),
    );

    // 4. Surface Tone
    let is_black = state.look.mode() == Mode::Black;
    let own_tone = state.look.tone() == Tone::Custom;
    let mut tone_seg = Segmented::new("neo-look-tone").dotted().disabled(is_black);
    tone_seg = match place_of(Tone::PRESETS, state.look.tone()) {
        Some(place) => tone_seg.selected_index(place),
        None => tone_seg.unselected(),
    };
    for &choice in Tone::PRESETS {
        let label = match choice {
            Tone::Auto => neo_i18n::text("common.appearance.tone.auto"),
            Tone::Neutral => neo_i18n::text("common.appearance.tone.neutral"),
            Tone::Warm => neo_i18n::text("common.appearance.tone.warm"),
            Tone::Navy | Tone::Custom => neo_i18n::text("common.appearance.tone.navy"),
        };
        tone_seg = match neo_look::tone_dot(choice) {
            Some(colour) => tone_seg.child_with(colour_dot(colour, false, cx), label),
            None => tone_seg.child(label),
        };
    }
    let on_tone = callbacks.on_select_tone;
    let on_tone_custom = on_tone.clone();
    let custom_tone_el: AnyElement = match state.custom_tone_slot {
        Some(slot) => slot,
        None => {
            let mark = if own_tone {
                colour_dot(neo_look::picked(state.look.custom_tone()), true, cx)
            } else {
                any_colour_dot(cx)
            };
            let choice = Choice::new(
                "neo-own-tone-choice",
                neo_i18n::text("common.appearance.tone.custom"),
            )
            .dot(mark)
            .chosen(own_tone)
            .disabled(is_black);
            if is_black {
                choice.into_any_element()
            } else {
                div()
                    .id("neo-own-tone-btn")
                    .child(choice.on_click(move |click, window, cx| {
                        if let Some(cb) = &on_tone_custom {
                            cb(Tone::Custom, click_reveal_origin(click), window, cx);
                        }
                    }))
                    .into_any_element()
            }
        }
    };
    let tone_seg = tone_seg
        .on_click(move |place: &usize, window, cx| {
            if let (Some(&tone), Some(cb)) = (Tone::PRESETS.get(*place), &on_tone) {
                cb(tone, pointer_reveal_origin(window), window, cx);
            }
        })
        .after(custom_tone_el);

    let tone_section = wrap(
        "tone",
        neo_setting_stacked(
            neo_i18n::text("common.appearance.tone.title"),
            is_black.then(|| neo_i18n::text("common.appearance.tone.black")),
            tone_seg.w_full(),
            cx,
        ),
    );

    // 5. Window Backdrop (OS-gated Win11 materials + optional Picture + Tone blend note)
    let available_backdrops = neo_available_backdrop_kinds(
        state.mica_supported,
        state.win11_22h2_supported,
        state.supports_picture_backdrop,
    );
    let selected_backdrop = place_of(&available_backdrops, state.backdrop_kind).unwrap_or(0);
    let mut backdrop_seg = Segmented::new("neo-look-backdrop").selected_index(selected_backdrop);
    for &kind in &available_backdrops {
        backdrop_seg = backdrop_seg.child(backdrop_kind_label(kind));
    }
    let on_backdrop = callbacks.on_select_backdrop_kind;
    let backdrop_seg = backdrop_seg.on_click(move |place: &usize, window, cx| {
        if let (Some(&kind), Some(cb)) = (available_backdrops.get(*place), &on_backdrop) {
            cb(kind, window, cx);
        }
    });

    let backdrop_note = match state.backdrop_kind {
        BackdropKind::Image => {
            if state.backdrop_image_broken {
                Some(neo_i18n::text("common.appearance.backdrop.broken"))
            } else {
                Some(neo_i18n::text("common.appearance.backdrop.image_note"))
            }
        }
        BackdropKind::Mica if state.mica_supported => {
            Some(neo_i18n::text("common.appearance.backdrop.mica_note"))
        }
        BackdropKind::MicaAlt if state.mica_supported && state.win11_22h2_supported => {
            Some(neo_i18n::text("common.appearance.backdrop.mica_alt_note"))
        }
        BackdropKind::Acrylic if state.mica_supported && state.win11_22h2_supported => {
            Some(neo_i18n::text("common.appearance.backdrop.acrylic_note"))
        }
        // Only an older Windows lacks them; macOS and Linux never offer them.
        _ if !state.mica_supported && cfg!(target_os = "windows") => {
            Some(neo_i18n::text("common.appearance.backdrop.mica_unsupported"))
        }
        _ => None,
    };

    let show_tone_blend_caption =
        backdrop_tone_conflict_hint(state.backdrop_kind, state.look.tone()) && !is_black;
    let tone_blend_caption = show_tone_blend_caption.then(|| {
        h_flex()
            .items_start()
            .gap_1p5()
            .mt_2()
            .text_size(CAPTION)
            .line_height(relative(1.5))
            .text_color(quiet)
            .child(
                Icon::new(Lucide::Info)
                    .size(rems(0.875))
                    .mt(rems(0.1875))
                    .flex_shrink_0(),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(neo_i18n::text("common.appearance.backdrop.tone_blend_note")),
            )
    });

    // The new sliders, of the strength and blur the state gives, or the
    // kit's over the app's own slider states (deprecated).
    #[allow(deprecated)]
    let strength_slider = backdrop_slider(
        "neo-backdrop-strength",
        state.backdrop_strength,
        (BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX),
        callbacks.on_backdrop_strength_change,
        state.backdrop_strength_slider,
        neo_i18n::text("common.appearance.backdrop.strength"),
    );
    #[allow(deprecated)]
    let blur_slider = backdrop_slider(
        "neo-backdrop-blur",
        state.backdrop_blur,
        (BACKDROP_BLUR_MIN, BACKDROP_BLUR_MAX),
        callbacks.on_backdrop_blur_change,
        state.backdrop_blur_slider,
        neo_i18n::text("common.appearance.backdrop.blur"),
    );

    let show_sliders = ((state.backdrop_kind == BackdropKind::Image
        && !state.backdrop_image_broken
        && state.backdrop_has_image)
        || (state.backdrop_kind.is_windows_material()
            && backdrop_kind_supported(
                state.backdrop_kind,
                state.mica_supported,
                state.win11_22h2_supported,
            )))
        && strength_slider.is_some();

    let sliders_section = strength_slider.map(|strength_slider| {
        let strength_pct = state
            .backdrop_strength
            .clamp(BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX);
        let strength_readout: SharedString = format!("{strength_pct}%").into();
        let strength_col = v_flex()
            .w_full()
            .min_w_0()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .text_size(BODY)
                    .font_medium()
                    .child(neo_i18n::text("common.appearance.backdrop.strength"))
                    .child(div().text_color(strong).child(strength_readout)),
            )
            .child(strength_slider);

        let blur_col = (state.backdrop_kind == BackdropKind::Image)
            .then_some(blur_slider)
            .flatten()
            .map(|blur_slider| {
                let blur_px = state
                    .backdrop_blur
                    .clamp(BACKDROP_BLUR_MIN, BACKDROP_BLUR_MAX);
                let blur_readout: SharedString = if blur_px == 0 {
                    neo_i18n::text("common.appearance.backdrop.no_blur")
                } else {
                    format!("{blur_px} px").into()
                };
                v_flex()
                    .w_full()
                    .min_w_0()
                    .gap_2()
                    .child(
                        h_flex()
                            .justify_between()
                            .gap_2()
                            .text_size(BODY)
                            .font_medium()
                            .child(neo_i18n::text("common.appearance.backdrop.blur"))
                            .child(div().text_color(strong).child(blur_readout)),
                    )
                    .child(blur_slider)
            });

        let grid = if wide {
            let cols = if blur_col.is_some() { 2 } else { 1 };
            div()
                .w_full()
                .grid()
                .grid_cols(cols)
                .items_start()
                .gap_8()
                .pt_4()
                .pb_3()
                .child(strength_col)
                .children(blur_col)
        } else {
            v_flex()
                .w_full()
                .gap_4()
                .pt_4()
                .pb_3()
                .child(strength_col)
                .children(blur_col)
        };

        CollapsibleSection::new("neo-backdrop-sliders", show_sliders)
            .w_full()
            .child(grid)
    });

    let picture_slot_section = state.backdrop_picture_slot.map(|slot| {
        CollapsibleSection::new(
            "neo-backdrop-picture-slot",
            state.backdrop_kind == BackdropKind::Image,
        )
        .w_full()
        .child(slot)
    });

    let backdrop_section = wrap(
        "backdrop",
        v_flex()
            .w_full()
            .child(neo_setting_row(
                neo_i18n::text("common.appearance.backdrop.title"),
                backdrop_note,
                backdrop_seg,
                wide,
                cx,
            ))
            .children(tone_blend_caption)
            .children(picture_slot_section)
            .children(sliders_section),
    );

    // 6. Scale, Language, Motion
    let on_scale = callbacks.on_select_scale;
    let scale_seg = Segmented::new("neo-look-scale")
        .selected_index(place_of(Scale::ALL, state.look.scale()).unwrap_or(0))
        .child(neo_i18n::text("common.appearance.scale.compact"))
        .child(neo_i18n::text("common.appearance.scale.small"))
        .child(neo_i18n::text("common.appearance.scale.standard"))
        .child(neo_i18n::text("common.appearance.scale.large"))
        .on_click(move |place: &usize, window, cx| {
            if let (Some(&scale), Some(cb)) = (Scale::ALL.get(*place), &on_scale) {
                cb(scale, window, cx);
            }
        });

    let is_en = normalize_locale(state.locale.as_ref()) == LOCALE_EN;
    let on_locale = callbacks.on_select_locale;
    let language_seg = Segmented::new("neo-look-language")
        .selected_index(usize::from(is_en))
        .child(neo_i18n::text("common.appearance.language.zh_cn"))
        .child(neo_i18n::text("common.appearance.language.en"))
        .on_click(move |place: &usize, window, cx| {
            if let Some(cb) = &on_locale {
                let target = if *place == 1 { LOCALE_EN } else { LOCALE_ZH_CN };
                cb(target, window, cx);
            }
        });

    let on_motion = callbacks.on_select_motion;
    let motion_seg = Segmented::new("neo-look-motion")
        .selected_index(place_of(Motion::ALL, state.look.motion()).unwrap_or(0))
        .child(neo_i18n::text("common.appearance.motion.full"))
        .child(neo_i18n::text("common.appearance.motion.reduced"))
        .child(neo_i18n::text("common.appearance.motion.off"))
        .on_click(move |place: &usize, window, cx| {
            if let (Some(&motion_choice), Some(cb)) = (Motion::ALL.get(*place), &on_motion) {
                cb(motion_choice, window, cx);
            }
        });
    let motion_note = (state.look.motion() == Motion::Full && cx.reduce_motion())
        .then(|| neo_i18n::text("common.appearance.motion.system_reduces"));

    let scale_section = wrap(
        "scale",
        neo_setting_row(
            neo_i18n::text("common.appearance.scale.title"),
            None,
            scale_seg,
            wide,
            cx,
        ),
    );
    let language_section = wrap(
        "language",
        neo_setting_row(
            neo_i18n::text("common.appearance.language.title"),
            None,
            language_seg,
            wide,
            cx,
        ),
    );
    let motion_section = wrap(
        "motion",
        neo_setting_row(
            neo_i18n::text("common.appearance.motion.title"),
            motion_note,
            motion_seg,
            wide,
            cx,
        ),
    );

    let mut body = fields()
        .child(mode_and_follow)
        .child(separator(cx))
        .child(accent_section)
        .child(separator(cx))
        .child(tone_section)
        .child(separator(cx))
        .child(backdrop_section)
        .child(separator(cx))
        .child(scale_section)
        .child(separator(cx))
        .child(language_section)
        .child(separator(cx))
        .child(motion_section);

    for extra in state.extra_slots {
        body = body.child(separator(cx)).child(extra);
    }

    v_flex()
        .min_w_0()
        .w_full()
        .gap_6()
        .child(themes_section)
        .child(separator(cx))
        .child(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn neo_theme_presets_expose_all_eight_cards_with_valid_i18n_and_matching() {
        let locale = crate::test_locale("en");

        let presets = neo_theme_presets();
        assert_eq!(
            presets.iter().map(|p| p.id).collect::<Vec<_>>(),
            vec!["neo-dawn", "neo-night", "graphite", "parchment", "night-flight", "custom"]
        );
        assert!(!presets[0].is_custom);
        assert!(presets[presets.len() - 1].is_custom);

        for code in ["zh-CN", "en"] {
            locale.set(code);
            for preset in &presets {
                let label = neo_theme_preset_label(preset);
                assert!(!label.is_empty() && label.as_ref() != preset.i18n_key);
                assert!(!label.contains('\u{00B7}'));
            }
        }

        // Applying any built-in preset preserves non-theme look fields and resolves active id.
        let base = Look::default()
            .with_scale(Scale::Large)
            .with_motion(Motion::Reduced);
        for preset in presets.iter().filter(|p| !p.is_custom) {
            let applied = preset.apply_to(base.clone());
            assert_eq!(applied.scale(), Scale::Large);
            assert_eq!(applied.motion(), Motion::Reduced);
            assert_eq!(active_neo_theme_preset_id(&applied), preset.id);
        }

        // Unmatched combination falls back cleanly to "custom".
        let custom = Look::default().with_mode(Mode::Black).with_accent(Accent::Rose);
        assert_eq!(active_neo_theme_preset_id(&custom), NEO_THEME_CUSTOM_ID);
    }

    #[::core::prelude::v1::test]
    fn available_backdrop_kinds_respect_os_and_picture_capabilities() {
        assert_eq!(
            neo_available_backdrop_kinds(false, false, false),
            vec![BackdropKind::None]
        );
        assert_eq!(
            neo_available_backdrop_kinds(false, false, true),
            vec![BackdropKind::None, BackdropKind::Image]
        );
        assert_eq!(
            neo_available_backdrop_kinds(true, false, false),
            vec![BackdropKind::None, BackdropKind::Mica]
        );
        assert_eq!(
            neo_available_backdrop_kinds(true, true, false),
            vec![
                BackdropKind::None,
                BackdropKind::Mica,
                BackdropKind::MicaAlt,
                BackdropKind::Acrylic,
            ]
        );
        assert_eq!(
            neo_available_backdrop_kinds(true, true, true),
            vec![
                BackdropKind::None,
                BackdropKind::Mica,
                BackdropKind::MicaAlt,
                BackdropKind::Acrylic,
                BackdropKind::Image,
            ]
        );
    }

    #[::core::prelude::v1::test]
    fn theme_grid_columns_scale_responsively() {
        let rem = px(16.);
        assert_eq!(neo_theme_grid_columns(px(64. * 16.), rem), 5);
        assert_eq!(neo_theme_grid_columns(px(32. * 16.), rem), 3);
        assert_eq!(neo_theme_grid_columns(px(10. * 16.), rem), 1);
    }

    #[::core::prelude::v1::test]
    fn cached_builtin_and_custom_sketches_match_direct_oklab_computation() {
        let cached = builtin_preset_sketches();
        for (idx, preset) in neo_look::builtin_theme_presets().enumerate() {
            let direct = sketch(&preset.preview_look());
            assert_eq!(cached[idx], direct, "cached sketch mismatch for {}", preset.id);
            assert_eq!(cached_sketch_for_look(&preset.preview_look()), direct);
        }

        let custom = Look::default()
            .with_mode(Mode::Black)
            .with_accent(Accent::Rose)
            .with_tone(Tone::Warm);
        let direct_custom = sketch(&custom);
        assert_eq!(cached_sketch_for_look(&custom), direct_custom);
        assert_eq!(cached_sketch_for_look(&custom), direct_custom);
    }
}

// Kept apart from `tests`: its glob import brings in GPUI's `test` attribute,
// so the `#[test]` that `#[gpui_kit::test]` expands to would expand again.
#[cfg(test)]
mod reveal {
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, Modifiers, Render, Styled, TestAppContext,
        VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size,
    };

    use super::pointer_reveal_origin;

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full()
        }
    }

    #[gpui_kit::test]
    async fn a_change_from_the_keyboard_is_revealed_from_no_pointer_spot(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(400.), px(300.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Page),
                )
            })
            .await
            .expect("open test window");
        let mut visual = VisualTestContext::from_window(window, cx);
        let spot = point(px(120.), px(80.));
        visual.simulate_mouse_move(spot, None, Modifiers::default());
        visual.update(|window, _| assert_eq!(pointer_reveal_origin(window), Some(spot)));
        visual.simulate_keystrokes("tab");
        visual.update(|window, _| assert_eq!(pointer_reveal_origin(window), None));
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod keys {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Role,
        Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{
        NeoAppearanceCallbacks, NeoAppearanceState, active_neo_theme_preset_id,
        render_neo_appearance,
    };

    /// The Appearance page, and what its choices were asked to do.
    struct Page {
        chose: Rc<RefCell<Vec<String>>>,
    }

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let (theme, accent, tone) =
                (self.chose.clone(), self.chose.clone(), self.chose.clone());
            let callbacks = NeoAppearanceCallbacks::new()
                .on_select_theme(move |id, origin, _, _| {
                    theme.borrow_mut().push(format!("theme {id} {origin:?}"))
                })
                .on_select_accent(move |accent_chosen, origin, _, _| {
                    accent
                        .borrow_mut()
                        .push(format!("accent {accent_chosen:?} {origin:?}"))
                })
                .on_select_tone(move |tone_chosen, origin, _, _| {
                    tone.borrow_mut()
                        .push(format!("tone {tone_chosen:?} {origin:?}"))
                });
            let state = NeoAppearanceState::new(Look::default().with_motion(Motion::Off))
                .content_width(px(900.));
            div()
                .w_full()
                .child(render_neo_appearance(state, callbacks, window, cx))
        }
    }

    async fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Rc<RefCell<Vec<String>>>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let chose = Rc::new(RefCell::new(Vec::new()));
        let log = chose.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(960.), px(2400.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| Page { chose: log }),
                )
            })
            .await
            .expect("open test window");
        (window, chose)
    }

    fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .expect("window is open");
        cx.run_until_parked();
    }

    fn focused(id: &str, window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
        let id = gpui_kit::ElementId::Name(id.to_owned().into());
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.find(id).focused() == Some(true)
        })
        .expect("window is open")
    }

    /// Presses Tab until `id` has the focus, as someone at the keyboard does.
    fn tab_to(id: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..60 {
            if focused(id, window, cx) {
                return;
            }
            press("tab", window, cx);
        }
        panic!("Tab never reached {id}");
    }

    #[gpui_kit::test]
    async fn the_theme_cards_are_one_stop_the_arrows_move_through(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let (window, chose) = open(cx).await;
        let ids: Vec<&'static str> = neo_look::builtin_theme_presets()
            .map(|preset| preset.id)
            .collect();
        let chosen = active_neo_theme_preset_id(&Look::default());
        let at = ids
            .iter()
            .position(|id| *id == chosen)
            .expect("the default look's theme is built in");
        press("tab", window, cx);
        assert!(
            focused(&format!("neo-theme-{chosen}"), window, cx),
            "Tab starts on the chosen theme"
        );
        cx.update_window(window, |_, window, _| {
            let card = window.find(gpui_kit::ElementId::Name(
                format!("neo-theme-{chosen}").into(),
            ));
            assert_eq!(card.role(), Some(Role::RadioButton));
            assert_eq!(card.selected(), Some(true));
            assert!(card.label().is_some_and(|label| !label.is_empty()));
        })
        .expect("window is open");
        let next = ids[(at + 1) % ids.len()];
        press("right", window, cx);
        assert!(focused(&format!("neo-theme-{next}"), window, cx));
        assert!(chose.borrow().is_empty(), "moving chooses nothing");
        press("enter", window, cx);
        assert_eq!(*chose.borrow(), [format!("theme {next} None")]);
        // The custom card is the last of them.
        press("end", window, cx);
        assert!(focused("neo-theme-custom", window, cx));
        // Tab leaves the set at once.
        press("tab", window, cx);
        assert!(
            !ids.iter()
                .any(|id| focused(&format!("neo-theme-{id}"), window, cx))
        );
    }

    #[gpui_kit::test]
    async fn the_own_accent_and_tone_are_pressed_from_the_keyboard(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let (window, chose) = open(cx).await;
        tab_to("neo-own-accent-choice", window, cx);
        press("space", window, cx);
        tab_to("neo-own-tone-choice", window, cx);
        press("enter", window, cx);
        assert_eq!(*chose.borrow(), ["accent Custom None", "tone Custom None"]);
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod backdrop {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::component::slider::SliderState;
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render,
        Role, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{BackdropKind, Look, Motion};

    use super::{NeoAppearanceCallbacks, NeoAppearanceState, render_neo_appearance};

    /// The Appearance page with a picture behind it, its sliders given as
    /// callbacks or, deprecated, as the kit's slider states.
    struct Page {
        moved: Rc<RefCell<Vec<String>>>,
        kit: Option<(Entity<SliderState>, Entity<SliderState>)>,
    }

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let look = Look::default().with_motion(Motion::Off);
            let mut state = NeoAppearanceState::new(look)
                .supports_picture_backdrop(true)
                .backdrop(BackdropKind::Image, 60)
                .backdrop_image_state(true, false, 8)
                .content_width(px(900.));
            let mut callbacks = NeoAppearanceCallbacks::new();
            match &self.kit {
                #[allow(deprecated)]
                Some((strength, blur)) => {
                    state = state
                        .backdrop_strength_slider(strength)
                        .backdrop_blur_slider(blur);
                }
                None => {
                    let (strength, blur) = (self.moved.clone(), self.moved.clone());
                    callbacks = callbacks
                        .on_backdrop_strength_change(move |value, _, _| {
                            strength.borrow_mut().push(format!("strength {value}"))
                        })
                        .on_backdrop_blur_change(move |value, _, _| {
                            blur.borrow_mut().push(format!("blur {value}"))
                        });
                }
            }
            div()
                .w_full()
                .child(render_neo_appearance(state, callbacks, window, cx))
        }
    }

    async fn open(
        kit: bool,
        cx: &mut TestAppContext,
    ) -> (AnyWindowHandle, Rc<RefCell<Vec<String>>>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let moved = Rc::new(RefCell::new(Vec::new()));
        let log = moved.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(960.), px(2400.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| {
                        let kit = kit.then(|| {
                            (
                                cx.new(|_| SliderState::new().min(10.).max(80.).default_value(30.)),
                                cx.new(|_| SliderState::new().min(0.).max(32.).default_value(4.)),
                            )
                        });
                        cx.new(|_| Page { moved: log, kit })
                    },
                )
            })
            .await
            .expect("open test window");
        for _ in 0..3 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
        (window, moved)
    }

    /// Where the slider named `said` stands.
    fn standing(said: &str, window: AnyWindowHandle, cx: &mut TestAppContext) -> Option<f64> {
        cx.update_window(window, |_, window, _| {
            let slider = window.find_by_label(said);
            assert_eq!(slider.role(), Some(Role::Slider), "{said}");
            slider.numeric_value()
        })
        .expect("window is open")
    }

    /// Presses Tab until the slider named `said` has the focus, then `key`.
    fn press_on(said: &str, key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..80 {
            let reached = cx
                .update_window(window, |_, window, cx| {
                    window.render_frame(cx);
                    window.find_by_label(said).focused() == Some(true)
                })
                .expect("window is open");
            if reached {
                cx.update_window(window, |_, window, cx| window.press(key, cx))
                    .expect("window is open");
                cx.run_until_parked();
                return;
            }
            cx.update_window(window, |_, window, cx| window.press("tab", cx))
                .expect("window is open");
            cx.run_until_parked();
        }
        panic!("Tab never reached {said}");
    }

    #[gpui_kit::test]
    async fn the_backdrop_sliders_stand_at_the_state_and_tell_their_moves(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("zh-CN");
        let strength = neo_i18n::text("common.appearance.backdrop.strength");
        let blur = neo_i18n::text("common.appearance.backdrop.blur");
        let (window, moved) = open(false, cx).await;
        assert_eq!(standing(&strength, window, cx), Some(60.));
        assert_eq!(standing(&blur, window, cx), Some(8.));
        press_on(&strength, "right", window, cx);
        press_on(&blur, "left", window, cx);
        assert_eq!(*moved.borrow(), ["strength 61", "blur 7"]);
    }

    /// The deprecated setters still draw the kit's slider over the app's own
    /// states.
    #[gpui_kit::test]
    async fn the_deprecated_slider_states_still_draw(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("zh-CN");
        let strength = neo_i18n::text("common.appearance.backdrop.strength");
        let blur = neo_i18n::text("common.appearance.backdrop.blur");
        let (window, moved) = open(true, cx).await;
        assert_eq!(standing(&strength, window, cx), Some(30.));
        assert_eq!(standing(&blur, window, cx), Some(4.));
        assert!(moved.borrow().is_empty());
    }
}
