// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The code of the guides for coding assistants (`ai/guides/snippets/`),
//! built here, so that what a guide shows compiles against neo-ui as it is.
//! Each snippet is a module of its own, as an app's file would be; the
//! testing guide's test runs. `neo-ui-mcp generate` refuses a `.rs` snippet
//! this file does not take in, and Rust written straight into a guide.

// The i18n guide's crate root, as an app writes it.
include!("../../../ai/guides/snippets/i18n_root.rs");

#[allow(dead_code)]
mod hello {
    include!("../../../ai/guides/snippets/hello.rs");
}

#[allow(dead_code)]
mod settings_view {
    include!("../../../ai/guides/snippets/settings_view.rs");
}

#[allow(dead_code)]
mod disclosure {
    include!("../../../ai/guides/snippets/disclosure.rs");
}

#[allow(dead_code)]
mod rows {
    include!("../../../ai/guides/snippets/rows.rs");
}

#[allow(dead_code)]
mod menus {
    include!("../../../ai/guides/snippets/menus.rs");
}

#[allow(dead_code)]
mod feedback {
    include!("../../../ai/guides/snippets/feedback.rs");
}

#[allow(dead_code)]
mod reply {
    include!("../../../ai/guides/snippets/reply.rs");
}

#[allow(dead_code)]
mod chat {
    include!("../../../ai/guides/snippets/chat.rs");
}

#[allow(dead_code)]
mod chat_list {
    include!("../../../ai/guides/snippets/chat_list.rs");
}

#[allow(dead_code)]
mod prompt {
    include!("../../../ai/guides/snippets/prompt.rs");
}

#[allow(dead_code)]
mod tokens {
    include!("../../../ai/guides/snippets/tokens.rs");
}

#[allow(dead_code)]
mod i18n_use {
    include!("../../../ai/guides/snippets/i18n_use.rs");
}

#[allow(dead_code)]
mod focus {
    include!("../../../ai/guides/snippets/focus.rs");
}

#[allow(dead_code)]
mod locale_lock {
    include!("../../../ai/guides/snippets/locale_lock.rs");
}

#[allow(dead_code)]
mod tool_call {
    include!("../../../ai/guides/snippets/tool_call.rs");
}

#[allow(dead_code)]
mod approval {
    include!("../../../ai/guides/snippets/approval.rs");
}

#[allow(dead_code)]
mod password {
    include!("../../../ai/guides/snippets/password.rs");
}

#[allow(dead_code)]
mod split {
    include!("../../../ai/guides/snippets/split.rs");
}

mod testing {
    include!("../../../ai/guides/snippets/testing.rs");
}

mod grid_basic {
    include!("../../../ai/guides/snippets/grid_basic.rs");
}

mod grid_floats {
    include!("../../../ai/guides/snippets/grid_floats.rs");
}

/// The dependency lines the getting-started guide gives pin the kit as the
/// workspace itself does.
#[test]
fn the_cargo_snippet_pins_the_kit_as_the_workspace_does() {
    let kit_line = |text: &'static str| {
        text.lines()
            .find(|line| line.starts_with("gpui-kit ="))
            .map(str::trim)
            .expect("a gpui-kit line")
    };
    assert_eq!(
        kit_line(include_str!("../../../ai/guides/snippets/cargo.toml")),
        kit_line(include_str!("../../../Cargo.toml")),
    );
}

/// The Rust the getting-started guide tells an app to build with is the
/// workspace's own: its edition, its oldest Rust and its toolchain.
#[test]
fn the_guides_rust_is_the_workspaces() {
    let value = |text: &'static str, key: &str| {
        text.lines()
            .find_map(|line| {
                let (name, value) = line.split_once('=')?;
                (name.trim() == key).then(|| value.trim().trim_matches('"').to_owned())
            })
            .unwrap_or_else(|| panic!("no {key}"))
    };
    let snippet = include_str!("../../../ai/guides/snippets/cargo.toml");
    let workspace = include_str!("../../../Cargo.toml");
    for key in ["edition", "rust-version"] {
        assert_eq!(value(snippet, key), value(workspace, key), "{key}");
    }
    assert_eq!(
        value(
            include_str!("../../../ai/guides/snippets/rust-toolchain.toml"),
            "channel"
        ),
        value(include_str!("../../../rust-toolchain.toml"), "channel"),
    );
}

