// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Single-source numeric, byte-size, memory, download-count, and transfer-speed
//! formatters shared across NeoCraft Launcher (NCL) and NeoServer Launcher (NSL).

const KIB: u64 = 1024;
const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * 1024 * 1024;
const TIB: u64 = 1024 * 1024 * 1024 * 1024;

/// Formats a byte count into a human-readable string (`"0 B"`, `"512 B"`,
/// `"1 KB"`, `"4.2 MB"`, `"1.3 GB"`, `"2.5 TB"`).
pub fn format_bytes(bytes: u64) -> String {
    if bytes < KIB {
        format!("{bytes} B")
    } else if bytes < MIB {
        format!("{:.0} KB", bytes as f64 / KIB as f64)
    } else if bytes < GIB {
        format!("{:.1} MB", bytes as f64 / MIB as f64)
    } else if bytes < TIB {
        format!("{:.1} GB", bytes as f64 / GIB as f64)
    } else {
        format!("{:.1} TB", bytes as f64 / TIB as f64)
    }
}

/// Formats memory in MiB (`< 1024` -> `"768 MB"`, `>= 1024` -> `"4 GB"`,
/// `"1.5 GB"`, `"1.25 GB"` with up to 2 decimals and trailing zeros stripped).
pub fn format_memory_mb(mb: u64) -> String {
    format_memory_mb_prec(mb, 2)
}

/// Formats memory in MiB with a configurable maximum decimal precision (`0..=4`),
/// trimming trailing zeros and dangling decimal points.
pub fn format_memory_mb_prec(mb: u64, max_decimals: usize) -> String {
    if mb < KIB {
        return format!("{mb} MB");
    }
    let gb = mb as f64 / KIB as f64;
    let formatted = format!("{gb:.prec$}", prec = max_decimals.min(4));
    let trimmed = if formatted.contains('.') {
        formatted.trim_end_matches('0').trim_end_matches('.')
    } else {
        formatted.as_str()
    };
    format!("{trimmed} GB")
}

/// Formats download/install counts compactly (`"0"`, `"999"`, `"1.2K"`, `"15K"`,
/// `"3.4M"`, `"1.2B"`).
pub fn format_downloads(count: u64) -> String {
    const THOUSAND: f64 = 1_000.0;
    const MILLION: f64 = 1_000_000.0;
    const BILLION: f64 = 1_000_000_000.0;

    if count < 1_000 {
        return count.to_string();
    }
    let (value, suffix) = if count < 1_000_000 {
        (count as f64 / THOUSAND, "K")
    } else if count < 1_000_000_000 {
        (count as f64 / MILLION, "M")
    } else {
        (count as f64 / BILLION, "B")
    };
    if value >= 100.0 {
        format!("{value:.0}{suffix}")
    } else {
        let raw = format!("{value:.1}");
        let trimmed = raw.trim_end_matches('0').trim_end_matches('.');
        format!("{trimmed}{suffix}")
    }
}

/// Formats a transfer speed in bytes per second (`"0 B/s"`, `"512 B/s"`,
/// `"128 KB/s"`, `"12.5 MB/s"`, `"1.2 GB/s"`).
pub fn format_speed_bps(bytes_per_sec: u64) -> String {
    format!("{}/s", format_bytes(bytes_per_sec))
}

/// Formats an integer with ASCII thousands separators (`"0"`, `"999"`,
/// `"1,000"`, `"1,234,567"`).
pub fn format_thousands(value: u64) -> String {
    let digits = value.to_string();
    let len = digits.len();
    if len <= 3 {
        return digits;
    }
    let mut out = String::with_capacity(len + (len - 1) / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        format_bytes, format_downloads, format_memory_mb, format_memory_mb_prec, format_speed_bps,
        format_thousands,
    };

    #[::core::prelude::v1::test]
    fn format_bytes_handles_zero_and_all_units() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1), "1 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1 KB");
        assert_eq!(format_bytes(812 * 1024), "812 KB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MB");
        assert_eq!(format_bytes(1_572_864), "1.5 MB");
        assert_eq!(format_bytes(2 * 1024 * 1024 * 1024), "2.0 GB");
        assert_eq!(format_bytes(3 * 1024 * 1024 * 1024 * 1024), "3.0 TB");
    }

    #[::core::prelude::v1::test]
    fn format_memory_mb_strips_trailing_zeros_and_respects_precision() {
        assert_eq!(format_memory_mb(0), "0 MB");
        assert_eq!(format_memory_mb(768), "768 MB");
        assert_eq!(format_memory_mb(1024), "1 GB");
        assert_eq!(format_memory_mb(1536), "1.5 GB");
        assert_eq!(format_memory_mb(1280), "1.25 GB");
        assert_eq!(format_memory_mb(4096), "4 GB");
        assert_eq!(format_memory_mb_prec(1280, 1), "1.2 GB");
        assert_eq!(format_memory_mb_prec(1280, 0), "1 GB");
    }

    #[::core::prelude::v1::test]
    fn format_downloads_formats_compact_tiers() {
        assert_eq!(format_downloads(0), "0");
        assert_eq!(format_downloads(42), "42");
        assert_eq!(format_downloads(999), "999");
        assert_eq!(format_downloads(1_000), "1K");
        assert_eq!(format_downloads(1_250), "1.2K");
        assert_eq!(format_downloads(15_400), "15.4K");
        assert_eq!(format_downloads(250_000), "250K");
        assert_eq!(format_downloads(1_000_000), "1M");
        assert_eq!(format_downloads(3_450_000), "3.5M");
        assert_eq!(format_downloads(2_300_000_000), "2.3B");
    }

    #[::core::prelude::v1::test]
    fn format_speed_bps_and_thousands_cover_boundaries() {
        assert_eq!(format_speed_bps(0), "0 B/s");
        assert_eq!(format_speed_bps(512), "512 B/s");
        assert_eq!(format_speed_bps(2048), "2 KB/s");
        assert_eq!(format_speed_bps(5 * 1024 * 1024), "5.0 MB/s");

        assert_eq!(format_thousands(0), "0");
        assert_eq!(format_thousands(999), "999");
        assert_eq!(format_thousands(1_000), "1,000");
        assert_eq!(format_thousands(12_345), "12,345");
        assert_eq!(format_thousands(1_234_567), "1,234,567");
        assert_eq!(format_thousands(9_876_543_210), "9,876,543,210");
    }
}
