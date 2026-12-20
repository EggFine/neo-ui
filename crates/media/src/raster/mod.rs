// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Unified `OnceLock`-cached `96x96` Gaussian icon halo generation, Discover
//! card banner rasterization, crisp pixel-icon scaling, and bomb-safe decoding.

mod decode;

use std::sync::{Arc, OnceLock};

use gpui_kit::RenderImage;
use image::imageops::{FilterType, resize};
use image::{Frame, Rgba, RgbaImage};

pub use decode::{
    ImageDecodeError, ImageDecodeLimits, MAX_ICON_EDGE_PX, MAX_PIXEL_SCALE, boost_saturation_rgb,
    crop_cover, decode_image_bounded, has_valid_image_header, looks_like_markup,
    looks_like_svg_url, rgba_to_render_image,
};

/// Square canvas edge for pre-blurred ambient icon halos (`96x96`).
pub const HALO_CANVAS_SIZE: u32 = 96;
/// Inner icon footprint placed at the center of the halo canvas before blur.
pub const HALO_ICON_SIZE: u32 = 36;
/// Gaussian sigma used for ambient halo blur (NCL & NSL parity).
pub const HALO_BLUR_SIGMA: f32 = 11.0;
/// 1D Gaussian kernel radius (`kernel len = 2 * radius + 1 = 65`).
pub const HALO_BLUR_RADIUS: usize = 32;
/// Unified saturation boost factor for icon halos (`1.5x`).
pub const HALO_SATURATION_DEFAULT: f32 = 1.5;

const HALO_INNER_R: f32 = 34.0;
const HALO_OUTER_R: f32 = 47.0;

/// Standard Discover Grid/List masked card banner width (`480x270`).
pub const BANNER_WIDTH: u32 = 480;
/// Standard Discover Grid/List masked card banner height (`480x270`).
pub const BANNER_HEIGHT: u32 = 270;
/// Maximum width for unmasked proportional Masonry banners.
pub const MASONRY_MAX_WIDTH: u32 = 480;
/// Maximum height for unmasked proportional Masonry banners.
pub const MASONRY_MAX_HEIGHT: u32 = 360;

static HALO_KERNEL: OnceLock<Vec<f32>> = OnceLock::new();

/// Visual treatment baked into a rasterized Discover card banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CardBannerStyle {
    /// `480x270` cover crop with Grid vertical (`180deg`) alpha fade.
    #[default]
    Grid,
    /// `480x270` cover crop with List right-to-left (`270deg`) alpha fade.
    List,
    /// Unmasked proportional banner up to `480x360` for Masonry cards.
    Masonry,
}

impl CardBannerStyle {
    /// Maps a boolean masonry flag (`true` -> `Masonry`, `false` -> `Grid`).
    pub const fn from_masonry(masonry: bool) -> Self {
        if masonry { Self::Masonry } else { Self::Grid }
    }

    /// Maps a boolean grid-mask flag (`true` -> `Grid`, `false` -> `List`).
    pub const fn from_grid_mask(grid_mask: bool) -> Self {
        if grid_mask { Self::Grid } else { Self::List }
    }

    /// Stable short cache tag (`"grid"`, `"list"`, `"masonry"`).
    pub const fn cache_tag(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::List => "list",
            Self::Masonry => "masonry",
        }
    }
}

/// Decoded crisp icon paired with its pre-blurred `96x96` ambient color halo.
#[derive(Clone)]
pub struct IconWithHalo {
    icon: Arc<RenderImage>,
    halo: Option<Arc<RenderImage>>,
}

impl IconWithHalo {
    /// Constructs a new `(icon, halo)` bundle.
    pub fn new(icon: Arc<RenderImage>, halo: Option<Arc<RenderImage>>) -> Self {
        Self { icon, halo }
    }

    /// The decoded icon texture in BGRA format.
    pub fn icon(&self) -> &Arc<RenderImage> {
        &self.icon
    }

    /// Optional pre-blurred `96x96` ambient color halo with strict `0` perimeter alpha.
    pub fn halo(&self) -> Option<&Arc<RenderImage>> {
        self.halo.as_ref()
    }

