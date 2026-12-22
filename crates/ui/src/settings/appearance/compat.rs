// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The Appearance page's 0.1 names, kept for one release:
//! `neo_ui::neo_settings` re-exports them. Each builds what took its place.

#![allow(deprecated)]

use std::rc::Rc;

use gpui_kit::component::slider::SliderState;
use gpui_kit::*;
use neo_i18n::{LOCALE_EN, LOCALE_ZH_CN, current_locale};
use neo_look::{
    Accent, BACKDROP_BLUR_MAX, BACKDROP_BLUR_MIN, BACKDROP_STRENGTH_MAX, BACKDROP_STRENGTH_MIN,
    BackdropKind, Look, Mode, Motion, Scale, ThemePreset, Tone,
};

use super::{Appearance, BackdropAmount, Chose, Pick, ThemeSketch, WIDE_REMS};
use crate::RevealOrigin;

/// Minimum measured content width (in rems) where setting labels and controls
/// share a horizontal row.
#[deprecated(since = "0.2.0", note = "use `neo_ui::settings::WIDE_REMS`")]
pub const NEO_SETTINGS_WIDE_REMS: f32 = WIDE_REMS;

/// Canonical id of the "Custom" theme card.
#[deprecated(since = "0.2.0", note = "use `neo_look::THEME_PRESET_CUSTOM`")]
pub const NEO_THEME_CUSTOM_ID: &str = neo_look::THEME_PRESET_CUSTOM;

/// One theme card of the installed catalog.
#[deprecated(since = "0.2.0", note = "use `neo_look::ThemePreset`")]
pub type NeoThemePreset = ThemePreset;

/// Localized display label for a theme preset.
#[deprecated(since = "0.2.0", note = "use `neo_ui::settings::theme_label`")]
pub fn neo_theme_preset_label(preset: &ThemePreset) -> SharedString {
    super::theme_label(preset)
}

/// Every theme card of the installed catalog in display order, ending with `"custom"`.
#[deprecated(since = "0.2.0", note = "use `neo_look::theme_presets().to_vec()`")]
pub fn neo_theme_presets() -> Vec<ThemePreset> {
    neo_look::theme_presets().to_vec()
}

/// Zero-allocation slice view of the installed theme catalog.
#[deprecated(since = "0.2.0", note = "use `neo_look::theme_presets`")]
pub fn neo_theme_presets_slice() -> &'static [ThemePreset] {
    neo_look::theme_presets()
}

/// Finds a canonical theme preset by `id`.
#[deprecated(
    since = "0.2.0",
    note = "use `neo_look::find_theme_preset(id).copied()`"
)]
pub fn find_neo_theme_preset(id: &str) -> Option<ThemePreset> {
    neo_look::find_theme_preset(id).copied()
}

/// Resolves which preset id of the installed catalog matches `look`.
#[deprecated(since = "0.2.0", note = "use `neo_look::active_theme_preset_id`")]
pub fn active_neo_theme_preset_id(look: &Look) -> &'static str {
    neo_look::active_theme_preset_id(look)
}

/// Responsive theme card grid column count for a measured content width.
#[deprecated(
    since = "0.2.0",
    note = "give the cards to `Appearance::extra_theme_cards`, or to `Appearance::extra_theme_group(title, cards)` for a group of their own: either lays them out in the built-in cards' columns"
)]
pub fn neo_theme_grid_columns(content_width: Pixels, rem: Pixels) -> u16 {
    super::theme_grid_columns(content_width, rem)
}

/// Returns the ordered backdrop kinds available for the host OS and product.
#[deprecated(since = "0.2.0", note = "use `neo_ui::settings::backdrop_kinds`")]
pub fn neo_available_backdrop_kinds(
    mica_supported: bool,
    win11_22h2_supported: bool,
    supports_picture_backdrop: bool,
) -> Vec<BackdropKind> {
    super::backdrop_kinds(
        mica_supported,
        win11_22h2_supported,
        supports_picture_backdrop,
    )
}

/// The point a click opens the theme reveal from; `None` for a key.
#[deprecated(since = "0.2.0", note = "use `RevealOrigin::from_click(click)`")]
pub fn click_reveal_origin(click: &ClickEvent) -> Option<Point<Pixels>> {
    RevealOrigin::from_click(click).point()
}

/// The point the pointer opens the theme reveal from; `None` after a key.
#[deprecated(since = "0.2.0", note = "use `RevealOrigin::from_pointer(window)`")]
pub fn pointer_reveal_origin(window: &Window) -> Option<Point<Pixels>> {
    RevealOrigin::from_pointer(window).point()
}

/// Draws the miniature window preview of `look`.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::ThemeSketch::new(&look)`"
)]
pub fn render_theme_sketch_preview(look: &Look) -> Div {
    let sketch = ThemeSketch::new(look);
    super::cards::render_theme_sketch_preview_from_sketch(&sketch.sketch, sketch.roundness)
}

