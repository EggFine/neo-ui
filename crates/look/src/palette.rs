// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The web interface's colour tokens (`src/index.css`), written as the
//! stylesheet writes them: in oklch, by mode, then by accent, then by the
//! tone of the surfaces, then for the black kind of dark. Each of those
//! changes some of what came before it, in that order, as the stylesheet's
//! rules do.

use gpui_kit::{Hsla, Rgba, rgb};

use crate::choices::{Accent, Hex, Look, Mode, Tone};

/// A colour in OKLab: how light, and how far along green to red and blue to
/// yellow. Colours are mixed and measured here, and shown as sRGB.
#[derive(Clone, Copy)]
struct Lab {
    lightness: f32,
    a: f32,
    b: f32,
}

impl Lab {
    /// `oklch(l c h)`.
    fn lch(lightness: f32, chroma: f32, hue: f32) -> Self {
        Self {
            lightness,
            a: chroma * hue.to_radians().cos(),
            b: chroma * hue.to_radians().sin(),
        }
    }

    /// A grey this light.
    fn grey(lightness: f32) -> Self {
        Self::lch(lightness, 0., 0.)
    }

    /// A colour as it was picked.
    fn of(colour: Hex) -> Self {
        let lit = |part: f32| {
            if part <= 0.040_45 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        };
        let [red, green, blue] = colour.parts().map(lit);
        // Linear sRGB to OKLab (Björn Ottosson's matrices).
        let long = (0.412_221_46 * red + 0.536_332_55 * green + 0.051_445_995 * blue).cbrt();
        let medium = (0.211_903_5 * red + 0.680_699_5 * green + 0.107_396_96 * blue).cbrt();
        let short = (0.088_302_46 * red + 0.281_718_85 * green + 0.629_978_7 * blue).cbrt();
        Self {
            lightness: 0.210_454_26 * long + 0.793_617_8 * medium - 0.004_072_047 * short,
            a: 1.977_998_5 * long - 2.428_592_2 * medium + 0.450_593_7 * short,
            b: 0.025_904_037 * long + 0.782_771_77 * medium - 0.808_675_77 * short,
        }
    }

    fn chroma(self) -> f32 {
        self.a.hypot(self.b)
    }

    /// In degrees, from 0 up to 360.
    fn hue(self) -> f32 {
        self.b.atan2(self.a).to_degrees().rem_euclid(360.)
    }

    /// Red, green and blue as light adds up (linear sRGB), which may fall
    /// outside what the screen can show.
    fn linear(self) -> [f32; 3] {
        let long = (self.lightness + 0.396_337_78 * self.a + 0.215_803_76 * self.b).powi(3);
        let medium = (self.lightness - 0.105_561_346 * self.a - 0.063_854_17 * self.b).powi(3);
        let short = (self.lightness - 0.089_484_18 * self.a - 1.291_485_5 * self.b).powi(3);
        [
            4.076_741_7 * long - 3.307_711_6 * medium + 0.230_969_93 * short,
            -1.268_438 * long + 2.609_757_4 * medium - 0.341_319_4 * short,
            -0.004_196_086_3 * long - 0.703_418_6 * medium + 1.707_614_7 * short,
        ]
    }

    /// Whether the screen can show it as it is.
    fn showable(self) -> bool {
        self.linear().iter().all(|part| (-1e-4..=1. + 1e-4).contains(part))
    }

    /// How bright it is to the eye, from 0 to 1 (WCAG's relative luminance).
    fn luminance(self) -> f32 {
        let [red, green, blue] = self.linear().map(|part| part.clamp(0., 1.));
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    }

    /// `share` of this in the rest of `base` (`color-mix(in oklab, …)`).
    fn in_base(self, share: f32, base: Lab) -> Self {
        let along = |from: f32, to: f32| to + (from - to) * share;
        Self {
            lightness: along(self.lightness, base.lightness),
            a: along(self.a, base.a),
            b: along(self.b, base.b),
        }
    }

    /// As a colour the screen can show. What falls outside sRGB is cut off
    /// channel by channel, as the web view does it.
    fn shown(self, alpha: f32) -> Hsla {
        let shown = |linear: f32| {
            let linear = linear.clamp(0., 1.);
            if linear <= 0.003_130_8 {
                12.92 * linear
            } else {
                1.055 * linear.powf(1. / 2.4) - 0.055
            }
        };
        let [red, green, blue] = self.linear().map(shown);
        Rgba {
            r: red,
            g: green,
            b: blue,
            a: alpha,
        }
        .into()
    }
}