    /// Consumes this bundle into its underlying `(icon, halo)` textures.
    pub fn into_images(self) -> (Arc<RenderImage>, Option<Arc<RenderImage>>) {
        (self.icon, self.halo)
    }
}

/// Returns the cached normalized 1D Gaussian kernel (`sigma = 11.0, radius = 32`).
pub fn halo_gaussian_kernel() -> &'static [f32] {
    HALO_KERNEL.get_or_init(|| {
        let mut weights = Vec::with_capacity(HALO_BLUR_RADIUS * 2 + 1);
        let denom = 2.0 * HALO_BLUR_SIGMA * HALO_BLUR_SIGMA;
        let mut sum = 0.0_f32;
        for i in 0..=(HALO_BLUR_RADIUS * 2) {
            let d = i as f32 - HALO_BLUR_RADIUS as f32;
            let w = (-d * d / denom).exp();
            weights.push(w);
            sum += w;
        }
        if sum > 0.0 {
            for w in &mut weights {
                *w /= sum;
            }
        }
        weights
    })
}

/// Exact CSS linear-gradient alpha mask for Discover cards:
/// - `grid_mask == true`: vertical `180deg` fade (`0.88@0% -> 0.44@48% -> 0.08@82% -> 0@100%`)
/// - `grid_mask == false`: right-to-left `270deg` fade (`0.88@0% -> 0.40@45% -> 0@80%`)
pub fn banner_mask_alpha(x: u32, y: u32, width: u32, height: u32, grid_mask: bool) -> f32 {
    if grid_mask {
        let t = if height <= 1 {
            0.0
        } else {
            (y as f32 / (height - 1) as f32).clamp(0.0, 1.0)
        };
        if t <= 0.48 {
            0.88 + (0.44 - 0.88) * (t / 0.48)
        } else if t <= 0.82 {
            0.44 + (0.08 - 0.44) * ((t - 0.48) / (0.82 - 0.48))
        } else {
            0.08 * (1.0 - (t - 0.82) / (1.0 - 0.82)).clamp(0.0, 1.0)
        }
    } else {
        let t = if width <= 1 {
            0.0
        } else {
            (1.0 - x as f32 / (width - 1) as f32).clamp(0.0, 1.0)
        };
        if t <= 0.45 {
            0.88 + (0.40 - 0.88) * (t / 0.45)
        } else if t <= 0.80 {
            0.40 * (1.0 - (t - 0.45) / (0.80 - 0.45)).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// Rasterizes a `96x96` premultiplied-alpha Gaussian halo in BGRA byte order
/// using the unified default saturation (`1.5x`).
pub fn rasterize_halo_bgra(decoded: &RgbaImage) -> Option<RgbaImage> {
    rasterize_halo_bgra_with_saturation(decoded, HALO_SATURATION_DEFAULT)
}

/// Rasterizes a `96x96` premultiplied-alpha Gaussian halo in BGRA byte order
/// with a custom saturation multiplier and strict `0` perimeter alpha.
pub fn rasterize_halo_bgra_with_saturation(
    decoded: &RgbaImage,
    saturation: f32,
) -> Option<RgbaImage> {
    let (sw, sh) = decoded.dimensions();
    if sw == 0 || sh == 0 {
        return None;
    }

    let filter = if sw <= 32 && sh <= 32 {
        FilterType::Nearest
    } else {
        FilterType::Triangle
    };
    let icon = crop_cover(decoded, HALO_ICON_SIZE, HALO_ICON_SIZE, filter);

    let size = HALO_CANVAS_SIZE as usize;
    let pad = ((HALO_CANVAS_SIZE - HALO_ICON_SIZE) / 2) as usize;
    let icon_center = (HALO_ICON_SIZE as f32 - 1.0) * 0.5;
    let icon_radius = HALO_ICON_SIZE as f32 * 0.5;

    let mut src = vec![[0.0_f32; 4]; size * size];
    for iy in 0..HALO_ICON_SIZE {
        for ix in 0..HALO_ICON_SIZE {
            let dx = ix as f32 - icon_center;
            let dy = iy as f32 - icon_center;
            let circle = (icon_radius - (dx * dx + dy * dy).sqrt() + 0.75).clamp(0.0, 1.0);
            if circle <= 0.0 {
                continue;
            }
            let px = icon.get_pixel(ix, iy);
            let alpha = (f32::from(px[3]) / 255.0) * circle;
            if alpha <= 0.0 {
                continue;
            }
            let (r, g, b) = boost_saturation_rgb(
                f32::from(px[0]),
                f32::from(px[1]),
                f32::from(px[2]),
                saturation,
            );
            src[(pad + iy as usize) * size + (pad + ix as usize)] =
                [r * alpha, g * alpha, b * alpha, alpha];
        }
    }

    let kernel = halo_gaussian_kernel();
    let horiz = blur_horizontal(&src, size, kernel);
    blur_vertical_vignette_bgra(&horiz, size, kernel)
}

fn blur_horizontal(src: &[[f32; 4]], size: usize, kernel: &[f32]) -> Vec<[f32; 4]> {
    let mut horiz = vec![[0.0_f32; 4]; size * size];
    let r_i = HALO_BLUR_RADIUS as isize;
    let max_i = (size - 1) as isize;

    for y in 0..size {
        let row_off = y * size;
        for x in 0..size {
            let mut acc = [0.0_f32; 4];
            for (k_ix, &w) in kernel.iter().enumerate() {
                let sx = (x as isize + k_ix as isize - r_i).clamp(0, max_i) as usize;
                let sample = src[row_off + sx];
                acc[0] += sample[0] * w;
                acc[1] += sample[1] * w;
                acc[2] += sample[2] * w;
                acc[3] += sample[3] * w;
            }
            horiz[row_off + x] = acc;
        }
    }
    horiz
}

fn blur_vertical_vignette_bgra(
    horiz: &[[f32; 4]],
    size: usize,
    kernel: &[f32],
) -> Option<RgbaImage> {
    let mut out = RgbaImage::new(HALO_CANVAS_SIZE, HALO_CANVAS_SIZE);
    let center = (HALO_CANVAS_SIZE as f32 - 1.0) * 0.5;
    let r_i = HALO_BLUR_RADIUS as isize;
    let max_i = (size - 1) as isize;
    let mut any_visible = false;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist >= HALO_OUTER_R {
                continue;
            }
            let mut acc = [0.0_f32; 4];
            for (k_ix, &w) in kernel.iter().enumerate() {
                let sy = (y as isize + k_ix as isize - r_i).clamp(0, max_i) as usize;
                let sample = horiz[sy * size + x];
                acc[0] += sample[0] * w;
                acc[1] += sample[1] * w;
                acc[2] += sample[2] * w;
                acc[3] += sample[3] * w;
            }
            let pa = acc[3];
            if pa <= 1e-4 {
                continue;
            }
            let vignette = if dist <= HALO_INNER_R {
                1.0
            } else {
                let t = ((dist - HALO_INNER_R) / (HALO_OUTER_R - HALO_INNER_R)).clamp(0.0, 1.0);
                1.0 - t * t * (3.0 - 2.0 * t)
            };
            let final_a = (pa * vignette).clamp(0.0, 1.0);
            let r = (acc[0] / pa).clamp(0.0, 255.0).round() as u8;
            let g = (acc[1] / pa).clamp(0.0, 255.0).round() as u8;
            let b = (acc[2] / pa).clamp(0.0, 255.0).round() as u8;
            let a = (final_a * 255.0).round() as u8;
            if a > 0 {
                any_visible = true;
            }
            out.put_pixel(x as u32, y as u32, Rgba([b, g, r, a]));
        }
    }

    any_visible.then_some(out)
}

/// Rasterizes a decoded RGBA image into a `96x96` BGRA [`RenderImage`] halo.
pub fn rasterize_halo_from_rgba(decoded: &RgbaImage) -> Option<Arc<RenderImage>> {
    let bgra = rasterize_halo_bgra(decoded)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(bgra)])))
}

