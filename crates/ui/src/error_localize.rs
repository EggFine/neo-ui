// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Unified backend error cleaning and localization (`localize_backend_error`).
//!
//! Strips internal `[CODE]` / `DomainError:` prefixes and translates common raw
//! OS / network / TLS / DNS / HTTP / filesystem error strings into natural
//! user-facing language while keeping already-localized messages intact.

use gpui_kit::SharedString;
use rust_i18n::t;

/// Strips one leading error category, such as `"HTTP error: "`, `"I/O error: "` or
/// `"Invalid input: "`, that a backend puts before the message itself.
fn strip_error_prefix(raw: &str) -> &str {
    let trimmed = raw.trim();
    for fixed in ["Operation cancelled: ", "Invalid input: "] {
        if let Some(rest) = trimmed.strip_prefix(fixed) {
            return rest.trim();
        }
    }
    if let Some((category, rest)) = trimmed.split_once(" error: ")
        && (1..=32).contains(&category.len())
        && category.starts_with(|c: char| c.is_ascii_uppercase())
        && category
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '/')
    {
        return rest.trim();
    }
    trimmed
}

/// Strips an optional leading `[ERROR_CODE]` prefix, returning `(Some(code), rest)`.
fn split_bracket_code(raw: &str) -> (Option<&str>, &str) {
    let trimmed = raw.trim();
    if let Some(after_open) = trimmed.strip_prefix('[')
        && let Some((code, rest)) = after_open.split_once(']')
        && !code.is_empty()
        && code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return (Some(code), rest.trim());
    }
    (None, trimmed)
}

/// Repeatedly strips `[CODE]` and `Domain:` prefixes until stable (up to 4 passes).
fn strip_all_prefixes(raw: &str) -> (Option<&str>, &str) {
    let mut code: Option<&str> = None;
    let mut cur = raw.trim();
    for _ in 0..4 {
        let (c, after_bracket) = split_bracket_code(cur);
        if code.is_none() && c.is_some() {
            code = c;
        }
        let after_domain = strip_error_prefix(after_bracket).trim();
        if after_domain.len() == cur.len() {
            cur = after_domain;
            break;
        }
        cur = after_domain;
    }
    (code, cur)
}

