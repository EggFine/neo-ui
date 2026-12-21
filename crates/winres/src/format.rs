// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Pure formatting & escaping helpers for Windows version tuples, release
//! channel tags, SxS XML manifests, and `.rc` resource scripts.

use std::env;
use std::fs;
use std::path::Path;

use crate::{DEFAULT_CHANNEL_ENV_VAR, LEGACY_CHANNEL_ENV_VAR, WinResConfig};

/// Parses a SemVer string into a 4-component Windows resource version tuple
/// `(major, minor, patch, build)` (e.g. `"0.1.1"` -> `(0, 1, 1, 0)`).
pub fn parse_numeric_version(raw: &str) -> (u16, u16, u16, u16) {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next().unwrap_or("");
    let mut parts = core.split('.');
    let parse_part = |seg: Option<&str>| -> u16 {
        seg.and_then(|s| s.trim().parse::<u16>().ok()).unwrap_or(0)
    };
    let major = parse_part(parts.next());
    let minor = parse_part(parts.next());
    let patch = parse_part(parts.next());
    let build = parse_part(parts.next());
    (major, minor, patch, build)
}

fn capitalize_ascii(raw: &str) -> String {
    let mut chars = raw.chars();
    match chars.next() {
        Some(first) => {
            let mut out = String::with_capacity(raw.len());
            out.push(first.to_ascii_uppercase());
            for ch in chars {
                out.push(ch.to_ascii_lowercase());
            }
            out
        }
        None => String::new(),
    }
}

/// Formats `ProductVersion` using explicit `runtime_channel` (highest priority),
/// `default_channel`, or SemVer pre-release tag (`"0.1.1-beta.2"` -> `"0.1.1-beta.2 (Beta)"`).
/// `"stable"` (case-insensitive) suppresses any channel suffix.
pub fn format_product_version(
    version: &str,
    runtime_channel: Option<&str>,
    default_channel: Option<&str>,
) -> String {
    let clean_version = version.trim();
    let effective_channel = runtime_channel
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| default_channel.map(str::trim).filter(|s| !s.is_empty()));

    let raw = match effective_channel {
        Some(ch) if ch.eq_ignore_ascii_case("stable") => clean_version.to_string(),
        Some(ch) => format!("{clean_version} ({})", capitalize_ascii(ch)),
        None => {
            if let Some((_, pre)) = clean_version.split_once('-') {
                let tag = pre.split(['.', '+']).next().unwrap_or(pre).trim();
                if !tag.is_empty() {
                    format!("{clean_version} ({})", capitalize_ascii(tag))
                } else {
                    clean_version.to_string()
                }
            } else {
                clean_version.to_string()
            }
        }
    };
    raw.chars()
        .filter(|c| !c.is_control() && *c != '"')
        .collect()
}

/// Resolves the release channel from runtime `std::env::var(channel_env_var)`
/// (strictly taking precedence over compile-time `option_env!` and `default_channel`)
/// and formats `ProductVersion`.
pub fn format_product_version_from_env(
    version: &str,
    channel_env_var: &str,
    default_channel: Option<&str>,
) -> String {
    let (runtime, _) = runtime_channel(channel_env_var, |name| env::var(name).ok());
    let compile_time_fallback = if channel_env_var == DEFAULT_CHANNEL_ENV_VAR {
        option_env!("NEO_RELEASE_CHANNEL").or(option_env!("NEOCRAFT_RELEASE_CHANNEL"))
    } else {
        None
    };
    let effective_default = compile_time_fallback.or(default_channel);
    format_product_version(version, runtime.as_deref(), effective_default)
}

/// Reads the release channel named by `channel_env_var` through `var`; when
/// that is [`DEFAULT_CHANNEL_ENV_VAR`] and it is unset or blank, reads
/// [`LEGACY_CHANNEL_ENV_VAR`] instead. Also says whether the value came from
/// the legacy name, so the build can warn about it.
pub(crate) fn runtime_channel(
    channel_env_var: &str,
    var: impl Fn(&str) -> Option<String>,
) -> (Option<String>, bool) {
    if channel_env_var.trim().is_empty() {
        return (None, false);
    }
    let own = var(channel_env_var);
    if channel_env_var != DEFAULT_CHANNEL_ENV_VAR
        || own.as_deref().is_some_and(|v| !v.trim().is_empty())
    {
        return (own, false);
    }
    match var(LEGACY_CHANNEL_ENV_VAR).filter(|v| !v.trim().is_empty()) {
        Some(legacy) => (Some(legacy), true),
        None => (own, false),
    }
}

