// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! neo-ui's look, on top of the kit's light and dark themes: the colours,
//! the size of a rem, the radii, the typeface and how much moves.
//!
//! The colours are design tokens written in oklch, by mode, then by accent,
//! then by tone, the way a stylesheet writes them (see `palette`). Which of them
//! apply is the user's choice (see `choices`): light, dark or black, an
//! accent, a tone for the surfaces, how round, how large, in which typeface.
//! This crate is the one place a raw colour may be written: everything else
//! reads the theme, or asks here for the few colours the kit's theme has no
//! name for.

mod choices;
mod cover;
mod palette;
pub mod presets;

use std::time::Duration;

use gpui_kit::base::{ReduceMotionPreference, set_reduce_motion_preference};
use gpui_kit::component::highlighter::{HighlightTheme, SyntaxColors, ThemeStyle};
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::{
    App, Background, Global, Hsla, Pixels, Rems, Rgba, SharedString, Styled, hsla,
    linear_color_stop, linear_gradient, px, rems, rgb,
};

pub use choices::{
    Accent, BACKDROP_BLUR_DEFAULT, BACKDROP_BLUR_MAX, BACKDROP_BLUR_MIN, BACKDROP_STRENGTH_DEFAULT,
    BACKDROP_STRENGTH_MAX, BACKDROP_STRENGTH_MIN, BackdropKind, Density, Hex, Look, Mode, Motion, Roundness, Scale,
    Tone, Typeface,
};
pub use cover::{
    CoverAccent, cover_accent, generated_cover_tint, instance_cover_seed, sample_picture_tint,
};
pub use presets::{
    DEFAULT_THEME_PRESETS, NEOTHEME_FILE_EXTENSION, NEOTHEME_FORMAT_ID, NEOTHEME_FORMAT_VERSION,
    NeoThemeDocument, THEME_NAME_MAX_CHARS, THEME_PRESET_CUSTOM, THEME_PRESET_GRAPHITE,
    THEME_PRESET_NEO_DAWN, THEME_PRESET_NEO_NIGHT, THEME_PRESET_NIGHT_FLIGHT,
    THEME_PRESET_PARCHMENT, ThemeFileError, ThemeLabel, ThemePreset, ThemeSpec,
    active_theme_preset_id, builtin_theme_presets, custom_theme_preset, find_builtin_theme_preset,
    find_theme_preset, install_theme_catalog, installed_theme_label, match_builtin_theme_preset_id,
    theme_presets,
    parse_neotheme_json, sanitize_font_family, sanitize_theme_name, serialize_neotheme_json,
    suggested_neotheme_filename,
};
use palette::Tokens;

/// How tall the window's title bar is. Whatever slides in over the page (a
/// sheet at the side) starts under it.
pub const TITLE_BAR: Rems = Rems(2.625);

/// How tall a control is (a button, a field, one choice of several), in the
/// web interface's four sizes: `h-7`, `h-8`, `h-9` and `h-10`.
pub const CONTROL_XS: Rems = Rems(1.75);
pub const CONTROL_SM: Rems = Rems(2.);
pub const CONTROL: Rems = Rems(2.25);
pub const CONTROL_LG: Rems = Rems(2.5);
/// A control a little shorter than `h-7`, for rows stacked three high, as a
/// ribbon group stacks its small buttons.
pub const CONTROL_2XS: Rems = Rems(1.5);

/// How thick the edge of a field (a text field, a search field, a select) is
/// while it has the focus: its border turns the accent and grows inward to
/// this, so that nothing inside it moves. A field wears no ring outside its
/// edge; controls without a border of their own (buttons, switches) wear a
/// line this thick outside it, [`FOCUS_GAP`] off. Either way the focus is one
/// line of the accent, never a pale band beside another.
pub const FOCUS_EDGE: Pixels = px(2.);

/// How far the focus line round a control without a border of its own stands
/// off its edge: what the control sits on shows between the two, so that the
/// line is told apart from a fill of the same colour, a primary button's.
pub const FOCUS_GAP: Pixels = px(2.);

/// How big the icon at the start of a field is, a search field's magnifier
/// above all, so that every search box shows the same one.
pub const FIELD_ICON: Rems = Rems(0.9375);

/// A ribbon, the band of commands across the top of a document window: its
/// row of tabs; one row of a group's small controls (a `2xs` control's
/// height); a group's body, three such rows high, which a large button
/// fills; the line under it that names the group.
pub const RIBBON_TAB: Rems = Rems(2.);
pub const RIBBON_ROW: Rems = CONTROL_2XS;
pub const RIBBON_BODY: Rems = Rems(4.5);
pub const RIBBON_LABEL: Rems = Rems(1.25);
/// A large ribbon button's icon, and how narrow such a button gets.
pub const RIBBON_ICON: Rems = Rems(1.5);
pub const RIBBON_LARGE_MIN: Rems = Rems(3.);
/// How wide one choice of a ribbon gallery is.
pub const RIBBON_TILE: Rems = Rems(4.5);
/// How wide an arrow beside a button is (a split button's, a gallery's
/// "more"), and how large the launcher at the end of a group's name is.
pub const RIBBON_ARROW: Rems = Rems(0.875);
pub const RIBBON_LAUNCHER: Rems = Rems(1.);

/// A backstage, the page a ribbon's application tab opens: how wide its
/// column of commands is, and how large the name over the page it shows.
pub const BACKSTAGE_NAV: Rems = Rems(10.);
pub const PAGE_TITLE: Rems = Rems(1.75);

/// How wide the zoom slider in a status bar is, between its minus and plus
/// buttons, as Word and Excel draw theirs.
pub const ZOOM_SLIDER: Rems = Rems(6.);

/// How tall a list that drops down from a select or a combo box grows before
/// it scrolls: about ten rows.
pub const LIST_MENU_MAX: Rems = Rems(20.);

/// One swatch of a palette of colours, as Word's and Excel's colour menus
/// draw theirs, and the space between two of them.
pub const SWATCH: Rems = Rems(1.125);
pub const SWATCH_GAP: Rems = Rems(0.25);

/// How narrow a colour picker gets: its plane, strips, swatches and fields
/// keep their shape at this width however little room the row it sits in
/// gives it.
pub const COLOUR_PICKER_MIN: Rems = Rems(14.);

/// How tall the row of a workbook's sheet tabs is, at the foot of its
/// window, and how narrow a tab gets.
pub const SHEET_TAB: Rems = Rems(1.75);
pub const SHEET_TAB_MIN: Rems = Rems(3.5);

/// The space round each thumbnail of a list of slides or pages, and how
/// wide the column of their numbers is.
pub const THUMB_GAP: Rems = Rems(0.5);
pub const THUMB_NUMBER: Rems = Rems(1.75);

/// A split view's divider: how wide the band is that the pointer takes it
/// by (its line is a hairline at the middle), how thick the bar it shows
/// under the pointer, while dragged or with the keyboard's focus, and how
/// far an arrow key moves it (with Shift, the larger step); and how narrow
/// a pane gets unless the app says otherwise.
pub const SPLIT_GRIP: Rems = Rems(0.5);
pub const SPLIT_BAR: Rems = Rems(0.1875);
pub const SPLIT_STEP: Rems = Rems(0.625);
pub const SPLIT_STEP_LARGE: Rems = Rems(3.125);
pub const SPLIT_PANE_MIN: Rems = Rems(3.);

/// One square of the chequered ground an opacity is shown over.
pub const CHECKER: Rems = Rems(0.25);

/// How tall a spreadsheet's column headers are at 100%, as Excel's: the
/// grid scales them with its zoom.
pub const GRID_HEADER: Rems = Rems(1.25);
/// How large the button a spreadsheet's cell may carry is at 100% (Excel's
/// filter button on a header row): the grid scales it with its zoom.
pub const GRID_BUTTON: Rems = Rems(0.9375);