/// Maps common raw network, TLS, DNS, HTTP, and OS filesystem errors to natural
/// localized copy, returning `None` when the message should be displayed verbatim.
fn match_known_error_key(lower: &str, code_upper: &str) -> Option<&'static str> {
    if lower.contains("502 bad gateway")
        || lower.contains("503 service unavailable")
        || lower.contains("504 gateway timeout")
        || lower.contains("500 internal server error")
        || lower.contains("status 500")
        || lower.contains("status 502")
        || lower.contains("status 503")
        || lower.contains("status 504")
        || lower.contains("http 500")
        || lower.contains("http 502")
        || lower.contains("http 503")
        || lower.contains("http 504")
    {
        return Some("errors.server_unavailable");
    }
    if lower.contains("timed out")
        || lower.contains("timeout")
        || lower.contains("deadline has elapsed")
        || lower.contains("os error 10060")
        || code_upper.contains("TIMEOUT")
    {
        return Some("errors.timeout");
    }
    if lower.contains("connection refused")
        || lower.contains("os error 10061")
        || lower.contains("econnrefused")
    {
        return Some("errors.connection_refused");
    }
    if lower.contains("connection reset")
        || lower.contains("os error 10054")
        || lower.contains("unexpected eof")
        || lower.contains("connection closed before")
        || lower.contains("broken pipe")
        || lower.contains("connection aborted")
        || lower.contains("os error 10053")
    {
        return Some("errors.connection_reset");
    }
    if lower.contains("dns error")
        || lower.contains("failed to lookup address")
        || lower.contains("no such host")
        || lower.contains("os error 11001")
        || lower.contains("name or service not known")
        || lower.contains("temporary failure in name resolution")
    {
        return Some("errors.dns");
    }
    // Phrases a TLS library uses, not the bare word: "certificate.pem: no
    // such file" is a missing file.
    if lower.contains("certificate verify")
        || lower.contains("certificate has expired")
        || lower.contains("certificate expired")
        || lower.contains("bad certificate")
        || lower.contains("self signed certificate")
        || lower.contains("self-signed certificate")
        || lower.contains("certificate is not valid")
        || lower.contains("certificate not valid")
        || lower.contains("tls handshake")
        || lower.contains("ssl error")
        || lower.contains("invalid peer certificate")
        || lower.contains("unknown issuer")
        || lower.contains("rustls")
    {
        return Some("errors.tls");
    }
    if lower.contains("proxy connect")
        || lower.contains("proxy tunnel")
        || lower.contains("proxy error")
        || lower.contains("proxy authentication")
        || lower.contains("407 proxy")
        || lower.contains("status 407")
        || lower.contains("http 407")
        || lower.contains("failed to connect to proxy")
        || lower.contains("unsuccessful tunnel")
    {
        return Some("errors.proxy");
    }
    if lower.contains("network is unreachable")
        || lower.contains("host is unreachable")
        || lower.contains("os error 10051")
        || lower.contains("os error 10065")
        || lower.contains("error sending request for url")
    {
        return Some("errors.network_unreachable");
    }
    if lower.contains("too many requests")
        || lower.contains("rate limit")
        || lower.contains("http 429")
        || lower.contains("status 429")
        || lower.contains("429 too")
        || code_upper == "HTTP_429"
        || code_upper == "RATE_LIMITED"
    {
        return Some("errors.rate_limited");
    }
    if lower.contains("401 unauthorized")
        || lower.contains("http 401")
        || lower.contains("status 401")
        || lower.trim() == "unauthorized"
        || code_upper == "HTTP_401"
    {
        return Some("errors.unauthorized");
    }
    if lower.contains("403 forbidden")
        || lower.contains("http 403")
        || lower.contains("status 403")
        || lower.trim() == "forbidden"
        || code_upper == "HTTP_403"
    {
        return Some("errors.forbidden");
    }
    if lower.contains("http 404")
        || lower.contains("status 404")
        || lower.contains("404 not found")
        || code_upper == "HTTP_404"
    {
        return Some("errors.http_not_found");
    }
    if lower.contains("being used by another process")
        || lower.contains("os error 32)")
        || lower.contains("os error 33)")
        || lower.contains("text file busy")
    {
        return Some("errors.file_in_use");
    }
    if lower.contains("no space left")
        || lower.contains("os error 112)")
        || lower.contains("disk full")
        || lower.contains("not enough space")
    {
        return Some("errors.disk_full");
    }
    if lower.contains("permission denied")
        || lower.contains("access is denied")
        || lower.contains("os error 5)")
    {
        return Some("errors.permission_denied");
    }
    if lower.contains("cannot find the file")
        || lower.contains("cannot find the path")
        || lower.contains("no such file or directory")
        || lower.contains("os error 2)")
        || lower.contains("os error 3)")
    {
        return Some("errors.file_not_found");
    }
    if lower.contains("invalid zip archive")
        || lower.contains("corrupt zip")
        || lower.contains("unexpected end of archive")
        || lower.contains("checksum mismatch")
        || lower.contains("sha1 mismatch")
        || lower.contains("sha256 mismatch")
        || lower.contains("hash mismatch")
    {
        return Some("errors.corrupt_archive");
    }
    None
}