/// `oklch(l c h)` as a colour the screen can show.
pub(crate) fn ok(lightness: f32, chroma: f32, hue: f32) -> Hsla {
    oka(lightness, chroma, hue, 1.)
}

/// `oklch(l c h / alpha)`.
pub(crate) fn oka(lightness: f32, chroma: f32, hue: f32, alpha: f32) -> Hsla {
    Lab::lch(lightness, chroma, hue).shown(alpha)
}

fn hex(colour: u32) -> Hsla {
    rgb(colour).into()
}

/// The tokens of one mode of one look.
#[derive(Clone, Copy)]
pub(crate) struct Tokens {
    pub background: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub popover: Hsla,
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub secondary: Hsla,
    pub secondary_foreground: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub accent: Hsla,
    pub accent_foreground: Hsla,
    pub destructive: Hsla,
    pub destructive_foreground: Hsla,
    /// Needs attention, but fixable (`--warning`): amber/ochre distinct from
    /// `destructive` red across both light and dark modes.
    pub warning: Hsla,
    pub warning_foreground: Hsla,
    /// For what went well: the web interface's emerald.
    pub success: Hsla,
    pub success_foreground: Hsla,
    /// With its alpha: borders are a tint over whatever they sit on.
    pub border: Hsla,
    pub input: Hsla,
    pub sidebar: Hsla,
    pub sidebar_foreground: Hsla,
    pub sidebar_accent: Hsla,
    pub sidebar_accent_foreground: Hsla,
    pub sidebar_border: Hsla,
}

/// `:root`.
fn light() -> Tokens {
    Tokens {
        background: ok(0.984, 0.003, 190.),
        foreground: ok(0.21, 0.021, 207.),
        card: ok(1., 0., 0.),
        popover: ok(1., 0., 0.),
        primary: ok(0.54, 0.105, 198.),
        primary_foreground: ok(0.995, 0.004, 198.),
        secondary: ok(0.952, 0.006, 190.),
        secondary_foreground: ok(0.25, 0.022, 207.),
        muted: ok(0.957, 0.005, 190.),
        muted_foreground: ok(0.5, 0.024, 213.),
        accent: ok(0.946, 0.008, 195.),
        accent_foreground: ok(0.22, 0.021, 207.),
        destructive: ok(0.58, 0.22, 26.),
        destructive_foreground: hex(0xffffff),
        warning: ok(0.555, 0.165, 58.),
        warning_foreground: hex(0xffffff),
        success: hex(0x008446),
        success_foreground: hex(0xffffff),
        border: oka(0.21, 0.021, 207., 0.11),
        input: oka(0.21, 0.021, 207., 0.14),
        sidebar: ok(0.968, 0.005, 188.),
        sidebar_foreground: ok(0.22, 0.021, 207.),
        sidebar_accent: ok(0.934, 0.009, 195.),
        sidebar_accent_foreground: ok(0.21, 0.021, 207.),
        sidebar_border: oka(0.21, 0.021, 207., 0.09),
    }
}

/// `.dark`.
fn dark() -> Tokens {
    Tokens {
        background: ok(0.179, 0.014, 213.),
        foreground: ok(0.959, 0.011, 190.),
        card: ok(0.212, 0.018, 215.),
        popover: ok(0.232, 0.02, 215.),
        primary: ok(0.815, 0.138, 191.),
        primary_foreground: ok(0.155, 0.03, 195.),
        secondary: ok(0.262, 0.024, 214.),
        secondary_foreground: ok(0.95, 0.011, 190.),
        muted: ok(0.252, 0.022, 214.),
        muted_foreground: ok(0.7, 0.026, 209.),
        accent: ok(0.276, 0.026, 214.),
        accent_foreground: ok(0.959, 0.011, 190.),
        destructive: ok(0.66, 0.205, 23.),
        destructive_foreground: ok(0.15, 0.03, 23.),
        warning: ok(0.78, 0.155, 76.),
        warning_foreground: ok(0.15, 0.03, 76.),
        success: hex(0x00c57d),
        success_foreground: ok(0.14, 0.025, 160.),
        border: oka(1., 0., 0., 0.09),
        input: oka(1., 0., 0., 0.13),
        sidebar: ok(0.196, 0.016, 214.),
        sidebar_foreground: ok(0.95, 0.011, 190.),
        sidebar_accent: ok(0.262, 0.024, 214.),
        sidebar_accent_foreground: ok(0.959, 0.011, 190.),
        sidebar_border: oka(1., 0., 0., 0.08),
    }
}