/// Bomb-safely decodes icon bytes and rasterizes a `96x96` BGRA [`RenderImage`] halo.
pub fn rasterize_card_halo(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let decoded = decode_image_bounded(bytes, ImageDecodeLimits::icon()).ok()?;
    rasterize_halo_from_rgba(&decoded)
}

/// Rasterizes a decoded RGBA banner into a GPUI BGRA [`RenderImage`] using `style`.
pub fn rasterize_card_banner_rgba(
    decoded: &RgbaImage,
    style: CardBannerStyle,
) -> Option<Arc<RenderImage>> {
    let (sw, sh) = decoded.dimensions();
    if sw == 0 || sh == 0 {
        return None;
    }

    match style {
        CardBannerStyle::Grid | CardBannerStyle::List => {
            let grid_mask = style == CardBannerStyle::Grid;
            let mut thumb = crop_cover(decoded, BANNER_WIDTH, BANNER_HEIGHT, FilterType::Triangle);
            let (w, h) = thumb.dimensions();
            for y in 0..h {
                for x in 0..w {
                    let mask = banner_mask_alpha(x, y, w, h, grid_mask);
                    let px = thumb.get_pixel_mut(x, y);
                    let (r, g, b) = boost_saturation_rgb(
                        f32::from(px[0]),
                        f32::from(px[1]),
                        f32::from(px[2]),
                        1.06,
                    );
                    let a = ((f32::from(px[3]) / 255.0) * mask * 255.0)
                        .clamp(0.0, 255.0)
                        .round() as u8;
                    *px = Rgba([b.round() as u8, g.round() as u8, r.round() as u8, a]);
                }
            }
            Some(Arc::new(RenderImage::new(vec![Frame::new(thumb)])))
        }
        CardBannerStyle::Masonry => {
            let target_w = sw.clamp(1, MASONRY_MAX_WIDTH);
            let scaled_h =
                ((f64::from(sh) * (f64::from(target_w) / f64::from(sw))).round() as u32).max(1);
            let thumb = if scaled_h > MASONRY_MAX_HEIGHT {
                crop_cover(decoded, target_w, MASONRY_MAX_HEIGHT, FilterType::Triangle)
            } else if target_w != sw || scaled_h != sh {
                resize(decoded, target_w, scaled_h, FilterType::Triangle)
            } else {
                decoded.clone()
            };
            Some(rgba_to_render_image(thumb))
        }
    }
}

