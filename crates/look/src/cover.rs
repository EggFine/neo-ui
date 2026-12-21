// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Cover-derived accent colours (`src/features/instances/cover-accent.ts`) and
//! deterministic cover seed / dominant-tint helpers matching `generated-cover.ts`.
//!
//! Pixel-landscape rasterization & caching lives in `neocraft-library::cover`.

use std::path::Path;

use gpui_kit::Hsla;
use image::imageops::FilterType;

use crate::choices::Hex;
use crate::palette;

const MIN_TINT_SATURATION: f32 = 0.45;

/// The widest and tallest picture [`sample_picture_tint`] decodes, and the
/// memory its decoder may take: a cover the user picks can be any photo,
/// and a huge one must not hold the thread or exhaust memory for a tint.
const PICTURE_MAX_EDGE: u32 = 8192;
const PICTURE_MAX_ALLOC: u64 = 256 * 1024 * 1024;

fn decode_bounded(path: &Path) -> Option<image::DynamicImage> {
    let mut reader = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(PICTURE_MAX_EDGE);
    limits.max_image_height = Some(PICTURE_MAX_EDGE);
    limits.max_alloc = Some(PICTURE_MAX_ALLOC);
    reader.limits(limits);
    reader.decode().ok()
}

fn hash_string(input: &str) -> u32 {
    let mut h: u32 = 2_166_136_261;
    for unit in input.encode_utf16() {
        h ^= u32::from(unit);
        h = h.wrapping_mul(16_777_619);
    }
    h
}

/// Deterministic mulberry32 PRNG matching `seededRandom` in `generated-cover.ts`.
struct Mulberry32(u32);

impl Mulberry32 {
    fn new(seed: &str) -> Self {
        let h = hash_string(seed);
        Self(if h == 0 { 1 } else { h })
    }

    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// Dominant tint candidates for each of the 6 procedural cover scenes.
#[derive(Clone, Copy)]
struct ScenePalette {
    sky_top: u32,
    ground_top: u32,
    leaves_primary: u32,
    water_primary: Option<u32>,
}

const SCENE_PALETTES: [ScenePalette; 6] = [
    // Plains at noon
    ScenePalette {
        sky_top: 0x4f93e0,
        ground_top: 0x5fa648,
        leaves_primary: 0x3f7d3a,
        water_primary: Some(0x3f76c9),
    },
    // Hills at dusk
    ScenePalette {
        sky_top: 0x3a3478,
        ground_top: 0x4f8a45,
        leaves_primary: 0x2f6336,
        water_primary: Some(0x3a4f9c),
    },
    // A clear night
    ScenePalette {
        sky_top: 0x0b1437,
        ground_top: 0x2c5a3a,
        leaves_primary: 0x1d4a2b,
        water_primary: Some(0x1c2f6b),
    },
    // Snowy taiga
    ScenePalette {
        sky_top: 0x6ea4de,
        ground_top: 0xf4f9fd,
        leaves_primary: 0x2f5d50,
        water_primary: Some(0x9ccbee),
    },
    // Desert
    ScenePalette {
        sky_top: 0x4d9de6,
        ground_top: 0xedd28f,
        leaves_primary: 0x6aa145,
        water_primary: None,
    },
    // Autumn woods
    ScenePalette {
        sky_top: 0x5a9bd8,
        ground_top: 0x7a9a3a,
        leaves_primary: 0xc9662a,
        water_primary: Some(0x3f6fb5),
    },
];

fn rgb_bytes(hex: u32) -> [u8; 3] {
    [
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
    ]
}

fn hex_of_u32(hex: u32) -> Hex {
    let [r, g, b] = rgb_bytes(hex);
    Hex::new(r, g, b)
}

/// Deterministic cover seed for an instance (`instance:<id>` or `instance:<id>:<variant>`),
/// matching `instanceCoverSeed` in `src/lib/generated-cover.ts`.
pub fn instance_cover_seed(instance_id: &str, cover_variant: Option<u32>) -> String {
    match cover_variant.unwrap_or(0) {
        0 => format!("instance:{instance_id}"),
        variant => format!("instance:{instance_id}:{variant}"),
    }
}

fn vividness(hex: u32) -> f32 {
    let [r, g, b] = rgb_bytes(hex);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    if max == 0 {
        return 0.0;
    }
    let light = (f32::from(max) + f32::from(min)) / 510.0;
    (f32::from(max - min) / f32::from(max)) * (1.0 - (light - 0.5).abs())
}

/// Dominant vivid colour of the generated cover for `seed`, matching `generatedCoverTint`
/// in `src/lib/generated-cover.ts`.
pub fn generated_cover_tint(seed: &str) -> Hex {
    let mut rand = Mulberry32::new(seed);
    let scene_ix = ((rand.next() * SCENE_PALETTES.len() as f64).floor() as usize)
        .min(SCENE_PALETTES.len() - 1);
    let scene = SCENE_PALETTES[scene_ix];
    let mut best = scene.sky_top;
    for candidate in [
        Some(scene.ground_top),
        Some(scene.leaves_primary),
        scene.water_primary,
    ]
    .into_iter()
    .flatten()
    {
        if vividness(candidate) > vividness(best) {
            best = candidate;
        }
    }
    hex_of_u32(best)
}

/// Samples the dominant hue-binned vivid colour from an image file on disk (`32×18`
/// thumbnail, 12 hue bins weighted by `weight²`, deepened to `>= 0.45` saturation),
/// matching `samplePictureTint` in `src/features/instances/cover-accent.ts`.
pub fn sample_picture_tint(path: &Path) -> Option<Hex> {
    let decoded = decode_bounded(path)?;
    let thumb = decoded.resize_exact(32, 18, FilterType::Triangle).to_rgba8();

    #[derive(Clone, Copy, Default)]
    struct Bin {
        r: f32,
        g: f32,
        b: f32,
        sum: f32,
        weight: f32,
    }

    let mut bins = [Bin::default(); 12];
    for px in thumb.pixels() {
        let (r, g, b) = (f32::from(px[0]), f32::from(px[1]), f32::from(px[2]));
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let spread = max - min;
        if spread < 24.0 {
            continue;
        }
        let hue = if (max - r).abs() < f32::EPSILON {
            ((g - b) / spread + 6.0) % 6.0
        } else if (max - g).abs() < f32::EPSILON {
            (b - r) / spread + 2.0
        } else {
            (r - g) / spread + 4.0
        };
        let light = (max + min) / 510.0;
        let weight = (spread / max) * (1.0 - (light - 0.5).abs());
        let w2 = weight * weight;
        let bin = &mut bins[((hue * 2.0).floor() as usize).min(11)];
        bin.r += r * w2;
        bin.g += g * w2;
        bin.b += b * w2;
        bin.sum += w2;
        bin.weight += w2;
    }

    let top = bins
        .into_iter()
        .reduce(|best, bin| if bin.weight > best.weight { bin } else { best })?;
    if top.weight <= 0.0 || top.sum <= 0.0 {
        return None;
    }

    let mut r = top.r / top.sum;
    let mut g = top.g / top.sum;
    let mut b = top.b / top.sum;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let saturation = if max <= 0.0 { 0.0 } else { (max - min) / max };
    if saturation > 0.04 && saturation < MIN_TINT_SATURATION {
        let deepen = MIN_TINT_SATURATION / saturation;
        r = max - (max - r) * deepen;
        g = max - (max - g) * deepen;
        b = max - (max - b) * deepen;
    }
    let clamp_u8 = |v: f32| v.clamp(0.0, 255.0).round() as u8;
    Some(Hex::new(clamp_u8(r), clamp_u8(g), clamp_u8(b)))
}

/// Resolved instance-scoped cover accent colours (`src/features/instances/cover-accent.ts`).
#[derive(Clone, Copy, Debug)]
pub struct CoverAccent {
    brand: Hsla,
    foreground: Hsla,
    soft: Hsla,
    glow: Hsla,
}

impl CoverAccent {
    pub fn brand(&self) -> Hsla {
        self.brand
    }