/// What kind of failure a backend error message describes, as
/// [`localize_backend_error_kind`] recognized it.
///
/// An app uses it to add its own next step after the localized text, such as
/// "try another download source" after a network failure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BackendErrorKind {
    /// The request took too long.
    Timeout,
    /// The remote host refused the connection.
    ConnectionRefused,
    /// The connection broke before the request finished.
    ConnectionReset,
    /// The server's name could not be resolved.
    Dns,
    /// The secure connection (TLS/SSL) failed.
    Tls,
    /// The proxy could not be reached or refused the request.
    Proxy,
    /// The network or the server could not be reached at all.
    NetworkUnreachable,
    /// The server asked to slow down (HTTP 429).
    RateLimited,
    /// The sign-in expired or was not accepted (HTTP 401).
    Unauthorized,
    /// The server denied access (HTTP 403).
    Forbidden,
    /// The server has no such file or resource (HTTP 404).
    HttpNotFound,
    /// The server failed or is down for now (HTTP 500, 502, 503, 504).
    ServerUnavailable,
    /// Another program holds the file.
    FileInUse,
    /// The disk has no room left.
    DiskFull,
    /// The app may not read or write the file or folder.
    PermissionDenied,
    /// The file or folder does not exist.
    FileNotFound,
    /// A downloaded file or archive is incomplete or damaged.
    CorruptArchive,
    /// None of the above: the text is the message itself, cleaned of prefixes.
    #[default]
    Other,
}

impl BackendErrorKind {
    const KNOWN: [Self; 17] = [
        Self::Timeout,
        Self::ConnectionRefused,
        Self::ConnectionReset,
        Self::Dns,
        Self::Tls,
        Self::Proxy,
        Self::NetworkUnreachable,
        Self::RateLimited,
        Self::Unauthorized,
        Self::Forbidden,
        Self::HttpNotFound,
        Self::ServerUnavailable,
        Self::FileInUse,
        Self::DiskFull,
        Self::PermissionDenied,
        Self::FileNotFound,
        Self::CorruptArchive,
    ];

    /// The connection could not be made or broke: timeout, refused, reset,
    /// DNS, TLS, proxy or unreachable network.
    pub fn is_network(self) -> bool {
        matches!(
            self,
            Self::Timeout
                | Self::ConnectionRefused
                | Self::ConnectionReset
                | Self::Dns
                | Self::Tls
                | Self::Proxy
                | Self::NetworkUnreachable
        )
    }

    /// The server answered, with an error: rate limit, sign-in, access, not
    /// found or a failure of its own.
    pub fn is_server(self) -> bool {
        matches!(
            self,
            Self::RateLimited
                | Self::Unauthorized
                | Self::Forbidden
                | Self::HttpNotFound
                | Self::ServerUnavailable
        )
    }

    /// A file on this computer: in use, disk full, no permission, missing or
    /// damaged.
    pub fn is_file(self) -> bool {
        matches!(
            self,
            Self::FileInUse
                | Self::DiskFull
                | Self::PermissionDenied
                | Self::FileNotFound
                | Self::CorruptArchive
        )
    }

    fn key(self) -> Option<&'static str> {
        Some(match self {
            Self::Timeout => "errors.timeout",
            Self::ConnectionRefused => "errors.connection_refused",
            Self::ConnectionReset => "errors.connection_reset",
            Self::Dns => "errors.dns",
            Self::Tls => "errors.tls",
            Self::Proxy => "errors.proxy",
            Self::NetworkUnreachable => "errors.network_unreachable",
            Self::RateLimited => "errors.rate_limited",
            Self::Unauthorized => "errors.unauthorized",
            Self::Forbidden => "errors.forbidden",
            Self::HttpNotFound => "errors.http_not_found",
            Self::ServerUnavailable => "errors.server_unavailable",
            Self::FileInUse => "errors.file_in_use",
            Self::DiskFull => "errors.disk_full",
            Self::PermissionDenied => "errors.permission_denied",
            Self::FileNotFound => "errors.file_not_found",
            Self::CorruptArchive => "errors.corrupt_archive",
            Self::Other => return None,
        })
    }

    fn of_key(key: &str) -> Self {
        Self::KNOWN
            .into_iter()
            .find(|kind| kind.key() == Some(key))
            .unwrap_or_default()
    }
}