/// The dictionary the i18n guide gives holds the key its code asks for, in
/// both languages, with the placeholder the code fills.
#[test]
fn the_dictionary_snippet_has_what_the_code_asks_for() {
    let dictionary = include_str!("../../../ai/guides/snippets/app.yml");
    let code = include_str!("../../../ai/guides/snippets/i18n_use.rs");
    assert!(code.contains(r#"app_text!("app.greeting", name = name)"#));
    let greeting = dictionary
        .split_once("app:\n  greeting:\n")
        .map(|(_, rest)| rest)
        .expect("app.greeting in the dictionary");
    for locale in ["en", "zh-CN"] {
        let line = greeting
            .lines()
            .find(|line| line.trim_start().starts_with(&format!("{locale}:")))
            .unwrap_or_else(|| panic!("app.greeting.{locale}"));
        assert!(line.contains("%{name}"), "{line}");
    }
}

/// Every word the grid guide's code asks for is in its dictionary, in both
/// languages.
#[test]
fn the_grid_dictionary_has_what_the_grid_code_asks_for() {
    let dictionary = include_str!("../../../ai/guides/snippets/grid.yml");
    let code = include_str!("../../../ai/guides/snippets/grid_basic.rs");
    let keys: Vec<&str> = code
        .split("app_text!(\"expenses.")
        .skip(1)
        .map(|rest| rest.split('"').next().expect("a key"))
        .collect();
    assert!(keys.len() >= 5, "{keys:?}");
    for key in keys {
        let entry = dictionary
            .split_once(&format!("\n  {key}:\n"))
            .map(|(_, rest)| rest)
            .unwrap_or_else(|| panic!("expenses.{key} in the dictionary"));
        for locale in ["en", "zh-CN"] {
            let line = entry
                .lines()
                .take(2)
                .find(|line| line.trim_start().starts_with(&format!("{locale}:")));
            assert!(line.is_some(), "expenses.{key}.{locale}");
        }
    }
}

/// The grid guide's table draws its rows, names its button, and takes one
/// more row when the button is pressed.
#[gpui_kit::test]
async fn the_grid_guides_table_adds_a_row(cx: &mut gpui_kit::TestAppContext) {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{AppContext, Bounds, WindowBounds, WindowOptions, px, size};
    use grid_basic::{Expense, Ledger};
    use neo_ui::grid::GridDelegate as _;

    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(
            neo_look::Look::default().with_motion(neo_look::Motion::Off),
            cx,
        );
    });
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            Default::default(),
            size(px(640.), px(360.)),
        ))),
        ..Default::default()
    };
    let (window, ledger) = cx
        .update(|cx| {
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| {
                    let rows = vec![Expense {
                        date: "2026-12-01".into(),
                        item: "Coffee".into(),
                        amount: 3.5,
                    }];
                    Ledger::new(rows, window, cx)
                })
            })
        })
        .await
        .expect("open test window");
    let rows = |cx: &mut gpui_kit::TestAppContext| {
        cx.update(|cx| ledger.read(cx).grid.read(cx).rows().count())
    };
    assert_eq!(rows(cx), 1);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("add-row", cx);
        window.render_frame(cx);
    })
    .expect("window is open");
    assert_eq!(rows(cx), 2);
    cx.update(|cx| {
        let grid = ledger.read(cx).grid.read(cx);
        assert_eq!(grid.columns().count(), 3);
        let amount = grid
            .delegate()
            .cell(neo_ui::grid::GridCell::new(0, 2), cx)
            .expect("a cell");
        assert_eq!(amount.text.as_ref(), "3.50");
        assert_eq!(amount.kind, neo_ui::grid::CellKind::Number);
    });
}

/// The grid guide's chart is drawn on its cell, at its size, and a drag
/// pins it to the cell it is let go of over.
#[gpui_kit::test]
async fn the_grid_guides_chart_sits_on_its_cell_and_moves(cx: &mut gpui_kit::TestAppContext) {
    use gpui_kit::test::{TestEventExt, TestWindowExt};
    use gpui_kit::{AppContext, Bounds, MouseButton, WindowBounds, WindowOptions, point, px, size};
    use grid_floats::Workbook;
    use neo_ui::grid::GridCell;

    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(
            neo_look::Look::default().with_motion(neo_look::Motion::Off),
            cx,
        );
    });
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            Default::default(),
            size(px(800.), px(500.)),
        ))),
        ..Default::default()
    };
    let (window, book) = cx
        .update(|cx| {
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Workbook::new("Sales".into(), window, cx))
            })
        })
        .await
        .expect("open test window");
    let draw = |cx: &mut gpui_kit::TestAppContext| {
        for _ in 0..3 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
    };
    draw(cx);
    let (d2, chart) = cx.update(|cx| {
        let grid = book.read(cx).grid.read(cx);
        (
            grid.cell_bounds(GridCell::new(1, 3)).expect("D2 in view"),
            grid.float_bounds(&"chart".into())
                .expect("the chart in view"),
        )
    });
    assert_eq!(chart.origin, d2.origin + point(px(6.), px(6.)));
    assert_eq!(chart.size, size(px(320.), px(200.)));
    // Dragged 64 across and 40 down: two columns and rows on.
    let from = chart.origin + point(px(30.), px(30.));
    let to = from + point(px(128.), px(40.));
    let step = |cx: &mut gpui_kit::TestAppContext,
                f: &dyn Fn(&mut gpui_kit::Window, &mut gpui_kit::App)| {
        cx.update_window(window, |_, window, cx| f(window, cx))
            .expect("window is open");
        draw(cx);
    };
    step(cx, &|window, cx| {
        window.pointer_move(from, None, cx);
        window.pointer_down(from, MouseButton::Left, cx);
    });
    step(cx, &|window, cx| {
        window.pointer_move(from + point(px(64.), px(20.)), Some(MouseButton::Left), cx)
    });
    step(cx, &|window, cx| {
        window.pointer_move(to, Some(MouseButton::Left), cx)
    });
    step(cx, &|window, cx| {
        window.pointer_up(to, MouseButton::Left, cx)
    });
    let at = cx.update(|cx| book.read(cx).grid.read(cx).delegate().chart_at);
    assert_eq!(at.cell, GridCell::new(3, 5), "F4");
    assert_eq!(at.offset, point(px(6.), px(6.)));
}

/// The locale guard of the testing guide puts back the locale it found.
#[test]
fn the_locale_guard_puts_the_locale_back() {
    let before = neo_i18n::current_locale();
    {
        let _held = locale_lock::in_locale("zh-CN");
        assert_eq!(neo_i18n::current_locale(), "zh-CN");
        assert!(!i18n_use::greeting("Ada").is_empty());
    }
    assert_eq!(neo_i18n::current_locale(), before);
}
