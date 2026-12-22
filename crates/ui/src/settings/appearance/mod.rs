// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The Appearance page ([`Appearance`]), the same in every app built on
//! neo-ui:
//! 1. **主题**: A preview card per theme of the installed catalog
//!    (`neo_look::theme_presets`), drawn via `neo_look::Sketch`
//! 2. **明暗**: 3-way segmented control (`浅色` / `深色` / `纯黑`)
//! 3. **跟随系统**: Switch + NCL subtitle
//! 4. **强调色**: NCL pill swatches + optional custom colour slot
//! 5. **底色**: NCL tone pills + optional custom tone slot
//! 6. **窗口背景**: OS-gated segmented control (`纯色`, `云母`, `高彩云母`,
//!    `亚克力`, optional `图片`) + Strength/Blur sliders + `tone_blend_note`
//!    caption when `backdrop_tone_conflict_hint` is active
//! 7. **界面大小**, **语言**, **动效**, plus optional extra slots

mod cards;
pub(crate) mod compat;
#[cfg(test)]
mod own_cards;
#[cfg(test)]
mod tests;

pub use cards::ThemeSketch;

use std::rc::Rc;

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::slider::SliderState;
use gpui_kit::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_i18n::{LOCALE_EN, LOCALE_ZH_CN, current_locale, normalize_locale};
use neo_look::{
    Accent, BACKDROP_BLUR_MAX, BACKDROP_BLUR_MIN, BACKDROP_STRENGTH_MAX, BACKDROP_STRENGTH_MIN,
    BODY, BackdropKind, CAPTION, HEADING, Look, Mode, Motion, Scale, ThemePreset, Tone,
    backdrop_tone_conflict_hint,
};

use super::SettingRow;
use crate::arrows::{Along, move_focus};
use crate::{
    Button, Choice, CollapsibleSection, RevealOrigin, Segmented, Slider, Switch, fields,
    keyboard_focus, separator,
};
use cards::{
    ThemeCard, ThemeCardFocus, ThemeCardPreview, ThemeSelect, any_colour_dot,
    builtin_preset_sketches, cached_sketch_for_look, colour_dot, render_theme_card, theme_card_id,
};

/// Minimum measured content width (in rems) where the backdrop's two
/// sliders share a row, matching NCL's `appearance::ONE_LINE_FROM`. Each
/// setting of choices puts them under its name at any width.
pub const WIDE_REMS: f32 = 48.5;

/// Minimum card width and grid gap in rems, matching NCL's `theme_cards.rs`.
const THEME_CARD_MIN_REMS: f32 = 7.75;
const THEME_CARD_GAP_REMS: f32 = 0.75;

/// A setting whose choices stack under its name: every setting of choices
/// on the page is laid out so, however wide the page and however many
/// choices it has, so that their choices start at one edge.
fn setting_stacked(
    label: SharedString,
    note: Option<SharedString>,
    control: impl IntoElement,
    cx: &App,
) -> Div {
    SettingRow::new(label)
        .note_opt(note)
        .control(control)
        .stacked()
        .into_div(cx)
}

/// What a theme card is called: the installed catalog's own name for it when
/// it brought one, otherwise its `i18n_key` in the shared dictionary.
pub fn theme_label(preset: &ThemePreset) -> SharedString {
    neo_look::installed_theme_label(preset).unwrap_or_else(|| neo_i18n::text(preset.i18n_key))
}

/// A group of the app's own theme cards under the built-in ones: its name,
/// quiet, over a grid of `columns`, the built-in cards' own.
fn theme_group(
    place: usize,
    title: SharedString,
    cards: Vec<AnyElement>,
    columns: u16,
    quiet: Hsla,
) -> Div {
    v_flex()
        .gap_2()
        .pt_1()
        .child(
            div()
                .text_size(CAPTION)
                .font_medium()
                .text_color(quiet)
                .child(title.clone()),
        )
        .child(
            div()
                .id(("neo-theme-group", place))
                .test_support()
                .role(Role::Group)
                .aria_label(title)
                .grid()
                .grid_cols(columns)
                .gap_3()
                .children(cards),
        )
}