/// The fonts that Chinese text falls back on, in order, where the font a
/// text is set in has no glyph for a character: so that Han characters take
/// their Simplified Chinese forms whatever the system's language, where the
/// system on its own may pick a Japanese font. Office's and each system's
/// own (Windows, macOS, Linux), then the interface's typeface; a family a
/// system lacks is passed over. A spreadsheet's cells take it.
pub const CJK_FALLBACKS: &[&str] = &[
    "DengXian",
    "Microsoft YaHei",
    "PingFang SC",
    "Noto Sans CJK SC",
    "Source Han Sans SC",
    "Noto Sans SC",
    "WenQuanYi Micro Hei",
];

/// How wide a formula bar's name box is, and how tall its formula field
/// grows to when the bar is expanded, in lines.
pub const NAME_BOX: Rems = Rems(7.);
pub const FORMULA_BAR_LINES: usize = 4;

/// The box a prompt to an AI is written in: how many lines its text grows
/// to before it scrolls inside, and how wide the chip of a file attached to
/// it gets.
pub const PROMPT_LINES: usize = 8;
pub const ATTACHMENT_CHIP: Rems = Rems(15.);

/// The list of suggestions a prompt box opens under `/` or `@`: how many
/// rows it shows before it scrolls, and how wide it is at most.
pub const PROMPT_SUGGESTIONS: usize = 6;
pub const PROMPT_SUGGESTIONS_WIDTH: Rems = Rems(20.);

/// How long a pause between keys starts typing a choice's name afresh, in a
/// select that is not searched (the web's and Windows' one second).
pub const TYPEAHEAD_RESET: Duration = Duration::from_secs(1);

/// The web interface's four speeds (`--motion-fast`, `--motion-base`,
/// `--motion-slow`, `--motion-slower`): a colour under the pointer; something
/// small that moves; something that slides in or fills; a large-surface moment.
pub const FAST: Duration = Duration::from_millis(120);
pub const BASE: Duration = Duration::from_millis(180);
pub const SLOW: Duration = Duration::from_millis(260);
pub const SLOWER: Duration = Duration::from_millis(400);

/// How entering or settling elements move (`--ease-out-quint`): off quickly, then settling.
pub fn ease_out_quint(along: f32) -> f32 {
    let t = along.clamp(0., 1.);
    1. - (1. - t).powi(5)
}

/// Exponential ease-out (`--ease-out-expo`), used for card backdrop/scale reveals.
pub fn ease_out_expo(along: f32) -> f32 {
    let t = along.clamp(0., 1.);
    if t >= 1. {
        1.
    } else {
        1. - 2f32.powf(-10. * t)
    }
}

/// Quadratic ease-in (`--ease-in` / `power2.in`), used for brisk exits.
pub fn ease_in_quad(along: f32) -> f32 {
    let t = along.clamp(0., 1.);
    t * t
}

/// The look in force, with its colours worked out for both modes: a change
/// of mode alone (the system going dark) then has them at hand.
struct Chosen {
    look: Look,
    light: Tokens,
    dark: Tokens,
}

impl Global for Chosen {}

/// The chosen look's primary colour as its light mode has it, whatever the
/// mode now: an accent made to read on white, for what stays white in a
/// dark interface too, such as a spreadsheet's paper.
pub fn light_primary(cx: &App) -> Hsla {
    cx.try_global::<Chosen>()
        .map(|chosen| chosen.light.primary)
        .unwrap_or_else(|| palette::tokens(&Look::default(), false).primary)
}

/// The look as it is chosen now.
pub fn chosen(cx: &App) -> Look {
    cx.try_global::<Chosen>()
        .map(|chosen| chosen.look.clone())
        .unwrap_or_default()
}

/// Makes this the look of the whole interface, from now on. A window draws
/// it the next time it draws: call `cx.notify()` in the view that chose it,
/// or `cx.refresh_windows()` for every window.
pub fn choose(look: Look, cx: &mut App) {
    let (light, dark) = (palette::tokens(&look, false), palette::tokens(&look, true));
    let goes_dark = look.mode().is_dark();
    // Said to the kit when it is first chosen and when it changes, not with
    // every other change of the look.
    let was = cx.try_global::<Chosen>().map(|chosen| chosen.look.motion());
    if was != Some(look.motion()) {
        // "Full" leaves it to the system, which may itself ask for less.
        let preference = match look.motion() {
            Motion::Full => ReduceMotionPreference::System,
            Motion::Reduced | Motion::Off => ReduceMotionPreference::Reduce,
        };
        set_reduce_motion_preference(preference, cx);
    }
    cx.set_global(Chosen { look, light, dark });
    if cx.theme().is_dark() != goes_dark {
        // Loads that mode's theme afresh: what is ours is put back below.
        let mode = if goes_dark { ThemeMode::Dark } else { ThemeMode::Light };
        Theme::change(mode, None, cx);
    }
    apply(cx);
}

/// How much moves, as things stand: the choice, unless the system asks for
/// less than the choice does.
pub fn motion(cx: &App) -> Motion {
    match chosen(cx).motion() {
        Motion::Full if cx.reduce_motion() => Motion::Reduced,
        motion => motion,
    }
}

/// One rem, in pixels, at the chosen size.
fn rem(cx: &App) -> f32 {
    cx.try_global::<Chosen>()
        .map(|chosen| chosen.look.scale())
        .unwrap_or_default()
        .rem()
}

/// The family name the chosen typeface goes by.
fn family(typeface: &Typeface) -> SharedString {
    match typeface {
        // The web interface's typeface for Chinese; where it is not
        // installed the system's own takes its place.
        Typeface::Bundled => "Noto Sans SC".into(),
        Typeface::System => ".SystemUIFont".into(),
        Typeface::Named(name) => name.clone(),
    }
}

/// What fills the dot that stands for an accent in the settings: the colour
/// its buttons take in the mode that is on; for Neo the mark's own run of
/// colours, and for Mono its two sides, the dark and the light.
pub fn accent_dot(accent: Accent, cx: &App) -> Background {
    match accent {
        Accent::Neo => {
            let run = brand_run();
            linear_gradient(135., linear_color_stop(run[1].0, 0.), linear_color_stop(run[3].0, 1.))
        }
        // Two stops a hair apart: a clean edge across the middle.
        Accent::Mono => linear_gradient(
            135.,
            linear_color_stop(solid(0x11191b), 0.495),
            linear_color_stop(solid(0xedf4f3), 0.505),
        ),
        // One of the user's own shows as the buttons use it.
        _ => palette::brand(accent, chosen(cx).custom_accent(), cx.theme().is_dark()).0.into(),
    }
}

/// A ready-made tone's own colour, for its dot. `Auto` has none.
pub fn tone_dot(tone: Tone) -> Option<Hsla> {
    palette::tone_dot(tone)
}

/// A picked colour, as it is.
pub fn picked(colour: Hex) -> Hsla {
    let [red, green, blue] = colour.parts();
    Rgba {
        r: red,
        g: green,
        b: blue,
        a: 1.,
    }
    .into()
}

/// A picked colour as the accent would use it in the mode that is on, and
/// whether that is visibly darker or lighter than the pick: an accent has to
/// read as a button under text and as text on the page.
pub fn fitted_accent(colour: Hex, cx: &App) -> (Hsla, bool) {
    let fitted = palette::custom_brand(colour, cx.theme().is_dark());
    (fitted.brand, fitted.adjusted)
}

/// White and black, as a colour picker lays them over a hue and rings its
/// knobs with them.
pub fn picker_inks() -> (Hsla, Hsla) {
    (solid(0xffffff), solid(0x000000))
}

/// Once round the wheel in six even steps, ending where it began: the strip
/// a hue is picked from.
pub fn hue_stops() -> [Hsla; 7] {
    [
        solid(0xff0000),
        solid(0xffff00),
        solid(0x00ff00),
        solid(0x00ffff),
        solid(0x0000ff),
        solid(0xff00ff),
        solid(0xff0000),
    ]
}

/// Ready picks under a colour picker: the web interface's ten.
pub fn quick_picks() -> [Hex; 10] {
    [
        Hex::new(0x06, 0xb6, 0xd4),
        Hex::new(0x14, 0xb8, 0xa6),
        Hex::new(0x84, 0xcc, 0x16),
        Hex::new(0x3b, 0x82, 0xf6),
        Hex::new(0x63, 0x66, 0xf1),
        Hex::new(0xa8, 0x55, 0xf7),
        Hex::new(0xec, 0x48, 0x99),
        Hex::new(0xef, 0x44, 0x44),
        Hex::new(0xf9, 0x73, 0x16),
        Hex::new(0x64, 0x74, 0x8b),
    ]
}

