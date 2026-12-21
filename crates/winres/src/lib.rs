// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Windows `.rc` / `.res` / SxS manifest / application icon resource
//! generator for an app's `build.rs`.
//!
//! - No-op when `CARGO_CFG_TARGET_OS != "windows"`.
//! - Dynamic Windows SDK discovery (`RC_EXE`, `PATH`, `WindowsSdkVerBinPath`,
//!   `WindowsSdkDir`, Registry `KitsRoot10`, `ProgramFiles`, `vswhere`) with
//!   ZERO hardcoded machine paths.
//! - Deterministic pure-Rust `.res` fallback (`RT_ICON`, `RT_GROUP_ICON`,
//!   `RT_MANIFEST` at `LANG_NEUTRAL`) if `rc.exe` is unavailable.
//! - Runtime environment channel lookup (`std::env::var`) always takes
//!   precedence over compile-time `option_env!` or [`WinResConfig::default_channel`].

mod format;
mod res;
mod sdk;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub use format::{
    build_manifest_xml, build_rc_script, escape_rc_path, escape_rc_string, escape_xml_text,
    format_product_version, format_product_version_from_env, parse_numeric_version,
};
use format::{authors_display, runtime_channel};
pub use res::{build_minimal_res_bytes, write_minimal_res};
pub use sdk::find_rc_exe;

/// Default environment variable read to resolve the release channel label
/// embedded into Windows `VERSIONINFO` `ProductVersion`.
pub const DEFAULT_CHANNEL_ENV_VAR: &str = "NEO_RELEASE_CHANNEL";

/// The earlier name of [`DEFAULT_CHANNEL_ENV_VAR`], deprecated. While a config
/// reads the default variable and it is unset, this one is still read, and the
/// build prints a warning saying to rename it.
pub const LEGACY_CHANNEL_ENV_VAR: &str = "NEOCRAFT_RELEASE_CHANNEL";

/// Configuration describing the Windows resources (`VERSIONINFO`, icon, SxS
/// manifest, and target binary name) emitted by [`emit_windows_resources`].
///
/// Built with [`WinResConfig::new`] and its `with_*` setters.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct WinResConfig {
    /// Cargo binary target name receiving `cargo:rustc-link-arg-bin=<bin_name>=...`.
    pub bin_name: String,
    /// SxS `<assemblyIdentity name="..."/>` (e.g. `"com.example.notes"`).
    pub assembly_name: String,
    /// `VERSIONINFO` `CompanyName` (defaults to the building package's
    /// `authors`, see [`WinResConfig::new`]).
    pub company_name: String,
    /// `VERSIONINFO` `ProductName` (e.g. `"Example Notes"`).
    pub product_name: String,
    /// `VERSIONINFO` `FileDescription` and manifest `<description>`.
    pub file_description: String,
    /// `VERSIONINFO` `InternalName` (e.g. `"notes"`).
    pub internal_name: String,
    /// `VERSIONINFO` `OriginalFilename` (e.g. `"notes.exe"`).
    pub original_filename: String,
    /// `VERSIONINFO` `LegalCopyright` (defaults to `"Copyright (C) <authors>"`,
    /// see [`WinResConfig::new`]).
    pub legal_copyright: String,
    /// Path to the `.ico` icon file (relative to `CARGO_MANIFEST_DIR` or absolute).
    pub icon_path: Option<PathBuf>,
    /// Optional custom SxS manifest XML overriding [`build_manifest_xml`].
    pub manifest_xml: Option<String>,
    /// Optional default release channel used only when `channel_env_var` is unset.
    pub default_channel: Option<String>,
    /// Environment variable name controlling release channel formatting.
    pub channel_env_var: String,
    /// Optional version string override; defaults to `CARGO_PKG_VERSION`.
    pub package_version: Option<String>,
}

impl WinResConfig {
    /// Creates a baseline configuration with `internal_name` and
    /// `original_filename` derived from `bin_name`, and `company_name` and
    /// `legal_copyright` from the `authors` of the package being built (the
    /// `CARGO_PKG_AUTHORS` Cargo gives its `build.rs`); both are empty when it
    /// names no authors.
    pub fn new(
        bin_name: impl Into<String>,
        assembly_name: impl Into<String>,
        product_name: impl Into<String>,
        file_description: impl Into<String>,
    ) -> Self {
        let bin = bin_name.into();
        let original_filename = format!("{bin}.exe");
        let authors = authors_display(&env::var("CARGO_PKG_AUTHORS").unwrap_or_default());
        let legal_copyright = if authors.is_empty() {
            String::new()
        } else {
            format!("Copyright (C) {authors}")
        };
        Self {
            internal_name: bin.clone(),
            original_filename,
            bin_name: bin,
            assembly_name: assembly_name.into(),
            company_name: authors,
            product_name: product_name.into(),
            file_description: file_description.into(),
            legal_copyright,
            icon_path: None,
            manifest_xml: None,
            default_channel: None,
            channel_env_var: DEFAULT_CHANNEL_ENV_VAR.to_string(),
            package_version: None,
        }
    }

