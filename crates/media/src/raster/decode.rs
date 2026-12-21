// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Bomb-safe bounded image decoding, header sniffing, RGBA-to-BGRA GPUI
//! [`RenderImage`] conversion, saturation boost, and cover-crop resizing.

use std::fmt;
use std::io::Cursor;
use std::sync::Arc;

use gpui_kit::RenderImage;
use image::imageops::{FilterType, crop_imm, resize};
use image::{Frame, ImageReader, Limits, RgbaImage};

/// Default maximum pixel edge for decoded project/server icons.
pub const MAX_ICON_EDGE_PX: u32 = 128;
/// Maximum integer nearest-neighbor upscale multiplier for crisp small icons.
pub const MAX_PIXEL_SCALE: u32 = 8;

/// Resource bounds enforced by [`decode_image_bounded`] to prevent memory and
/// decompression bombs from untrusted remote or local images.
///
/// Built from one of the presets ([`ImageDecodeLimits::favicon`], `icon`,
/// `banner`, `screenshot`) and the `with_*` setters, all `const fn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ImageDecodeLimits {
    /// Maximum encoded input byte length accepted prior to decoding.
    pub max_input_bytes: usize,
    /// Maximum decoded image width in pixels.
    pub max_width: u32,
    /// Maximum decoded image height in pixels.
    pub max_height: u32,
    /// Maximum decoder allocation budget in bytes (`image::Limits::max_alloc`).
    pub max_alloc_bytes: u64,
}

impl ImageDecodeLimits {
    /// Strict limits for untrusted remote server favicons (`256 KiB` / `1024px` / `8 MiB`).
    pub const fn favicon() -> Self {
        Self {
            max_input_bytes: 256 * 1024,
            max_width: 1024,
            max_height: 1024,
            max_alloc_bytes: 8 * 1024 * 1024,
        }
    }

    /// Limits for hub project icons, world icons, and halos (`4 MiB` / `4096px` / `64 MiB`).
    pub const fn icon() -> Self {
        Self {
            max_input_bytes: 4 * 1024 * 1024,
            max_width: 4096,
            max_height: 4096,
            max_alloc_bytes: 64 * 1024 * 1024,
        }
    }

    /// Limits for Discover gallery banners and covers (`16 MiB` / `8192px` / `192 MiB`).
    pub const fn banner() -> Self {
        Self {
            max_input_bytes: 16 * 1024 * 1024,
            max_width: 8192,
            max_height: 8192,
            max_alloc_bytes: 192 * 1024 * 1024,
        }
    }

    /// Limits for full-resolution local screenshots (`32 MiB` / `16384px` / `256 MiB`).
    pub const fn screenshot() -> Self {
        Self {
            max_input_bytes: 32 * 1024 * 1024,
            max_width: 16384,
            max_height: 16384,
            max_alloc_bytes: 256 * 1024 * 1024,
        }
    }

    /// The longest encoded input accepted, in bytes.
    pub const fn with_max_input_bytes(mut self, max_input_bytes: usize) -> Self {
        self.max_input_bytes = max_input_bytes;
        self
    }

    /// The widest decoded image accepted, in pixels.
    pub const fn with_max_width(mut self, max_width: u32) -> Self {
        self.max_width = max_width;
        self
    }

    /// The tallest decoded image accepted, in pixels.
    pub const fn with_max_height(mut self, max_height: u32) -> Self {
        self.max_height = max_height;
        self
    }

    /// What the decoder may allocate, in bytes (`image::Limits::max_alloc`).
    pub const fn with_max_alloc_bytes(mut self, max_alloc_bytes: u64) -> Self {
        self.max_alloc_bytes = max_alloc_bytes;
        self
    }
}

impl Default for ImageDecodeLimits {
    fn default() -> Self {
        Self::icon()
    }
}

/// Reason why [`decode_image_bounded`] rejected an input payload.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImageDecodeError {
    EmptyInput,
    InputTooLarge { actual: usize, max: usize },
    UnsupportedMarkup,
    InvalidHeader,
    ZeroDimensions,
    DimensionsExceedLimit {
        width: u32,
        height: u32,
        max_width: u32,
        max_height: u32,
    },
    DecodeFailed(String),
}

impl fmt::Display for ImageDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "image input is empty"),
            Self::InputTooLarge { actual, max } => {
                write!(f, "image input size {actual} exceeds limit {max}")
            }
            Self::UnsupportedMarkup => write!(f, "markup payload (SVG/XML/HTML) is not supported"),
            Self::InvalidHeader => write!(f, "unrecognized raster image header"),
            Self::ZeroDimensions => write!(f, "decoded image has zero width or height"),
            Self::DimensionsExceedLimit {
                width,
                height,
                max_width,
                max_height,
            } => write!(
                f,
                "image dimensions {width}x{height} exceed limit {max_width}x{max_height}"
            ),
            Self::DecodeFailed(msg) => write!(f, "image decode failed: {msg}"),
        }
    }
}