/// An accent of the user's own, as the theme uses it.
pub(crate) struct CustomBrand {
    pub brand: Hsla,
    /// What is written on it.
    pub foreground: Hsla,
    /// It is visibly darker (light mode) or lighter (dark mode) than what
    /// was picked.
    pub adjusted: bool,
}

/// The picked colour made fit for a mode (the web interface's
/// `resolveCustomAccent`). It is the fill of buttons under text and it is
/// text on the page, so only its lightness is moved, keeping its hue and as
/// much of its chroma as the screen can show: in light mode darkened (to
/// L 0.62 at most) until near-white text on it and it on the page both reach
/// 4.5 to 1; in dark mode lightened (to L 0.72 at least) likewise.
pub(crate) fn custom_brand(picked: Hex, dark: bool) -> CustomBrand {
    // WCAG AA for body text, aimed a hair above so rounding cannot drop below.
    const READS_AT: f32 = 4.55;
    let picked = Lab::of(picked);
    // Below this the pick counts as grey: there is no hue to keep.
    let grey = picked.chroma() < 0.002;
    let (hue, chroma) = if grey { (0., 0.) } else { (picked.hue(), picked.chroma()) };
    // Tinted like the ready-made ones' text: near-white in light, near-black in dark.
    let foreground = match (dark, grey) {
        (true, true) => Lab::grey(0.15),
        (true, false) => Lab::lch(0.15, 0.025, hue),
        (false, true) => Lab::grey(0.99),
        (false, false) => Lab::lch(0.99, 0.005, hue),
    };
    // `--background` of each mode: a custom accent keeps the plain surfaces.
    let page = if dark {
        Lab::lch(0.179, 0.014, 213.)
    } else {
        Lab::lch(0.984, 0.003, 190.)
    };
    let contrast = |one: f32, other: f32| (one.max(other) + 0.05) / (one.min(other) + 0.05);
    let (foreground_bright, page_bright) = (foreground.luminance(), page.luminance());
    let reads = |colour: Lab| {
        let bright = colour.luminance();
        contrast(bright, foreground_bright) >= READS_AT && contrast(bright, page_bright) >= READS_AT
    };
    // At this lightness, the most chroma (up to the pick's) the screen can show.
    let at = |lightness: f32| {
        let full = Lab::lch(lightness, chroma, hue);
        if full.showable() {
            return full;
        }
        let (mut least, mut most) = (0., chroma);
        for _ in 0..18 {
            let middle = (least + most) / 2.;
            if Lab::lch(lightness, middle, hue).showable() {
                least = middle;
            } else {
                most = middle;
            }
        }
        Lab::lch(lightness, least, hue)
    };
    // Contrast only grows the further the lightness moves (down in light
    // mode, up in dark), so halving finds the nearest lightness that reads.
    let start = if dark {
        picked.lightness.max(0.72)
    } else {
        picked.lightness.min(0.62)
    };
    let mut brand = at(start);
    if !reads(brand) {
        let (mut near, mut far) = (start, if dark { 1. } else { 0. });
        for _ in 0..20 {
            let middle = (near + far) / 2.;
            if reads(at(middle)) {
                far = middle;
            } else {
                near = middle;
            }
        }
        brand = at(far);
    }
    CustomBrand {
        brand: brand.shown(1.),
        foreground: foreground.shown(1.),
        adjusted: (brand.lightness - picked.lightness).abs() > 0.03 || brand.chroma() < chroma - 0.02,
    }
}

