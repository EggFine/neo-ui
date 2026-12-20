// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Multi-size `.ico` and `.png` icon encoding for desktop shortcuts using
//! `image::codecs::ico::{IcoEncoder, IcoFrame}` (zero hand-rolled ICO headers)
//! with crisp nearest-neighbor pixel-art scaling and bounded disk image loading.

use std::fs::{self, File};
use std::io::{Cursor, Read as _};
use std::path::Path;

use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder as _, ImageReader, Limits};

/// Multi-size icon dimensions embedded as crisp nearest-neighbor PNG frames inside `.ico`.
pub const SHORTCUT_ICO_SIZES: [u32; 4] = [16, 32, 48, 256];

/// Maximum decoded source icon dimension accepted by [`encode_rgba_to_ico`].
pub const MAX_SOURCE_ICON_DIMENSION: u32 = 4096;

/// Nearest-neighbor resize of RGBA pixels into a square `target x target` RGBA
/// canvas, aspect-fit centered on transparent pixels so pixel art stays crisp.
pub(crate) fn resize_nearest_square_rgba(
    src_w: u32,
    src_h: u32,
    src_rgba: &[u8],
    target: u32,
) -> Result<Vec<u8>, String> {
    if src_w == 0 || src_h == 0 || target == 0 {
        return Err("Icon dimensions must be non-zero".to_string());
    }
    let target_usize = target as usize;
    let out_len = target_usize
        .checked_mul(target_usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "Target icon dimensions overflowed".to_string())?;
    let mut out = vec![0u8; out_len];

    let max_dim = u64::from(src_w.max(src_h));
    let target_u64 = u64::from(target);
    let draw_w = ((u64::from(src_w) * target_u64 + max_dim / 2) / max_dim).clamp(1, target_u64) as u32;
    let draw_h = ((u64::from(src_h) * target_u64 + max_dim / 2) / max_dim).clamp(1, target_u64) as u32;
    let offset_x = (target - draw_w) / 2;
    let offset_y = (target - draw_h) / 2;

    let src_w_usize = src_w as usize;
    for y in 0..draw_h {
        let src_y = ((u64::from(y) * u64::from(src_h)) / u64::from(draw_h))
            .min(u64::from(src_h) - 1) as usize;
        let dst_y = (y + offset_y) as usize;
        for x in 0..draw_w {
            let src_x = ((u64::from(x) * u64::from(src_w)) / u64::from(draw_w))
                .min(u64::from(src_w) - 1) as usize;
            let dst_x = (x + offset_x) as usize;
            let src_idx = (src_y * src_w_usize + src_x) * 4;
            let dst_idx = (dst_y * target_usize + dst_x) * 4;
            if let (Some(src_px), Some(dst_px)) = (
                src_rgba.get(src_idx..src_idx + 4),
                out.get_mut(dst_idx..dst_idx + 4),
            ) {
                dst_px.copy_from_slice(src_px);
            }
        }
    }
    Ok(out)
}

fn validate_rgba_source(width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err("Icon width and height must be non-zero".to_string());
    }
    if width > MAX_SOURCE_ICON_DIMENSION || height > MAX_SOURCE_ICON_DIMENSION {
        return Err(format!(
            "Icon dimensions {width}x{height} exceed maximum supported size {MAX_SOURCE_ICON_DIMENSION}"
        ));
    }
    let expected_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "Icon pixel buffer size overflowed".to_string())?;
    if rgba.len() != expected_len {
        return Err(format!(
            "Invalid RGBA buffer length: expected {expected_len} bytes for {width}x{height}, got {}",
            rgba.len()
        ));
    }
    Ok(())
}

/// Encodes raw RGBA8 pixels into a multi-size PNG-in-ICO (`.ico`) container
/// containing nearest-neighbor 16x16, 32x32, 48x48, and 256x256 frames via
/// [`image::codecs::ico::IcoEncoder`].
pub fn encode_rgba_to_ico(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    validate_rgba_source(width, height, rgba)?;

    let mut frames: Vec<IcoFrame<'static>> = Vec::with_capacity(SHORTCUT_ICO_SIZES.len());
    for size in SHORTCUT_ICO_SIZES {
        let scaled = resize_nearest_square_rgba(width, height, rgba, size)?;
        let frame = IcoFrame::as_png(&scaled, size, size, ExtendedColorType::Rgba8)
            .map_err(|err| format!("Failed to encode {size}px ICO frame: {err}"))?;
        frames.push(frame);
    }

    let mut ico = Vec::new();
    IcoEncoder::new(&mut ico)
        .encode_images(&frames)
        .map_err(|err| format!("Failed to write ICO container: {err}"))?;
    Ok(ico)
}

