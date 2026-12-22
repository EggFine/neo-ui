// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Theme presets and the portable `*.neotheme.json` schema.
//!
//! The framework ships a default catalog of 5 general-purpose presets plus the
//! `"custom"` card ([`DEFAULT_THEME_PRESETS`]). An app can replace it at startup
//! with its own ordered catalog through [`install_theme_catalog`], for example to
//! add presets of its own between the built-in ones.

use std::fmt;
use std::sync::OnceLock;

use gpui_kit::SharedString;

use crate::{Accent, Hex, Look, Mode, Roundness, Tone, Typeface};

/// Canonical preset identifier for the default Neo Dawn theme.
pub const THEME_PRESET_NEO_DAWN: &str = "neo-dawn";
/// Canonical preset identifier for the Neo Night theme.
pub const THEME_PRESET_NEO_NIGHT: &str = "neo-night";
/// Canonical preset identifier for the Graphite theme.
pub const THEME_PRESET_GRAPHITE: &str = "graphite";
/// Canonical preset identifier for the Parchment theme.
pub const THEME_PRESET_PARCHMENT: &str = "parchment";
/// Canonical preset identifier for the Night Flight theme.
pub const THEME_PRESET_NIGHT_FLIGHT: &str = "night-flight";
/// Canonical preset identifier for a custom theme combination.
pub const THEME_PRESET_CUSTOM: &str = "custom";

/// File extension for portable theme files.
pub const NEOTHEME_FILE_EXTENSION: &str = ".neotheme.json";
/// Wire `format` discriminator inside `.neotheme.json`. The value is the one the
/// first theme files were written with; it stays as it is so that those files,
/// and the apps that read them, keep working.
pub const NEOTHEME_FORMAT_ID: &str = "neocraft-theme";
/// Wire schema version supported for `.neotheme.json`.
pub const NEOTHEME_FORMAT_VERSION: u64 = 1;
/// Maximum character length for a saved custom theme's display caption.
pub const THEME_NAME_MAX_CHARS: usize = 24;

/// One theme card: a built-in preset or the `"custom"` card, built with
/// [`ThemePreset::new`] or [`ThemePreset::custom`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ThemePreset {
    pub id: &'static str,
    pub i18n_key: &'static str,
    pub mode: Mode,
    pub accent: Accent,
    pub tone: Tone,
    pub roundness: Roundness,
    pub is_custom: bool,
}

impl ThemePreset {
    /// A built-in preset: its `id`, the dictionary key of its name, and the
    /// theme it chooses.
    pub const fn new(
        id: &'static str,
        i18n_key: &'static str,
        mode: Mode,
        accent: Accent,
        tone: Tone,
        roundness: Roundness,
    ) -> Self {
        Self {
            id,
            i18n_key,
            mode,
            accent,
            tone,
            roundness,
            is_custom: false,
        }
    }

    /// The `"custom"` card a catalog ends with: it applies nothing, and keeps
    /// the look the user put together. Its sketch is the default look's.
    pub const fn custom(id: &'static str, i18n_key: &'static str) -> Self {
        Self {
            is_custom: true,
            ..Self::new(
                id,
                i18n_key,
                Mode::Light,
                Accent::Neo,
                Tone::Auto,
                Roundness::Standard,
            )
        }
    }

    /// Standalone [`Look`] representing this preset for `neo_look::sketch`.
    pub fn preview_look(&self) -> Look {
        Look::default()
            .with_mode(self.mode)
            .with_accent(self.accent)
            .with_tone(self.tone)
            .with_roundness(self.roundness)
    }

    /// Applies this preset's theme attributes onto `current`, preserving scale,
    /// motion, density, backdrop, and saved custom swatch hex values.
    pub fn apply_to(&self, current: Look) -> Look {
        if self.is_custom {
            return current;
        }
        current
            .with_mode(self.mode)
            .with_accent(self.accent)
            .with_tone(self.tone)
            .with_roundness(self.roundness)
    }

    /// Returns `true` when `look` matches this built-in preset's theme tokens.
    pub fn matches_look(&self, look: &Look) -> bool {
        !self.is_custom
            && look.mode() == self.mode
            && look.accent() == self.accent
            && look.tone() == self.tone
            && look.roundness() == self.roundness
    }
}

