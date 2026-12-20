// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What a user can choose of the look (the web interface's 设置 → 外观), and
//! the names each choice is kept under. The names are the web interface's
//! own, so that what one of the two interfaces stores the other can read.

use gpui_kit::SharedString;

/// A choice of a few, each with the name it is stored under.
macro_rules! choices {
    ($(#[$about:meta])* $name:ident { $($(#[$each:meta])* $choice:ident = $id:literal),+ $(,)? }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub enum $name {
            $($(#[$each])* $choice),+
        }

        impl $name {
            /// Every choice, in the order the settings show them.
            pub const ALL: &'static [Self] = &[$(Self::$choice),+];

            /// The name this choice is stored under.
            pub fn id(self) -> &'static str {
                match self {
                    $(Self::$choice => $id),+
                }
            }

            /// The choice stored under `id`, if it is one.
            pub fn named(id: &str) -> Option<Self> {
                match id {
                    $($id => Some(Self::$choice),)+
                    _ => None,
                }
            }
        }
    };
}

choices! {
    /// Light, dark, or the dark that is black itself (for OLED screens).
    Mode {
        #[default]
        Light = "light",
        Dark = "dark",
        Black = "black",
    }
}

impl Mode {
    pub fn is_dark(self) -> bool {
        self != Mode::Light
    }
}

choices! {
    /// The colour of what is pressed and what is chosen.
    Accent {
        #[default]
        Neo = "neo",
        Mono = "mono",
        Emerald = "emerald",
        Sky = "sky",
        Violet = "violet",
        Amber = "amber",
        Rose = "rose",
        /// A colour of the user's own (see [`Look::custom_accent`]).
        Custom = "custom",
    }
}

impl Accent {
    /// The ready-made ones, in the order the settings show them.
    pub const PRESETS: &'static [Self] = &[
        Self::Neo,
        Self::Mono,
        Self::Emerald,
        Self::Sky,
        Self::Violet,
        Self::Amber,
        Self::Rose,
    ];
}

choices! {
    /// The colour the surfaces lean to. `Auto` leaves that to the accent.
    Tone {
        #[default]
        Auto = "auto",
        Neutral = "neutral",
        Warm = "warm",
        Navy = "navy",
        /// Towards a colour of the user's own (see [`Look::custom_tone`]).
        Custom = "custom",
    }
}

impl Tone {
    /// The ready-made ones, in the order the settings show them.
    pub const PRESETS: &'static [Self] = &[Self::Auto, Self::Neutral, Self::Warm, Self::Navy];
}

/// A colour as its user picked or wrote it: `#rrggbb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hex {
    red: u8,
    green: u8,
    blue: u8,
}

impl Hex {
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    /// `#rgb` or `#rrggbb`, the `#` optional, in either case.
    pub fn written(text: &str) -> Option<Self> {
        let digits = text.trim().trim_start_matches('#');
        if !digits.chars().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        let part = |from: usize, len: usize| u8::from_str_radix(&digits[from..from + len], 16).ok();
        match digits.len() {
            3 => Some(Self::new(part(0, 1)? * 17, part(1, 1)? * 17, part(2, 1)? * 17)),
            6 => Some(Self::new(part(0, 2)?, part(2, 2)?, part(4, 2)?)),
            _ => None,
        }
    }

    /// As `#rrggbb`, in lower case.
    pub fn text(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.red, self.green, self.blue)
    }

    /// Red, green and blue, each from 0 to 1.
    pub fn parts(self) -> [f32; 3] {
        [
            f32::from(self.red) / 255.,
            f32::from(self.green) / 255.,
            f32::from(self.blue) / 255.,
        ]
    }

    /// From red, green and blue, each from 0 to 1.
    pub fn from_parts(parts: [f32; 3]) -> Self {
        let part = |value: f32| (value.clamp(0., 1.) * 255.).round() as u8;
        Self::new(part(parts[0]), part(parts[1]), part(parts[2]))
    }

    /// From a hue in degrees, and how saturated and how bright it is, each
    /// from 0 to 1: the three a colour picker is moved along.
    pub fn from_hsv(hue: f32, saturation: f32, value: f32) -> Self {
        let hue = hue.rem_euclid(360.);
        let chroma = value * saturation;
        let second = chroma * (1. - ((hue / 60.) % 2. - 1.).abs());
        let (red, green, blue) = match hue {
            hue if hue < 60. => (chroma, second, 0.),
            hue if hue < 120. => (second, chroma, 0.),
            hue if hue < 180. => (0., chroma, second),
            hue if hue < 240. => (0., second, chroma),
            hue if hue < 300. => (second, 0., chroma),
            _ => (chroma, 0., second),
        };
        let lift = value - chroma;
        Self::from_parts([red + lift, green + lift, blue + lift])
    }

    /// The hue in degrees, the saturation and the brightness.
    pub fn hsv(self) -> (f32, f32, f32) {
        let [red, green, blue] = self.parts();
        let most = red.max(green).max(blue);
        let spread = most - red.min(green).min(blue);
        let hue = if spread <= 0. {
            0.
        } else if most == red {
            60. * ((green - blue) / spread).rem_euclid(6.)
        } else if most == green {
            60. * ((blue - red) / spread + 2.)
        } else {
            60. * ((red - green) / spread + 4.)
        };
        (hue, if most <= 0. { 0. } else { spread / most }, most)
    }
}