/// An accent's own colour and what is written on it (`--accent-brand` and
/// `--accent-brand-foreground`), in one mode.
pub(crate) fn brand(accent: Accent, custom: Hex, dark: bool) -> (Hsla, Hsla) {
    match (accent, dark) {
        (Accent::Neo, false) => (ok(0.54, 0.105, 198.), ok(0.995, 0.004, 198.)),
        (Accent::Neo, true) => (ok(0.815, 0.138, 191.), ok(0.155, 0.03, 195.)),
        (Accent::Mono, false) => (hex(0x11191b), hex(0xf7fbfa)),
        (Accent::Mono, true) => (hex(0xedf4f3), hex(0x091315)),
        (Accent::Emerald, false) => (ok(0.52, 0.165, 160.), ok(0.99, 0.005, 160.)),
        (Accent::Emerald, true) => (ok(0.72, 0.175, 160.), ok(0.14, 0.025, 160.)),
        (Accent::Sky, false) => (ok(0.54, 0.16, 238.), ok(0.99, 0.005, 238.)),
        (Accent::Sky, true) => (ok(0.71, 0.155, 235.), ok(0.14, 0.025, 238.)),
        (Accent::Violet, false) => (ok(0.55, 0.22, 292.), ok(0.99, 0.005, 292.)),
        (Accent::Violet, true) => (ok(0.69, 0.195, 292.), ok(0.14, 0.025, 292.)),
        (Accent::Amber, false) => (ok(0.64, 0.17, 68.), ok(0.15, 0.025, 68.)),
        (Accent::Amber, true) => (ok(0.78, 0.168, 75.), ok(0.15, 0.03, 75.)),
        (Accent::Rose, false) => (ok(0.57, 0.215, 14.), ok(0.99, 0.005, 14.)),
        (Accent::Rose, true) => (ok(0.68, 0.205, 15.), ok(0.14, 0.025, 15.)),
        (Accent::Custom, _) => {
            let fitted = custom_brand(custom, dark);
            (fitted.brand, fitted.foreground)
        }
    }
}

/// `[data-accent]`: the accent's own colour, and for Neo and Mono the
/// surfaces that lean to it.
fn with_accent(tokens: Tokens, accent: Accent, custom: Hex, dark: bool) -> Tokens {
    let (primary, primary_foreground) = brand(accent, custom, dark);
    let tokens = Tokens {
        primary,
        primary_foreground,
        ..tokens
    };
    match (accent, dark) {
        (Accent::Neo, false) => Tokens {
            background: ok(0.986, 0.006, 194.),
            secondary: ok(0.948, 0.024, 195.),
            muted: ok(0.955, 0.019, 195.),
            accent: ok(0.938, 0.03, 195.),
            border: oka(0.32, 0.055, 196., 0.12),
            input: oka(0.32, 0.06, 196., 0.16),
            sidebar: ok(0.968, 0.014, 194.),
            sidebar_accent: ok(0.93, 0.032, 195.),
            sidebar_border: oka(0.32, 0.05, 196., 0.1),
            ..tokens
        },
        (Accent::Neo, true) => Tokens {
            background: ok(0.18, 0.018, 200.),
            card: ok(0.214, 0.024, 199.),
            popover: ok(0.234, 0.028, 199.),
            secondary: ok(0.268, 0.042, 196.),
            muted: ok(0.254, 0.036, 196.),
            accent: ok(0.288, 0.048, 195.),
            border: oka(0.84, 0.07, 195., 0.11),
            input: oka(0.84, 0.09, 195., 0.15),
            sidebar: ok(0.198, 0.024, 200.),
            sidebar_accent: ok(0.276, 0.046, 195.),
            sidebar_border: oka(0.84, 0.07, 195., 0.09),
            ..tokens
        },
        (Accent::Mono, false) => Tokens {
            secondary: ok(0.954, 0.002, 210.),
            muted: ok(0.959, 0.002, 210.),
            accent: ok(0.946, 0.002, 210.),
            sidebar: ok(0.969, 0.002, 210.),
            sidebar_accent: ok(0.936, 0.003, 210.),
            ..tokens
        },
        (Accent::Mono, true) => Tokens {
            secondary: ok(0.255, 0.005, 215.),
            muted: ok(0.245, 0.005, 215.),
            accent: ok(0.27, 0.006, 215.),
            sidebar: ok(0.192, 0.004, 215.),
            sidebar_accent: ok(0.255, 0.006, 215.),
            ..tokens
        },
        (Accent::Rose, false) => Tokens {
            warning: ok(0.555, 0.168, 50.),
            warning_foreground: hex(0xffffff),
            ..tokens
        },
        (Accent::Rose, true) => Tokens {
            warning: ok(0.75, 0.155, 58.),
            warning_foreground: ok(0.15, 0.03, 58.),
            ..tokens
        },
        _ => tokens,
    }
}

