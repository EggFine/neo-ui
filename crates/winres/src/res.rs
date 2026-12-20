// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Pure-Rust Win32 `.res` file generator used as a deterministic fallback when
//! `rc.exe` (Windows SDK resource compiler) is not available on the host.
//!
//! Emits:
//! - `RT_ICON` (3) frames extracted from an optional `.ico` file (`LANG_EN_US`)
//! - `RT_GROUP_ICON` (14, ID 1, `LANG_EN_US`) referencing those frames
//! - `RT_MANIFEST` (24, ID 1, `LANG_NEUTRAL`) containing the UTF-8 SxS manifest

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_MANIFEST: u16 = 24;

/// `LANG_NEUTRAL` (`0x0000`): avoids `CVT1100` collisions with `gpui-pre`'s
/// `0x0409` manifest resource while taking priority in Windows' SxS loader
/// (`LdrFindResource_U` resolves `LANG_NEUTRAL` first).
const LANG_NEUTRAL: u16 = 0x0000;
const LANG_EN_US: u16 = 0x0409;

/// Standard 32-byte empty `.res` file header record required at offset 0.
const EMPTY_RES_HEADER: [u8; 32] = [
    0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00, 0xFF, 0xFF, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00,
];

/// Builds a valid Win32 `.res` binary payload in memory containing optional
/// `.ico` frames (`RT_ICON` + `RT_GROUP_ICON` ID 1) and `RT_MANIFEST` (ID 1,
/// `LANG_NEUTRAL`).
pub fn build_minimal_res_bytes(
    ico_bytes: Option<&[u8]>,
    manifest_bytes: &[u8],
) -> io::Result<Vec<u8>> {
    let mut out = Vec::with_capacity(manifest_bytes.len().saturating_add(1024));
    out.extend_from_slice(&EMPTY_RES_HEADER);

    if let Some(ico) = ico_bytes {
        append_ico_resources(&mut out, ico)?;
    }

    push_res_entry(&mut out, RT_MANIFEST, 1, LANG_NEUTRAL, manifest_bytes)?;
    Ok(out)
}

/// Writes a valid Win32 `.res` file to `res_path` containing optional
/// `ico_path` frames and `manifest_bytes`.
pub fn write_minimal_res(
    ico_path: Option<&Path>,
    manifest_bytes: &[u8],
    res_path: &Path,
) -> io::Result<()> {
    let ico_bytes = match ico_path {
        Some(path) => Some(fs::read(path)?),
        None => None,
    };
    let bytes = build_minimal_res_bytes(ico_bytes.as_deref(), manifest_bytes)?;
    fs::write(res_path, bytes)
}

fn append_ico_resources(out: &mut Vec<u8>, ico: &[u8]) -> io::Result<()> {
    if ico.len() < 6 {
        return Err(io::Error::new(ErrorKind::InvalidData, "icon.ico too small"));
    }
    let reserved = u16::from_le_bytes([ico[0], ico[1]]);
    let img_type = u16::from_le_bytes([ico[2], ico[3]]);
    let count = usize::from(u16::from_le_bytes([ico[4], ico[5]]));
    let header_end = 6usize
        .checked_add(count.saturating_mul(16))
        .ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "icon.ico directory overflow"))?;
    if reserved != 0 || img_type != 1 || count == 0 || ico.len() < header_end {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "invalid icon.ico directory",
        ));
    }

    let mut grp_data = Vec::with_capacity(6 + count * 14);
    grp_data.extend_from_slice(&ico[0..6]);

    for idx in 0..count {
        let off = 6 + idx * 16;
        let bytes_in_res = u32::from_le_bytes([
            ico[off + 8],
            ico[off + 9],
            ico[off + 10],
            ico[off + 11],
        ]) as usize;
        let img_offset = u32::from_le_bytes([
            ico[off + 12],
            ico[off + 13],
            ico[off + 14],
            ico[off + 15],
        ]) as usize;
        let end = img_offset
            .checked_add(bytes_in_res)
            .ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "icon frame offset overflow"))?;
        let frame = ico
            .get(img_offset..end)
            .ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "icon frame out of range"))?;
        let icon_id = u16::try_from(idx + 1)
            .map_err(|_| io::Error::new(ErrorKind::InvalidData, "too many icon frames"))?;
        push_res_entry(out, RT_ICON, icon_id, LANG_EN_US, frame)?;

        // GRPICONDIRENTRY is the first 12 bytes of ICONDIRENTRY + 2-byte resource ID.
        grp_data.extend_from_slice(&ico[off..off + 12]);
        grp_data.extend_from_slice(&icon_id.to_le_bytes());
    }

    push_res_entry(out, RT_GROUP_ICON, 1, LANG_EN_US, &grp_data)
}