/// The framework's default catalog in display order: `Neo Dawn`, `Neo Night`,
/// `Graphite`, `Parchment`, `Night Flight`, then the `"custom"` card (always last).
pub const DEFAULT_THEME_PRESETS: [ThemePreset; 6] = [
    ThemePreset::new(
        THEME_PRESET_NEO_DAWN,
        "common.appearance.themes.builtin.neo_dawn",
        Mode::Light,
        Accent::Neo,
        Tone::Auto,
        Roundness::Standard,
    ),
    ThemePreset::new(
        THEME_PRESET_NEO_NIGHT,
        "common.appearance.themes.builtin.neo_night",
        Mode::Dark,
        Accent::Neo,
        Tone::Auto,
        Roundness::Standard,
    ),
    ThemePreset::new(
        THEME_PRESET_GRAPHITE,
        "common.appearance.themes.builtin.graphite",
        Mode::Dark,
        Accent::Mono,
        Tone::Neutral,
        Roundness::Sharp,
    ),
    ThemePreset::new(
        THEME_PRESET_PARCHMENT,
        "common.appearance.themes.builtin.parchment",
        Mode::Light,
        Accent::Amber,
        Tone::Warm,
        Roundness::Round,
    ),
    ThemePreset::new(
        THEME_PRESET_NIGHT_FLIGHT,
        "common.appearance.themes.builtin.night_flight",
        Mode::Dark,
        Accent::Sky,
        Tone::Navy,
        Roundness::Standard,
    ),
    ThemePreset::custom(
        THEME_PRESET_CUSTOM,
        "common.appearance.themes.builtin.custom",
    ),
];

/// Resolves a preset's display name for an installed catalog whose names do not
/// all live in the shared `common.*` dictionary.
pub type ThemeLabel = fn(&ThemePreset) -> SharedString;

struct ThemeCatalog {
    presets: &'static [ThemePreset],
    label: Option<ThemeLabel>,
}

static CATALOG: OnceLock<ThemeCatalog> = OnceLock::new();

/// Replaces the default catalog with an app's own, in display order. It must end
/// with exactly one `"custom"` card. `label` names the presets; without it the
/// UI looks each `i18n_key` up in the shared dictionary. Only the first call takes
/// effect, so call it at startup before any theme is resolved.
pub fn install_theme_catalog(presets: &'static [ThemePreset], label: Option<ThemeLabel>) {
    debug_assert!(
        presets.last().is_some_and(|p| p.is_custom)
            && presets.iter().filter(|p| p.is_custom).count() == 1,
        "a theme catalog must end with exactly one custom card"
    );
    let _ = CATALOG.set(ThemeCatalog { presets, label });
}

/// Every theme card in display order, ending with the `"custom"` card.
pub fn theme_presets() -> &'static [ThemePreset] {
    CATALOG.get().map_or(&DEFAULT_THEME_PRESETS[..], |catalog| catalog.presets)
}

/// The built-in (non-custom) presets, in display order.
pub fn builtin_theme_presets() -> impl Iterator<Item = &'static ThemePreset> {
    theme_presets().iter().filter(|preset| !preset.is_custom)
}

/// The `"custom"` card of the installed catalog.
pub fn custom_theme_preset() -> &'static ThemePreset {
    theme_presets()
        .iter()
        .find(|preset| preset.is_custom)
        .unwrap_or(&DEFAULT_THEME_PRESETS[DEFAULT_THEME_PRESETS.len() - 1])
}

/// The installed catalog's own name for `preset`, if it brought a [`ThemeLabel`].
pub fn installed_theme_label(preset: &ThemePreset) -> Option<SharedString> {
    CATALOG.get().and_then(|catalog| catalog.label).map(|label| label(preset))
}

/// Finds a built-in (non-custom) [`ThemePreset`] by `id` (case-insensitive, trimmed).
pub fn find_builtin_theme_preset(id: &str) -> Option<&'static ThemePreset> {
    let key = id.trim();
    builtin_theme_presets().find(|preset| preset.id.eq_ignore_ascii_case(key))
}