/// `[data-tone]`: every surface and what is written on it, whatever the
/// accent made of them.
fn with_tone(tokens: Tokens, tone: Tone, custom: Hex, dark: bool) -> Tokens {
    match (tone, dark) {
        (Tone::Auto, _) => tokens,
        (Tone::Custom, _) => toned_to(tokens, custom, dark),
        (Tone::Neutral, false) => Tokens {
            background: ok(0.982, 0.001, 260.),
            foreground: ok(0.21, 0.006, 260.),
            card: ok(1., 0., 0.),
            popover: ok(1., 0., 0.),
            secondary: ok(0.951, 0.002, 260.),
            secondary_foreground: ok(0.25, 0.006, 260.),
            muted: ok(0.956, 0.002, 260.),
            muted_foreground: ok(0.5, 0.008, 260.),
            accent: ok(0.944, 0.002, 260.),
            accent_foreground: ok(0.22, 0.006, 260.),
            border: oka(0.21, 0.006, 260., 0.11),
            input: oka(0.21, 0.006, 260., 0.15),
            sidebar: ok(0.966, 0.002, 260.),
            sidebar_foreground: ok(0.22, 0.006, 260.),
            sidebar_accent: ok(0.932, 0.003, 260.),
            sidebar_accent_foreground: ok(0.21, 0.006, 260.),
            sidebar_border: oka(0.21, 0.006, 260., 0.09),
            ..tokens
        },
        (Tone::Neutral, true) => Tokens {
            background: ok(0.178, 0.003, 260.),
            foreground: ok(0.955, 0.003, 260.),
            card: ok(0.21, 0.004, 260.),
            popover: ok(0.23, 0.004, 260.),
            secondary: ok(0.26, 0.005, 260.),
            secondary_foreground: ok(0.95, 0.003, 260.),
            muted: ok(0.25, 0.005, 260.),
            muted_foreground: ok(0.7, 0.008, 260.),
            accent: ok(0.274, 0.005, 260.),
            accent_foreground: ok(0.955, 0.003, 260.),
            border: oka(1., 0., 0., 0.09),
            input: oka(1., 0., 0., 0.13),
            sidebar: ok(0.194, 0.004, 260.),
            sidebar_foreground: ok(0.95, 0.003, 260.),
            sidebar_accent: ok(0.26, 0.005, 260.),
            sidebar_accent_foreground: ok(0.955, 0.003, 260.),
            sidebar_border: oka(1., 0., 0., 0.08),
            ..tokens
        },
        // Paper: cream surfaces under brown-black ink.
        (Tone::Warm, false) => Tokens {
            background: ok(0.965, 0.018, 85.),
            foreground: ok(0.25, 0.025, 60.),
            card: ok(0.988, 0.011, 88.),
            popover: ok(0.992, 0.008, 88.),
            secondary: ok(0.93, 0.024, 84.),
            secondary_foreground: ok(0.28, 0.025, 60.),
            muted: ok(0.937, 0.022, 84.),
            muted_foreground: ok(0.48, 0.035, 65.),
            accent: ok(0.918, 0.03, 82.),
            accent_foreground: ok(0.25, 0.025, 60.),
            border: oka(0.36, 0.05, 70., 0.15),
            input: oka(0.36, 0.05, 70., 0.2),
            sidebar: ok(0.945, 0.022, 84.),
            sidebar_foreground: ok(0.26, 0.025, 60.),
            sidebar_accent: ok(0.9, 0.034, 82.),
            sidebar_accent_foreground: ok(0.25, 0.025, 60.),
            sidebar_border: oka(0.36, 0.05, 70., 0.12),
            ..tokens
        },
        (Tone::Warm, true) => Tokens {
            background: ok(0.185, 0.011, 70.),
            foreground: ok(0.95, 0.014, 85.),
            card: ok(0.217, 0.013, 70.),
            popover: ok(0.237, 0.015, 70.),
            secondary: ok(0.268, 0.018, 72.),
            secondary_foreground: ok(0.945, 0.014, 85.),
            muted: ok(0.256, 0.016, 72.),
            muted_foreground: ok(0.71, 0.025, 80.),
            accent: ok(0.284, 0.02, 72.),
            accent_foreground: ok(0.95, 0.014, 85.),
            border: oka(0.92, 0.05, 80., 0.1),
            input: oka(0.92, 0.05, 80., 0.14),
            sidebar: ok(0.2, 0.012, 70.),
            sidebar_foreground: ok(0.945, 0.014, 85.),
            sidebar_accent: ok(0.27, 0.019, 72.),
            sidebar_accent_foreground: ok(0.95, 0.014, 85.),
            sidebar_border: oka(0.92, 0.05, 80., 0.08),
            ..tokens
        },
        // Deep blue.
        (Tone::Navy, false) => Tokens {
            background: ok(0.98, 0.007, 258.),
            foreground: ok(0.22, 0.035, 264.),
            card: ok(1., 0., 0.),
            popover: ok(1., 0., 0.),
            secondary: ok(0.945, 0.016, 258.),
            secondary_foreground: ok(0.26, 0.035, 264.),
            muted: ok(0.951, 0.014, 258.),
            muted_foreground: ok(0.5, 0.035, 260.),
            accent: ok(0.934, 0.021, 258.),
            accent_foreground: ok(0.22, 0.035, 264.),
            border: oka(0.3, 0.07, 262., 0.12),
            input: oka(0.3, 0.07, 262., 0.16),
            sidebar: ok(0.962, 0.012, 258.),
            sidebar_foreground: ok(0.23, 0.035, 264.),
            sidebar_accent: ok(0.924, 0.024, 258.),
            sidebar_accent_foreground: ok(0.22, 0.035, 264.),
            sidebar_border: oka(0.3, 0.07, 262., 0.1),
            ..tokens
        },
        (Tone::Navy, true) => Tokens {
            background: ok(0.165, 0.032, 264.),
            foreground: ok(0.955, 0.012, 255.),
            card: ok(0.2, 0.038, 264.),
            popover: ok(0.222, 0.042, 264.),
            secondary: ok(0.258, 0.05, 264.),
            secondary_foreground: ok(0.95, 0.012, 255.),
            muted: ok(0.245, 0.045, 264.),
            muted_foreground: ok(0.7, 0.035, 258.),
            accent: ok(0.278, 0.055, 264.),
            accent_foreground: ok(0.955, 0.012, 255.),
            border: oka(0.8, 0.09, 258., 0.13),
            input: oka(0.8, 0.09, 258., 0.17),
            sidebar: ok(0.183, 0.036, 264.),
            sidebar_foreground: ok(0.95, 0.012, 255.),
            sidebar_accent: ok(0.266, 0.052, 264.),
            sidebar_accent_foreground: ok(0.955, 0.012, 255.),
            sidebar_border: oka(0.8, 0.09, 258., 0.1),
            ..tokens
        },
    }
}

