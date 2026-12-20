// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared internationalization dictionary and locale helpers of the UI layer.
//!
//! The common Chinese (`zh-CN`) and English (`en`) copy every app built on it
//! needs: settings navigation, appearance, window backdrops, the About page's
//! sections, system info, common errors and action verbs. Anything about a
//! particular product or domain belongs in that product's own dictionary.

use gpui_kit::SharedString;

// Touchpoint for rust_i18n locale table rebuilds (`locales/common.yml`).
rust_i18n::i18n!("locales", fallback = "en");

/// Canonical locale identifier for Simplified Chinese.
pub const LOCALE_ZH_CN: &str = "zh-CN";
/// Canonical locale identifier for English.
pub const LOCALE_EN: &str = "en";

/// Declares a single crate-level `pub(crate)` localization macro backed by the
/// calling crate's `rust_i18n::i18n!` table.
///
/// Keys prefixed with `"common."` are automatically served from
/// [`neo_i18n`](crate)'s shared `common.yml` dictionary so downstream
/// crates do not need to duplicate shared action verbs or settings labels.
///
/// Place once in the crate root (`src/lib.rs` or `src/main.rs`) right after
/// `rust_i18n::i18n!("locales", fallback = "en");`. When the crate root uses a
/// glob import such as `use gpui_kit::*;` (which also exports `gpui_fast::text!`),
/// declare an internal name and explicitly re-export it so `crate::text`
/// shadows the glob import cleanly in all submodules:
///
/// ```ignore
/// neo_i18n::define_crate_text_macro!(__i18n_text);
/// pub(crate) use __i18n_text as text;
/// ```
#[macro_export]
macro_rules! define_crate_text_macro {
    ($name:ident) => {
        $crate::define_crate_text_macro!(@impl $name, $);
    };
    (@impl $name:ident, $d:tt) => {
        mod __neocraft_i18n_text_macro {
            #[allow(unused_macros)]
            macro_rules! $name {
                ($key:expr) => {{
                    let __i18n_key: &str = $key;
                    if __i18n_key.starts_with("common.") {
                        $crate::text(__i18n_key)
                    } else {
                        ::gpui_kit::SharedString::from(::rust_i18n::t!(__i18n_key).into_owned())
                    }
                }};
                ($key:expr, $d ($d arg_name:ident = $d arg_val:expr),+ $d (,)?) => {{
                    let __i18n_key: &str = $key;
                    if __i18n_key.starts_with("common.") {
                        $crate::text_with(
                            __i18n_key,
                            &[ $d ((::core::stringify!($d arg_name), &$d arg_val.to_string())),+ ],
                        )
                    } else {
                        ::gpui_kit::SharedString::from(
                            ::rust_i18n::t!(__i18n_key, $d ($d arg_name = $d arg_val),+).into_owned(),
                        )
                    }
                }};
            }
            pub(super) use $name;
        }
        #[allow(unused_imports)]
        pub(crate) use __neocraft_i18n_text_macro::$name;
    };
}

/// Typed accessors for standard UI verbs and labels defined in `common.yml`.
pub mod common {
    use gpui_kit::SharedString;

    use crate::{text, text_owned};

    pub fn cancel() -> SharedString { text("common.actions.cancel") }
    pub fn save() -> SharedString { text("common.actions.save") }
    pub fn delete() -> SharedString { text("common.actions.delete") }
    pub fn close() -> SharedString { text("common.actions.close") }
    pub fn confirm() -> SharedString { text("common.actions.confirm") }
    pub fn refresh() -> SharedString { text("common.actions.refresh") }
    pub fn retry() -> SharedString { text("common.actions.retry") }
    pub fn copy() -> SharedString { text("common.actions.copy") }
    pub fn copied() -> SharedString { text("common.actions.copied") }
    pub fn back() -> SharedString { text("common.actions.back") }
    pub fn next() -> SharedString { text("common.actions.next") }
    pub fn search() -> SharedString { text("common.actions.search") }
    pub fn loading() -> SharedString { text("common.actions.loading") }
    pub fn none() -> SharedString { text("common.actions.none") }
    pub fn all() -> SharedString { text("common.actions.all") }
    pub fn enable() -> SharedString { text("common.actions.enable") }
    pub fn disable() -> SharedString { text("common.actions.disable") }
    pub fn enabled() -> SharedString { text("common.actions.enabled") }
    pub fn disabled() -> SharedString { text("common.actions.disabled") }
    pub fn install() -> SharedString { text("common.actions.install") }
    pub fn uninstall() -> SharedString { text("common.actions.uninstall") }
    pub fn export() -> SharedString { text("common.actions.export") }
    pub fn import() -> SharedString { text("common.actions.import") }
    pub fn edit() -> SharedString { text("common.actions.edit") }
    pub fn add() -> SharedString { text("common.actions.add") }
    pub fn remove() -> SharedString { text("common.actions.remove") }
    pub fn reset() -> SharedString { text("common.actions.reset") }
    pub fn undo() -> SharedString { text("common.actions.undo") }
    pub fn clear() -> SharedString { text("common.actions.clear") }
    pub fn browse() -> SharedString { text("common.actions.browse") }
    pub fn open_folder() -> SharedString { text("common.actions.open_folder") }
    pub fn show_in_folder() -> SharedString { text("common.actions.show_in_folder") }
    pub fn rename() -> SharedString { text("common.actions.rename") }
    pub fn open() -> SharedString { text("common.actions.open") }
    pub fn resume() -> SharedString { text("common.actions.resume") }
    pub fn update() -> SharedString { text("common.actions.update") }
    pub fn empty() -> SharedString { text("common.actions.empty") }
    pub fn discard() -> SharedString { text("common.settings.discard") }
    pub fn list_separator() -> String { text_owned("common.punctuation.list_separator") }
}