/// Finds any theme card of the installed catalog (including `"custom"`) by `id`.
pub fn find_theme_preset(id: &str) -> Option<&'static ThemePreset> {
    let key = id.trim();
    theme_presets()
        .iter()
        .find(|preset| preset.id.eq_ignore_ascii_case(key))
}

/// Resolves which preset id of the installed catalog matches `look`, falling back
/// to [`THEME_PRESET_CUSTOM`] (`"custom"`).
pub fn active_theme_preset_id(look: &Look) -> &'static str {
    builtin_theme_presets()
        .find(|preset| preset.matches_look(look))
        .map_or(THEME_PRESET_CUSTOM, |preset| preset.id)
}

/// Matches raw `(mode, accent, tone, roundness)` against the built-in presets of the
/// installed catalog, returning [`THEME_PRESET_CUSTOM`] when none matches.
pub fn match_builtin_theme_preset_id(
    mode: Mode,
    accent: Accent,
    tone: Tone,
    roundness: Roundness,
) -> &'static str {
    builtin_theme_presets()
        .find(|preset| {
            preset.mode == mode
                && preset.accent == accent
                && preset.tone == tone
                && preset.roundness == roundness
        })
        .map_or(THEME_PRESET_CUSTOM, |preset| preset.id)
}

/// Theme-recorded visual properties exchanged via portable `*.neotheme.json` files.
///
/// Built with [`ThemeSpec::from_look`] or read with
/// [`ThemeSpec::from_json_value`]; its fields can then be set, and
/// [`ThemeSpec::normalized`] makes them agree.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ThemeSpec {
    pub mode: Mode,
    pub accent: Accent,
    pub custom_accent: Option<Hex>,
    pub tone: Tone,
    pub custom_tone: Option<Hex>,
    pub roundness: Roundness,
    pub typeface: Typeface,
}

impl ThemeSpec {
    /// Captures the theme-relevant visual properties of `look`.
    pub fn from_look(look: &Look) -> Self {
        Self {
            mode: look.mode(),
            accent: look.accent(),
            custom_accent: (look.accent() == Accent::Custom).then(|| look.custom_accent()),
            tone: look.tone(),
            custom_tone: (look.tone() == Tone::Custom).then(|| look.custom_tone()),
            roundness: look.roundness(),
            typeface: look.typeface().clone(),
        }
        .normalized()
    }

    /// Returns a self-consistent copy (falling back to defaults when `Custom` lacks a hex
    /// color or a named typeface has an empty sanitized family name).
    pub fn normalized(self) -> Self {
        let accent = match (self.accent, self.custom_accent) {
            (Accent::Custom, None) => Accent::default(),
            (accent, _) => accent,
        };
        let tone = match (self.tone, self.custom_tone) {
            (Tone::Custom, None) => Tone::default(),
            (tone, _) => tone,
        };
        let typeface = match self.typeface {
            Typeface::Bundled => Typeface::Bundled,
            Typeface::System => Typeface::System,
            Typeface::Named(name) => {
                let clean = sanitize_font_family(name.as_ref());
                if clean.is_empty() {
                    Typeface::Bundled
                } else {
                    Typeface::Named(SharedString::from(clean))
                }
            }
        };
        Self {
            mode: self.mode,
            accent,
            custom_accent: self.custom_accent.filter(|_| accent == Accent::Custom),
            tone,
            custom_tone: self.custom_tone.filter(|_| tone == Tone::Custom),
            roundness: self.roundness,
            typeface,
        }
    }

    /// Overlays this theme's attributes onto `current`, preserving scale, motion,
    /// density, and backdrop settings.
    pub fn apply_to(&self, current: Look) -> Look {
        let look = current
            .with_mode(self.mode)
            .with_roundness(self.roundness)
            .with_typeface(self.typeface.clone());
        let look = match (self.accent, self.custom_accent) {
            (Accent::Custom, Some(colour)) => look.with_custom_accent(colour),
            (Accent::Custom, None) => look.with_accent(Accent::default()),
            (accent, _) => look.with_accent(accent),
        };
        match (self.tone, self.custom_tone) {
            (Tone::Custom, Some(colour)) => look.with_custom_tone(colour),
            (Tone::Custom, None) => look.with_tone(Tone::default()),
            (tone, _) => look.with_tone(tone),
        }
    }