/// `[data-tone="custom"]`: a little of the picked colour's hue in every
/// surface, on the same steps of lightness as the ready-made tones. Only the
/// hue and (up to a point) the chroma of the pick are used, at one fixed
/// lightness, so how light a pick is does not shift the surfaces; a grey
/// pick gives grey ones.
fn toned_to(tokens: Tokens, picked: Hex, dark: bool) -> Tokens {
    let picked = Lab::of(picked);
    // Beyond this much colour the page turns garish.
    let tint = Lab::lch(0.62, picked.chroma().min(0.16), picked.hue());
    let mixed = |share: f32, lightness: f32| tint.in_base(share, Lab::grey(lightness));
    let solid = |share: f32, lightness: f32| mixed(share, lightness).shown(1.);
    if dark {
        let foreground = solid(0.07, 0.98);
        let edge = mixed(0.5, 1.);
        Tokens {
            background: solid(0.175, 0.0685),
            foreground,
            card: solid(0.21, 0.0886),
            popover: solid(0.23, 0.103),
            secondary: solid(0.275, 0.1207),
            secondary_foreground: foreground,
            muted: solid(0.25, 0.12),
            muted_foreground: solid(0.2, 0.72),
            accent: solid(0.3, 0.1314),
            accent_foreground: foreground,
            border: edge.shown(0.13),
            input: edge.shown(0.17),
            sidebar: solid(0.195, 0.0771),
            sidebar_foreground: foreground,
            sidebar_accent: solid(0.29, 0.1214),
            sidebar_accent_foreground: foreground,
            sidebar_border: edge.shown(0.1),
            ..tokens
        }
    } else {
        let foreground = solid(0.25, 0.08);
        let edge = mixed(0.45, 0.05);
        Tokens {
            background: solid(0.05, 1.),
            foreground,
            card: solid(0.015, 1.),
            popover: solid(0.015, 1.),
            secondary: solid(0.11, 0.99),
            secondary_foreground: solid(0.25, 0.14),
            muted: solid(0.1, 0.995),
            muted_foreground: solid(0.22, 0.46),
            accent: solid(0.14, 0.99),
            accent_foreground: foreground,
            border: edge.shown(0.12),
            input: edge.shown(0.16),
            sidebar: solid(0.08, 0.995),
            sidebar_foreground: solid(0.25, 0.1),
            sidebar_accent: solid(0.16, 0.985),
            sidebar_accent_foreground: foreground,
            sidebar_border: edge.shown(0.1),
            ..tokens
        }
    }
}