/// Bomb-safely decodes banner bytes and rasterizes a BGRA [`RenderImage`] in `style`.
pub fn rasterize_card_banner(bytes: &[u8], style: CardBannerStyle) -> Option<Arc<RenderImage>> {
    let decoded = decode_image_bounded(bytes, ImageDecodeLimits::banner()).ok()?;
    rasterize_card_banner_rgba(&decoded, style)
}

/// Bomb-safely decodes icon bytes into a BGRA [`RenderImage`], proportionally
/// downscaling images whose longest edge exceeds `max_edge_px`.
pub fn decode_icon_render_image(bytes: &[u8], max_edge_px: u32) -> Option<Arc<RenderImage>> {
    let decoded = decode_image_bounded(bytes, ImageDecodeLimits::icon()).ok()?;
    let cap = max_edge_px.max(1);
    let (sw, sh) = decoded.dimensions();
    let img = if sw > cap || sh > cap {
        let scale = f64::from(cap) / f64::from(sw.max(sh));
        let tw = ((f64::from(sw) * scale).round() as u32).clamp(1, cap);
        let th = ((f64::from(sh) * scale).round() as u32).clamp(1, cap);
        resize(&decoded, tw, th, FilterType::Triangle)
    } else {
        decoded
    };
    Some(rgba_to_render_image(img))
}

/// Bomb-safely decodes an untrusted server favicon (`256 KiB` / `1024px` / `8 MiB` limits)
/// into a BGRA [`RenderImage`].
pub fn decode_favicon_render_image(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let decoded = decode_image_bounded(bytes, ImageDecodeLimits::favicon()).ok()?;
    Some(rgba_to_render_image(decoded))
}

