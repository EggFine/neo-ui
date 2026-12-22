// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The clipboard's text, as Excel writes and reads it.

use super::super::tsv::{decode, encode};

fn rows(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|row| row.iter().map(|cell| (*cell).to_owned()).collect())
        .collect()
}

#[::core::prelude::v1::test]
fn cells_are_split_by_tabs_and_rows_end_with_crlf() {
    let sheet = rows(&[&["名称", "数量"], &["苹果", "3"]]);
    let text = encode(&sheet);
    assert_eq!(text, "名称\t数量\r\n苹果\t3\r\n");
    assert_eq!(decode(&text), sheet);
}

#[::core::prelude::v1::test]
fn a_cell_with_a_tab_a_line_break_or_a_leading_quote_is_quoted() {
    let sheet = rows(&[
        &["a\tb", "上\n下", "\"引号\"", "说\"你好\""],
        &["\r\n", "", "x"],
    ]);
    let text = encode(&sheet);
    assert_eq!(
        text,
        "\"a\tb\"\t\"上\n下\"\t\"\"\"引号\"\"\"\t说\"你好\"\r\n\"\r\n\"\t\tx\r\n"
    );
    assert_eq!(decode(&text), sheet, "round trip");
}

#[::core::prelude::v1::test]
fn rows_may_end_with_lf_cr_or_crlf_and_the_last_line_end_makes_no_row() {
    assert_eq!(decode("a\tb\nc\td"), rows(&[&["a", "b"], &["c", "d"]]));
    assert_eq!(decode("a\rb\r"), rows(&[&["a"], &["b"]]));
    assert_eq!(decode("a\r\nb\r\n"), rows(&[&["a"], &["b"]]));
    assert_eq!(decode("a\r\n\r\n"), rows(&[&["a"], &[""]]));
    assert_eq!(decode("\r\n"), rows(&[&[""]]));
    assert_eq!(decode(""), Vec::<Vec<String>>::new());
    assert_eq!(decode("a\t"), rows(&[&["a", ""]]));
    // Rows keep as many cells as they have.
    assert_eq!(decode("a\tb\tc\r\nd"), rows(&[&["a", "b", "c"], &["d"]]));
}

#[::core::prelude::v1::test]
fn quotes_are_read_as_excel_reads_them() {
    // Doubled quotes in a quoted cell are one; a line break and a tab
    // inside it stay.
    assert_eq!(
        decode("\"多\r\n行\t\"\"x\"\"\"\tz\r\n"),
        rows(&[&["多\r\n行\t\"x\"", "z"]])
    );
    // A quote inside an unquoted cell is just a quote.
    assert_eq!(decode("a\"b\tc"), rows(&[&["a\"b", "c"]]));
    // A quote never closed is read as it stands.
    assert_eq!(decode("\"abc\tdef"), rows(&[&["\"abc", "def"]]));
    // What follows a closing quote, up to the tab, is kept.
    assert_eq!(decode("\"ab\"cd\te"), rows(&[&["abcd", "e"]]));
}

#[::core::prelude::v1::test]
fn any_rows_round_trip() {
    let cells = [
        "",
        "a",
        "\t",
        "\n",
        "\r",
        "\r\n",
        "\"",
        "\"\"",
        "a\"",
        "\"a",
        "中文",
        "😀\t😀",
        " ",
        "=A1",
    ];
    let mut seed = 7u32;
    for _ in 0..200 {
        let mut sheet = Vec::new();
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let height = 1 + (seed >> 16) % 4;
        for _ in 0..height {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let width = 1 + (seed >> 16) % 4;
            let mut row = Vec::new();
            for _ in 0..width {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                row.push(cells[(seed >> 16) as usize % cells.len()].to_owned());
            }
            sheet.push(row);
        }
        assert_eq!(decode(&encode(&sheet)), sheet, "{sheet:?}");
    }
}