/// The light and the dark squares of the chequered ground an opacity is
/// shown over.
pub fn checker_inks() -> (Hsla, Hsla) {
    (solid(0xffffff), solid(0xcccccc))
}

/// The ten standard colours of Office's colour menus, in their order: dark
/// red, red, orange, yellow, light green, green, light blue, blue, dark
/// blue and purple.
pub fn standard_colours() -> [Hex; 10] {
    [
        Hex::new(0xc0, 0x00, 0x00),
        Hex::new(0xff, 0x00, 0x00),
        Hex::new(0xff, 0xc0, 0x00),
        Hex::new(0xff, 0xff, 0x00),
        Hex::new(0x92, 0xd0, 0x50),
        Hex::new(0x00, 0xb0, 0x50),
        Hex::new(0x00, 0xb0, 0xf0),
        Hex::new(0x00, 0x70, 0xc0),
        Hex::new(0x00, 0x20, 0x60),
        Hex::new(0x70, 0x30, 0xa0),
    ]
}

/// The ten colours of Office's default theme, as its colour menus' first
/// row shows them: background 1 and text 1, background 2 and text 2, then
/// the six accents.
pub fn theme_colours() -> [Hex; 10] {
    [
        Hex::new(0xff, 0xff, 0xff),
        Hex::new(0x00, 0x00, 0x00),
        Hex::new(0xe7, 0xe6, 0xe6),
        Hex::new(0x44, 0x54, 0x6a),
        Hex::new(0x44, 0x72, 0xc4),
        Hex::new(0xed, 0x7d, 0x31),
        Hex::new(0xa5, 0xa5, 0xa5),
        Hex::new(0xff, 0xc0, 0x00),
        Hex::new(0x5b, 0x9b, 0xd5),
        Hex::new(0x70, 0xad, 0x47),
    ]
}

/// Four colours round the wheel, for the dot that stands for "any colour".
pub fn any_colour() -> [Hsla; 4] {
    [solid(0xef4444), solid(0xeab308), solid(0x22c55e), solid(0x3b82f6)]
}

/// White or near-black, whichever reads better on a picked colour: for a
/// mark drawn on a swatch of it.
pub fn mark_on(colour: Hex) -> Hsla {
    let lit = |part: f32| {
        if part <= 0.040_45 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    };
    let [red, green, blue] = colour.parts().map(lit);
    let bright = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
    // Against white, and against near-black.
    if 1.05 / (bright + 0.05) >= (bright + 0.05) / 0.056 {
        solid(0xffffff)
    } else {
        solid(0x000000)
    }
}

/// How close the rows of a list are, as chosen.
pub fn density(cx: &App) -> Density {
    cx.try_global::<Chosen>()
        .map(|chosen| chosen.look.density())
        .unwrap_or_default()
}

/// A length inside a list (a row's height, its padding, the picture in it),
/// at the chosen density: `rems` is what it is at the standard one.
pub fn in_list(rems: f32, cx: &App) -> Rems {
    Rems(rems * density(cx).scale())
}

/// The colours of a look drawn small (a theme's picture in the settings):
/// its page, its sidebar, a card on the page, text, a line, and the accent
/// with what is written on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sketch {
    page: Hsla,
    side: Hsla,
    card: Hsla,
    text: Hsla,
    line: Hsla,
    accent: Hsla,
    accent_text: Hsla,
}

impl Sketch {
    pub fn page(&self) -> Hsla {
        self.page
    }

    pub fn side(&self) -> Hsla {
        self.side
    }

    pub fn card(&self) -> Hsla {
        self.card
    }

    pub fn text(&self) -> Hsla {
        self.text
    }

    pub fn line(&self) -> Hsla {
        self.line
    }

    pub fn accent(&self) -> Hsla {
        self.accent
    }

    pub fn accent_text(&self) -> Hsla {
        self.accent_text
    }
}

/// The colours a look would have, whether or not it is the one on show.
pub fn sketch(look: &Look) -> Sketch {
    let tokens = palette::tokens(look, look.mode().is_dark());
    Sketch {
        page: tokens.background,
        side: tokens.sidebar,
        card: tokens.popover,
        text: tokens.foreground,
        line: tokens.input,
        accent: tokens.primary,
        accent_text: tokens.primary_foreground,
    }
}

/// The web interface's steps of roundness (`--radius-sm` to `--radius-xl`),
/// each a part of the one radius the theme holds. Change that one and every
/// corner follows, so a corner is always one of these and never a length
/// written where it is used, nor the theme's own two fields (whose names are
/// a step off: its `radius` is the `lg` here, its `radius_lg` the `xl`).
///
/// Which step, as the web interface uses them:
/// - `sm`: a key cap, a mark inside a control.
/// - `md`: a picture in a row (a mod's icon, a world's, a server's, an
///   instance's), a chip, a note set into a card, a heading that can be pressed.
/// - `lg`: a control; a row that can be pressed; a box set into a page or a
///   form (an option with its explanation, a log, a task); the square behind
///   an icon; a picture that is the thing shown (a screenshot, a head).
/// - `xl`: a card; a bar floating over the page; the page's own corner; the
///   picture and the button of a page's heading.
pub fn radius_sm(cx: &App) -> Pixels {
    cx.theme().radius * 0.6
}

pub fn radius_md(cx: &App) -> Pixels {
    cx.theme().radius * 0.8
}

pub fn radius_lg(cx: &App) -> Pixels {
    cx.theme().radius
}

pub fn radius_xl(cx: &App) -> Pixels {
    cx.theme().radius * 1.4
}

/// The corner of a small control, the size a toolbar's are
/// (`min(--radius-md, 12px)`): capped, so that the roundest setting does not
/// make a pill of something this low.
pub fn radius_control_sm(cx: &App) -> Pixels {
    radius_md(cx).min(px(12.))
}

/// The same for the smallest controls (`min(--radius-md, 10px)`).
pub fn radius_control_xs(cx: &App) -> Pixels {
    radius_md(cx).min(px(10.))
}

fn tokens(cx: &App) -> Tokens {
    let dark = cx.theme().is_dark();
    match cx.try_global::<Chosen>() {
        Some(chosen) if dark => chosen.dark,
        Some(chosen) => chosen.light,
        None => palette::tokens(&Look::default(), dark),
    }
}