    /// Builds a standalone [`Look`] preview for miniature theme cards.
    pub fn preview_look(&self) -> Look {
        self.apply_to(Look::default())
    }

    /// Returns `true` when `look` matches all theme-recorded tokens of this spec.
    pub fn matches_look(&self, look: &Look) -> bool {
        self.apply_to(look.clone()).same_theme(look)
    }

    /// Serializes the `"look"` JSON object of a `*.neotheme.json` document.
    pub fn to_json_value(&self) -> serde_json::Value {
        let norm = self.clone().normalized();
        let mut obj = serde_json::Map::new();
        let mut put = |key: &str, value: String| {
            obj.insert(key.to_string(), serde_json::Value::String(value));
        };
        put("mode", norm.mode.id().to_string());
        put("accent", norm.accent.id().to_string());
        if let Some(colour) = norm.custom_accent {
            put("customAccent", colour.text());
        }
        put("tone", norm.tone.id().to_string());
        if let Some(colour) = norm.custom_tone {
            put("customTone", colour.text());
        }
        put("radius", norm.roundness.id().to_string());
        match &norm.typeface {
            Typeface::Bundled => put("font", "default".to_string()),
            Typeface::System => put("font", "system".to_string()),
            Typeface::Named(name) => {
                put("font", "custom".to_string());
                put("customFont", name.to_string());
            }
        }
        serde_json::Value::Object(obj)
    }

    /// Parses the `"look"` JSON object of a `*.neotheme.json` document.
    pub fn from_json_value(look: &serde_json::Value) -> Option<Self> {
        let written = |key: &str| look.get(key).and_then(serde_json::Value::as_str);
        // A choice by its id, however a hand-edited file spells or spaces it.
        let choice = |key: &str| written(key).map(|id| id.trim().to_ascii_lowercase());
        // Without mode and accent it is not a valid look object.
        let (raw_mode, raw_accent) = (choice("mode")?, choice("accent")?);
        // An id this version does not know falls back to the default, as the
        // other choices do.
        let mode = Mode::named(&raw_mode).unwrap_or_default();
        let accent = Accent::named(&raw_accent).unwrap_or_default();
        let custom_accent = written("customAccent").and_then(Hex::written);
        let tone = choice("tone")
            .and_then(|id| Tone::named(&id))
            .unwrap_or_default();
        let custom_tone = written("customTone").and_then(Hex::written);
        let roundness = choice("radius")
            .and_then(|id| Roundness::named(&id))
            .unwrap_or_default();
        let raw_font = written("font").unwrap_or("default");
        let custom_font = sanitize_font_family(written("customFont").unwrap_or(""));
        let typeface = match raw_font.trim().to_ascii_lowercase().as_str() {
            "system" => Typeface::System,
            "custom" | "named" if !custom_font.is_empty() => {
                Typeface::Named(SharedString::from(custom_font))
            }
            _ => Typeface::Bundled,
        };
        Some(
            Self {
                mode,
                accent,
                custom_accent,
                tone,
                custom_tone,
                roundness,
                typeface,
            }
            .normalized(),
        )
    }
}

/// Parsed portable `*.neotheme.json` document.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct NeoThemeDocument {
    pub name: String,
    pub spec: ThemeSpec,
}

impl NeoThemeDocument {
    /// A theme called `name` (on one line, at most
    /// [`THEME_NAME_MAX_CHARS`] characters, as [`parse_neotheme_json`] reads
    /// it) that holds `spec`.
    pub fn new(name: &str, spec: ThemeSpec) -> Self {
        Self {
            name: sanitize_theme_name(name),
            spec,
        }
    }
}

/// Error returned when parsing a `*.neotheme.json` file fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ThemeFileError {
    /// Not JSON, wrong `"format"`, or missing required `"look"` fields.
    InvalidFormat,
    /// Schema `"version"` is newer than [`NEOTHEME_FORMAT_VERSION`].
    NewerVersion(u64),
}

impl fmt::Display for ThemeFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => f.write_str("file is not a valid .neotheme.json theme"),
            Self::NewerVersion(v) => {
                write!(
                    f,
                    "theme file schema version {v} was made by a newer version of this app"
                )
            }
        }
    }
}