impl std::error::Error for ImageDecodeError {}

/// Returns `true` when `url` appears to reference a vector `.svg` asset.
pub fn looks_like_svg_url(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    path.to_ascii_lowercase().ends_with(".svg")
}

/// Returns `true` when `bytes` appear to begin with SVG/XML/HTML markup (`<`).
pub fn looks_like_markup(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(256)];
    let trimmed = head
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .map(|pos| &head[pos..])
        .unwrap_or(head);
    trimmed.first() == Some(&b'<')
}

/// Fast magic-byte validation for supported raster formats (PNG, JPEG, WebP, GIF, BMP, ICO/CUR).
pub fn has_valid_image_header(bytes: &[u8]) -> bool {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return true;
    }
    if bytes.starts_with(b"\xff\xd8\xff") {
        return true;
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return true;
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return true;
    }
    if bytes.len() >= 12 && bytes.starts_with(b"BM") {
        return true;
    }
    bytes.len() >= 6
        && (bytes.starts_with(b"\x00\x00\x01\x00") || bytes.starts_with(b"\x00\x00\x02\x00"))
}

/// Decodes raster image bytes into an RGBA buffer while strictly enforcing [`ImageDecodeLimits`].
pub fn decode_image_bounded(
    bytes: &[u8],
    limits: ImageDecodeLimits,
) -> Result<RgbaImage, ImageDecodeError> {
    if bytes.is_empty() {
        return Err(ImageDecodeError::EmptyInput);
    }
    if bytes.len() > limits.max_input_bytes {
        return Err(ImageDecodeError::InputTooLarge {
            actual: bytes.len(),
            max: limits.max_input_bytes,
        });
    }
    if looks_like_markup(bytes) {
        return Err(ImageDecodeError::UnsupportedMarkup);
    }
    if !has_valid_image_header(bytes) {
        return Err(ImageDecodeError::InvalidHeader);
    }

    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|err| ImageDecodeError::DecodeFailed(err.to_string()))?;

    let mut img_limits = Limits::default();
    img_limits.max_image_width = Some(limits.max_width);
    img_limits.max_image_height = Some(limits.max_height);
    img_limits.max_alloc = Some(limits.max_alloc_bytes);
    reader.limits(img_limits);

    let decoded = reader
        .decode()
        .map_err(|err| ImageDecodeError::DecodeFailed(err.to_string()))?
        .into_rgba8();
    let (width, height) = decoded.dimensions();
    if width == 0 || height == 0 {
        return Err(ImageDecodeError::ZeroDimensions);
    }
    if width > limits.max_width || height > limits.max_height {
        return Err(ImageDecodeError::DimensionsExceedLimit {
            width,
            height,
            max_width: limits.max_width,
            max_height: limits.max_height,
        });
    }
    Ok(decoded)
}

/// Converts an RGBA raster image in-place to BGRA byte order and wraps it in a GPUI [`RenderImage`].
pub fn rgba_to_render_image(mut rgba: RgbaImage) -> Arc<RenderImage> {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![Frame::new(rgba)]))
}

/// Rec.709 luma-preserving RGB saturation multiplier.
#[inline]
pub fn boost_saturation_rgb(r: f32, g: f32, b: f32, factor: f32) -> (f32, f32, f32) {
    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    (
        (luma + (r - luma) * factor).clamp(0.0, 255.0),
        (luma + (g - luma) * factor).clamp(0.0, 255.0),
        (luma + (b - luma) * factor).clamp(0.0, 255.0),
    )
}

/// Center-crops `src` to match `target_w x target_h` aspect ratio and resizes with `filter`.
pub fn crop_cover(src: &RgbaImage, target_w: u32, target_h: u32, filter: FilterType) -> RgbaImage {
    let (sw, sh) = src.dimensions();
    if sw == 0 || sh == 0 || target_w == 0 || target_h == 0 {
        return RgbaImage::new(target_w.max(1), target_h.max(1));
    }
    let src_ratio = f64::from(sw) / f64::from(sh);
    let dst_ratio = f64::from(target_w) / f64::from(target_h);
    let (cx, cy, cw, ch) = if src_ratio > dst_ratio {
        let cw = ((f64::from(sh) * dst_ratio).round() as u32).clamp(1, sw);
        ((sw - cw) / 2, 0, cw, sh)
    } else {
        let ch = ((f64::from(sw) / dst_ratio).round() as u32).clamp(1, sh);
        (0, (sh - ch) / 2, sw, ch)
    };
    let cropped = crop_imm(src, cx, cy, cw, ch).to_image();
    resize(&cropped, target_w, target_h, filter)
}