    pub fn foreground(&self) -> Hsla {
        self.foreground
    }

    pub fn soft(&self) -> Hsla {
        self.soft
    }

    pub fn glow(&self) -> Hsla {
        self.glow
    }
}

/// Contrast-safe accent tokens derived from a cover's `tint` for light or dark mode.
pub fn cover_accent(tint: Hex, dark: bool) -> CoverAccent {
    let fitted = palette::custom_brand(tint, dark);
    CoverAccent {
        brand: fitted.brand,
        foreground: fitted.foreground,
        soft: fitted.brand.opacity(if dark { 0.16 } else { 0.14 }),
        glow: fitted.brand.opacity(if dark { 0.30 } else { 0.28 }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_past_the_decode_limits_gives_no_tint() {
        let dir = std::env::temp_dir().join(format!("neo-look-cover-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let vivid = image::RgbaImage::from_pixel(64, 36, image::Rgba([220, 40, 60, 255]));
        let small = dir.join("small.png");
        vivid.save(&small).expect("save small");
        assert!(
            sample_picture_tint(&small).is_some(),
            "a normal picture gives a tint"
        );

        // Wider than any cover needs: refused from its header, before decoding.
        let wide =
            image::RgbaImage::from_pixel(PICTURE_MAX_EDGE + 1, 1, image::Rgba([220, 40, 60, 255]));
        let wide_path = dir.join("wide.png");
        wide.save(&wide_path).expect("save wide");
        assert!(sample_picture_tint(&wide_path).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cover_seed_matches_web_format() {
        assert_eq!(instance_cover_seed("abc", None), "instance:abc");
        assert_eq!(instance_cover_seed("abc", Some(0)), "instance:abc");
        assert_eq!(instance_cover_seed("abc", Some(3)), "instance:abc:3");
    }

    #[test]
    fn generated_cover_tint_is_deterministic() {
        let seed = instance_cover_seed("test-instance-1", Some(2));
        let tint = generated_cover_tint(&seed);
        assert_eq!(tint, generated_cover_tint(&seed));
    }
}