/// Current Appearance state and optional extension slots rendered by
/// [`render_neo_appearance`].
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::Appearance::new(look)`, with a setter for each field"
)]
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

#[allow(deprecated)]
impl<'a> NeoAppearanceState<'a> {
    pub fn new(look: Look) -> Self {
        let backdrop_kind = look.backdrop_kind();
        let backdrop_strength = look
            .backdrop_strength()
            .clamp(BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX);
        let backdrop_blur = look
            .backdrop_blur()
            .clamp(BACKDROP_BLUR_MIN, BACKDROP_BLUR_MAX);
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
#[deprecated(
    since = "0.2.0",
    note = "`Appearance::on_select_theme` takes `impl Fn(&Picked<SharedString>, &mut Window, &mut App)`"
)]
pub type NeoThemeSelectCallback = Rc<dyn Fn(&str, Option<Point<Pixels>>, &mut Window, &mut App)>;
/// Callback for an action button inside Appearance (e.g. Import Theme).
#[deprecated(
    since = "0.2.0",
    note = "`Appearance`'s setters take `impl Fn(&mut Window, &mut App)`"
)]
pub type NeoAppearanceActionCallback = Rc<dyn Fn(&mut Window, &mut App)>;
/// Callback for selecting [`Mode`] with optional circular-reveal click origin.
#[deprecated(
    since = "0.2.0",
    note = "`Appearance::on_select_mode` takes `impl Fn(&Picked<Mode>, &mut Window, &mut App)`"
)]
pub type NeoModeSelectCallback = Rc<dyn Fn(Mode, Option<Point<Pixels>>, &mut Window, &mut App)>;
/// Callback for toggling Follow System Theme.
#[deprecated(
    since = "0.2.0",
    note = "`Appearance::on_toggle_follow_system` takes `impl Fn(&bool, &mut Window, &mut App)`"
)]
pub type NeoToggleCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;
/// Callback for selecting [`Accent`] with optional circular-reveal click origin.
#[deprecated(
    since = "0.2.0",
    note = "`Appearance::on_select_accent` takes `impl Fn(&Picked<Accent>, &mut Window, &mut App)`"
)]
pub type NeoAccentSelectCallback = Rc<dyn Fn(Accent, Option<Point<Pixels>>, &mut Window, &mut App)>;
/// Callback for selecting [`Tone`] with optional circular-reveal click origin.
#[deprecated(
    since = "0.2.0",
    note = "`Appearance::on_select_tone` takes `impl Fn(&Picked<Tone>, &mut Window, &mut App)`"
)]
pub type NeoToneSelectCallback = Rc<dyn Fn(Tone, Option<Point<Pixels>>, &mut Window, &mut App)>;
/// Callback for selecting [`BackdropKind`].
#[deprecated(
    since = "0.2.0",
    note = "`Appearance::on_select_backdrop_kind` takes `impl Fn(&BackdropKind, &mut Window, &mut App)`"
)]
pub type NeoBackdropKindCallback = Rc<dyn Fn(BackdropKind, &mut Window, &mut App)>;
/// Callback for selecting [`Scale`].
#[deprecated(
    since = "0.2.0",
    note = "`Appearance::on_select_scale` takes `impl Fn(&Scale, &mut Window, &mut App)`"
)]
pub type NeoScaleSelectCallback = Rc<dyn Fn(Scale, &mut Window, &mut App)>;
/// Callback for selecting a canonical locale tag (`"zh-CN"` / `"en"`).
#[deprecated(
    since = "0.2.0",
    note = "`Appearance::on_select_locale` takes `impl Fn(&SharedString, &mut Window, &mut App)`"
)]
pub type NeoLocaleSelectCallback = Rc<dyn Fn(&'static str, &mut Window, &mut App)>;
/// Callback for selecting [`Motion`].
#[deprecated(
    since = "0.2.0",
    note = "`Appearance::on_select_motion` takes `impl Fn(&Motion, &mut Window, &mut App)`"
)]
pub type NeoMotionSelectCallback = Rc<dyn Fn(Motion, &mut Window, &mut App)>;

/// Optional wrapper for named Appearance groups (`"themes"`, `"mode"`,
/// `"accent"`, `"tone"`, `"backdrop"`, `"scale"`, `"language"`, `"motion"`).
#[deprecated(
    since = "0.2.0",
    note = "`Appearance::wrap_section` takes `impl Fn(&'static str, Div, &App) -> Div`"
)]
pub type NeoAppearanceGroupWrapper = Rc<dyn Fn(&'static str, Div, &App) -> Div>;

/// Ergonomic callback bundle for [`render_neo_appearance`].
#[deprecated(
    since = "0.2.0",
    note = "set the callbacks on the element: `Appearance::on_select_theme(&Picked<SharedString>)`, `on_select_mode(&Picked<Mode>)`…"
)]
#[allow(deprecated)]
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
    pub on_backdrop_strength_change: Option<BackdropAmount>,
    pub on_backdrop_blur_change: Option<BackdropAmount>,
    pub wrap_group: Option<NeoAppearanceGroupWrapper>,
}