impl std::error::Error for ThemeFileError {}

/// Sanitizes a font family name by stripping control/CSS-unsafe characters and
/// clamping to 80 Unicode scalar values.
pub fn sanitize_font_family(raw: &str) -> String {
    let kept: String = raw
        .chars()
        .filter(|ch| !ch.is_control() && !"\"'\\;{}<>|".contains(*ch))
        .collect();
    kept.trim().chars().take(80).collect()
}

/// Normalizes a theme's display caption to a single line with collapsed spaces,
/// capped at [`THEME_NAME_MAX_CHARS`] characters.
pub fn sanitize_theme_name(raw: &str) -> String {
    raw.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(THEME_NAME_MAX_CHARS)
        .collect()
}

/// Names Windows keeps for devices, with any extension after them.
const WINDOWS_RESERVED_NAMES: [&str; 24] = [
    "CON", "CONIN$", "CONOUT$", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5",
    "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8",
    "LPT9",
];

/// Builds a cross-platform safe `*.neotheme.json` filename from a theme name:
/// without the characters Windows refuses, a leading dot (a hidden file on
/// macOS and Linux) or a name Windows keeps for a device.
pub fn suggested_neotheme_filename(name: &str) -> String {
    let safe: String = name
        .chars()
        .filter(|ch| !"\\/:*?\"<>|".contains(*ch) && !ch.is_control())
        .collect();
    let trimmed = safe.trim().trim_start_matches('.').trim();
    // Windows reads a device name in the part before the first dot, so
    // "aux.v2" is as much the AUX device as "aux" is.
    let first_dot = trimmed.find('.').unwrap_or(trimmed.len());
    let device = trimmed[..first_dot].trim_end();
    let stem = if trimmed.is_empty() {
        "theme".to_string()
    } else if WINDOWS_RESERVED_NAMES
        .iter()
        .any(|reserved| device.eq_ignore_ascii_case(reserved))
    {
        format!("{device} theme{}", &trimmed[first_dot..])
    } else {
        trimmed.to_string()
    };
    format!("{stem}{NEOTHEME_FILE_EXTENSION}")
}

/// Serializes `(name, spec)` into a pretty-printed `*.neotheme.json` document
/// with a trailing newline.
pub fn serialize_neotheme_json(name: &str, spec: &ThemeSpec) -> Result<String, serde_json::Error> {
    let doc = serde_json::json!({
        "format": NEOTHEME_FORMAT_ID,
        "version": NEOTHEME_FORMAT_VERSION,
        "name": name,
        "look": spec.to_json_value(),
    });
    let mut text = serde_json::to_string_pretty(&doc)?;
    text.push('\n');
    Ok(text)
}