fn crisp_render_image_from_rgba(
    decoded: &RgbaImage,
    target_min_px: u32,
) -> Option<Arc<RenderImage>> {
    let (w, h) = decoded.dimensions();
    let max_side = w.max(h);
    let rgba = if target_min_px > 0 && max_side < target_min_px {
        let scale = target_min_px.div_ceil(max_side).clamp(1, MAX_PIXEL_SCALE);
        let scaled_w = w.checked_mul(scale)?;
        let scaled_h = h.checked_mul(scale)?;
        resize(decoded, scaled_w, scaled_h, FilterType::Nearest)
    } else {
        decoded.clone()
    };
    Some(rgba_to_render_image(rgba))
}

/// Decodes small square icon bytes with integer nearest-neighbor upscaling so
/// pixel-art edges (such as `64x64` world icons) stay razor-sharp.
pub fn decode_crisp_icon_render_image(
    bytes: &[u8],
    target_min_px: u32,
) -> Option<Arc<RenderImage>> {
    let decoded = decode_image_bounded(bytes, ImageDecodeLimits::icon()).ok()?;
    crisp_render_image_from_rgba(&decoded, target_min_px)
}

/// Decodes icon bytes ONCE into both a crisp icon [`RenderImage`] and its
/// pre-blurred `96x96` ambient Gaussian halo.
pub fn decode_icon_with_halo(bytes: &[u8], target_min_px: u32) -> Option<IconWithHalo> {
    let decoded = decode_image_bounded(bytes, ImageDecodeLimits::icon()).ok()?;
    let icon = crisp_render_image_from_rgba(&decoded, target_min_px)?;
    let halo = rasterize_halo_from_rgba(&decoded);
    Some(IconWithHalo::new(icon, halo))
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::ImageFormat;

    use super::*;

    fn encode_image(w: u32, h: u32, rgba: [u8; 4], format: ImageFormat) -> Vec<u8> {
        let img = RgbaImage::from_pixel(w, h, Rgba(rgba));
        let mut buf = Cursor::new(Vec::new());
        if format == ImageFormat::Jpeg {
            image::DynamicImage::ImageRgba8(img)
                .to_rgb8()
                .write_to(&mut buf, format)
                .expect("encode test jpeg");
        } else {
            img.write_to(&mut buf, format).expect("encode test image");
        }
        buf.into_inner()
    }

    #[test]
    fn halo_gaussian_kernel_is_cached_symmetric_and_normalized() {
        let k1 = halo_gaussian_kernel();
        let k2 = halo_gaussian_kernel();
        assert!(std::ptr::eq(k1.as_ptr(), k2.as_ptr()));
        assert_eq!(k1.len(), HALO_BLUR_RADIUS * 2 + 1);
        let sum: f32 = k1.iter().sum();
        assert!((sum - 1.0).abs() < 1e-5, "kernel sum={sum}");
        for i in 0..HALO_BLUR_RADIUS {
            assert!((k1[i] - k1[k1.len() - 1 - i]).abs() < 1e-6);
        }
    }

    #[test]
    fn halo_is_deterministic_monotonic_and_zero_perimeter() {
        let raw = encode_image(64, 64, [40, 210, 90, 255], ImageFormat::Png);
        let halo_a = rasterize_card_halo(&raw).expect("halo a");
        let halo_b = rasterize_card_halo(&raw).expect("halo b");
        let bytes_a = halo_a.as_bytes(0).expect("halo a bytes");
        assert_eq!(bytes_a, halo_b.as_bytes(0).expect("halo b bytes"));

        let dim = HALO_CANVAS_SIZE as usize;
        let mid = dim / 2;
        let last = dim - 1;
        let off = (mid * dim + mid) * 4;
        let (b, g, r, a) = (bytes_a[off], bytes_a[off + 1], bytes_a[off + 2], bytes_a[off + 3]);
        assert!(a > 160);
        assert!(g > r && g > b);

        let mut prev_a = a;
        for step in 1..=(last - mid) {
            let cur_a = bytes_a[(mid * dim + mid + step) * 4 + 3];
            assert!(cur_a <= prev_a);
            prev_a = cur_a;
        }
        assert_eq!(prev_a, 0);
        for (x, y) in [(0, 0), (last, 0), (0, last), (last, last), (mid, 0), (0, mid)] {
            assert_eq!(bytes_a[(y * dim + x) * 4 + 3], 0);
        }
        assert!(rasterize_card_halo(&encode_image(16, 16, [0, 0, 0, 0], ImageFormat::Png)).is_none());
    }

    #[test]
    fn decode_image_bounded_rejects_bombs_oversized_and_markup() {
        assert_eq!(
            decode_image_bounded(&[], ImageDecodeLimits::favicon()),
            Err(ImageDecodeError::EmptyInput)
        );
        let svg = br#"  <svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"></svg>"#;
        assert_eq!(
            decode_image_bounded(svg, ImageDecodeLimits::icon()),
            Err(ImageDecodeError::UnsupportedMarkup)
        );
        assert_eq!(
            decode_image_bounded(b"not an image", ImageDecodeLimits::icon()),
            Err(ImageDecodeError::InvalidHeader)
        );
        let oversized = vec![0u8; ImageDecodeLimits::favicon().max_input_bytes + 1];
        assert!(matches!(
            decode_image_bounded(&oversized, ImageDecodeLimits::favicon()),
            Err(ImageDecodeError::InputTooLarge { .. })
        ));

        let mut bomb = Vec::new();
        bomb.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        bomb.extend_from_slice(&13u32.to_be_bytes());
        bomb.extend_from_slice(b"IHDR");
        bomb.extend_from_slice(&10_000u32.to_be_bytes());
        bomb.extend_from_slice(&10_000u32.to_be_bytes());
        bomb.extend_from_slice(&[8, 6, 0, 0, 0]);
        bomb.extend_from_slice(&0u32.to_be_bytes());
        assert!(decode_image_bounded(&bomb, ImageDecodeLimits::favicon()).is_err());
    }

    #[test]
    fn banners_and_crisp_icons_produce_expected_dimensions_and_bgra() {
        let raw = encode_image(640, 360, [220, 80, 40, 255], ImageFormat::WebP);
        let grid = rasterize_card_banner(&raw, CardBannerStyle::Grid).expect("grid banner");
        assert_eq!(
            (grid.size(0).width.0, grid.size(0).height.0),
            (BANNER_WIDTH as i32, BANNER_HEIGHT as i32)
        );
        let gb = grid.as_bytes(0).expect("grid bytes");
        assert!(gb[2] > gb[0] && gb[3] > 200);
        assert!(gb[((BANNER_HEIGHT as usize - 1) * BANNER_WIDTH as usize) * 4 + 3] < 8);

        let list = rasterize_card_banner(&raw, CardBannerStyle::List).expect("list banner");
        let lb = list.as_bytes(0).expect("list bytes");
        assert!(lb[(BANNER_WIDTH as usize - 1) * 4 + 3] > 200 && lb[3] == 0);

        let tall = encode_image(600, 1200, [10, 20, 30, 255], ImageFormat::Png);
        let masonry = rasterize_card_banner(&tall, CardBannerStyle::Masonry).expect("masonry");
        assert_eq!(
            (masonry.size(0).width.0, masonry.size(0).height.0),
            (MASONRY_MAX_WIDTH as i32, MASONRY_MAX_HEIGHT as i32)
        );

        let icon_raw = encode_image(64, 64, [10, 120, 230, 255], ImageFormat::Png);
        let bundle = decode_icon_with_halo(&icon_raw, 128).expect("icon with halo");
        assert_eq!((bundle.icon().size(0).width.0, bundle.icon().size(0).height.0), (128, 128));
        assert_eq!(
            bundle.halo().map(|h| (h.size(0).width.0, h.size(0).height.0)),
            Some((HALO_CANVAS_SIZE as i32, HALO_CANVAS_SIZE as i32))
        );

        let big_icon = encode_image(256, 128, [220, 80, 40, 255], ImageFormat::Png);
        let shrunk = decode_icon_render_image(&big_icon, MAX_ICON_EDGE_PX).expect("shrunk icon");
        assert_eq!((shrunk.size(0).width.0, shrunk.size(0).height.0), (128, 64));
    }
}