fn push_res_entry(
    out: &mut Vec<u8>,
    res_type: u16,
    res_id: u16,
    lang_id: u16,
    data: &[u8],
) -> io::Result<()> {
    let data_size = u32::try_from(data.len())
        .map_err(|_| io::Error::new(ErrorKind::InvalidData, "resource payload exceeds u32"))?;
    let header_size: u32 = 32;
    out.extend_from_slice(&data_size.to_le_bytes());
    out.extend_from_slice(&header_size.to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&res_type.to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&res_id.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    out.extend_from_slice(&0x1030u16.to_le_bytes()); // MemoryFlags
    out.extend_from_slice(&lang_id.to_le_bytes()); // LanguageId
    out.extend_from_slice(&0u32.to_le_bytes()); // Version
    out.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    out.extend_from_slice(data);
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_single_frame_ico(frame_payload: &[u8]) -> Vec<u8> {
        let mut ico = Vec::new();
        ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // type = ICO
        ico.extend_from_slice(&1u16.to_le_bytes()); // count = 1
        ico.push(16); // width
        ico.push(16); // height
        ico.push(0); // color count
        ico.push(0); // reserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // planes
        ico.extend_from_slice(&32u16.to_le_bytes()); // bpp
        ico.extend_from_slice(&(frame_payload.len() as u32).to_le_bytes());
        ico.extend_from_slice(&(22u32).to_le_bytes()); // offset = 6 + 16
        ico.extend_from_slice(frame_payload);
        ico
    }

    #[test]
    fn minimal_res_embeds_icon_group_and_manifest_with_dword_alignment() {
        let frame = b"\x89PNG\r\n\x1a\nFRAME";
        let ico = sample_single_frame_ico(frame);
        let manifest = b"<assembly/>";
        let res = build_minimal_res_bytes(Some(&ico), manifest).expect("build .res");

        assert_eq!(&res[..32], &EMPTY_RES_HEADER);
        assert_eq!(res.len() % 4, 0);

        // First entry after empty header: RT_ICON (3), ID 1, LANG_EN_US (0x0409).
        let entry1 = &res[32..];
        let size1 = u32::from_le_bytes([entry1[0], entry1[1], entry1[2], entry1[3]]) as usize;
        assert_eq!(size1, frame.len());
        assert_eq!(u16::from_le_bytes([entry1[10], entry1[11]]), RT_ICON);
        assert_eq!(u16::from_le_bytes([entry1[14], entry1[15]]), 1);
        assert_eq!(u16::from_le_bytes([entry1[22], entry1[23]]), LANG_EN_US);
        assert_eq!(&entry1[32..32 + size1], frame);
    }

    #[test]
    fn minimal_res_rejects_corrupt_ico_headers() {
        assert!(build_minimal_res_bytes(Some(&[0, 1, 2]), b"<a/>").is_err());
        // Valid length, count = 0
        assert!(build_minimal_res_bytes(Some(&[0, 0, 1, 0, 0, 0]), b"<a/>").is_err());
        // Invalid type = 2 (CUR)
        assert!(build_minimal_res_bytes(Some(&[0, 0, 2, 0, 1, 0]), b"<a/>").is_err());
    }
}