/// `.dark[data-black]`: the page itself is black; what sits on it is grey
/// without a tint, whatever the tone.
fn black(tokens: Tokens) -> Tokens {
    Tokens {
        background: ok(0., 0., 0.),
        foreground: ok(0.96, 0., 0.),
        card: ok(0.175, 0., 0.),
        popover: ok(0.2, 0., 0.),
        secondary: ok(0.24, 0., 0.),
        secondary_foreground: ok(0.95, 0., 0.),
        muted: ok(0.225, 0., 0.),
        muted_foreground: ok(0.71, 0., 0.),
        accent: ok(0.26, 0., 0.),
        accent_foreground: ok(0.96, 0., 0.),
        border: oka(1., 0., 0., 0.12),
        input: oka(1., 0., 0., 0.16),
        sidebar: ok(0.13, 0., 0.),
        sidebar_foreground: ok(0.95, 0., 0.),
        sidebar_accent: ok(0.24, 0., 0.),
        sidebar_accent_foreground: ok(0.96, 0., 0.),
        sidebar_border: oka(1., 0., 0., 0.1),
        ..tokens
    }
}

/// The tokens of `look`, in its light mode or in its dark one.
pub(crate) fn tokens(look: &Look, dark: bool) -> Tokens {
    let base = if dark { self::dark() } else { light() };
    let accented = with_accent(base, look.accent(), look.custom_accent(), dark);
    let toned = with_tone(accented, look.tone(), look.custom_tone(), dark);
    if dark && look.mode() == Mode::Black {
        black(toned)
    } else {
        toned
    }
}