choices! {
    /// How round corners are.
    Roundness {
        Sharp = "sharp",
        #[default]
        Standard = "standard",
        Round = "round",
    }
}

impl Roundness {
    /// The one radius every corner is a part of (`--radius`), in rems.
    pub(crate) fn radius(self) -> f32 {
        match self {
            Roundness::Sharp => 0.3125,
            Roundness::Standard => 0.625,
            Roundness::Round => 0.875,
        }
    }
}

choices! {
    /// How large the whole interface is: everything in it is measured in
    /// rems, and this is the size of one. (The stored names are older than
    /// what the settings call them: "comfortable" is the standard size, and
    /// "standard" the one below it.)
    Scale {
        Compact = "compact",
        Small = "standard",
        #[default]
        Standard = "comfortable",
        Large = "large",
    }
}

impl Scale {
    /// One rem, in pixels.
    pub(crate) fn rem(self) -> f32 {
        match self {
            Scale::Compact => 15.,
            Scale::Small => 16.,
            Scale::Standard => 17.,
            Scale::Large => 18.,
        }
    }
}

choices! {
    /// How much moves. `Full` still gives way to the system's own setting.
    Motion {
        #[default]
        Full = "full",
        /// Nothing travels; what appears still fades in.
        Reduced = "reduced",
        /// Nothing fades either.
        Off = "off",
    }
}

choices! {
    /// How close the rows of a list are.
    Density {
        Compact = "compact",
        #[default]
        Standard = "standard",
        Roomy = "roomy",
    }
}

choices! {
    /// What shows behind the window's chrome (title bar and sidebar).
    BackdropKind {
        #[default]
        None = "none",
        Image = "image",
        Mica = "mica",
        MicaAlt = "mica_alt",
        Acrylic = "acrylic",
    }
}

impl BackdropKind {
    /// Whether this backdrop uses a native Windows 11 DWM translucent material.
    pub const fn is_windows_material(self) -> bool {
        matches!(self, Self::Mica | Self::MicaAlt | Self::Acrylic)
    }

    /// Whether this backdrop requires Windows 11 22H2+ (`build >= 22621`, `DWMWA_SYSTEMBACKDROP_TYPE`).
    pub const fn requires_win11_22h2(self) -> bool {
        matches!(self, Self::MicaAlt | Self::Acrylic)
    }
}

pub const BACKDROP_STRENGTH_MIN: u8 = 10;
pub const BACKDROP_STRENGTH_MAX: u8 = 80;
pub const BACKDROP_STRENGTH_DEFAULT: u8 = 40;

pub const BACKDROP_BLUR_MIN: u8 = 0;
pub const BACKDROP_BLUR_MAX: u8 = 32;
pub const BACKDROP_BLUR_DEFAULT: u8 = 8;

impl Density {
    /// What a list's own spacing is multiplied by (`--spacing` inside a
    /// table or a list, in the web interface).
    pub fn scale(self) -> f32 {
        match self {
            Density::Compact => 0.86,
            Density::Standard => 1.,
            Density::Roomy => 1.16,
        }
    }
}

/// What the interface is written in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Typeface {
    /// The web interface's own face for Chinese.
    #[default]
    Bundled,
    /// The system's.
    System,
    /// One the user named, by its family name.
    Named(SharedString),
}

/// The whole look, as chosen.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    mode: Mode,
    accent: Accent,
    /// The accent of the user's own. It is kept while a ready-made one is
    /// on, to come back to.
    custom_accent: Hex,
    tone: Tone,
    /// The colour the surfaces lean to under [`Tone::Custom`]; kept likewise.
    custom_tone: Hex,
    roundness: Roundness,
    scale: Scale,
    typeface: Typeface,
    motion: Motion,
    density: Density,
    backdrop_kind: BackdropKind,
    /// The picture for [`BackdropKind::Image`], kept while another kind is on.
    backdrop_path: SharedString,
    /// How much of the picture (or Mica) shows through the chrome, 10..=80 (%).
    backdrop_strength: u8,
    /// How far the picture is blurred, `BACKDROP_BLUR_MIN..=BACKDROP_BLUR_MAX` (0..=32 px).
    backdrop_blur: u8,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            mode: Mode::default(),
            accent: Accent::default(),
            custom_accent: Hex::new(0x63, 0x66, 0xf1),
            tone: Tone::default(),
            custom_tone: Hex::new(0x5b, 0x7f, 0xd6),
            roundness: Roundness::default(),
            scale: Scale::default(),
            typeface: Typeface::default(),
            motion: Motion::default(),
            density: Density::default(),
            backdrop_kind: BackdropKind::default(),
            backdrop_path: SharedString::default(),
            backdrop_strength: BACKDROP_STRENGTH_DEFAULT,
            backdrop_blur: BACKDROP_BLUR_DEFAULT,
        }
    }
}