/// Parses a `*.neotheme.json` document (stripping any leading UTF-8 BOM).
pub fn parse_neotheme_json(raw: &str) -> Result<NeoThemeDocument, ThemeFileError> {
    let clean = raw.trim_start_matches('\u{feff}');
    let doc: serde_json::Value =
        serde_json::from_str(clean).map_err(|_| ThemeFileError::InvalidFormat)?;
    if doc.get("format").and_then(serde_json::Value::as_str) != Some(NEOTHEME_FORMAT_ID) {
        return Err(ThemeFileError::InvalidFormat);
    }
    if let Some(version) = doc.get("version") {
        // A version written as text, a fraction or below zero is not one this
        // can compare: it might be newer.
        let version = version.as_u64().ok_or(ThemeFileError::InvalidFormat)?;
        if version > NEOTHEME_FORMAT_VERSION {
            return Err(ThemeFileError::NewerVersion(version));
        }
    }
    let spec = doc
        .get("look")
        .and_then(ThemeSpec::from_json_value)
        .ok_or(ThemeFileError::InvalidFormat)?;
    let name = doc
        .get("name")
        .and_then(serde_json::Value::as_str)
        .map(sanitize_theme_name)
        .unwrap_or_default();
    Ok(NeoThemeDocument { name, spec })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_and_custom_make_the_cards_a_literal_does() {
        // An app's own catalog, built in a `const`.
        const OWN: [ThemePreset; 2] = [
            ThemePreset::new(
                "harbour",
                "app.themes.harbour",
                Mode::Dark,
                Accent::Sky,
                Tone::Navy,
                Roundness::Round,
            ),
            ThemePreset::custom("custom", "app.themes.custom"),
        ];
        assert_eq!(
            OWN[0],
            ThemePreset {
                id: "harbour",
                i18n_key: "app.themes.harbour",
                mode: Mode::Dark,
                accent: Accent::Sky,
                tone: Tone::Navy,
                roundness: Roundness::Round,
                is_custom: false,
            }
        );
        assert_eq!(
            OWN[1],
            ThemePreset {
                id: "custom",
                i18n_key: "app.themes.custom",
                mode: Mode::Light,
                accent: Accent::Neo,
                tone: Tone::Auto,
                roundness: Roundness::Standard,
                is_custom: true,
            }
        );
        // The default catalog is the one it was as literals.
        assert_eq!(
            DEFAULT_THEME_PRESETS[2],
            ThemePreset {
                id: THEME_PRESET_GRAPHITE,
                i18n_key: "common.appearance.themes.builtin.graphite",
                mode: Mode::Dark,
                accent: Accent::Mono,
                tone: Tone::Neutral,
                roundness: Roundness::Sharp,
                is_custom: false,
            }
        );
        assert_eq!(
            DEFAULT_THEME_PRESETS[5],
            ThemePreset::custom(
                THEME_PRESET_CUSTOM,
                "common.appearance.themes.builtin.custom"
            )
        );
        assert!(DEFAULT_THEME_PRESETS[5].is_custom);
    }

    #[test]
    fn seven_builtin_presets_and_custom_card_are_consistent() {
        assert_eq!(theme_presets().len(), 6);
        assert_eq!(builtin_theme_presets().count(), 5);
        assert!(custom_theme_preset().is_custom);
        assert_eq!(custom_theme_preset().id, THEME_PRESET_CUSTOM);

        for &preset in builtin_theme_presets() {
            assert!(!preset.is_custom);
            assert_eq!(find_builtin_theme_preset(preset.id), Some(&preset));
            let look = preset.apply_to(Look::default());
            assert!(preset.matches_look(&look));
            assert_eq!(active_theme_preset_id(&look), preset.id);
            assert_eq!(
                match_builtin_theme_preset_id(
                    preset.mode,
                    preset.accent,
                    preset.tone,
                    preset.roundness
                ),
                preset.id
            );
        }

        let custom = Look::default().with_mode(Mode::Black).with_accent(Accent::Rose);
        assert_eq!(active_theme_preset_id(&custom), THEME_PRESET_CUSTOM);
    }

    #[test]
    fn neotheme_json_round_trips_and_rejects_invalid_or_newer_versions() {
        let raw = "\u{feff}{\"format\":\"neocraft-theme\",\"version\":1,\"name\":\"  Dusk   Rose \",\"look\":{\"mode\":\"dark\",\"accent\":\"custom\",\"customAccent\":\"#E11D48\",\"tone\":\"navy\",\"radius\":\"round\",\"font\":\"custom\",\"customFont\":\"Inter\"}}";
        let parsed = parse_neotheme_json(raw).expect("parse valid neotheme");
        assert_eq!(parsed.name, "Dusk Rose");
        assert_eq!(parsed.spec.mode, Mode::Dark);
        assert_eq!(parsed.spec.accent, Accent::Custom);
        assert_eq!(parsed.spec.custom_accent.map(Hex::text).as_deref(), Some("#e11d48"));
        assert_eq!(parsed.spec.tone, Tone::Navy);
        assert_eq!(parsed.spec.roundness, Roundness::Round);
        assert_eq!(parsed.spec.typeface, Typeface::Named("Inter".into()));

        let encoded = serialize_neotheme_json(&parsed.name, &parsed.spec).expect("serialize");
        assert_eq!(parse_neotheme_json(&encoded), Ok(parsed));

        assert_eq!(parse_neotheme_json("not json"), Err(ThemeFileError::InvalidFormat));
        assert_eq!(
            parse_neotheme_json(r#"{"format":"other"}"#),
            Err(ThemeFileError::InvalidFormat)
        );
        assert_eq!(
            parse_neotheme_json(
                r#"{"format":"neocraft-theme","version":2,"look":{"mode":"dark","accent":"neo"}}"#
            ),
            Err(ThemeFileError::NewerVersion(2))
        );
        assert_eq!(suggested_neotheme_filename("夜航 / 2"), "夜航  2.neotheme.json");
        assert_eq!(suggested_neotheme_filename("???"), "theme.neotheme.json");
    }

    #[test]
    fn a_document_made_with_new_is_the_one_its_file_reads_back() {
        let spec = ThemeSpec::from_look(&Look::default().with_mode(Mode::Dark));
        let doc = NeoThemeDocument::new("  Dusk \n Rose ", spec);
        assert_eq!(doc.name, "Dusk Rose");
        let written = serialize_neotheme_json(&doc.name, &doc.spec).expect("serialize");
        assert_eq!(parse_neotheme_json(&written), Ok(doc));
    }

    #[test]
    fn theme_files_keep_their_format_id_and_errors_name_no_product() {
        // The id older versions read, so a file written now opens in them too.
        let spec = ThemeSpec::from_look(&Look::default());
        let written = serialize_neotheme_json("Dusk", &spec).expect("serialize");
        assert!(
            written.contains(r#""format": "neocraft-theme""#),
            "{written}"
        );
        assert!(parse_neotheme_json(&written).is_ok());

        for error in [
            ThemeFileError::InvalidFormat,
            ThemeFileError::NewerVersion(2),
        ] {
            let message = error.to_string().to_lowercase();
            for product in ["neocraft", "neoserver", "neomc"] {
                assert!(!message.contains(product), "{message}");
            }
        }
        assert_eq!(
            ThemeFileError::InvalidFormat.to_string(),
            "file is not a valid .neotheme.json theme"
        );
    }

    #[test]
    fn a_hand_edited_theme_file_is_read_as_meant_or_refused() {
        let with = |version: &str, mode: &str| {
            format!(
                r#"{{"format":"neocraft-theme","version":{version},"look":{{"mode":"{mode}","accent":"neo","tone":" Navy ","radius":"ROUND"}}}}"#
            )
        };
        // A version this cannot compare might be newer.
        for version in [r#""2""#, "2.0", "-1", "true"] {
            assert_eq!(
                parse_neotheme_json(&with(version, "dark")),
                Err(ThemeFileError::InvalidFormat),
                "version {version}"
            );
        }
        // Ids read whatever their case and spaces.
        let parsed = parse_neotheme_json(&with("1", " Light ")).expect("parse");
        assert_eq!(parsed.spec.mode, Mode::Light);
        assert_eq!(parsed.spec.tone, Tone::Navy);
        assert_eq!(parsed.spec.roundness, Roundness::Round);
        // An id this version does not know falls back to the default.
        let unknown = parse_neotheme_json(&with("1", "sepia")).expect("parse");
        assert_eq!(unknown.spec.mode, Mode::default());
    }

    #[test]
    fn a_suggested_file_name_is_neither_hidden_nor_a_windows_device() {
        assert_eq!(
            suggested_neotheme_filename(".hidden"),
            "hidden.neotheme.json"
        );
        assert_eq!(suggested_neotheme_filename("..."), "theme.neotheme.json");
        assert_eq!(
            suggested_neotheme_filename("con"),
            "con theme.neotheme.json"
        );
        assert_eq!(
            suggested_neotheme_filename("COM1"),
            "COM1 theme.neotheme.json"
        );
        assert_eq!(
            suggested_neotheme_filename("Console"),
            "Console.neotheme.json"
        );
        assert_eq!(
            suggested_neotheme_filename("aux.v2"),
            "aux theme.v2.neotheme.json"
        );
        assert_eq!(
            suggested_neotheme_filename("nul .old"),
            "nul theme.old.neotheme.json"
        );
        assert_eq!(
            suggested_neotheme_filename("conout$"),
            "conout$ theme.neotheme.json"
        );
        assert_eq!(
            suggested_neotheme_filename("Auxiliary.v2"),
            "Auxiliary.v2.neotheme.json"
        );
    }
}