pub(crate) fn theme_grid_columns(content_width: Pixels, rem: Pixels) -> u16 {
    let rem_px = f32::from(rem).max(1.0);
    let across = f32::from(content_width) / rem_px;
    let room = (across.min(48.) - 3.).max(0.);
    (((room + THEME_CARD_GAP_REMS) / (THEME_CARD_MIN_REMS + THEME_CARD_GAP_REMS)).floor() as u16)
        .max(1)
}

/// The backdrop kinds a window can wear, in order: plain colour; Mica where
/// the system has it (`mica_supported`), and Mica Alt and Acrylic too where
/// it is Windows 11 22H2 or later; a picture where the app offers one.
pub fn backdrop_kinds(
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

/// A choice on the Appearance page, and where the theme reveal opens from
/// for it: the card or choice clicked, or the corner for a key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picked<T> {
    /// What was chosen.
    pub value: T,
    /// Where the circle of the new look opens from.
    pub origin: RevealOrigin,
}

impl<T> Picked<T> {
    /// `value`, picked by `click`.
    fn from_click(value: impl Into<T>, click: &ClickEvent) -> Self {
        Self {
            value: value.into(),
            origin: RevealOrigin::from_click(click),
        }
    }

    /// `value`, picked from a row of choices where the pointer is.
    fn from_pointer(value: T, window: &Window) -> Self {
        Self {
            value,
            origin: RevealOrigin::from_pointer(window),
        }
    }
}