/// A backend error made fit to show: its [`BackendErrorKind`] and the text,
/// from [`localize_backend_error_kind`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocalizedError {
    /// What kind of failure the message describes; [`BackendErrorKind::Other`]
    /// when it is none neo-ui knows.
    pub kind: BackendErrorKind,
    /// The localized sentence for a known kind, else the message cleaned of
    /// `[CODE]` and `IoError:`-style prefixes. Empty for an empty message.
    pub text: SharedString,
}

/// Cleans internal backend prefixes (`[CODE]`, `IoError:`, etc.) and translates
/// common raw OS / network / TLS / DNS / HTTP errors into natural localized text.
///
/// [`localize_backend_error_kind`] returns the kind of failure too, so that an
/// app can add its own next step.
pub fn localize_backend_error(raw: &str) -> SharedString {
    localize_backend_error_kind(raw).text
}

/// Like [`localize_backend_error`], and also says what kind of failure the
/// message describes, so that an app can add its own next step:
///
/// ```
/// use neo_ui::{BackendErrorKind, localize_backend_error_kind};
///
/// let error = localize_backend_error_kind("dns error: failed to lookup address");
/// assert_eq!(error.kind, BackendErrorKind::Dns);
/// assert!(error.kind.is_network());
/// let shown = format!("{} Or try another download source.", error.text);
/// # let _ = shown;
/// ```
///
/// The kind is found even when the locale has no text for it; the text then
/// falls back to the cleaned message.
pub fn localize_backend_error_kind(raw: &str) -> LocalizedError {
    let (code, cleaned) = strip_all_prefixes(raw);
    if cleaned.is_empty() {
        return LocalizedError::default();
    }
    let lower = cleaned.to_ascii_lowercase();
    let code_upper = code.unwrap_or_default().to_ascii_uppercase();
    let Some(key) = match_known_error_key(&lower, &code_upper) else {
        return LocalizedError {
            kind: BackendErrorKind::Other,
            text: SharedString::from(cleaned.to_string()),
        };
    };
    let translated = t!(key).into_owned();
    let text = if !translated.is_empty() && translated != key {
        translated
    } else {
        cleaned.to_string()
    };
    LocalizedError {
        kind: BackendErrorKind::of_key(key),
        text: SharedString::from(text),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BackendErrorKind, LocalizedError, localize_backend_error, localize_backend_error_kind,
    };
    use rust_i18n::t;

    #[::core::prelude::v1::test]
    fn strips_nested_prefixes_and_maps_common_network_and_os_errors() {
        let locale = crate::test_locale("zh-CN");
        assert_eq!(
            localize_backend_error("[IO_ERROR] Connection refused (os error 10061)").as_ref(),
            "连接被目标服务器拒绝，请检查服务是否在线或代理设置。"
        );
        assert_eq!(
            localize_backend_error("Network error: dns error: failed to lookup address information")
                .as_ref(),
            "无法解析服务器域名，请检查网络连接或 DNS 设置。"
        );
        assert_eq!(
            localize_backend_error("IO error: The process cannot access the file because it is being used by another process. (os error 32)").as_ref(),
            "文件正被其他程序占用，请先关闭那个程序后重试。"
        );
        assert_eq!(
            localize_backend_error("[FILE_MISSING] Missing settings.toml").as_ref(),
            "Missing settings.toml"
        );
        assert_eq!(
            localize_backend_error("文档名称已存在").as_ref(),
            "文档名称已存在"
        );
        // Unanchored numbers must NOT trigger false HTTP/OS error rewrites.
        assert_eq!(
            localize_backend_error("Failed to install update 21.1.401 (file 4031820)").as_ref(),
            "Failed to install update 21.1.401 (file 4031820)"
        );
        assert_eq!(
            localize_backend_error("Network path not found (os error 53)").as_ref(),
            "Network path not found (os error 53)"
        );
        assert_eq!(
            localize_backend_error("SHA1 mismatch: expected 401deadbeef, got 403cafebabe").as_ref(),
            t!("errors.corrupt_archive").as_ref()
        );

        locale.set("en");
        assert_eq!(
            localize_backend_error("[HTTP_429] Too Many Requests").as_ref(),
            "Too many requests. Please wait a moment and try again."
        );
        assert_eq!(
            localize_backend_error("IO error: Permission denied (os error 5)").as_ref(),
            "Permission denied. Check folder access permissions or run with sufficient rights."
        );

        // Idempotency: re-running localize_backend_error on every localized error message
        // must return the exact same string in both English and Simplified Chinese.
        let all_keys = [
            "errors.timeout",
            "errors.connection_refused",
            "errors.connection_reset",
            "errors.dns",
            "errors.tls",
            "errors.proxy",
            "errors.network_unreachable",
            "errors.rate_limited",
            "errors.unauthorized",
            "errors.forbidden",
            "errors.http_not_found",
            "errors.server_unavailable",
            "errors.file_in_use",
            "errors.disk_full",
            "errors.permission_denied",
            "errors.file_not_found",
            "errors.corrupt_archive",
        ];
        for loc in ["en", "zh-CN"] {
            locale.set(loc);
            for key in all_keys {
                let first = t!(key).into_owned();
                let second = localize_backend_error(&first);
                assert_eq!(
                    second.as_ref(),
                    first.as_str(),
                    "localize_backend_error must be idempotent for {key} in {loc}"
                );
            }
        }
    }

    #[::core::prelude::v1::test]
    fn ordinary_words_in_a_message_are_not_mistaken_for_server_errors() {
        let _locale = crate::test_locale("en");
        for message in [
            "Forbidden character in name",
            "Unauthorized changes were kept",
            "Failed to read certificate.pem",
        ] {
            assert_eq!(localize_backend_error(message).as_ref(), message);
        }
        assert_eq!(
            localize_backend_error("invalid peer certificate: UnknownIssuer").as_ref(),
            t!("errors.tls").as_ref()
        );
        assert_eq!(
            localize_backend_error("certificate has expired").as_ref(),
            t!("errors.tls").as_ref()
        );
        for forbidden in ["Forbidden", "HTTP status client error (403 Forbidden)"] {
            assert_eq!(
                localize_backend_error(forbidden).as_ref(),
                t!("errors.forbidden").as_ref(),
                "{forbidden}"
            );
        }
        assert_eq!(
            localize_backend_error("Unauthorized").as_ref(),
            t!("errors.unauthorized").as_ref()
        );
    }

    #[::core::prelude::v1::test]
    fn hints_speak_of_the_network_files_and_rights_not_of_one_app() {
        let locale = crate::test_locale("en");
        let app_words = [
            "mirror",
            "launcher",
            "in settings",
            "game",
            "下载源",
            "启动器",
            "设置中",
            "游戏",
        ];
        let keys = [
            "errors.timeout",
            "errors.connection_refused",
            "errors.connection_reset",
            "errors.dns",
            "errors.tls",
            "errors.proxy",
            "errors.network_unreachable",
            "errors.rate_limited",
            "errors.unauthorized",
            "errors.forbidden",
            "errors.http_not_found",
            "errors.server_unavailable",
            "errors.file_in_use",
            "errors.disk_full",
            "errors.permission_denied",
            "errors.file_not_found",
            "errors.corrupt_archive",
        ];
        for loc in ["en", "zh-CN"] {
            locale.set(loc);
            for key in keys {
                let hint = t!(key).to_lowercase();
                assert_ne!(hint, key, "{key} has a hint in {loc}");
                for word in app_words {
                    assert!(!hint.contains(word), "{loc}: {key} -> {hint}");
                }
            }
        }
        locale.set("en");
        assert_eq!(
            localize_backend_error("Network is unreachable (os error 101)").as_ref(),
            "Unable to reach the server. Check your network connection and try again."
        );
    }

    #[::core::prelude::v1::test]
    fn the_kind_comes_with_the_same_text_the_plain_function_gives() {
        use BackendErrorKind as K;
        let locale = crate::test_locale("en");
        let cases = [
            (
                "[IO_ERROR] Connection refused (os error 10061)",
                K::ConnectionRefused,
            ),
            ("Network error: dns error: failed to lookup address", K::Dns),
            ("proxy error: 407 Proxy Authentication Required", K::Proxy),
            ("operation timed out", K::Timeout),
            ("[HTTP_429] Too Many Requests", K::RateLimited),
            (
                "HTTP status server error (503 Service Unavailable)",
                K::ServerUnavailable,
            ),
            (
                "IO error: Permission denied (os error 5)",
                K::PermissionDenied,
            ),
            ("SHA1 mismatch: expected 401deadbeef", K::CorruptArchive),
            ("[FILE_MISSING] Missing settings.toml", K::Other),
            ("文档名称已存在", K::Other),
        ];
        for loc in ["en", "zh-CN"] {
            locale.set(loc);
            for (raw, kind) in cases {
                let error = localize_backend_error_kind(raw);
                assert_eq!(error.kind, kind, "{loc}: {raw}");
                assert_eq!(error.text, localize_backend_error(raw), "{loc}: {raw}");
            }
        }
        let missing = localize_backend_error_kind("[FILE_MISSING] Missing settings.toml");
        assert_eq!(missing.text.as_ref(), "Missing settings.toml");
        assert_eq!(localize_backend_error_kind("  "), LocalizedError::default());
        assert_eq!(localize_backend_error_kind("").kind, K::Other);
    }

    #[::core::prelude::v1::test]
    fn an_already_localized_text_is_kept_and_never_taken_for_another_kind() {
        let locale = crate::test_locale("en");
        for loc in ["en", "zh-CN"] {
            locale.set(loc);
            for kind in BackendErrorKind::KNOWN {
                let text = t!(kind.key().unwrap()).into_owned();
                let again = localize_backend_error_kind(&text);
                assert_eq!(again.text.as_ref(), text, "{loc}: {kind:?}");
                let same = again.kind == kind || again.kind == BackendErrorKind::Other;
                assert!(same, "{loc}: {text} read as {:?}", again.kind);
            }
        }
    }

    #[::core::prelude::v1::test]
    fn every_known_kind_has_a_text_and_one_group() {
        let _locale = crate::test_locale("en");
        for kind in BackendErrorKind::KNOWN {
            let key = kind.key().expect("a known kind has a text");
            assert_eq!(BackendErrorKind::of_key(key), kind);
            assert_ne!(t!(key), key, "{kind:?}");
            let groups = [kind.is_network(), kind.is_server(), kind.is_file()];
            let in_groups = groups.iter().filter(|in_group| **in_group).count();
            assert_eq!(in_groups, 1, "{kind:?}");
        }
        let other = BackendErrorKind::Other;
        assert_eq!(other.key(), None);
        assert!(!other.is_network() && !other.is_server() && !other.is_file());
        assert_eq!(BackendErrorKind::of_key("errors.no_such_text"), other);
        assert!(BackendErrorKind::Proxy.is_network());
    }

    #[::core::prelude::v1::test]
    fn strips_one_leading_error_category() {
        assert_eq!(super::strip_error_prefix("HTTP error: 404"), "404");
        assert_eq!(super::strip_error_prefix("I/O error: disk full"), "disk full");
        assert_eq!(super::strip_error_prefix("Invalid input: empty name"), "empty name");
        assert_eq!(super::strip_error_prefix("plain message: kept"), "plain message: kept");
        assert_eq!(super::strip_error_prefix("no category here"), "no category here");
    }
}