/// Normalizes a BCP-47 or shorthand language tag to a supported canonical
/// locale (`"zh-CN"` or `"en"`).
pub fn normalize_locale(locale: &str) -> &'static str {
    if locale.trim().to_ascii_lowercase().starts_with("zh") {
        LOCALE_ZH_CN
    } else {
        LOCALE_EN
    }
}

/// Sets the active process locale for both `rust-i18n` and `gpui-kit`.
pub fn set_locale(locale: &str) {
    let normalized = normalize_locale(locale);
    rust_i18n::set_locale(normalized);
    gpui_kit::component::set_locale(normalized);
}

/// Returns the currently active process locale identifier.
pub fn current_locale() -> String {
    rust_i18n::locale().to_string()
}

/// Returns `true` when the active process locale is Chinese (`zh*`).
pub fn is_zh() -> bool {
    rust_i18n::locale()
        .trim()
        .to_ascii_lowercase()
        .starts_with("zh")
}

/// Looks up `key` in the shared dictionary for the current locale and returns
/// an owned [`String`].
pub fn text_owned(key: &str) -> String {
    rust_i18n::t!(key).into_owned()
}

/// Looks up `key` in the shared dictionary for the current locale and returns
/// a GPUI [`SharedString`].
pub fn text(key: &str) -> SharedString {
    SharedString::from(text_owned(key))
}

/// Looks up `key` in the shared dictionary for an explicit `locale` and
/// returns an owned [`String`] without mutating global locale state.
pub fn text_owned_for_locale(key: &str, locale: &str) -> String {
    let normalized = normalize_locale(locale);
    rust_i18n::t!(key, locale = normalized).into_owned()
}

/// Looks up `key` in the shared dictionary for an explicit `locale` and
/// returns a GPUI [`SharedString`] without mutating global locale state.
pub fn text_for_locale(key: &str, locale: &str) -> SharedString {
    SharedString::from(text_owned_for_locale(key, locale))
}

/// Looks up `key` in the shared dictionary for the current locale, performs
/// single-pass `%{name}` placeholder substitution from `args`, and returns an
/// owned [`String`].
pub fn text_with_owned(key: &str, args: &[(&str, &str)]) -> String {
    let template = text_owned(key);
    substitute(&template, args)
}

/// Looks up `key` in the shared dictionary for the current locale, performs
/// single-pass `%{name}` placeholder substitution from `args`, and returns a
/// GPUI [`SharedString`].
pub fn text_with(key: &str, args: &[(&str, &str)]) -> SharedString {
    SharedString::from(text_with_owned(key, args))
}