fn solid(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// `amount` of one colour over the rest of another, as CSS `color-mix` in
/// sRGB does it.
pub fn mix(of: Hsla, amount: f32, over: Hsla) -> Hsla {
    let (of, over) = (Rgba::from(of), Rgba::from(over));
    let along = |from: f32, to: f32| to + (from - to) * amount;
    Rgba {
        r: along(of.r, over.r),
        g: along(of.g, over.g),
        b: along(of.b, over.b),
        a: along(of.a, over.a),
    }
    .into()
}

/// Puts the chosen [`Look`] into whichever theme is active. Call it after the
/// kit is initialised and after every change of mode, since a change loads
/// that mode's theme afresh.
pub fn apply(cx: &mut App) {
    let look = tokens(cx);
    let choice = chosen(cx);
    let dark = cx.theme().is_dark();
    let (background, foreground) = (look.background, look.foreground);
    let primary = look.primary;
    let secondary = look.secondary;
    let destructive = look.destructive;
    let muted_foreground = look.muted_foreground;
    let rem = rem(cx);
    let radius = rem * choice.roundness().radius();
    let family = family(choice.typeface());

    Theme::update(cx, |theme| {
        // Sizes. Everything in the interface is measured in rems.
        theme.font_size = px(rem);
        theme.sheet.margin_top = px(TITLE_BAR.0 * rem);
        // The kit's two radii are the web's `--radius-lg` and `--radius-xl`.
        theme.radius = px(radius);
        theme.radius_lg = px(radius * 1.4);
        theme.font_family = family;

        theme.background = background;
        theme.foreground = foreground;
        theme.border = look.border;
        theme.input = look.input;
        theme.ring = focus_line(&look);
        // The kit rings a focused control with a pale band outside its
        // tinted edge: two lines where neo-ui draws one. Without the band a
        // kit control wears its edge in the accent alone.
        theme.focus_ring = false;
        theme.caret = foreground;
        theme.selection = primary.opacity(0.25);
        theme.link = primary;
        theme.link_hover = mix(primary, 0.88, background);
        theme.link_active = mix(primary, 0.8, background);

        theme.primary = primary;
        theme.primary_hover = mix(primary, 0.88, background);
        theme.primary_active = mix(primary, 0.8, background);
        theme.primary_foreground = look.primary_foreground;
        theme.button_primary = theme.primary;
        theme.button_primary_hover = theme.primary_hover;
        theme.button_primary_active = theme.primary_active;
        theme.button_primary_foreground = theme.primary_foreground;

        theme.secondary = secondary;
        theme.secondary_hover = mix(foreground, 0.05, secondary);
        theme.secondary_active = mix(foreground, 0.09, secondary);
        theme.secondary_foreground = look.secondary_foreground;
        theme.button_secondary = theme.secondary;
        theme.button_secondary_hover = theme.secondary_hover;
        theme.button_secondary_active = theme.secondary_active;
        theme.button_secondary_foreground = theme.secondary_foreground;
        // The kit's plain button: the web interface's "outline" one.
        theme.button = if dark { look.input.alpha(0.05) } else { background };
        theme.button_hover = look.muted;
        theme.button_active = mix(foreground, 0.06, look.muted);
        theme.button_foreground = foreground;

        theme.muted = look.muted;
        theme.muted_foreground = muted_foreground;
        theme.accent = look.accent;
        theme.accent_foreground = look.accent_foreground;
        theme.popover = look.popover;
        theme.popover_foreground = foreground;
        theme.group_box = look.card;
        theme.group_box_foreground = foreground;
        // A shape that stands for what is loading, and the track a value
        // moves along (a progress bar's, a slider's): the text's colour, a
        // little of it over whatever it sits on, enough for the shape to
        // read at a glance.
        theme.skeleton = foreground.opacity(0.17);

        theme.danger = destructive;
        theme.danger_hover = mix(destructive, 0.88, background);
        theme.danger_active = mix(destructive, 0.8, background);
        theme.danger_foreground = look.destructive_foreground;
        theme.button_danger = theme.danger;
        theme.button_danger_hover = theme.danger_hover;
        theme.button_danger_active = theme.danger_active;
        theme.button_danger_foreground = look.destructive_foreground;

        theme.warning = look.warning;
        theme.warning_hover = mix(look.warning, 0.88, background);
        theme.warning_active = mix(look.warning, 0.8, background);
        theme.warning_foreground = look.warning_foreground;
        theme.button_warning = theme.warning;
        theme.button_warning_hover = theme.warning_hover;
        theme.button_warning_active = theme.warning_active;
        theme.button_warning_foreground = look.warning_foreground;

        theme.success = look.success;
        theme.success_hover = mix(look.success, 0.88, background);
        theme.success_active = mix(look.success, 0.8, background);
        theme.success_foreground = look.success_foreground;
        theme.button_success = theme.success;
        theme.button_success_hover = theme.success_hover;
        theme.button_success_active = theme.success_active;
        theme.button_success_foreground = look.success_foreground;

        // The chrome: the title bar and the sidebar are one surface.
        theme.sidebar = look.sidebar;
        theme.sidebar_foreground = look.sidebar_foreground;
        theme.sidebar_border = look.sidebar_border;
        theme.sidebar_accent = look.sidebar_accent;
        theme.sidebar_accent_foreground = look.sidebar_accent_foreground;
        theme.sidebar_primary = primary;
        theme.sidebar_primary_foreground = theme.primary_foreground;
        theme.title_bar = theme.sidebar;
        theme.title_bar_border = theme.sidebar;

        // Lists and tabs take the page's own tints instead of neutral greys.
        // (`theme.list` itself is the kit's list settings, not a colour.)
        theme.colors.list = background;
        theme.list_even = background;
        theme.list_head = look.muted;
        // A table's header row (a Markdown table's too) takes the same tint
        // as a list's, not the kit's neutral grey.
        theme.table_head = look.muted;
        theme.table_head_foreground = muted_foreground;
        theme.list_hover = look.muted;
        theme.list_active = look.accent;
        theme.list_active_border = primary.opacity(0.35);
        theme.tab_bar_segmented = look.muted;
        theme.tab_active = look.card;
        theme.tab_active_foreground = foreground;
        theme.tab_foreground = muted_foreground;
        theme.switch = off_track(&look);
        theme.progress_bar = primary;
        theme.slider_bar = primary;
        theme.scrollbar_thumb = muted_foreground.opacity(0.26);
        theme.scrollbar_thumb_hover = muted_foreground.opacity(0.48);
        theme.drag_border = primary;
        theme.drop_target = primary.opacity(0.15);

        // Code takes one set of colours wherever it is shown: a Markdown
        // code block, the kit's code editor, an app's own panel of code.
        let mut highlight = (*if dark {
            HighlightTheme::default_dark()
        } else {
            HighlightTheme::default_light()
        })
        .clone();
        highlight.name = "neo".into();
        highlight.style.syntax = code_colours(dark, primary, muted_foreground, &look);
        // The editor's own surfaces too: left alone, its line numbers stand on
        // the kit's neutral black or white, a strip beside the page's colour.
        highlight.style.editor_background = Some(background);
        highlight.style.editor_foreground = Some(foreground);
        highlight.style.editor_active_line = Some(look.muted);
        highlight.style.editor_line_number = Some(muted_foreground);
        highlight.style.editor_active_line_number = Some(foreground);
        theme.highlight_theme = std::sync::Arc::new(highlight);
    });
}

/// WCAG's contrast between two colours, from 1 to 21.
fn contrast(one: Hsla, other: Hsla) -> f32 {
    let luminance = |colour: Hsla| {
        let rgb = Rgba::from(colour);
        let lit = |part: f32| {
            if part <= 0.040_45 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lit(rgb.r) + 0.7152 * lit(rgb.g) + 0.0722 * lit(rgb.b)
    };
    let (one, other) = (luminance(one), luminance(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

/// How far code's colours stand from the block they sit on, at least:
/// WCAG's 4.5:1 for text.
const CODE_CONTRAST: f32 = 4.5;

/// `colour`, taken towards `ink` as little as it needs to read at
/// [`CODE_CONTRAST`] on `on`, with a little to spare for its rounding to
/// eight bits a channel.
fn readable(colour: Hsla, on: Hsla, ink: Hsla) -> Hsla {
    (0..=40)
        .map(|step| mix(ink, step as f32 / 40., colour))
        .find(|tried| contrast(*tried, on) >= CODE_CONTRAST + 0.05)
        .unwrap_or(ink)
}

/// `colour` in OKLab, where a distance reads as about as different anywhere
/// in the range: lightness, then the green–red and blue–yellow axes.
fn oklab(colour: Hsla) -> [f32; 3] {
    let colour = Rgba::from(colour);
    let linear = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (linear(colour.r), linear(colour.g), linear(colour.b));
    let l = (0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_99 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// How far apart two colours read, in OKLab.
fn apart(one: Hsla, other: Hsla) -> f32 {
    let (one, other) = (oklab(one), oklab(other));
    one.iter()
        .zip(other)
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f32>()
        .sqrt()
}

/// How far apart two colours of code are at least, in OKLab: any nearer and
/// a type reads as a keyword, or a string as a type.
const CODE_APART: f32 = 0.1;

/// How far a control's edge stands from what it sits on, at least: WCAG's
/// 3:1 for the parts of a control that say what it is.
const CONTROL_EDGE: f32 = 3.;

/// How much of the text's colour a switch that is off lays over what it sits
/// on, at most (under the pointer): its light fill.
const OFF_FILL: f32 = 0.08;

/// The outline and thumb of a switch that is off: the text's colour over the
/// page, as little of it as stands at [`CONTROL_EDGE`] against every surface
/// a switch sits on (the page, a card, a popover, the sidebar, a tint) and
/// against its own light fill over each.
fn off_track(look: &Tokens) -> Hsla {
    let surfaces = [
        look.background,
        look.card,
        look.popover,
        look.sidebar,
        look.muted,
    ];
    let filled = surfaces.map(|surface| mix(look.foreground, OFF_FILL, surface));
    (0..=40)
        .map(|step| mix(look.foreground, step as f32 / 40., look.background))
        .find(|tried| {
            surfaces
                .iter()
                .chain(&filled)
                .all(|surface| contrast(*tried, *surface) >= CONTROL_EDGE + 0.05)
        })
        .unwrap_or(look.foreground)
}

/// The focus line, a field's edge or the ring round any other control: the
/// accent, taken towards the text's colour as little as it needs to stand at
/// [`CONTROL_EDGE`] against every surface a control sits on (the page, a
/// card, a popover, the sidebar and title bar, a tint). It is the accent
/// itself in all but the palest accents on the warmest paper.
fn focus_line(look: &Tokens) -> Hsla {
    let surfaces = [
        look.background,
        look.card,
        look.popover,
        look.sidebar,
        mix(look.muted, look.muted.a, look.background),
    ];
    (0..=40)
        .map(|step| mix(look.foreground, step as f32 / 40., look.primary))
        .find(|tried| {
            surfaces
                .iter()
                .all(|surface| contrast(*tried, *surface) >= CONTROL_EDGE + 0.05)
        })
        .unwrap_or(look.foreground)
}

/// The colours code is set in, by what a run of it is: comments (quiet and
/// slanted), strings, numbers, keywords, type names (the accent) and calls,
/// each taken towards the text's colour as far as it needs to read on a
/// code block (`muted`), and each at least [`CODE_APART`] from the others. Everything else (names, operators, punctuation) is
/// the text's own colour. An app's own panels of code take them from the
/// theme's highlight theme by these names: `comment`, `string`, `number`,
/// `keyword`, `type` and `function`.
fn code_colours(dark: bool, primary: Hsla, muted_foreground: Hsla, look: &Tokens) -> SyntaxColors {
    let ink = |colour: Hsla| readable(colour, look.muted, look.foreground);
    let style = |colour: Hsla, italic: bool| -> Option<ThemeStyle> {
        let mut written = serde_json::json!({ "color": colour });
        if italic {
            written["font_style"] = "italic".into();
        }
        serde_json::from_value(written).ok()
    };
    let pick = |light: Hsla, on_dark: Hsla| ink(if dark { on_dark } else { light });
    // A type takes the accent; an accent with no colour of its own, which
    // would read as plain text, gives way to Neo's teal.
    let mut kind = ink(primary);
    if apart(kind, look.foreground) < CODE_APART {
        kind = pick(hsla(0.49, 0.8, 0.3, 1.), hsla(0.49, 0.6, 0.62, 1.));
    }
    // Each other kind of word has a hue of its own, and others to take
    // instead where the type's colour, or a kind's chosen before it, would
    // come too near: the first that clears them all, or else the clearest.
    let mut taken = vec![kind];
    let mut choose = |hues: &[f32], (sat, light): (f32, f32), (dark_sat, on_dark): (f32, f32)| {
        let tried = hues
            .iter()
            .map(|&hue| pick(hsla(hue, sat, light, 1.), hsla(hue, dark_sat, on_dark, 1.)));
        let room = |colour: &Hsla| {
            taken
                .iter()
                .map(|other| apart(*colour, *other))
                .fold(f32::MAX, f32::min)
        };
        let chosen = tried
            .clone()
            .find(|colour| room(colour) >= CODE_APART)
            .or_else(|| tried.max_by(|one, other| room(one).total_cmp(&room(other))))
            .unwrap_or(kind);
        taken.push(chosen);
        chosen
    };
    let keyword = choose(&[0.78, 0.9, 0.72], (0.5, 0.45), (0.55, 0.75));
    let call = choose(&[0.57, 0.63, 0.53, 0.68], (0.6, 0.38), (0.55, 0.7));
    let string = choose(&[0.36, 0.2, 0.93, 0.44], (0.55, 0.32), (0.45, 0.68));
    let number = choose(&[0.07, 0.99, 0.12], (0.75, 0.42), (0.7, 0.68));
    let comment = style(muted_foreground, true);
    let (string, number, keyword, kind, call) = (
        style(string, false),
        style(number, false),
        style(keyword, false),
        style(kind, false),
        style(call, false),
    );

    let mut colours = SyntaxColors::default();
    colours.comment = comment;
    colours.comment_doc = comment;
    colours.string = string;
    colours.string_escape = string;
    colours.string_regex = string;
    colours.string_special = string;
    colours.string_special_symbol = string;
    colours.text_literal = string;
    colours.link_uri = string;
    colours.number = number;
    colours.constant = number;
    // `true`, `false` and `self` are keywords, as an app's panels colour
    // them.
    colours.keyword = keyword;
    colours.boolean = keyword;
    colours.preproc = keyword;
    colours.variable_special = keyword;
    colours.tag = keyword;
    colours.title = keyword;
    colours.type_ = kind;
    colours.constructor = kind;
    colours.enum_ = kind;
    colours.variant = kind;
    // A function's name and a macro's, and an attribute: what is called.
    colours.function = call;
    colours.attribute = call;
    colours
}

/// What a card is filled with: a surface lifted off the page.
pub fn card(cx: &App) -> Hsla {
    tokens(cx).card
}

/// Needs attention, but fixable (`--warning` in `index.css`).
pub fn warning(cx: &App) -> Hsla {
    tokens(cx).warning
}

/// The six group colour swatches (`GROUP_COLOR_SWATCHES` in `InstanceLifecycleModals.tsx`),
/// each as `("#rrggbb", Hex, Hsla)`.
pub fn group_swatches() -> [(&'static str, Hex, Hsla); 6] {
    [
        ("#10b981", Hex::new(0x10, 0xb9, 0x81), solid(0x10b981)),
        ("#0ea5e9", Hex::new(0x0e, 0xa5, 0xe9), solid(0x0ea5e9)),
        ("#8b5cf6", Hex::new(0x8b, 0x5c, 0xf6), solid(0x8b5cf6)),
        ("#f59e0b", Hex::new(0xf5, 0x9e, 0x0b), solid(0xf59e0b)),
        ("#f43f5e", Hex::new(0xf4, 0x3f, 0x5e), solid(0xf43f5e)),
        ("#64748b", Hex::new(0x64, 0x74, 0x8b), solid(0x64748b)),
    ]
}

/// The three ambient aurora colours for the Home hero (`HomeHeroAurora` in `index.css`).
pub fn aurora_stops(cx: &App) -> [Hsla; 3] {
    let dark = cx.theme().is_dark();
    if chosen(cx).accent() == Accent::Neo {
        let run = brand_run();
        if dark {
            [run[1].0.opacity(0.14), run[2].0.opacity(0.11), run[3].0.opacity(0.13)]
        } else {
            [run[1].0.opacity(0.18), run[2].0.opacity(0.14), run[3].0.opacity(0.16)]
        }
    } else {
        let primary = cx.theme().primary;
        if dark {
            [primary.opacity(0.15), primary.opacity(0.11), primary.opacity(0.17)]
        } else {
            [primary.opacity(0.20), primary.opacity(0.15), primary.opacity(0.22)]
        }
    }
}

/// Opacity of the theme sidebar tint painted over native Windows 11 Mica.
///
/// Windows 11 Mica (`DWMSBT_MAINWINDOW`) is already a softly wallpaper-tinted
/// system material (~92% tinted surface). Higher `strength_pct` (`10..=80`,
/// default `40`) lets more native Mica shine through:
/// - `80%` (maximum Mica strength) -> `0.00` (100% pure native Windows 11 Mica)
/// - `40%` (default strength) -> `0.28` (clear Mica with a soft theme tint)
/// - `10%` (subtle Mica strength) -> `0.49` (gentle Mica under theme chrome)
pub fn mica_tint_alpha(strength_pct: u8) -> f32 {
    let clamped = strength_pct.clamp(BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX);
    (f32::from(BACKDROP_STRENGTH_MAX.saturating_sub(clamped)) * 0.007).clamp(0.0, 1.0)
}

/// Chrome tint over Windows 11 Mica, preserving a subtle [`Tone`]-aware tint
/// floor when a non-neutral surface tone is active and staying crystal clear
/// under [`Tone::Neutral`] or [`Mode::Black`].
pub fn mica_chrome_fill(strength_pct: u8, cx: &App) -> Hsla {
    backdrop_chrome_fill(BackdropKind::Mica, strength_pct, cx)
}

/// Opacity of the theme chrome tint painted over a native Windows 11 DWM material
/// (`Mica`, `MicaAlt`, or `Acrylic`) under a neutral surface tone. Higher
/// `strength_pct` (`10..=80`, default `40`) lets more of the native DWM surface
/// show through (`80%` -> `0.00` pure native material).
pub fn backdrop_tint_alpha(kind: BackdropKind, strength_pct: u8) -> f32 {
    let clamped = strength_pct.clamp(BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX);
    let remaining = f32::from(BACKDROP_STRENGTH_MAX.saturating_sub(clamped));
    match kind {
        BackdropKind::Mica | BackdropKind::MicaAlt => (remaining * 0.007).clamp(0.0, 1.0),
        // Acrylic benefits from a slightly lighter tint veil so live frosted blur reads crisply.
        BackdropKind::Acrylic => (remaining * 0.006).clamp(0.0, 1.0),
        BackdropKind::None | BackdropKind::Image => 1.0,
    }
}

/// Returns `true` when both a non-[`BackdropKind::None`] window backdrop and a
/// non-[`Tone::Neutral`] surface tone are active simultaneously.
///
/// Settings UI uses this to show the calm blending caption
/// (`common.appearance.backdrop.tone_blend_note`) without blocking the user.
pub const fn backdrop_tone_conflict_hint(kind: BackdropKind, tone: Tone) -> bool {
    !matches!(kind, BackdropKind::None) && !matches!(tone, Tone::Neutral)
}

/// Tone-aware chrome tint floor so non-neutral surface tones (`Warm`, `Navy`,
/// `Custom`, and accent-tinted `Auto`) keep a cohesive colour presence over
/// translucent backdrops instead of dropping to `0.0` at `80%` strength, while
/// [`Tone::Neutral`] and [`Mode::Black`] remain crystal clear.
fn tone_chrome_floor(kind: BackdropKind, tone: Tone, mode: Mode) -> f32 {
    if mode == Mode::Black || tone == Tone::Neutral {
        return 0.0;
    }
    match (kind, tone) {
        (BackdropKind::None, _) | (_, Tone::Neutral) => 0.0,
        (BackdropKind::Mica | BackdropKind::MicaAlt, Tone::Auto) => 0.14,
        (BackdropKind::Mica | BackdropKind::MicaAlt, Tone::Warm | Tone::Navy | Tone::Custom) => 0.24,
        (BackdropKind::Acrylic, Tone::Auto) => 0.12,
        (BackdropKind::Acrylic, Tone::Warm | Tone::Navy | Tone::Custom) => 0.20,
        (BackdropKind::Image, Tone::Auto) => 0.08,
        (BackdropKind::Image, Tone::Warm | Tone::Navy | Tone::Custom) => 0.16,
    }
}

/// Pure tone-aware opacity for window chrome (`titlebar` + `sidebar`) painted
/// over `kind` at `strength_pct` (`10..=80`).
///
/// - Under [`Tone::Neutral`] or [`Mode::Black`], native DWM materials match
///   [`backdrop_tint_alpha`] verbatim (reaching `0.0` pure glass at `80%`).
/// - Under non-neutral tones (`Auto`, `Warm`, `Navy`, `Custom`), Porter-Duff
///   composition with a subtle tone floor keeps the chosen surface tone visible
///   and harmonized with the main content surface across the entire `10..=80%`
///   range while remaining strictly monotonic.
pub fn backdrop_chrome_alpha(
    kind: BackdropKind,
    strength_pct: u8,
    tone: Tone,
    mode: Mode,
) -> f32 {
    let clamped = strength_pct.clamp(BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX);
    let base = match kind {
        BackdropKind::None => return 1.0,
        BackdropKind::Mica | BackdropKind::MicaAlt | BackdropKind::Acrylic => {
            backdrop_tint_alpha(kind, clamped)
        }
        BackdropKind::Image => (1.0 - (f32::from(clamped) / 100.0) * 0.62).clamp(0.28, 0.96),
    };
    let floor = tone_chrome_floor(kind, tone, mode);
    (floor + (1.0 - floor) * base).clamp(0.0, 1.0)
}

/// Pure tone-aware opacity for the main content page surface when `kind` is
/// active at `strength_pct` (`10..=80`).
///
/// Returns `1.0` (fully opaque) for [`BackdropKind::None`], and a calibrated
/// WCAG AA-safe translucency (`0.90..=0.98`) for `Mica`, `MicaAlt`, `Acrylic`,
/// and `Image` so the transition between translucent chrome and the main page
/// never looks abrupt or muddy while keeping foreground and muted text crisp.
pub fn backdrop_page_alpha(
    kind: BackdropKind,
    strength_pct: u8,
    tone: Tone,
    mode: Mode,
) -> f32 {
    if kind == BackdropKind::None {
        return 1.0;
    }
    let clamped = strength_pct.clamp(BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX);
    let span = f32::from(BACKDROP_STRENGTH_MAX - BACKDROP_STRENGTH_MIN);
    let frac = (f32::from(clamped - BACKDROP_STRENGTH_MIN) / span).clamp(0.0, 1.0);
    let strong_surface =
        mode == Mode::Black || matches!(tone, Tone::Warm | Tone::Navy | Tone::Custom);
    let (at_min, at_max) = match (kind, strong_surface) {
        (BackdropKind::Mica | BackdropKind::MicaAlt, false) => (0.97, 0.90),
        (BackdropKind::Mica | BackdropKind::MicaAlt, true) => (0.98, 0.93),
        (BackdropKind::Acrylic, false) => (0.97, 0.92),
        (BackdropKind::Acrylic, true) => (0.98, 0.94),
        (BackdropKind::Image, false) => (0.97, 0.92),
        (BackdropKind::Image, true) => (0.98, 0.94),
        (BackdropKind::None, _) => (1.0, 1.0),
    };
    (at_min + (at_max - at_min) * frac).clamp(0.90, 1.0)
}

/// Chrome tint (`titlebar` + `sidebar`) over `kind` at `strength` (`10..=80`),
/// preserving a subtle [`Tone`]-aware tint floor when `Tone != Tone::Neutral`
/// while keeping pure native Mica/Acrylic crystal clear under [`Tone::Neutral`].
pub fn backdrop_chrome_fill(kind: BackdropKind, strength: u8, cx: &App) -> Hsla {
    let choice = chosen(cx);
    let alpha = backdrop_chrome_alpha(kind, strength, choice.tone(), choice.mode());
    cx.theme().sidebar.opacity(alpha)
}

/// Main content page surface fill harmonized with `kind` at `strength`
/// (`10..=80`). Returns clean opaque `theme.background` for [`BackdropKind::None`],
/// and a calibrated WCAG AA-safe harmonious surface for `Mica`, `MicaAlt`,
/// `Acrylic`, and `Image`.
pub fn backdrop_page_fill(kind: BackdropKind, strength: u8, cx: &App) -> Hsla {
    if kind == BackdropKind::None {
        return cx.theme().background;
    }
    let choice = chosen(cx);
    let alpha = backdrop_page_alpha(kind, strength, choice.tone(), choice.mode());
    cx.theme().background.opacity(alpha)
}

/// What the chrome (title bar, sidebar) shows under the pointer: its accent,
/// let through at 70%.
pub fn chrome_hover(cx: &App) -> Hsla {
    cx.theme().sidebar_accent.opacity(0.7)
}

/// The colours of what is drawn on top of a picture: the same in either
/// mode, since the picture is what they have to be read against.
pub struct OnPicture {
    text: Hsla,
    quiet_text: Hsla,
    border: Hsla,
    fill: Hsla,
    fill_hover: Hsla,
    fill_active: Hsla,
}

impl OnPicture {
    pub fn text(&self) -> Hsla {
        self.text
    }

    /// Secondary text: a little of the picture shows through.
    pub fn quiet_text(&self) -> Hsla {
        self.quiet_text
    }

    pub fn border(&self) -> Hsla {
        self.border
    }

    /// The fill of a control laid over the picture.
    pub fn fill(&self) -> Hsla {
        self.fill
    }

    pub fn fill_hover(&self) -> Hsla {
        self.fill_hover
    }

    pub fn fill_active(&self) -> Hsla {
        self.fill_active
    }
}

/// The plate a server's own message (its MOTD) is shown on, and the colour
/// of what the message does not colour itself. The message is written for
/// the game's dark screen, in the game's colours, so the plate is dark in
/// either theme.
pub fn server_message() -> (Hsla, Hsla) {
    (solid(0x111214), solid(0xe4e4e7))
}

/// A colour that comes with what is shown rather than from the theme, such
/// as one a server's message asks for: `#rrggbb`.
pub fn colour_named(hex: &str) -> Option<Hsla> {
    let digits = hex.trim().strip_prefix('#')?;
    if digits.len() != 6 {
        return None;
    }
    u32::from_str_radix(digits, 16).ok().map(solid)
}

/// What dims the window behind something laid over it, such as a drawer.
pub fn scrim() -> Hsla {
    solid(0x000000).opacity(0.25)
}

pub fn on_picture() -> OnPicture {
    let white = solid(0xffffff);
    let black = solid(0x000000);
    OnPicture {
        text: white,
        quiet_text: white.opacity(0.9),
        border: white.opacity(0.35),
        fill: black.opacity(0.4),
        fill_hover: black.opacity(0.55),
        fill_active: black.opacity(0.65),
    }
}

/// The shade laid over a picture that text sits on: a little at the top,
/// none a third of the way down, most at the foot. Each with where it stands,
/// from 0 at the top to 1 at the foot.
pub fn picture_shade() -> [(Hsla, f32); 3] {
    let shade = solid(0x08181c);
    [(shade.opacity(0.3), 0.), (shade.opacity(0.), 0.34), (shade.opacity(0.8), 1.)]
}

/// The brand's own colours, from sky blue to green, as the logo and a
/// picture drawn for an instance that has none run through them: each with
/// where it stands along the way.
pub fn brand_run() -> [(Hsla, f32); 4] {
    [
        (solid(0x8ce6ff), 0.),
        (solid(0x3dd5ff), 0.24),
        (solid(0x5fdfcb), 0.6),
        (solid(0xa3ea6e), 1.),
    ]
}

/// The web interface's type sizes that the kit's own scale has no step for.
pub trait TypeScale: Styled + Sized {
    /// The small size: captions, counts, second lines.
    fn text_caption(self) -> Self {
        self.text_size(CAPTION).line_height(rems(1.2))
    }
}

impl<T: Styled> TypeScale for T {}

/// The small type size (the web interface's `--text-xs`): second lines and
/// counts.
pub const CAPTION: Rems = Rems(0.8125);
/// The type size controls and labels are written in (`--text-sm`).
pub const BODY: Rems = Rems(0.8824);
/// The type size of a heading over a group of fields or a section
/// (`--text-base`); `neo_ui::chrome::SectionHeader` writes its title in it.
pub const HEADING: Rems = Rems(1.);

#[cfg(test)]
mod tests {
    use super::*;

    /// The kinds of word in a code block keep colours apart from each other
    /// and from the text in every look: a type, which takes the accent, never
    /// reads as a keyword, a string or a call.
    #[test]
    fn code_colours_stay_apart_in_every_look() {
        let mut nearest = (f32::MAX, String::new());
        for &mode in Mode::ALL {
            for &accent in Accent::ALL {
                for &tone in Tone::ALL {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    let tokens = palette::tokens(&look, mode.is_dark());
                    let code = code_colours(
                        mode.is_dark(),
                        tokens.primary,
                        tokens.muted_foreground,
                        &tokens,
                    );
                    let colour = |style: &Option<ThemeStyle>| {
                        style
                            .as_ref()
                            .and_then(|style| style.color)
                            .expect("coloured")
                    };
                    let kinds = [
                        ("string", colour(&code.string)),
                        ("number", colour(&code.number)),
                        ("keyword", colour(&code.keyword)),
                        ("type", colour(&code.type_)),
                        ("function", colour(&code.function)),
                        ("text", tokens.foreground),
                    ];
                    for (ix, (one, a)) in kinds.iter().enumerate() {
                        for (other, b) in &kinds[ix + 1..] {
                            let far = apart(*a, *b);
                            if far < nearest.0 {
                                let what =
                                    format!("{one} and {other}, {mode:?} {accent:?} {tone:?}");
                                nearest = (far, what);
                            }
                        }
                    }
                }
            }
        }
        eprintln!("nearest code colours {:.3} apart: {}", nearest.0, nearest.1);
        assert!(
            nearest.0 >= CODE_APART,
            "{} apart: {}",
            nearest.0,
            nearest.1
        );
    }

    #[test]
    fn mica_tint_alpha_is_translucent_monotonic_and_pure_at_max_strength() {
        let min_strength_alpha = mica_tint_alpha(BACKDROP_STRENGTH_MIN);
        let default_alpha = mica_tint_alpha(BACKDROP_STRENGTH_DEFAULT);
        let max_strength_alpha = mica_tint_alpha(BACKDROP_STRENGTH_MAX);

        // Out-of-range inputs clamp cleanly to the [10, 80] domain.
        assert_eq!(mica_tint_alpha(0), min_strength_alpha);
        assert_eq!(mica_tint_alpha(100), max_strength_alpha);

        // Max strength lets 100% native Windows 11 Mica show through.
        assert_eq!(max_strength_alpha, 0.0);
        // Default strength (40%) keeps a light theme tint without washing out Mica.
        assert!(
            (default_alpha - 0.28).abs() < 1e-5,
            "unexpected default mica tint alpha: {default_alpha}"
        );
        // Even minimum strength stays genuinely translucent (< 0.55).
        assert!(
            min_strength_alpha < 0.55 && min_strength_alpha > default_alpha,
            "unexpected min-strength mica tint alpha: {min_strength_alpha}"
        );

        // Strictly decreasing tint alpha as Mica strength increases.
        let mut prev = mica_tint_alpha(BACKDROP_STRENGTH_MIN);
        for strength in (BACKDROP_STRENGTH_MIN + 1)..=BACKDROP_STRENGTH_MAX {
            let next = mica_tint_alpha(strength);
            assert!(
                next < prev,
                "expected mica_tint_alpha({strength})={next} < previous {prev}"
            );
            prev = next;
        }

        // Mica Alt matches Mica tint curve; Acrylic stays slightly clearer and still reaches 0.0 at 80%.
        assert_eq!(
            backdrop_tint_alpha(BackdropKind::MicaAlt, BACKDROP_STRENGTH_DEFAULT),
            backdrop_tint_alpha(BackdropKind::Mica, BACKDROP_STRENGTH_DEFAULT)
        );
        let acrylic_default = backdrop_tint_alpha(BackdropKind::Acrylic, BACKDROP_STRENGTH_DEFAULT);
        assert!(acrylic_default > 0.15 && acrylic_default < default_alpha);
        assert_eq!(
            backdrop_tint_alpha(BackdropKind::Acrylic, BACKDROP_STRENGTH_MAX),
            0.0
        );
        assert_eq!(
            backdrop_tint_alpha(BackdropKind::None, BACKDROP_STRENGTH_DEFAULT),
            1.0
        );
        assert_eq!(BackdropKind::named("mica_alt"), Some(BackdropKind::MicaAlt));
        assert_eq!(BackdropKind::named("acrylic"), Some(BackdropKind::Acrylic));
    }

    #[test]
    fn backdrop_tone_conflict_hint_flags_only_non_none_backdrop_with_non_neutral_tone() {
        for &tone in Tone::ALL {
            assert!(
                !backdrop_tone_conflict_hint(BackdropKind::None, tone),
                "solid backdrop never conflicts with tone {tone:?}"
            );
        }
        for &kind in BackdropKind::ALL {
            assert!(
                !backdrop_tone_conflict_hint(kind, Tone::Neutral),
                "neutral tone never conflicts with backdrop {kind:?}"
            );
        }
        for kind in [
            BackdropKind::Mica,
            BackdropKind::MicaAlt,
            BackdropKind::Acrylic,
            BackdropKind::Image,
        ] {
            for tone in [Tone::Auto, Tone::Warm, Tone::Navy, Tone::Custom] {
                assert!(
                    backdrop_tone_conflict_hint(kind, tone),
                    "expected conflict hint for {kind:?} + {tone:?}"
                );
            }
        }
    }

    #[test]
    fn backdrop_chrome_alpha_keeps_neutral_crystal_clear_and_preserves_colored_tone_floor() {
        for &tone in Tone::ALL {
            for &mode in Mode::ALL {
                assert_eq!(
                    backdrop_chrome_alpha(BackdropKind::None, BACKDROP_STRENGTH_MAX, tone, mode),
                    1.0
                );
            }
        }

        // Neutral and OLED Black keep pure native Mica/MicaAlt/Acrylic at 80% strength.
        for kind in [BackdropKind::Mica, BackdropKind::MicaAlt, BackdropKind::Acrylic] {
            for &(tone, mode) in &[
                (Tone::Neutral, Mode::Light),
                (Tone::Neutral, Mode::Dark),
                (Tone::Warm, Mode::Black),
                (Tone::Custom, Mode::Black),
            ] {
                assert_eq!(
                    backdrop_chrome_alpha(kind, BACKDROP_STRENGTH_MAX, tone, mode),
                    0.0,
                    "expected pure glass for {kind:?} under ({tone:?}, {mode:?})"
                );
                assert_eq!(
                    backdrop_chrome_alpha(kind, BACKDROP_STRENGTH_DEFAULT, tone, mode),
                    backdrop_tint_alpha(kind, BACKDROP_STRENGTH_DEFAULT)
                );
            }
        }

        // Colored tones retain a non-zero tint floor even at 80% strength and stay strictly monotonic.
        for kind in [
            BackdropKind::Mica,
            BackdropKind::MicaAlt,
            BackdropKind::Acrylic,
            BackdropKind::Image,
        ] {
            for mode in [Mode::Light, Mode::Dark] {
                let neutral_max = backdrop_chrome_alpha(kind, BACKDROP_STRENGTH_MAX, Tone::Neutral, mode);
                let auto_max = backdrop_chrome_alpha(kind, BACKDROP_STRENGTH_MAX, Tone::Auto, mode);
                let warm_max = backdrop_chrome_alpha(kind, BACKDROP_STRENGTH_MAX, Tone::Warm, mode);
                let navy_max = backdrop_chrome_alpha(kind, BACKDROP_STRENGTH_MAX, Tone::Navy, mode);
                let custom_max = backdrop_chrome_alpha(kind, BACKDROP_STRENGTH_MAX, Tone::Custom, mode);

                assert!(
                    auto_max > neutral_max,
                    "Auto tone must preserve subtle tint floor over Neutral for {kind:?}"
                );
                assert!(
                    warm_max > auto_max && warm_max == navy_max && warm_max == custom_max,
                    "Explicit chromatic tones must preserve stronger tint floor for {kind:?}"
                );
                if kind.is_windows_material() {
                    let min_warm = backdrop_chrome_alpha(kind, BACKDROP_STRENGTH_MIN, Tone::Warm, mode);
                    assert!(
                        min_warm < 0.65 && warm_max >= 0.18,
                        "Win11 material {kind:?} under Warm must remain both tinted and translucent: min={min_warm}, max={warm_max}"
                    );
                }

                // Strictly monotonically decreasing from strength 10% to 80%.
                for tone in [Tone::Neutral, Tone::Auto, Tone::Warm, Tone::Navy, Tone::Custom] {
                    let mut prev = backdrop_chrome_alpha(kind, BACKDROP_STRENGTH_MIN, tone, mode);
                    for strength in (BACKDROP_STRENGTH_MIN + 1)..=BACKDROP_STRENGTH_MAX {
                        let next = backdrop_chrome_alpha(kind, strength, tone, mode);
                        assert!(
                            next < prev,
                            "expected monotonic decrease for {kind:?}/{tone:?}/{mode:?} at {strength}%: {next} < {prev}"
                        );
                        prev = next;
                    }
                }
            }
        }
    }

    #[test]
    fn backdrop_page_alpha_preserves_wcag_aa_contrast_across_all_tones_and_backdrops() {
        let luminance = |rgb: Rgba| {
            let lin = |c: f32| {
                let c = c.clamp(0.0, 1.0);
                if c <= 0.040_45 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * lin(rgb.r) + 0.7152 * lin(rgb.g) + 0.0722 * lin(rgb.b)
        };
        let contrast = |a: Rgba, b: Rgba| {
            let (la, lb) = (luminance(a), luminance(b));
            (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
        };
        let composite_over = |fg: Hsla, alpha: f32, bg: Rgba| {
            let f = Rgba::from(fg);
            Rgba {
                r: f.r * alpha + bg.r * (1.0 - alpha),
                g: f.g * alpha + bg.g * (1.0 - alpha),
                b: f.b * alpha + bg.b * (1.0 - alpha),
                a: 1.0,
            }
        };

        // BackdropKind::None is always 100% opaque.
        for &tone in Tone::ALL {
            for &mode in Mode::ALL {
                assert_eq!(backdrop_page_alpha(BackdropKind::None, 80, tone, mode), 1.0);
            }
        }

        // Simulated worst-case surface behind the page (light mode over dark wallpaper,
        // dark mode over bright frosted Win11 Acrylic ~#525252).
        let dark_underlay = Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        let bright_dark_acrylic_underlay = Rgba {
            r: 0.32,
            g: 0.32,
            b: 0.32,
            a: 1.0,
        };

        for (mode, dark) in [(Mode::Light, false), (Mode::Dark, true), (Mode::Black, true)] {
            for accent in [Accent::Neo, Accent::Mono, Accent::Emerald, Accent::Amber, Accent::Sky] {
                for tone in [Tone::Auto, Tone::Neutral, Tone::Warm, Tone::Navy, Tone::Custom] {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone)
                        .keeping_custom_tone(Hex::new(0x5b, 0x7f, 0xd6));
                    let tok = palette::tokens(&look, dark);
                    let worst_underlay = if dark {
                        bright_dark_acrylic_underlay
                    } else {
                        dark_underlay
                    };
                    for kind in [
                        BackdropKind::Mica,
                        BackdropKind::MicaAlt,
                        BackdropKind::Acrylic,
                        BackdropKind::Image,
                    ] {
                        let a_min = backdrop_page_alpha(kind, BACKDROP_STRENGTH_MIN, tone, mode);
                        let a_max = backdrop_page_alpha(kind, BACKDROP_STRENGTH_MAX, tone, mode);
                        assert!(a_min > a_max && a_max >= 0.90 && a_min <= 0.99);

                        let effective_page = composite_over(tok.background, a_max, worst_underlay);
                        let fg_ratio = contrast(Rgba::from(tok.foreground), effective_page);
                        let muted_ratio = contrast(Rgba::from(tok.muted_foreground), effective_page);
                        assert!(
                            fg_ratio >= 7.0,
                            "foreground contrast too low ({fg_ratio:.2}:1) for {mode:?}/{accent:?}/{tone:?}/{kind:?}"
                        );
                        assert!(
                            muted_ratio >= 4.5,
                            "muted_foreground contrast failed WCAG AA ({muted_ratio:.2}:1) for {mode:?}/{accent:?}/{tone:?}/{kind:?}"
                        );
                    }
                }
            }
        }
    }
}
