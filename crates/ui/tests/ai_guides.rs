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
mod menus {
    include!("../../../ai/guides/snippets/menus.rs");
}

#[allow(dead_code)]
mod feedback {
    include!("../../../ai/guides/snippets/feedback.rs");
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

mod testing {
    include!("../../../ai/guides/snippets/testing.rs");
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