/// A press of one of the page's buttons.
type Press = Rc<dyn Fn(&mut Window, &mut App)>;
/// Told of a choice, and where the reveal opens from.
type Pick<T> = Rc<dyn Fn(&Picked<T>, &mut Window, &mut App)>;
/// Told of a value chosen.
type Chose<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
/// Callback for a backdrop slider moved to a value: a strength in per cent,
/// a blur in pixels.
type BackdropAmount = Rc<dyn Fn(&u8, &mut Window, &mut App)>;
/// Wraps a named group of the page.
type SectionWrapper = Rc<dyn Fn(&'static str, Div, &App) -> Div>;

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

/// A backdrop slider standing at `value` within `range`, telling `on_change`
/// where it is moved, or else the kit's slider over the app's `kit_state`;
/// none when neither is given.
fn backdrop_slider(
    id: &'static str,
    value: u8,
    (least, most): (u8, u8),
    on_change: Option<BackdropAmount>,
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

/// The Appearance page of `look`: theme cards, mode and following the
/// system, accent, tone, the window's backdrop, size, language and motion.
/// The page shows the look it is given; each choice is told to the app,
/// which chooses the new look (`neo_look::choose`) and gives it back.
///
/// ```ignore
/// Appearance::new(neo_look::chosen(cx))
///     .locale(neo_i18n::current_locale())
///     .on_select_theme(|picked: &Picked<SharedString>, window, cx| ..)
///     .on_select_mode(|picked: &Picked<Mode>, window, cx| ..)
/// ```
#[derive(IntoElement)]
pub struct Appearance {
    look: Look,
    follow_system: bool,
    locale: SharedString,
    active_theme_id: Option<SharedString>,
    custom_theme_preview: Option<Look>,
    extra_theme_cards: Vec<AnyElement>,
    extra_theme_groups: Vec<(SharedString, Vec<AnyElement>)>,
    themes_header_actions: Vec<AnyElement>,
    custom_accent_slot: Option<AnyElement>,
    custom_tone_slot: Option<AnyElement>,
    backdrop_kind: BackdropKind,
    backdrop_strength: u8,
    backdrop_blur: u8,
    backdrop_has_image: bool,
    backdrop_image_broken: bool,
    mica_supported: bool,
    win11_22h2_supported: bool,
    supports_picture_backdrop: bool,
    /// The kit's sliders over the app's own states, which only the
    /// deprecated 0.1 state gives.
    kit_strength_slider: Option<Entity<SliderState>>,
    kit_blur_slider: Option<Entity<SliderState>>,
    backdrop_picture_slot: Option<AnyElement>,
    content_width: Option<Pixels>,
    extra_slots: Vec<AnyElement>,
    on_select_theme: Option<ThemeSelect>,
    on_import_theme: Option<Press>,
    on_select_mode: Option<Pick<Mode>>,
    on_toggle_follow_system: Option<Chose<bool>>,
    on_select_accent: Option<Pick<Accent>>,
    on_select_tone: Option<Pick<Tone>>,
    on_select_backdrop_kind: Option<Chose<BackdropKind>>,
    on_select_scale: Option<Chose<Scale>>,
    on_select_locale: Option<Chose<SharedString>>,
    on_select_motion: Option<Chose<Motion>>,
    on_backdrop_strength_change: Option<BackdropAmount>,
    on_backdrop_blur_change: Option<BackdropAmount>,
    wrap_section: Option<SectionWrapper>,
    style: StyleRefinement,
}

impl Appearance {
    /// The page of `look`, its backdrop as `look` has it.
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
            extra_theme_groups: Vec::new(),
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
            kit_strength_slider: None,
            kit_blur_slider: None,
            backdrop_picture_slot: None,
            content_width: None,
            extra_slots: Vec::new(),
            on_select_theme: None,
            on_import_theme: None,
            on_select_mode: None,
            on_toggle_follow_system: None,
            on_select_accent: None,
            on_select_tone: None,
            on_select_backdrop_kind: None,
            on_select_scale: None,
            on_select_locale: None,
            on_select_motion: None,
            on_backdrop_strength_change: None,
            on_backdrop_blur_change: None,
            wrap_section: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the look follows the system's light or dark, which the
    /// switch shows.
    pub fn follow_system(mut self, follow: bool) -> Self {
        self.follow_system = follow;
        self
    }

    /// The language chosen (`"zh-CN"`, `"en"`); the current locale until set.
    pub fn locale(mut self, locale: impl Into<SharedString>) -> Self {
        self.locale = locale.into();
        self
    }

    /// Which theme card is chosen; the one matching the look until set.
    pub fn active_theme_id(mut self, id: impl Into<SharedString>) -> Self {
        self.active_theme_id = Some(id.into());
        self
    }

    /// The look the custom card shows while it is not chosen.
    pub fn custom_theme_preview(mut self, look: Look) -> Self {
        self.custom_theme_preview = Some(look);
        self
    }

    /// Cards of the app's own after the built-in ones, before the custom one,
    /// in the same grid: as many to a row as the built-in cards, as wide as
    /// they are, at any width of the page. Give each card no width of its
    /// own.
    pub fn extra_theme_cards(mut self, cards: impl IntoIterator<Item = AnyElement>) -> Self {
        self.extra_theme_cards = cards.into_iter().collect();
        self
    }

    /// A group of the app's own cards under the built-in ones, called
    /// `title` (the app's imported themes, say), laid out in the same
    /// columns as the built-in cards, as wide as they are, at any width of
    /// the page. Each call adds a group, in order; one with no cards is left
    /// out. Give each card no width of its own.
    pub fn extra_theme_group(
        mut self,
        title: impl Into<SharedString>,
        cards: impl IntoIterator<Item = AnyElement>,
    ) -> Self {
        let cards: Vec<AnyElement> = cards.into_iter().collect();
        if !cards.is_empty() {
            self.extra_theme_groups.push((title.into(), cards));
        }
        self
    }

    /// Puts `action` in the themes' header, before "Import".
    pub fn themes_header_action(mut self, action: impl IntoElement) -> Self {
        self.themes_header_actions.push(action.into_any_element());
        self
    }

    /// What stands for the custom accent in place of neo-ui's own choice.
    pub fn custom_accent_slot(mut self, slot: impl IntoElement) -> Self {
        self.custom_accent_slot = Some(slot.into_any_element());
        self
    }

    /// What stands for the custom tone in place of neo-ui's own choice.
    pub fn custom_tone_slot(mut self, slot: impl IntoElement) -> Self {
        self.custom_tone_slot = Some(slot.into_any_element());
        self
    }

    /// The backdrop chosen and its strength, in per cent.
    pub fn backdrop(mut self, kind: BackdropKind, strength: u8) -> Self {
        self.backdrop_kind = kind;
        self.backdrop_strength = strength.clamp(BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX);
        self
    }

    /// Whether the backdrop picture is set and whether it failed to load,
    /// and its blur, in pixels.
    pub fn backdrop_image_state(mut self, has_image: bool, broken: bool, blur: u8) -> Self {
        self.backdrop_has_image = has_image;
        self.backdrop_image_broken = broken;
        self.backdrop_blur = blur.clamp(BACKDROP_BLUR_MIN, BACKDROP_BLUR_MAX);
        self
    }

    /// Whether the system has Mica, and whether it is Windows 11 22H2 or
    /// later (Mica Alt and Acrylic).
    pub fn os_capabilities(mut self, mica_supported: bool, win11_22h2_supported: bool) -> Self {
        self.mica_supported = mica_supported;
        self.win11_22h2_supported = win11_22h2_supported;
        self
    }

    /// Whether the app offers a picture behind the window.
    pub fn supports_picture_backdrop(mut self, supported: bool) -> Self {
        self.supports_picture_backdrop = supported;
        self
    }

    /// What stands under the backdrop's row while the picture is chosen,
    /// such as a button to choose one.
    pub fn backdrop_picture_slot(mut self, slot: impl IntoElement) -> Self {
        self.backdrop_picture_slot = Some(slot.into_any_element());
        self
    }

    /// The width the page has, which decides how many theme cards share a
    /// row and whether the backdrop's sliders do; the window's, less a
    /// sidebar, until set.
    pub fn content_width(mut self, width: Pixels) -> Self {
        self.content_width = Some(width);
        self
    }

    /// Puts `slot` at the end of the page, after a separator.
    pub fn extra_slot(mut self, slot: impl IntoElement) -> Self {
        self.extra_slots.push(slot.into_any_element());
        self
    }

    /// Called when a theme card is chosen, with its preset's id.
    pub fn on_select_theme(
        mut self,
        f: impl Fn(&Picked<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_theme = Some(Rc::new(f));
        self
    }

    /// Shows "Import" in the themes' header, which calls `f`.
    pub fn on_import_theme(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_import_theme = Some(Rc::new(f));
        self
    }

    /// Called when light, dark or black is chosen.
    pub fn on_select_mode(
        mut self,
        f: impl Fn(&Picked<Mode>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_mode = Some(Rc::new(f));
        self
    }

    /// Called when following the system is switched, with whether it is on.
    pub fn on_toggle_follow_system(
        mut self,
        f: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_follow_system = Some(Rc::new(f));
        self
    }

    /// Called when an accent is chosen ([`Accent::Custom`] for the own one).
    pub fn on_select_accent(
        mut self,
        f: impl Fn(&Picked<Accent>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_accent = Some(Rc::new(f));
        self
    }

    /// Called when a tone is chosen ([`Tone::Custom`] for the own one).
    pub fn on_select_tone(
        mut self,
        f: impl Fn(&Picked<Tone>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_tone = Some(Rc::new(f));
        self
    }

    /// Called when a backdrop is chosen.
    pub fn on_select_backdrop_kind(
        mut self,
        f: impl Fn(&BackdropKind, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_backdrop_kind = Some(Rc::new(f));
        self
    }

    /// Called when a size is chosen.
    pub fn on_select_scale(mut self, f: impl Fn(&Scale, &mut Window, &mut App) + 'static) -> Self {
        self.on_select_scale = Some(Rc::new(f));
        self
    }

    /// Called when a language is chosen, with its locale tag (`"zh-CN"`,
    /// `"en"`).
    pub fn on_select_locale(
        mut self,
        f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_locale = Some(Rc::new(f));
        self
    }

    /// Called when how much the interface moves is chosen.
    pub fn on_select_motion(
        mut self,
        f: impl Fn(&Motion, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_motion = Some(Rc::new(f));
        self
    }

    /// Shows the backdrop's strength slider, standing at the strength given
    /// to [`Self::backdrop`], and is called with the strength, in per cent,
    /// it is moved to.
    pub fn on_backdrop_strength_change(
        mut self,
        f: impl Fn(&u8, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_backdrop_strength_change = Some(Rc::new(f));
        self
    }

    /// Shows the backdrop picture's blur slider beside the strength's,
    /// standing at the blur given to [`Self::backdrop_image_state`], and is
    /// called with the blur, in pixels, it is moved to.
    pub fn on_backdrop_blur_change(
        mut self,
        f: impl Fn(&u8, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_backdrop_blur_change = Some(Rc::new(f));
        self
    }

    /// Wraps each named group (`"themes"`, `"mode"`, `"accent"`, `"tone"`,
    /// `"backdrop"`, `"scale"`, `"language"`, `"motion"`), such as for a
    /// settings search's highlight ring.
    pub fn wrap_section(mut self, f: impl Fn(&'static str, Div, &App) -> Div + 'static) -> Self {
        self.wrap_section = Some(Rc::new(f));
        self
    }
}

impl Styled for Appearance {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Appearance {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_page(window, cx)
    }
}

impl Appearance {
    /// The page itself, as a [`Div`]: what the deprecated
    /// [`render_neo_appearance`](compat::render_neo_appearance) returned.
    pub(super) fn into_page(self, window: &mut Window, cx: &mut App) -> Div {
        let state = self;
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
        let wide = (f32::from(content_width) / rem_px) >= WIDE_REMS;
        let theme_cols = theme_grid_columns(content_width, rem);

        let theme = cx.theme();
        let (strong, quiet) = (theme.foreground, theme.muted_foreground);

        // The built-in cards and the custom one are one stop for `Tab`, entered
        // on the chosen card, or else on the first; the arrow keys move between
        // them, and `Enter` or `Space` chooses one.
        let active_theme = state
            .active_theme_id
            .as_deref()
            .unwrap_or_else(|| neo_look::active_theme_preset_id(&state.look));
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
            match &state.wrap_section {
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
                label: theme_label(preset),
                preview: ThemeCardPreview {
                    sketch: preset_sketch,
                    roundness: preset.roundness,
                },
                chosen: active_theme == preset.id,
                dashed: false,
                on_select: state.on_select_theme.clone(),
                keys: card_keys(place),
            };
            cards_grid = cards_grid.child(render_theme_card(shown, window, cx));
        }
        for extra_card in state.extra_theme_cards {
            cards_grid = cards_grid.child(extra_card);
        }
        let custom_chosen = active_theme == neo_look::THEME_PRESET_CUSTOM;
        let custom_preview = if custom_chosen {
            &state.look
        } else {
            state.custom_theme_preview.as_ref().unwrap_or(&state.look)
        };
        let custom_sketch = cached_sketch_for_look(custom_preview);
        let custom_card = ThemeCard {
            preset_id: custom_preset.id,
            label: theme_label(custom_preset),
            preview: ThemeCardPreview {
                sketch: &custom_sketch,
                roundness: custom_preview.roundness(),
            },
            chosen: custom_chosen,
            dashed: true,
            on_select: state.on_select_theme.clone(),
            keys: card_keys(card_count - 1),
        };
        cards_grid = cards_grid.child(render_theme_card(custom_card, window, cx));

        let import_btn = state.on_import_theme.map(|cb| {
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
                .child(cards_grid)
                .children(state.extra_theme_groups.into_iter().enumerate().map(
                    |(place, (title, cards))| theme_group(place, title, cards, theme_cols, quiet),
                )),
        );

        // 2. Mode (Light / Dark / Black) & Follow System
        let mode_icon = |icon: Lucide| Icon::new(icon).size(rems(1.));
        let on_mode = state.on_select_mode;
        let mode_seg = Segmented::new("neo-look-mode")
            .selected_index(place_of(Mode::ALL, state.look.mode()).unwrap_or(0))
            .child_with(
                mode_icon(Lucide::Sun),
                neo_i18n::text("common.appearance.mode.light"),
            )
            .child_with(
                mode_icon(Lucide::Moon),
                neo_i18n::text("common.appearance.mode.dark"),
            )
            .child_with(
                mode_icon(Lucide::MoonStar),
                neo_i18n::text("common.appearance.mode.black"),
            )
            .on_click(move |place: &usize, window, cx| {
                if let (Some(&mode), Some(cb)) = (Mode::ALL.get(*place), &on_mode) {
                    cb(&Picked::from_pointer(mode, window), window, cx);
                }
            });

        let on_follow = state.on_toggle_follow_system;
        let follow_switch = Switch::new("neo-follow-system")
            .checked(state.follow_system)
            .accessibility_label(neo_i18n::text("common.appearance.follow_system.title"))
            .on_click(move |checked: &bool, window, cx| {
                if let Some(cb) = &on_follow {
                    cb(checked, window, cx);
                }
            });

        let mode_and_follow = wrap(
            "mode",
            fields()
                .child(setting_stacked(
                    neo_i18n::text("common.appearance.mode.title"),
                    None,
                    mode_seg,
                    cx,
                ))
                .child(
                    h_flex()
                        .w_full()
                        .gap_3()
                        .child(
                            SettingRow::new(neo_i18n::text(
                                "common.appearance.follow_system.title",
                            ))
                            .note(neo_i18n::text("common.appearance.follow_system.note"))
                            .into_div(cx)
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
            let mark = colour_dot(
                neo_look::accent_dot(choice, cx),
                choice == state.look.accent(),
                cx,
            );
            accent_seg = accent_seg.child_with(mark, label);
        }
        let on_accent = state.on_select_accent;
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
                            cb(&Picked::from_click(Accent::Custom, click), window, cx);
                        }
                    }),
                    )
                    .into_any_element()
            }
        };
        let accent_seg = accent_seg
            .on_click(move |place: &usize, window, cx| {
                if let (Some(&accent), Some(cb)) = (Accent::PRESETS.get(*place), &on_accent) {
                    cb(&Picked::from_pointer(accent, window), window, cx);
                }
            })
            .after(custom_accent_el);

        let accent_section = wrap(
            "accent",
            setting_stacked(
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
        let on_tone = state.on_select_tone;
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
                                cb(&Picked::from_click(Tone::Custom, click), window, cx);
                            }
                        }))
                        .into_any_element()
                }
            }
        };
        let tone_seg = tone_seg
            .on_click(move |place: &usize, window, cx| {
                if let (Some(&tone), Some(cb)) = (Tone::PRESETS.get(*place), &on_tone) {
                    cb(&Picked::from_pointer(tone, window), window, cx);
                }
            })
            .after(custom_tone_el);

        let tone_section = wrap(
            "tone",
            setting_stacked(
                neo_i18n::text("common.appearance.tone.title"),
                is_black.then(|| neo_i18n::text("common.appearance.tone.black")),
                tone_seg.w_full(),
                cx,
            ),
        );

        // 5. Window Backdrop (OS-gated Win11 materials + optional Picture + Tone blend note)
        let available_backdrops = backdrop_kinds(
            state.mica_supported,
            state.win11_22h2_supported,
            state.supports_picture_backdrop,
        );
        let backdrop_choices = available_backdrops.len();
        let selected_backdrop = place_of(&available_backdrops, state.backdrop_kind).unwrap_or(0);
        let mut backdrop_seg =
            Segmented::new("neo-look-backdrop").selected_index(selected_backdrop);
        for &kind in &available_backdrops {
            backdrop_seg = backdrop_seg.child(backdrop_kind_label(kind));
        }
        let on_backdrop = state.on_select_backdrop_kind;
        let backdrop_seg = backdrop_seg.on_click(move |place: &usize, window, cx| {
            if let (Some(kind), Some(cb)) = (available_backdrops.get(*place), &on_backdrop) {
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
            _ if !state.mica_supported && cfg!(target_os = "windows") => Some(neo_i18n::text(
                "common.appearance.backdrop.mica_unsupported",
            )),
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
        let strength_slider = backdrop_slider(
            "neo-backdrop-strength",
            state.backdrop_strength,
            (BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX),
            state.on_backdrop_strength_change,
            state.kit_strength_slider.as_ref(),
            neo_i18n::text("common.appearance.backdrop.strength"),
        );
        let blur_slider = backdrop_slider(
            "neo-backdrop-blur",
            state.backdrop_blur,
            (BACKDROP_BLUR_MIN, BACKDROP_BLUR_MAX),
            state.on_backdrop_blur_change,
            state.kit_blur_slider.as_ref(),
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

        // A backdrop that has no other to choose from is no choice: the
        // row is left out.
        let backdrop_section = (backdrop_choices > 1).then(|| {
            wrap(
                "backdrop",
                v_flex()
                    .w_full()
                    .child(setting_stacked(
                        neo_i18n::text("common.appearance.backdrop.title"),
                        backdrop_note,
                        backdrop_seg,
                        cx,
                    ))
                    .children(tone_blend_caption)
                    .children(picture_slot_section)
                    .children(sliders_section),
            )
        });

        // 6. Scale, Language, Motion
        let on_scale = state.on_select_scale;
        let scale_seg = Segmented::new("neo-look-scale")
            .selected_index(place_of(Scale::ALL, state.look.scale()).unwrap_or(0))
            .child(neo_i18n::text("common.appearance.scale.compact"))
            .child(neo_i18n::text("common.appearance.scale.small"))
            .child(neo_i18n::text("common.appearance.scale.standard"))
            .child(neo_i18n::text("common.appearance.scale.large"))
            .on_click(move |place: &usize, window, cx| {
                if let (Some(scale), Some(cb)) = (Scale::ALL.get(*place), &on_scale) {
                    cb(scale, window, cx);
                }
            });

        let is_en = normalize_locale(state.locale.as_ref()) == LOCALE_EN;
        let on_locale = state.on_select_locale;
        let language_seg = Segmented::new("neo-look-language")
            .selected_index(usize::from(is_en))
            .child(neo_i18n::text("common.appearance.language.zh_cn"))
            .child(neo_i18n::text("common.appearance.language.en"))
            .on_click(move |place: &usize, window, cx| {
                if let Some(cb) = &on_locale {
                    let target = if *place == 1 { LOCALE_EN } else { LOCALE_ZH_CN };
                    cb(&SharedString::new_static(target), window, cx);
                }
            });

        let on_motion = state.on_select_motion;
        let motion_seg = Segmented::new("neo-look-motion")
            .selected_index(place_of(Motion::ALL, state.look.motion()).unwrap_or(0))
            .child(neo_i18n::text("common.appearance.motion.full"))
            .child(neo_i18n::text("common.appearance.motion.reduced"))
            .child(neo_i18n::text("common.appearance.motion.off"))
            .on_click(move |place: &usize, window, cx| {
                if let (Some(motion_choice), Some(cb)) = (Motion::ALL.get(*place), &on_motion) {
                    cb(motion_choice, window, cx);
                }
            });
        let motion_note = (state.look.motion() == Motion::Full && cx.reduce_motion())
            .then(|| neo_i18n::text("common.appearance.motion.system_reduces"));

        let scale_section = wrap(
            "scale",
            setting_stacked(
                neo_i18n::text("common.appearance.scale.title"),
                None,
                scale_seg,
                cx,
            ),
        );
        let language_section = wrap(
            "language",
            setting_stacked(
                neo_i18n::text("common.appearance.language.title"),
                None,
                language_seg,
                cx,
            ),
        );
        let motion_section = wrap(
            "motion",
            setting_stacked(
                neo_i18n::text("common.appearance.motion.title"),
                motion_note,
                motion_seg,
                cx,
            ),
        );

        let mut body = fields()
            .child(mode_and_follow)
            .child(separator(cx))
            .child(accent_section)
            .child(separator(cx))
            .child(tone_section)
            .when_some(backdrop_section, |body, backdrop| {
                body.child(separator(cx)).child(backdrop)
            })
            .child(separator(cx))
            .child(scale_section)
            .child(separator(cx))
            .child(language_section)
            .child(separator(cx))
            .child(motion_section);

        for extra in state.extra_slots {
            body = body.child(separator(cx)).child(extra);
        }

        let mut page = v_flex()
            .min_w_0()
            .w_full()
            .gap_6()
            .child(themes_section)
            .child(separator(cx))
            .child(body);
        page.style().refine(&state.style);
        page
    }
}