/// The dot that stands for a ready-made tone in the settings, in the tone's
/// own colour. `Auto` has none.
pub(crate) fn tone_dot(tone: Tone) -> Option<Hsla> {
    match tone {
        Tone::Auto | Tone::Custom => None,
        Tone::Neutral => Some(ok(0.62, 0.004, 260.)),
        Tone::Warm => Some(ok(0.8, 0.085, 82.)),
        Tone::Navy => Some(ok(0.47, 0.13, 264.)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As `#rrggbb`.
    fn written(colour: Hsla) -> String {
        let colour = Rgba::from(colour);
        let part = |value: f32| (value * 255.).round() as u8;
        format!("#{:02x}{:02x}{:02x}", part(colour.r), part(colour.g), part(colour.b))
    }

    /// The values the web view shows for the same `oklch()` (read off the
    /// running web interface when this crate held them as hex).
    #[test]
    fn oklch_comes_out_as_the_web_view_shows_it() {
        assert_eq!(written(ok(1., 0., 0.)), "#ffffff");
        assert_eq!(written(ok(0., 0., 0.)), "#000000");
        assert_eq!(written(ok(0.986, 0.006, 194.)), "#f6fcfc");
        assert_eq!(written(ok(0.54, 0.105, 198.)), "#008085");
        assert_eq!(written(ok(0.815, 0.138, 191.)), "#17ded8");
        assert_eq!(written(ok(0.58, 0.22, 26.)), "#df212a");
        assert_eq!(written(ok(0.18, 0.018, 200.)), "#081415");
    }

    #[test]
    fn the_default_look_is_the_neo_one() {
        let light = tokens(&Look::default(), false);
        assert_eq!(written(light.background), "#f6fcfc");
        assert_eq!(written(light.sidebar_accent), "#d0efee");
        assert_eq!(written(light.muted_foreground), "#54676b");
        let dark = tokens(&Look::default(), true);
        assert_eq!(written(dark.card), "#0a1d1d");
        assert_eq!(written(dark.secondary), "#052c2d");
    }

    /// An accent of the user's own reads in both modes, and a pick that
    /// already reads is left as it is.
    #[test]
    fn a_custom_accent_is_fitted_to_read() {
        // A pale yellow: far too light for white text in light mode.
        let pale = Hex::written("#fde047").unwrap();
        let fitted = custom_brand(pale, false);
        assert!(fitted.adjusted);
        let (brand, text) = (Rgba::from(fitted.brand), Rgba::from(fitted.foreground));
        let bright = |colour: Rgba| {
            let lit = |part: f32| {
                if part <= 0.040_45 {
                    part / 12.92
                } else {
                    ((part + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * lit(colour.r) + 0.7152 * lit(colour.g) + 0.0722 * lit(colour.b)
        };
        let (one, other) = (bright(brand), bright(text));
        assert!((one.max(other) + 0.05) / (one.min(other) + 0.05) >= 4.5);
        // The web interface's default pick, in light mode: dark enough already.
        let indigo = Hex::written("#6366f1").unwrap();
        assert!(!custom_brand(indigo, false).adjusted);
        // A grey pick has no hue, and its text none either.
        let grey = custom_brand(Hex::written("#808080").unwrap(), true);
        let text = Rgba::from(grey.foreground);
        assert!((text.r - text.g).abs() < 0.01 && (text.g - text.b).abs() < 0.01);
    }

    /// A tone of the user's own: a grey pick gives grey surfaces, a coloured
    /// one tints them, and the page stays light in light mode.
    #[test]
    fn a_custom_tone_takes_the_hue_alone() {
        let grey = Look::default().with_custom_tone(Hex::written("#777777").unwrap());
        let page = Rgba::from(tokens(&grey, false).background);
        assert!((page.r - page.b).abs() < 0.005);
        let red = Look::default().with_custom_tone(Hex::written("#ff0000").unwrap());
        let page = Rgba::from(tokens(&red, false).background);
        assert!(page.r > page.b && page.b > 0.9);
        let page = Rgba::from(tokens(&red, true).background);
        assert!(page.r > page.b && page.r < 0.2);
    }

    #[test]
    fn hex_reads_what_is_written() {
        assert_eq!(Hex::written("#ABC").map(Hex::text).as_deref(), Some("#aabbcc"));
        assert_eq!(Hex::written("6366f1").map(Hex::text).as_deref(), Some("#6366f1"));
        assert!(Hex::written("#12345").is_none());
        assert!(Hex::written("#zzzzzz").is_none());
    }

    #[test]
    fn black_is_black_whatever_the_tone() {
        let look = Look::default().with_mode(Mode::Black).with_tone(Tone::Warm);
        assert_eq!(written(tokens(&look, true).background), "#000000");
        // Its light side is still the tone's own.
        assert_ne!(written(tokens(&look, false).background), "#000000");
    }

    fn wcag_contrast(one: Hsla, other: Hsla) -> f32 {
        let lum = |colour: Hsla| {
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
        let (a, b) = (lum(one), lum(other));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn all_themes_and_accents_meet_wcag_aa_semantic_and_brand_contrast() {
        let accents = [
            Accent::Neo,
            Accent::Mono,
            Accent::Emerald,
            Accent::Sky,
            Accent::Violet,
            Accent::Amber,
            Accent::Rose,
        ];
        let tones = [Tone::Auto, Tone::Neutral, Tone::Warm, Tone::Navy];
        let modes = [(Mode::Light, false), (Mode::Dark, true), (Mode::Black, true)];

        for (mode, dark) in modes {
            for accent in accents {
                for tone in tones {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    let t = tokens(&look, dark);
                    assert_ne!(
                        written(t.warning),
                        written(t.destructive),
                        "warning must remain visually distinct from destructive ({mode:?}, {accent:?}, {tone:?})"
                    );

                    let pairs = [
                        ("primary", t.primary, t.primary_foreground),
                        ("destructive", t.destructive, t.destructive_foreground),
                        ("warning", t.warning, t.warning_foreground),
                        ("success", t.success, t.success_foreground),
                        ("foreground/bg", t.foreground, t.background),
                        ("foreground/card", t.foreground, t.card),
                        ("muted_fg/bg", t.muted_foreground, t.background),
                        ("muted_fg/card", t.muted_foreground, t.card),
                    ];
                    for (label, a, b) in pairs {
                        let ratio = wcag_contrast(a, b);
                        assert!(
                            ratio >= 4.5,
                            "WCAG AA failed for {label} ({mode:?}, {accent:?}, {tone:?}): {ratio:.2}:1"
                        );
                    }
                    if dark {
                        // Semantic text/icons on dark cards must also stay readable.
                        for (label, color) in [
                            ("destructive/card", t.destructive),
                            ("warning/card", t.warning),
                            ("success/card", t.success),
                        ] {
                            let ratio = wcag_contrast(color, t.card);
                            assert!(
                                ratio >= 4.5,
                                "Dark surface contrast failed for {label} ({mode:?}, {accent:?}, {tone:?}): {ratio:.2}:1"
                            );
                        }
                        // Dark `theme.button` uses `look.input.alpha(0.05)`, not double-multiplied opacity.
                        assert!((t.input.alpha(0.05).a - 0.05).abs() < 1e-5);
                    }
                }
            }
        }
    }
}