/// Encodes raw RGBA8 pixels into a crisp nearest-neighbor 256x256 PNG icon
/// (used for FreeDesktop `.desktop` shortcuts on Linux).
pub fn encode_rgba_to_png_256(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    validate_rgba_source(width, height, rgba)?;
    let scaled = resize_nearest_square_rgba(width, height, rgba, 256)?;
    let mut buf = Vec::new();
    PngEncoder::new(&mut buf)
        .write_image(&scaled, 256, 256, ExtendedColorType::Rgba8)
        .map_err(|err| format!("Failed to encode 256px PNG icon: {err}"))?;
    Ok(buf)
}

/// Safely loads and decodes an on-disk image into `(width, height, rgba8)` while
/// enforcing file-size and decoded-dimension limits against decompression bombs.
pub fn load_image_file_as_rgba(
    path: &Path,
    max_file_bytes: u64,
    max_dim: u32,
) -> Option<(u32, u32, Vec<u8>)> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > max_file_bytes {
        return None;
    }

    let file = File::open(path).ok()?;
    let mut raw_bytes = Vec::new();
    file.take(max_file_bytes.saturating_add(1))
        .read_to_end(&mut raw_bytes)
        .ok()?;
    if raw_bytes.is_empty() || raw_bytes.len() as u64 > max_file_bytes {
        return None;
    }

    let capped_dim = max_dim.min(MAX_SOURCE_ICON_DIMENSION);
    let mut limits = Limits::default();
    limits.max_image_width = Some(capped_dim);
    limits.max_image_height = Some(capped_dim);
    limits.max_alloc = Some(64 * 1024 * 1024);

    let mut reader = ImageReader::new(Cursor::new(&raw_bytes))
        .with_guessed_format()
        .ok()?;
    reader.limits(limits);
    let decoded = reader.decode().ok()?.to_rgba8();
    let (w, h) = decoded.dimensions();
    if w == 0 || h == 0 || w > capped_dim || h > capped_dim {
        return None;
    }
    Some((w, h, decoded.into_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_rgba_to_ico_uses_ico_encoder_with_nearest_neighbor_frames() {
        let rgba: Vec<u8> = vec![
            255, 0, 0, 255, 0, 255, 0, 255, // top row: red, green
            0, 0, 255, 255, 255, 255, 0, 255, // bottom row: blue, yellow
        ];
        let ico = encode_rgba_to_ico(2, 2, &rgba).expect("encode ico");

        assert!(ico.len() > 6 + 16 * 4);
        assert_eq!(u16::from_le_bytes([ico[0], ico[1]]), 0);
        assert_eq!(u16::from_le_bytes([ico[2], ico[3]]), 1);
        assert_eq!(u16::from_le_bytes([ico[4], ico[5]]), 4);

        let expected_dims: [(u8, u32); 4] = [(16, 16), (32, 32), (48, 48), (0, 256)];
        for (i, (dir_dim, actual_dim)) in expected_dims.iter().enumerate() {
            let entry_off = 6 + i * 16;
            assert_eq!(ico[entry_off], *dir_dim);
            assert_eq!(ico[entry_off + 1], *dir_dim);
            let size = u32::from_le_bytes([
                ico[entry_off + 8],
                ico[entry_off + 9],
                ico[entry_off + 10],
                ico[entry_off + 11],
            ]) as usize;
            let offset = u32::from_le_bytes([
                ico[entry_off + 12],
                ico[entry_off + 13],
                ico[entry_off + 14],
                ico[entry_off + 15],
            ]) as usize;
            let frame_bytes = &ico[offset..offset + size];
            assert_eq!(&frame_bytes[..8], b"\x89PNG\r\n\x1a\n");

            let decoded =
                image::load_from_memory_with_format(frame_bytes, image::ImageFormat::Png)
                    .expect("decode embedded png")
                    .to_rgba8();
            assert_eq!(decoded.dimensions(), (*actual_dim, *actual_dim));
            assert_eq!(decoded.get_pixel(0, 0).0, [255, 0, 0, 255]);
            assert_eq!(decoded.get_pixel(*actual_dim - 1, 0).0, [0, 255, 0, 255]);
            assert_eq!(decoded.get_pixel(0, *actual_dim - 1).0, [0, 0, 255, 255]);
            assert_eq!(
                decoded.get_pixel(*actual_dim - 1, *actual_dim - 1).0,
                [255, 255, 0, 255]
            );
        }

        assert!(encode_rgba_to_ico(0, 16, &[]).is_err());
        assert!(encode_rgba_to_ico(2, 2, &[0u8; 4]).is_err());
    }
}