    pub fn with_icon_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.icon_path = Some(path.into());
        self
    }

    pub fn with_company_name(mut self, company: impl Into<String>) -> Self {
        self.company_name = company.into();
        self
    }

    pub fn with_legal_copyright(mut self, copyright: impl Into<String>) -> Self {
        self.legal_copyright = copyright.into();
        self
    }

    pub fn with_manifest_xml(mut self, xml: impl Into<String>) -> Self {
        self.manifest_xml = Some(xml.into());
        self
    }

    pub fn with_default_channel(mut self, channel: impl Into<String>) -> Self {
        self.default_channel = Some(channel.into());
        self
    }

    pub fn with_channel_env_var(mut self, env_var: impl Into<String>) -> Self {
        self.channel_env_var = env_var.into();
        self
    }

    pub fn with_package_version(mut self, version: impl Into<String>) -> Self {
        self.package_version = Some(version.into());
        self
    }
}

/// Emits Cargo rerun directives, builds the Windows `.res` resource object, and
/// links it into `config.bin_name`. No-op on non-Windows compilation targets.
pub fn emit_windows_resources(config: &WinResConfig) {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR").map(PathBuf::from) else {
        println!("cargo:warning=CARGO_MANIFEST_DIR not set; skipping Windows resources");
        return;
    };
    let Ok(out_dir) = env::var("OUT_DIR").map(PathBuf::from) else {
        println!("cargo:warning=OUT_DIR not set; skipping Windows resources");
        return;
    };

    let resolved_ico = config.icon_path.as_ref().map(|p| {
        if p.is_absolute() {
            p.clone()
        } else {
            manifest_dir.join(p)
        }
    });

    if let Some(ref ico) = resolved_ico {
        println!("cargo:rerun-if-changed={}", ico.display());
    }
    println!("cargo:rerun-if-changed=build.rs");
    if !config.channel_env_var.trim().is_empty() {
        println!("cargo:rerun-if-env-changed={}", config.channel_env_var);
    }
    if config.channel_env_var == DEFAULT_CHANNEL_ENV_VAR {
        println!("cargo:rerun-if-env-changed={LEGACY_CHANNEL_ENV_VAR}");
        if runtime_channel(DEFAULT_CHANNEL_ENV_VAR, |name| env::var(name).ok()).1 {
            println!(
                "cargo:warning={LEGACY_CHANNEL_ENV_VAR} is deprecated; set {DEFAULT_CHANNEL_ENV_VAR} instead"
            );
        }
    }
    println!("cargo:rerun-if-env-changed=RC_EXE");
    println!("cargo:rerun-if-env-changed=WindowsSdkDir");
    println!("cargo:rerun-if-env-changed=WindowsSdkVerBinPath");

    let version = config
        .package_version
        .clone()
        .or_else(|| env::var("CARGO_PKG_VERSION").ok())
        .unwrap_or_else(|| "0.0.0".to_string());
    let version_quad = parse_numeric_version(&version);

    let manifest_xml = config.manifest_xml.clone().unwrap_or_else(|| {
        build_manifest_xml(&config.assembly_name, &config.file_description, version_quad)
    });
    let manifest_path = out_dir.join(format!("{}.exe.manifest", config.bin_name));
    if let Err(err) = fs::write(&manifest_path, manifest_xml.as_bytes()) {
        println!("cargo:warning=failed to write Windows manifest file: {err}");
        return;
    }

    let ico_for_embed = resolved_ico.as_deref().and_then(|p| {
        if p.is_file() {
            Some(p)
        } else {
            println!(
                "cargo:warning={} Windows icon not found at {}",
                config.product_name,
                p.display()
            );
            None
        }
    });

    let res_path = out_dir.join(format!("{}.res", config.bin_name));
    let product_version = format_product_version_from_env(
        &version,
        &config.channel_env_var,
        config.default_channel.as_deref(),
    );

    let compiled_with_rc = compile_with_rc(&RcCompileJob {
        config,
        ico_path: ico_for_embed,
        manifest_path: &manifest_path,
        version_quad,
        product_version: &product_version,
        out_dir: &out_dir,
        res_path: &res_path,
    });

    if !compiled_with_rc
        && let Err(err) = write_minimal_res(ico_for_embed, manifest_xml.as_bytes(), &res_path)
    {
        println!("cargo:warning=failed to generate Windows resource (.res): {err}");
        return;
    }

    println!(
        "cargo:rustc-link-arg-bin={}={}",
        config.bin_name,
        res_path.display()
    );
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "msvc" {
        // Avoid linker auto-generating a duplicate manifest alongside RT_MANIFEST ID 1.
        println!("cargo:rustc-link-arg-bin={}=/MANIFEST:NO", config.bin_name);
    }
}