impl Look {
    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn accent(&self) -> Accent {
        self.accent
    }

    pub fn custom_accent(&self) -> Hex {
        self.custom_accent
    }

    pub fn tone(&self) -> Tone {
        self.tone
    }

    pub fn custom_tone(&self) -> Hex {
        self.custom_tone
    }

    pub fn density(&self) -> Density {
        self.density
    }

    /// Whether this and `other` are the same theme: everything a theme
    /// records (light or dark, the accent, the tone, the corners, the
    /// typeface). The size, how much moves and how close the rows are do not
    /// make a theme, and a colour of the user's own counts only while on.
    pub fn same_theme(&self, other: &Look) -> bool {
        self.mode == other.mode
            && self.accent == other.accent
            && (self.accent != Accent::Custom || self.custom_accent == other.custom_accent)
            && self.tone == other.tone
            && (self.tone != Tone::Custom || self.custom_tone == other.custom_tone)
            && self.roundness == other.roundness
            && self.typeface == other.typeface
    }

    pub fn roundness(&self) -> Roundness {
        self.roundness
    }

    pub fn scale(&self) -> Scale {
        self.scale
    }

    pub fn typeface(&self) -> &Typeface {
        &self.typeface
    }

    pub fn motion(&self) -> Motion {
        self.motion
    }

    pub fn with_mode(mut self, mode: Mode) -> Self {
        self.mode = mode;
        self
    }

    pub fn with_accent(mut self, accent: Accent) -> Self {
        self.accent = accent;
        self
    }

    /// A colour of the user's own for the accent, and on.
    pub fn with_custom_accent(mut self, colour: Hex) -> Self {
        self.custom_accent = colour;
        self.accent = Accent::Custom;
        self
    }

    /// The colour kept for [`Accent::Custom`], whichever accent is on.
    pub fn keeping_custom_accent(mut self, colour: Hex) -> Self {
        self.custom_accent = colour;
        self
    }

    pub fn with_tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// A colour of the user's own for the surfaces to lean to, and on.
    pub fn with_custom_tone(mut self, colour: Hex) -> Self {
        self.custom_tone = colour;
        self.tone = Tone::Custom;
        self
    }

    /// The colour kept for [`Tone::Custom`], whichever tone is on.
    pub fn keeping_custom_tone(mut self, colour: Hex) -> Self {
        self.custom_tone = colour;
        self
    }

    pub fn with_density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn with_roundness(mut self, roundness: Roundness) -> Self {
        self.roundness = roundness;
        self
    }

    pub fn with_scale(mut self, scale: Scale) -> Self {
        self.scale = scale;
        self
    }

    pub fn with_typeface(mut self, typeface: Typeface) -> Self {
        self.typeface = typeface;
        self
    }

    pub fn with_motion(mut self, motion: Motion) -> Self {
        self.motion = motion;
        self
    }

    pub fn backdrop_kind(&self) -> BackdropKind {
        self.backdrop_kind
    }

    pub fn backdrop_path(&self) -> &str {
        self.backdrop_path.as_ref()
    }

    pub fn backdrop_strength(&self) -> u8 {
        self.backdrop_strength
    }

    pub fn backdrop_blur(&self) -> u8 {
        self.backdrop_blur
    }

    pub fn with_backdrop_kind(mut self, kind: BackdropKind) -> Self {
        self.backdrop_kind = kind;
        self
    }

    pub fn with_backdrop_path(mut self, path: impl Into<SharedString>) -> Self {
        let raw = path.into();
        let trimmed: String = raw.trim().chars().take(1024).collect();
        self.backdrop_path = SharedString::from(trimmed);
        self
    }

    pub fn with_backdrop_strength(mut self, strength: u8) -> Self {
        self.backdrop_strength = strength.clamp(BACKDROP_STRENGTH_MIN, BACKDROP_STRENGTH_MAX);
        self
    }

    pub fn with_backdrop_blur(mut self, blur: u8) -> Self {
        self.backdrop_blur = blur.clamp(BACKDROP_BLUR_MIN, BACKDROP_BLUR_MAX);
        self
    }
}