#[allow(deprecated)]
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
    /// to `NeoAppearanceState::backdrop`, and is called with the strength,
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
    /// `NeoAppearanceState::backdrop_image_state`, and is called with the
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

impl Appearance {
    /// The page the 0.1 state and callbacks describe.
    pub(super) fn from_parts(
        state: NeoAppearanceState<'_>,
        callbacks: NeoAppearanceCallbacks,
    ) -> Self {
        let NeoAppearanceCallbacks {
            on_select_theme,
            on_import_theme,
            on_select_mode,
            on_toggle_follow_system,
            on_select_accent,
            on_select_tone,
            on_select_backdrop_kind,
            on_select_scale,
            on_select_locale,
            on_select_motion,
            on_backdrop_strength_change,
            on_backdrop_blur_change,
            wrap_group,
        } = callbacks;
        Self {
            follow_system: state.follow_system,
            locale: state.locale,
            active_theme_id: state.active_theme_id,
            custom_theme_preview: state.custom_theme_preview,
            extra_theme_cards: state.extra_theme_cards,
            themes_header_actions: state.themes_header_actions,
            custom_accent_slot: state.custom_accent_slot,
            custom_tone_slot: state.custom_tone_slot,
            backdrop_kind: state.backdrop_kind,
            backdrop_strength: state.backdrop_strength,
            backdrop_blur: state.backdrop_blur,
            backdrop_has_image: state.backdrop_has_image,
            backdrop_image_broken: state.backdrop_image_broken,
            mica_supported: state.mica_supported,
            win11_22h2_supported: state.win11_22h2_supported,
            supports_picture_backdrop: state.supports_picture_backdrop,
            kit_strength_slider: state.backdrop_strength_slider.cloned(),
            kit_blur_slider: state.backdrop_blur_slider.cloned(),
            backdrop_picture_slot: state.backdrop_picture_slot,
            content_width: state.content_width,
            extra_slots: state.extra_slots,
            on_select_theme: on_select_theme.map(|cb| -> Pick<SharedString> {
                Rc::new(move |picked, window, cx| {
                    cb(&picked.value, picked.origin.point(), window, cx)
                })
            }),
            on_import_theme,
            on_select_mode: on_select_mode.map(|cb| -> Pick<Mode> {
                Rc::new(move |picked, window, cx| {
                    cb(picked.value, picked.origin.point(), window, cx)
                })
            }),
            on_toggle_follow_system: on_toggle_follow_system.map(|cb| -> Chose<bool> {
                Rc::new(move |follow, window, cx| cb(*follow, window, cx))
            }),
            on_select_accent: on_select_accent.map(|cb| -> Pick<Accent> {
                Rc::new(move |picked, window, cx| {
                    cb(picked.value, picked.origin.point(), window, cx)
                })
            }),
            on_select_tone: on_select_tone.map(|cb| -> Pick<Tone> {
                Rc::new(move |picked, window, cx| {
                    cb(picked.value, picked.origin.point(), window, cx)
                })
            }),
            on_select_backdrop_kind: on_select_backdrop_kind.map(|cb| -> Chose<BackdropKind> {
                Rc::new(move |kind, window, cx| cb(*kind, window, cx))
            }),
            on_select_scale: on_select_scale.map(|cb| -> Chose<Scale> {
                Rc::new(move |scale, window, cx| cb(*scale, window, cx))
            }),
            on_select_locale: on_select_locale.map(|cb| -> Chose<SharedString> {
                Rc::new(move |locale, window, cx| {
                    let tag = if locale.as_ref() == LOCALE_EN {
                        LOCALE_EN
                    } else {
                        LOCALE_ZH_CN
                    };
                    cb(tag, window, cx)
                })
            }),
            on_select_motion: on_select_motion.map(|cb| -> Chose<Motion> {
                Rc::new(move |motion, window, cx| cb(*motion, window, cx))
            }),
            on_backdrop_strength_change,
            on_backdrop_blur_change,
            wrap_section: wrap_group,
            ..Self::new(state.look)
        }
    }
}

/// Renders the shared Neo Settings Appearance page.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::Appearance::new(look)`: `.follow_system(..).on_select_theme(..)`"
)]
pub fn render_neo_appearance(
    state: NeoAppearanceState<'_>,
    callbacks: NeoAppearanceCallbacks,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    Appearance::from_parts(state, callbacks).into_page(window, cx)
}