struct RcCompileJob<'a> {
    config: &'a WinResConfig,
    ico_path: Option<&'a Path>,
    manifest_path: &'a Path,
    version_quad: (u16, u16, u16, u16),
    product_version: &'a str,
    out_dir: &'a Path,
    res_path: &'a Path,
}

fn compile_with_rc(job: &RcCompileJob<'_>) -> bool {
    let Some(rc_exe) = find_rc_exe() else {
        return false;
    };

    let rc_content = build_rc_script(
        job.config,
        job.version_quad,
        job.product_version,
        job.manifest_path,
        job.ico_path,
    );
    let rc_path = job.out_dir.join(format!("{}.rc", job.config.bin_name));
    if fs::write(&rc_path, rc_content).is_err() {
        return false;
    }

    Command::new(rc_exe)
        .args(["/nologo", "/c", "65001", "/fo"])
        .arg(job.res_path)
        .arg(&rc_path)
        .status()
        .is_ok_and(|s| s.success())
        && job.res_path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_numeric_version_extracts_quad_and_strips_prerelease_metadata() {
        assert_eq!(parse_numeric_version("0.1.1"), (0, 1, 1, 0));
        assert_eq!(parse_numeric_version("1.2.3.4"), (1, 2, 3, 4));
        assert_eq!(parse_numeric_version("v2.10.5-beta.3+sha123"), (2, 10, 5, 0));
        assert_eq!(parse_numeric_version("1.0"), (1, 0, 0, 0));
        assert_eq!(parse_numeric_version(""), (0, 0, 0, 0));
        assert_eq!(parse_numeric_version("bad.ver.x"), (0, 0, 0, 0));
    }

    #[test]
    fn format_product_version_respects_runtime_channel_precedence_and_stable() {
        assert_eq!(
            format_product_version("0.1.1", Some("beta"), Some("canary")),
            "0.1.1 (Beta)"
        );
        assert_eq!(
            format_product_version("0.1.1", Some("STABLE"), Some("canary")),
            "0.1.1"
        );
        assert_eq!(
            format_product_version("0.1.1", Some("   "), Some("canary")),
            "0.1.1 (Canary)"
        );
        assert_eq!(
            format_product_version("0.1.1-rc.2", None, None),
            "0.1.1-rc.2 (Rc)"
        );
        assert_eq!(format_product_version("0.1.1", None, None), "0.1.1");
        assert_eq!(
            format_product_version("0.1.1\"bad\n", Some("beta"), None),
            "0.1.1bad (Beta)"
        );
    }

    #[test]
    fn rc_path_and_string_escaping_strip_extended_prefix_and_escape_specials() {
        assert_eq!(
            escape_rc_path(Path::new(r"\\?\C:\Build\App\icon.ico")),
            r"C:\\Build\\App\\icon.ico"
        );
        assert_eq!(
            escape_rc_path(Path::new(r"\\?\UNC\server\share\icon.ico")),
            r"\\\\server\\share\\icon.ico"
        );
        assert_eq!(
            escape_rc_string("Notes \"Pro\" \\ v1\n"),
            r#"Notes ""Pro"" \\ v1"#
        );
        assert_eq!(
            escape_xml_text("Notes <A&B> \"1\" '2'"),
            "Notes &lt;A&amp;B&gt; &quot;1&quot; &apos;2&apos;"
        );
    }

    #[test]
    fn manifest_and_rc_script_render_expected_fields() {
        let cfg = WinResConfig::new(
            "notes",
            "com.example.notes",
            "Example Notes",
            "Example Notes",
        );
        let xml = build_manifest_xml(&cfg.assembly_name, &cfg.file_description, (0, 1, 1, 0));
        assert!(xml.contains(r#"version="0.1.1.0""#));
        assert!(xml.contains(r#"name="com.example.notes""#));
        assert!(xml.contains("<description>Example Notes</description>"));
        assert!(xml.contains("PerMonitorV2"));
        assert!(xml.contains("SegmentHeap"));

        let rc = build_rc_script(
            &cfg,
            (0, 1, 1, 0),
            "0.1.1 (Canary)",
            Path::new(r"C:\out\notes.exe.manifest"),
            Some(Path::new(r"C:\assets\notes.ico")),
        );
        assert!(rc.contains("LANGUAGE 0, 0"));
        assert!(rc.contains(r#"1 24 "C:\\out\\notes.exe.manifest""#));
        assert!(rc.contains(r#"1 ICON "C:\\assets\\notes.ico""#));
        assert!(rc.contains("FILEVERSION 0,1,1,0"));
        assert!(rc.contains(r#"VALUE "OriginalFilename", "notes.exe""#));
        assert!(rc.contains(r#"VALUE "ProductVersion", "0.1.1 (Canary)""#));
    }

    #[test]
    fn company_and_copyright_come_from_the_building_package() {
        assert_eq!(
            format::authors_display("Jane Doe <jane@example.com>:Bob: :<x@y>"),
            "Jane Doe, Bob"
        );
        assert_eq!(format::authors_display(""), "");

        let cfg = WinResConfig::new("notes", "com.example.notes", "Notes", "Notes");
        let authors = format::authors_display(&env::var("CARGO_PKG_AUTHORS").unwrap_or_default());
        assert_eq!(cfg.company_name, authors);
        if authors.is_empty() {
            assert_eq!(cfg.legal_copyright, "");
        } else {
            assert_eq!(cfg.legal_copyright, format!("Copyright (C) {authors}"));
        }
    }

    #[test]
    fn the_release_channel_is_read_from_the_neutral_name_then_the_legacy_one() {
        assert_eq!(DEFAULT_CHANNEL_ENV_VAR, "NEO_RELEASE_CHANNEL");
        assert_eq!(
            WinResConfig::new("a", "b", "c", "d").channel_env_var,
            DEFAULT_CHANNEL_ENV_VAR
        );
        let vars = |set: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                set.iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| value.to_string())
            }
        };
        let both = vars(&[
            (DEFAULT_CHANNEL_ENV_VAR, "beta"),
            (LEGACY_CHANNEL_ENV_VAR, "canary"),
        ]);
        assert_eq!(
            format::runtime_channel(DEFAULT_CHANNEL_ENV_VAR, both),
            (Some("beta".to_string()), false)
        );
        let legacy = vars(&[(LEGACY_CHANNEL_ENV_VAR, "canary")]);
        assert_eq!(
            format::runtime_channel(DEFAULT_CHANNEL_ENV_VAR, legacy),
            (Some("canary".to_string()), true)
        );
        let blank = vars(&[
            (DEFAULT_CHANNEL_ENV_VAR, " "),
            (LEGACY_CHANNEL_ENV_VAR, "canary"),
        ]);
        assert_eq!(
            format::runtime_channel(DEFAULT_CHANNEL_ENV_VAR, blank),
            (Some("canary".to_string()), true)
        );
        // An app that names its own variable gets only that one.
        let legacy = vars(&[(LEGACY_CHANNEL_ENV_VAR, "canary")]);
        assert_eq!(
            format::runtime_channel("NOTES_CHANNEL", legacy),
            (None, false)
        );
        assert_eq!(format::runtime_channel(" ", vars(&[])), (None, false));
        assert_eq!(
            format::runtime_channel(DEFAULT_CHANNEL_ENV_VAR, vars(&[])),
            (None, false)
        );
    }

    #[test]
    fn write_minimal_res_roundtrips_to_disk() {
        let dir = tempfile::tempdir().expect("tempdir");
        let res_path = dir.path().join("test.res");
        let manifest = build_manifest_xml("com.example.test", "Test App", (0, 1, 1, 0));
        write_minimal_res(None, manifest.as_bytes(), &res_path).expect("write res");
        let bytes = fs::read(&res_path).expect("read res");
        assert!(bytes.len() > 64);
        assert_eq!(bytes.len() % 4, 0);
    }
}