/// The names in Cargo's `CARGO_PKG_AUTHORS` (authors separated by `:`), each
/// without its `<email>`, joined with `", "`.
pub(crate) fn authors_display(raw: &str) -> String {
    raw.split(':')
        .map(|author| match author.split_once('<') {
            Some((name, _)) => name.trim(),
            None => author.trim(),
        })
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Escapes XML special characters for safe embedding inside SxS manifests.
pub fn escape_xml_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_control() && ch != '\t' && ch != '\n' && ch != '\r' {
            continue;
        }
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

/// Escapes a filesystem path for inclusion inside an `.rc` double-quoted string:
/// canonicalizes if present on disk, strips Windows `\\?\` extended-length
/// prefixes (`rc.exe` rejects them), doubles backslashes, and escapes quotes.
pub fn escape_rc_path(path: &Path) -> String {
    let abs = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let raw = abs.to_string_lossy();
    let stripped = if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(local) = raw.strip_prefix(r"\\?\") {
        local.to_string()
    } else {
        raw.into_owned()
    };
    escape_rc_string(&stripped)
}

/// Escapes a string literal value for Windows `.rc` `VALUE` directives:
/// removes control characters, doubles backslashes, and escapes `"` as `""`.
pub fn escape_rc_string(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_control() {
            continue;
        }
        match ch {
            '\\' => out.push_str(r"\\"),
            '"' => out.push_str("\"\""),
            other => out.push(other),
        }
    }
    out
}

/// Builds the standard UTF-8 Windows 10/11 DPI-aware, long-path-aware,
/// SegmentHeap, Common-Controls v6 SxS application manifest XML.
pub fn build_manifest_xml(
    assembly_name: &str,
    description: &str,
    (major, minor, patch, build): (u16, u16, u16, u16),
) -> String {
    let safe_name = escape_xml_text(assembly_name);
    let safe_desc = escape_xml_text(description);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="{major}.{minor}.{patch}.{build}" processorArchitecture="*" name="{safe_name}" type="win32"/>
  <description>{safe_desc}</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <!-- Windows 10 and Windows 11 -->
      <supportedOS Id="{{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}}"/>
      <!-- Windows 8.1 -->
      <supportedOS Id="{{1f676c76-80e1-4239-95bb-83d0f6d0da78}}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>
      <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
      <heapType xmlns="http://schemas.microsoft.com/SMI/2020/WindowsSettings">SegmentHeap</heapType>
    </windowsSettings>
  </application>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df"/>
    </dependentAssembly>
  </dependency>
</assembly>
"#
    )
}

/// Renders the complete Windows `.rc` script containing `RT_MANIFEST` (at
/// `LANG_NEUTRAL`), optional `1 ICON`, and `1 VERSIONINFO`.
pub fn build_rc_script(
    config: &WinResConfig,
    (major, minor, patch, build): (u16, u16, u16, u16),
    product_version: &str,
    manifest_path: &Path,
    ico_path: Option<&Path>,
) -> String {
    let escaped_manifest = escape_rc_path(manifest_path);
    let icon_line = ico_path
        .map(|ico| format!("1 ICON \"{}\"\n\n", escape_rc_path(ico)))
        .unwrap_or_default();

    let company = escape_rc_string(&config.company_name);
    let description = escape_rc_string(&config.file_description);
    let internal = escape_rc_string(&config.internal_name);
    let copyright = escape_rc_string(&config.legal_copyright);
    let original = escape_rc_string(&config.original_filename);
    let product = escape_rc_string(&config.product_name);
    let prod_ver = escape_rc_string(product_version);

    format!(
        r#"LANGUAGE 0, 0
1 24 "{escaped_manifest}"

LANGUAGE 9, 1
{icon_line}1 VERSIONINFO
FILEVERSION {major},{minor},{patch},{build}
PRODUCTVERSION {major},{minor},{patch},{build}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "CompanyName", "{company}"
            VALUE "FileDescription", "{description}"
            VALUE "FileVersion", "{major}.{minor}.{patch}.{build}"
            VALUE "InternalName", "{internal}"
            VALUE "LegalCopyright", "{copyright}"
            VALUE "OriginalFilename", "{original}"
            VALUE "ProductName", "{product}"
            VALUE "ProductVersion", "{prod_ver}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#
    )
}