/// Performs single-pass `%{name}` substitution on `template`.
///
/// Replacement values are never re-scanned, preventing accidental double
/// substitution when an argument value contains `%{...}`. Unknown or unclosed
/// placeholders are preserved verbatim. Crates with dictionaries of their own use it
/// for their `%{name}` placeholders too.
pub fn substitute(template: &str, args: &[(&str, &str)]) -> String {
    if args.is_empty() || !template.contains("%{") {
        return template.to_string();
    }
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some((before, after_open)) = rest.split_once("%{") {
        out.push_str(before);
        if let Some((name, after_close)) = after_open.split_once('}') {
            if let Some((_, value)) = args.iter().find(|(k, _)| *k == name) {
                out.push_str(value);
            } else {
                out.push_str("%{");
                out.push_str(name);
                out.push('}');
            }
            rest = after_close;
        } else {
            out.push_str("%{");
            out.push_str(after_open);
            return out;
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::Mutex;

    use super::*;

    /// Serializes tests that mutate the process-global `rust-i18n` locale.
    static LOCALE_TEST_LOCK: Mutex<()> = Mutex::new(());

    const COMMON_YML: &str = include_str!("../locales/common.yml");

    fn unquote_key(raw: &str) -> &str {
        let trimmed = raw.trim();
        if trimmed.len() >= 2
            && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
                || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
        {
            &trimmed[1..trimmed.len() - 1]
        } else {
            trimmed
        }
    }

    fn parse_locale_keys(yml: &str) -> BTreeMap<String, BTreeSet<String>> {
        let mut by_locale: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut stack: Vec<(usize, String)> = Vec::new();

        for (idx, raw_line) in yml.lines().enumerate() {
            let line_no = idx + 1;
            let trimmed = raw_line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("_version:") {
                continue;
            }
            let indent = raw_line.len() - raw_line.trim_start_matches(' ').len();
            let Some((raw_key, raw_val)) = trimmed.split_once(':') else {
                panic!("Malformed YAML line {line_no}: {raw_line}");
            };
            let key = unquote_key(raw_key).to_string();
            let val = raw_val.trim();

            while stack.last().is_some_and(|(top_indent, _)| *top_indent >= indent) {
                stack.pop();
            }

            if val.is_empty() {
                stack.push((indent, key));
            } else {
                let full_key = stack
                    .iter()
                    .map(|(_, segment)| segment.as_str())
                    .collect::<Vec<_>>()
                    .join(".");
                assert!(
                    !full_key.is_empty(),
                    "Leaf locale entry '{key}' on line {line_no} has no parent key"
                );
                let inserted = by_locale
                    .entry(key.clone())
                    .or_default()
                    .insert(full_key.clone());
                assert!(
                    inserted,
                    "Duplicate entry for key '{full_key}' locale '{key}' on line {line_no}"
                );
            }
        }

        by_locale
    }

    fn extract_placeholders(value: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut rest = value;
        while let Some((_, after_open)) = rest.split_once("%{") {
            if let Some((name, after_close)) = after_open.split_once('}') {
                out.insert(name.to_string());
                rest = after_close;
            } else {
                break;
            }
        }
        out
    }

    #[test]
    fn zh_cn_and_en_have_full_key_parity_and_resolve_via_rust_i18n() {
        let by_locale = parse_locale_keys(COMMON_YML);
        let locales: BTreeSet<&str> = by_locale.keys().map(String::as_str).collect();
        assert_eq!(
            locales,
            BTreeSet::from([LOCALE_EN, LOCALE_ZH_CN]),
            "common.yml must contain only 'en' and 'zh-CN' locales"
        );

        let en_keys = &by_locale[LOCALE_EN];
        let zh_keys = &by_locale[LOCALE_ZH_CN];
        let missing_in_zh: Vec<_> = en_keys.difference(zh_keys).collect();
        let missing_in_en: Vec<_> = zh_keys.difference(en_keys).collect();
        assert!(
            missing_in_zh.is_empty(),
            "Keys present in 'en' but missing in 'zh-CN': {missing_in_zh:?}"
        );
        assert!(
            missing_in_en.is_empty(),
            "Keys present in 'zh-CN' but missing in 'en': {missing_in_en:?}"
        );
        assert!(
            en_keys.len() >= 100,
            "Expected comprehensive shared key set, found {}",
            en_keys.len()
        );

        for key in en_keys {
            let zh = text_owned_for_locale(key, LOCALE_ZH_CN);
            let en = text_owned_for_locale(key, LOCALE_EN);
            assert!(
                !zh.trim().is_empty() && zh != *key,
                "zh-CN lookup failed for key '{key}': got '{zh}'"
            );
            assert!(
                !en.trim().is_empty() && en != *key,
                "en lookup failed for key '{key}': got '{en}'"
            );
            assert_eq!(
                extract_placeholders(&zh),
                extract_placeholders(&en),
                "Placeholder mismatch between zh-CN and en for key '{key}'"
            );
        }
    }

    #[test]
    fn common_yml_has_zero_middle_dots_and_ascii_en_ellipsis() {
        assert!(
            !COMMON_YML.contains('\u{00B7}'),
            "locales/common.yml must not contain U+00B7 middle dots"
        );
        for (idx, line) in COMMON_YML.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("en:") {
                assert!(
                    !trimmed.contains('\u{2026}'),
                    "English string on line {} must use ASCII '...' instead of U+2026: {trimmed}",
                    idx + 1
                );
            }
        }
    }

    #[test]
    fn common_yml_strictly_excludes_tech_stack_terms() {
        let lower = COMMON_YML.to_ascii_lowercase();
        for forbidden in ["gpui-kit", "gpui", "tokio", "reqwest", "sqlite", "开源组件"] {
            assert!(
                !lower.contains(forbidden),
                "locales/common.yml must not contain excluded tech-stack term '{forbidden}'"
            );
        }
    }

    #[test]
    fn text_with_substitutes_placeholders_in_zh_cn_and_en() {
        let _guard = LOCALE_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        set_locale("zh-CN");
        assert_eq!(current_locale(), LOCALE_ZH_CN);
        assert!(is_zh());
        assert_eq!(
            text_with("common.about.version", &[("version", "0.1.1")]),
            "版本 0.1.1"
        );

        set_locale("en-US");
        assert_eq!(current_locale(), LOCALE_EN);
        assert!(!is_zh());
        assert_eq!(
            text_with("common.about.version", &[("version", "0.1.1")]),
            "Version 0.1.1"
        );
    }

    #[test]
    fn substitute_is_single_pass_and_preserves_unknown_or_unclosed_tokens() {
        assert_eq!(
            substitute("%{a} %{b}", &[("a", "%{b}"), ("b", "ok")]),
            "%{b} ok"
        );
        assert_eq!(
            substitute("Hello %{missing} 100% %{unclosed", &[("a", "1")]),
            "Hello %{missing} 100% %{unclosed"
        );
        assert_eq!(substitute("plain text", &[]), "plain text");
    }

    #[test]
    fn baseline_copy_and_locale_normalization_match() {
        assert_eq!(normalize_locale("zh"), LOCALE_ZH_CN);
        assert_eq!(normalize_locale("zh-CN"), LOCALE_ZH_CN);
        assert_eq!(normalize_locale("en-US"), LOCALE_EN);
        assert_eq!(normalize_locale("en"), LOCALE_EN);

        assert_eq!(
            text_for_locale("common.appearance.themes.builtin.neo_dawn", "zh-CN"),
            "Neo 晨光"
        );
        assert_eq!(
            text_for_locale("common.appearance.themes.builtin.night_flight", "en"),
            "Night Flight"
        );
        assert_eq!(
            text_for_locale("common.appearance.motion.off", "en"),
            "Off"
        );
        assert_eq!(
            text_for_locale("common.appearance.motion.off", "zh-CN"),
            "关闭"
        );
    }

    #[test]
    fn common_helpers_resolve_cleanly_in_zh_cn_and_en() {
        let _guard = LOCALE_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        set_locale("zh-CN");
        assert_eq!(common::cancel(), "取消");
        assert_eq!(common::save(), "保存");
        assert_eq!(common::delete(), "删除");
        assert_eq!(common::close(), "关闭");
        assert_eq!(common::confirm(), "确认");
        assert_eq!(common::refresh(), "刷新");
        assert_eq!(common::retry(), "重试");
        assert_eq!(common::copy(), "复制");
        assert_eq!(common::back(), "返回");
        assert_eq!(common::next(), "下一步");
        assert_eq!(common::search(), "搜索");
        assert_eq!(common::loading(), "正在加载…");
        assert_eq!(common::none(), "无");
        assert_eq!(common::all(), "全部");
        assert_eq!(common::enabled(), "已启用");
        assert_eq!(common::disabled(), "已禁用");
        assert_eq!(common::install(), "安装");
        assert_eq!(common::uninstall(), "卸载");
        assert_eq!(common::export(), "导出");
        assert_eq!(common::import(), "导入");
        assert_eq!(common::edit(), "编辑");
        assert_eq!(common::add(), "添加");
        assert_eq!(common::remove(), "移除");
        assert_eq!(common::reset(), "重置");
        assert_eq!(common::open_folder(), "打开文件夹");
        assert_eq!(common::list_separator(), "、");

        set_locale("en");
        assert_eq!(common::cancel(), "Cancel");
        assert_eq!(common::save(), "Save");
        assert_eq!(common::delete(), "Delete");
        assert_eq!(common::close(), "Close");
        assert_eq!(common::confirm(), "Confirm");
        assert_eq!(common::refresh(), "Refresh");
        assert_eq!(common::retry(), "Retry");
        assert_eq!(common::copy(), "Copy");
        assert_eq!(common::back(), "Back");
        assert_eq!(common::next(), "Next");
        assert_eq!(common::search(), "Search");
        assert_eq!(common::loading(), "Loading...");
        assert_eq!(common::none(), "None");
        assert_eq!(common::all(), "All");
        assert_eq!(common::enabled(), "Enabled");
        assert_eq!(common::disabled(), "Disabled");
        assert_eq!(common::install(), "Install");
        assert_eq!(common::uninstall(), "Uninstall");
        assert_eq!(common::export(), "Export");
        assert_eq!(common::import(), "Import");
        assert_eq!(common::edit(), "Edit");
        assert_eq!(common::add(), "Add");
        assert_eq!(common::remove(), "Remove");
        assert_eq!(common::reset(), "Reset");
        assert_eq!(common::open_folder(), "Open Folder");
        assert_eq!(common::list_separator(), ", ");
    }
}
