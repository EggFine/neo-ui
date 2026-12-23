#!/usr/bin/env python3
"""NeoCraft & NeoServer CI engineering guardrails.

Zero-dependency Python 3 script run both locally and in `.github/workflows/ci.yml`:
  1. Workspace version parity (all crates share `[workspace.package].version`), and toolchain
     parity: every crate's `rust-version` and CI's `RUST_TOOLCHAIN` name the channel
     `rust-toolchain.toml` pins.
  2. i18n locale integrity (missing `text!()` keys, en/zh-CN symmetry, duplicate/empty keys,
     and `--strict-no-i18n-bypass` forbidding `tr_fallback(`, `tr_disc(`, `localized(`, and
     hand-written `macro_rules! text!/ui_text!/nsl_text!` definitions).
  3. Asset hygiene (orphan unreferenced assets & `--strict-no-dup-assets` SHA-256 duplicate gate).
  4. Forbidden hardcoded paths/URLs (personal SDK paths, private 404 issue URLs).
  5. Production file-size guardrail (`--strict-file-size`: warn > 1,200 prod LOC, fail > 1,800
     prod LOC, excluding `tests.rs`, `tests/**`, and `#[cfg(test)]` items).
  6. Production panic hygiene (`--strict-no-panic`: fail on non-test `.unwrap(`, `panic!(`,
     `todo!(`, or `unimplemented!(`).
  7. Clippy argument-count hygiene (`--strict-too-many-args`: fail if production
     `#[allow(clippy::too_many_arguments)]` count exceeds `--max-too-many-args`, default 0).
  8. Architectural dependency boundaries via `cargo tree`:
     - `--strict-no-nsl-backend`: 0 paths from `server-app`/`ui`/`history` to `neocraft-backend`
       and 0 paths from `server-app` to `neocraft-library`.
     - `--strict-no-nsl-sqlite`: 0 paths from `neocraft-server-app` and `neocraft-server-core`
       to `rusqlite`.
     - `--strict-no-ui-core`: 0 paths from `neo-ui` to `neo-mc-core`.
  9. Unsafe isolation boundary (`--strict-forbid-unsafe`: verify all 17 NCL feature crates +
     all 11 NSL UI/editor crates + 4 safe shared crates enforce `#![forbid(unsafe_code)]`;
     the skin renderer is now the external `neocraft-skin-render` crate, which forbids it too).
 10. Line-ending hygiene (`--strict-lf`: 0 CRLF files across `crates/**/*.rs`, `scripts/**/*.py`,
     `packaging/**/*.sh`, `.github/**/*`).
 11. UI layer independence (`--strict-ui-layer`): the UI layer crates (see `UI_LAYER_CRATES`)
     depend only on each other, and their sources, dictionaries and tests name nothing
     from Minecraft; Minecraft content lives in `mc-widgets` and the crates above it.
 12. Product names (`--strict-product-names`): production code (comments included, tests
     left out), locale files and manifests under `crates/` name none of the products
     neo-ui was taken from (NeoCraft, NeoMC); an app's own names come from the app.
     `PRODUCT_NAME_COMPAT` lists the old wire names kept so that older files and builds
     keep working.
 13. Kit types out of neo-ui's API (`--strict-no-kit-in-api`): no public item in `crates/ui`
     names one of the kit's component state, event or component types (`KIT_API_TYPES`, such as
     `SelectState`, `SliderValue`, `PopupMenu`, `DialogId`), nor a type the file imports from the
     kit's component layers (`gpui_kit::base`, `gpui_kit::component`; a kit `Button` brought in
     as `BaseButton`, the kit's `Slider` as `KitSlider`) or names by such a path. It reads the
     signatures of `pub fn`, `pub struct`, `pub enum` and `pub trait`, the `pub` fields of a
     public struct, the variants of a public enum, the items of a public trait, and `pub type`,
     `pub const` and `pub static`; apps reach neo-ui's controls through its own types. A kit
     type that neo-ui re-exports under its own path (`pub use gpui_kit::...` in `crates/ui`,
     such as `neo_ui::input::InputState`) is part of neo-ui's API and may be named, except the
     components and handles neo-ui wraps (`KIT_NEVER_REEXPORTED`), which may not be re-exported
     either. `KIT_API_ALLOWED` lists the deprecated shims that may still name one until they
     go (none since 0.3); each must be `#[deprecated]`.
 14. English UI text (`--strict-en-style`): the `en` strings of `crates/*/locales/*.yml` use
     American spelling: no `colour`, `behaviour`, `grey`, `centre`, `favourite`, `cancelled`,
     `licence` or `-ise` forms (`EN_BRITISH_SPELLINGS`); a code name in the text, such as
     `ColourPicked` or `theme_colour`, keeps its spelling, as the API's names do; and a label (a
     short string that is not a sentence) is in sentence case: no word after the first is
     capitalised unless it is a name, a key, a product, a short form, a language, a month or a day
     (`EN_LABEL_CAPITALS`) or stands in “quotes”, or the whole string is a name (`EN_NAMES`, such
     as a theme's, or a person's in the gallery's samples).
 15. Agent Skills (`--strict-skills`): every `skills/<name>/SKILL.md` follows the Agent Skills
     format (agentskills.io): YAML frontmatter whose `name` (1-64 characters of `a-z`, `0-9` and
     single hyphens, not at either end) is the folder's name, a `description` of 1-1,024
     characters, an optional `compatibility` of at most 500 and `metadata` of string values; a
     body under 500 lines (a warning past about 5,000 tokens); and every file it links to inside
     the Skill exists, one level down at most (`references/x.md`).
 16. Convenience meta-flag `--all-strict` enabling all permanent Phase 3 strict gates.
"""

from __future__ import annotations

import argparse
import bisect
import collections
import dataclasses
import hashlib
import json
import pathlib
import re
import subprocess
import sys

REPO_ROOT = pathlib.Path(__file__).resolve().parent.parent

# What this repository holds; the checks below read their crate lists from here.
REPO_CONFIG = {
    'forbid_unsafe': ['runtime', 'media', 'gallery', 'mcp'],
    'ui_layer': {'winres': 'neo-winres', 'desktop': 'neo-desktop', 'runtime': 'neo-runtime', 'i18n': 'neo-i18n', 'look': 'neo-look', 'media': 'neo-media', 'ui': 'neo-ui', 'gallery': 'neo-gallery', 'mcp': 'neo-ui-mcp'},
    # Agent Skills (agentskills.io), one folder each.
    'skills_dir': 'skills',
    'common_dictionary': 'neo-i18n',
    'mc_dictionary': None,
    'arch': [],
}

# Documented intentional en-omission whitelist in `crates/tasks/locales/ui.yml`
# (`crates/tasks/src/words.rs` passes through English backend strings when `tasks.kind.general`
# is absent in English locale).
TASKS_EN_OMISSION_PREFIXES = (
    "tasks.of",
    "tasks.kind.",
    "tasks.name.",
    "tasks.stage.",
)

# Design-source vector files intentionally stored in `assets/icons/` (warn only unless --strict-svg).
DESIGN_SOURCE_EXTENSIONS = {".svg"}

# Binary / asset extensions tracked by orphan & duplicate checks.
ASSET_EXTENSIONS = {".png", ".ico", ".icns", ".svg", ".webp", ".jpg", ".jpeg", ".gif"}

# Binary extensions skipped when checking LF endings under `.github/**/*`.
LF_BINARY_EXTENSIONS = {
    ".png",
    ".ico",
    ".icns",
    ".webp",
    ".jpg",
    ".jpeg",
    ".gif",
    ".zip",
    ".gz",
    ".exe",
    ".dll",
    ".so",
    ".dylib",
    ".dmg",
    ".deb",
    ".appimage",
}

STRICT_FILE_SIZE_DEFAULT_MAX_LOC = 1800

# Static `text!("...")`, `ui_text!("...")`, `nsl_text!("...")`, or `neo_i18n::text!("...")` invocation matcher.
# Avoids matching macro definitions (`macro_rules! text`) or `tr_fallback` helpers.
TEXT_CALL_RE = re.compile(
    r'(?<![A-Za-z0-9_])(?:crate::|neo_i18n::|neocraft_server_ui::)?(?:ui_|nsl_)?text!\(\s*"([^"\\]+)"'
)

# Direct `neocraft_server_ui::t_nsl*("nsl....")` lookup matcher (checked against `crates/server-ui/locales/ui.yml` + `common.yml`).
NSL_TEXT_FN_CALL_RE = re.compile(
    r'(?<![A-Za-z0-9_])neocraft_server_ui::t_nsl(?:_owned|_with|_with_owned|_for_locale|_owned_for_locale|_with_for_locale)?\(\s*"([^"\\]+)"'
)

# Direct `neo_i18n::text*("common....")` lookup matcher (checked against `common.yml`).
COMMON_TEXT_CALL_RE = re.compile(
    r'(?<![A-Za-z0-9_])neo_i18n::text(?:_owned|_with|_with_owned|_for_locale|_owned_for_locale)?\(\s*"([^"\\]+)"'
)

# Direct `neo_mc_widgets::text*("mc....")` lookup matcher (checked against `crates/mc-widgets/locales/ui.yml`).
MC_TEXT_CALL_RE = re.compile(
    r'(?<![A-Za-z0-9_])neo_mc_widgets::(?:shared_)?text(?:_with|_for_locale)?\(\s*"([^"\\]+)"'
)

# The UI layer: app-agnostic crates that must never depend on, or mention, Minecraft.
# The UI layer crates of this repository (crate folder -> package), if it holds any.
UI_LAYER_PACKAGES = REPO_CONFIG["ui_layer"]
UI_LAYER_CRATES = tuple(UI_LAYER_PACKAGES)
# Words that only make sense in a Minecraft app (checked in UI layer sources, dictionaries and tests).
UI_LAYER_FORBIDDEN_RE = re.compile(
    r"minecraft|mojang|modrinth|curseforge|forgecdn|neoforge|optifine|liteloader|\bjvm\b|\bjdk\b|\bjava\b|我的世界|麦块"
    r"|\bfabric\b|\bforge\b|\bquilt\b|modpack|mrpack|spigot|bukkit|整合包|模组|光影包|材质包",
    re.IGNORECASE,
)

# The products neo-ui was taken from (`--strict-product-names`): production code, locale files
# and manifests under `crates/` must not name them.
PRODUCT_NAME_RE = re.compile(r"neocraft|neomc", re.IGNORECASE)
# Old wire names kept on purpose, by file, so that files and builds made before keep working.
PRODUCT_NAME_COMPAT = {
    # The `format` id every `.neotheme.json` carries; older versions read only this one.
    "crates/look/src/presets.rs": ("neocraft-theme",),
    # The release channel variable's earlier name, still read as a deprecated fallback.
    "crates/winres/src/lib.rs": ("NEOCRAFT_RELEASE_CHANNEL",),
    "crates/winres/src/format.rs": ("NEOCRAFT_RELEASE_CHANNEL",),
}

# The kit's component state and event types (`gpui_kit::base::*`, `gpui_kit::component::*`), and
# the kit components neo-ui wraps whose names are the kit's alone, which `--strict-no-kit-in-api`
# keeps out of the signatures of neo-ui's public items. Names neo-ui gives types of its own
# (`CheckboxState`, `Select`, `Slider`, `Popover`) are left out.
KIT_API_TYPES = (
    "SelectState", "SelectEvent", "SearchableVec", "SearchableListState", "IndexPath",
    "SliderState", "SliderEvent", "SliderValue",
    "InputState", "InputEvent", "TextareaState", "NumberInputEvent",
    "TableState", "TableEvent", "ListState", "ListEvent", "SelectionModel",
    "ColorPickerState", "ColorPickerEvent", "ComboboxState", "ComboboxEvent",
    "DatePickerState", "DatePickerEvent", "CalendarState", "CalendarEvent",
    "TimeFieldState", "TimeFieldEvent", "TreeState", "TreeEvent", "TabGroupEvent",
    "OtpState", "OtpEvent", "ResizableState", "ResizablePanelEvent", "DockState", "DockEvent",
    "PopoverState", "NavStackState", "NavStackEvent", "CarouselState", "CarouselEvent",
    "PopupMenu", "PopupMenuItem", "ContextMenu", "DialogId", "Notification",
    "TextView", "TextViewState", "TextViewStyle", "TextViewMotion", "CodeBlock",
    "MarkdownExtensions", "Avatar", "LiveRegion", "MessageScroller", "MessageScrollerState",
)
KIT_API_TYPES_RE = re.compile(r"(?<![A-Za-z0-9_])(" + "|".join(KIT_API_TYPES) + r")(?![A-Za-z0-9_])")
# A public item (`pub fn`, `pub struct`, `pub enum`, `pub trait`, not `pub(crate)`) and its name.
PUB_API_ITEM_RE = re.compile(
    r"(?<![A-Za-z0-9_])pub\s+(?:(?:const|async|unsafe)\s+)*(fn|struct|enum|trait)\s+([A-Za-z_][A-Za-z0-9_]*)"
)
# `pub type`, `pub const` and `pub static` items (not `pub const fn`) and their names.
PUB_API_VALUE_RE = re.compile(
    r"(?<![A-Za-z0-9_])pub\s+(type|const|static)\s+(?:mut\s+)?(?!(?:fn|unsafe|async|extern)\b)"
    r"([A-Za-z_][A-Za-z0-9_]*)"
)
# Kit types neo-ui re-exports under paths of its own (`pub use gpui_kit::...` in `crates/ui`), with
# what they are re-exported as: the kit's foundation that neo-ui's API is built on, which a
# signature may name.
PUB_USE_KIT_RE = re.compile(r"(?<![A-Za-z0-9_])pub\s+use\s+gpui_kit::([^;]*);")
# Every `use gpui_kit::...;`, public or not: what a file calls the kit's types by.
USE_KIT_RE = re.compile(r"(?<![A-Za-z0-9_])use\s+gpui_kit::([^;]*);")
# The kit's component layers: a type from one of them is the kit's, not GPUI's (tier A).
KIT_LAYERS = ("base", "component")
# A kit type named by its path through a component layer (`gpui_kit::component::select::Select`).
KIT_LAYER_PATH_RE = re.compile(
    r"(?<![A-Za-z0-9_])gpui_kit\s*::\s*(?:base|component)\s*::(?:\s*[a-z_][a-z0-9_]*\s*::)*"
    r"\s*([A-Z][A-Za-z0-9_]*)"
)
# The kit's components and handles neo-ui wraps: not in its API even re-exported (tier C).
KIT_NEVER_REEXPORTED = (
    "PopupMenu", "PopupMenuItem", "ContextMenu", "DialogId", "PopoverState", "Notification",
)
RUST_IDENT_RE = re.compile(r"(?<![A-Za-z0-9_])[A-Za-z_][A-Za-z0-9_]*")
# Deprecated shims that still name a kit type, by file and item (a struct or trait for what its
# fields or items name), until they go with the kit types they name. Each one must be
# `#[deprecated]`; add none that is not. The last ones (the kit's select and slider over the
# app's own states) went in 0.3.
KIT_API_ALLOWED: dict[str, tuple[str, ...]] = {}

# British spellings the English UI text does not use (`--strict-en-style`): neo-ui's English text is
# American ("Accent color"), though its API keeps the names it was built with (`ColourPicker`,
# `colour`), which a text may quote (`en_british_spellings` skips a code name).
EN_BRITISH_SPELLINGS = re.compile(
    r"\b(?:colour\w*|behaviour\w*|grey(?:s|ed|ish)?|centre(?:s|d)?|centring|favourite\w*"
    r"|cancell(?:ed|ing)|labell(?:ed|ing)|modell(?:ed|ing)|travell(?:ed|ing)|licence[sd]?"
    r"|catalogue[sd]?|honour\w*|neighbour\w*|analys(?:e|es|ed|ing)|metre[sd]?|programme[sd]?"
    r"|whilst|(?:minimis|maximis|customis|organis|initialis|recognis|optimis|normalis|synchronis"
    r"|prioritis|summaris|visualis|realis|apologis|authoris|categoris|finalis|localis|personalis"
    r"|serialis|capitalis|emphasis|standardis|utilis)(?:e|es|ed|ing|ation|ations))\b",
    re.IGNORECASE,
)
# Words a label may capitalise after its first: names of keys, systems and products, short forms
# written in capitals, languages, months and days.
EN_LABEL_CAPITALS = {
    "Alt", "Ctrl", "Shift", "Cmd", "Esc", "Escape", "Enter", "Tab", "Space", "Home", "End", "Page",
    "Up", "Down", "Left", "Right", "Delete", "F2", "F10", "S", "R", "C",
    "Windows", "Explorer", "Finder", "Mac", "macOS", "Linux", "Excel", "PowerPoint", "Word", "Office",
    "Mica", "Acrylic", "DirectX", "Metal", "Vulkan", "Wayland", "X11", "UTF-8", "SHA-256", "Black",
    "AI", "PDF", "KB", "MB", "GB", "AM", "PM", "English", "Chinese",
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
    "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday",
}
# Strings that are names, and so keep their capitals: built-in themes, the gallery's own name, the
# Windows material, the bundled font.
EN_NAMES = re.compile(
    r"^(?:common\.appearance\.themes\.builtin\..*|app\.name|common\.appearance\.backdrop\.mica_alt"
    r"|common\.appearance\.font\.default|sample_text\..*\.person_[a-z0-9_]+)$"
)

# Forbidden i18n bypass helpers in production Rust code (`--strict-no-i18n-bypass`).
FORBIDDEN_I18N_BYPASSES = (
    ("tr_fallback(", re.compile(r"(?<![A-Za-z0-9_])tr_fallback\s*\(")),
    ("tr_disc(", re.compile(r"(?<![A-Za-z0-9_])tr_disc\s*\(")),
    ("localized(", re.compile(r"(?<![A-Za-z0-9_])localized\s*\(")),
)

MACRO_TEXT_DEF_RE = re.compile(r"(?<![A-Za-z0-9_])macro_rules!\s+(?:ui_|nsl_)?text\b")
BARE_IS_ZH_RE = re.compile(r"\b(?:is_zh(?:_locale)?|spoken\s*\(\))")
UI_STRING_LITERAL_RE = re.compile(r'"([^"\\]{2,})"')
LOCALE_TAG_LITERALS = {"zh", "zh-CN", "zh-cn", "en", "en-US", "en-us"}

# Forbidden panic / unwrap / unfinished markers in non-test production Rust code (`--strict-no-panic`).
PANIC_PATTERNS = (
    (".unwrap(", re.compile(r"\.unwrap\s*\(")),
    ("panic!(", re.compile(r"(?<![A-Za-z0-9_])panic!\s*[\(\[\{]")),
    ("todo!(", re.compile(r"(?<![A-Za-z0-9_])todo!\s*[\(\[\{]")),
    ("unimplemented!(", re.compile(r"(?<![A-Za-z0-9_])unimplemented!\s*[\(\[\{]")),
)

TOO_MANY_ARGS_RE = re.compile(
    r"#!?\s*\[\s*(?:allow|expect)\s*\([^)]*clippy::too_many_arguments[^)]*\)\s*\]"
)
FORBID_UNSAFE_RE = re.compile(r"#!\s*\[\s*forbid\s*\(\s*unsafe_code\s*\)\s*\]")

# Crates required to enforce `#![forbid(unsafe_code)]` (`--strict-forbid-unsafe`).

FORBID_UNSAFE_REQUIRED_CRATES = tuple(REPO_CONFIG["forbid_unsafe"])

CFG_ATTR_START_RE = re.compile(r"#\s*\[\s*cfg\s*\(")
INNER_CFG_ATTR_RE = re.compile(r"#!\s*\[\s*cfg\s*\(([^]]*)\)\s*\]")
SEMICOLON_ITEM_RE = re.compile(
    r"^(?:pub(?:\s*\([^)]*\))?\s+)?"
    r"(?:(?:use|static|type)\b|const\b(?!\s+(?:unsafe\s+)?(?:extern\s+)?fn\b))"
)


@dataclasses.dataclass(frozen=True)
class ParsedRustFile:
    path: pathlib.Path
    rel: str
    crate_name: str
    is_test_only: bool
    raw_text: str
    prod_no_comments: str
    prod_code_only: str
    prod_loc: int
    total_loc: int
    # The source with test items blanked out, comments and strings kept.
    prod_text: str


def is_test_only_rs(rs_file: pathlib.Path) -> bool:
    rel_parts = rs_file.relative_to(REPO_ROOT / "crates").parts
    return rs_file.name == "tests.rs" or "tests" in rel_parts


def is_test_only_cfg(inner: str) -> bool:
    """Return True if a `cfg(...)` predicate is only active under `test`."""
    compact = re.sub(r"\s+", "", inner)
    if compact == "test":
        return True
    if compact.startswith("all(") and compact.endswith(")"):
        body = compact[4:-1]
        depth = 0
        parts: list[str] = []
        current: list[str] = []
        for ch in body:
            if ch == "(":
                depth += 1
                current.append(ch)
            elif ch == ")":
                depth -= 1
                current.append(ch)
            elif ch == "," and depth == 0:
                parts.append("".join(current))
                current = []
            else:
                current.append(ch)
        if current:
            parts.append("".join(current))
        return "test" in parts
    return False


def blank_rust_comments_and_strings(src: str) -> tuple[str, str]:
    """Return `(no_comments, code_only)` with identical length & newlines as `src`.

    - `no_comments`: blanks line (`//`) and nested block (`/* ... */`) comments while
      preserving string/char literals intact (needed for static `text!("...")` scanning).
    - `code_only`: blanks comments AND string/byte/c-string/raw-string/char literals so
      code-token regexes never false-positive on comments or string contents.
    """
    n = len(src)
    code_chars = list(src)
    no_comment_chars = list(src)

    def try_raw_string(pos: int) -> int | None:
        j = pos
        if src[j] in ("b", "c") and j + 1 < n and src[j + 1] == "r":
            j += 2
        elif src[j] == "r":
            j += 1
        else:
            return None
        if pos > 0 and (src[pos - 1].isalnum() or src[pos - 1] == "_"):
            return None
        hashes = 0
        while j < n and src[j] == "#":
            hashes += 1
            j += 1
        if j >= n or src[j] != '"':
            return None
        j += 1
        closer = '"' + ("#" * hashes)
        end = src.find(closer, j)
        return n if end == -1 else end + len(closer)

    def skip_normal_string(quote_pos: int) -> int:
        j = quote_pos + 1
        while j < n:
            ch = src[j]
            if ch == "\\":
                j += 2
            elif ch == '"':
                return j + 1
            else:
                j += 1
        return n

    def try_char_literal(pos: int) -> int | None:
        j = pos
        if src[j] == "b" and j + 1 < n and src[j + 1] == "'":
            if pos > 0 and (src[pos - 1].isalnum() or src[pos - 1] == "_"):
                return None
            j += 1
        if src[j] != "'":
            return None
        k = j + 1
        if k >= n:
            return None
        if src[k] == "\\":
            k += 2
            while k < n and src[k] != "'" and src[k] != "\n" and (k - j) < 16:
                k += 1
            if k < n and src[k] == "'":
                return k + 1
            return None
        if k + 1 < n and src[k] != "\n" and src[k] != "'" and src[k + 1] == "'":
            return k + 2
        return None

    i = 0
    while i < n:
        ch = src[i]
        if ch == "/" and i + 1 < n and src[i + 1] == "/":
            end = src.find("\n", i + 2)
            j = n if end == -1 else end
            for k in range(i, j):
                code_chars[k] = " "
                no_comment_chars[k] = " "
            i = j
            continue
        if ch == "/" and i + 1 < n and src[i + 1] == "*":
            depth = 1
            j = i + 2
            while j < n and depth > 0:
                if src[j : j + 2] == "/*":
                    depth += 1
                    j += 2
                elif src[j : j + 2] == "*/":
                    depth -= 1
                    j += 2
                else:
                    j += 1
            for k in range(i, j):
                if code_chars[k] != "\n":
                    code_chars[k] = " "
                    no_comment_chars[k] = " "
            i = j
            continue
        raw_end = try_raw_string(i)
        if raw_end is not None:
            for k in range(i, raw_end):
                if code_chars[k] != "\n":
                    code_chars[k] = " "
            i = raw_end
            continue
        if (
            ch in ("b", "c")
            and i + 1 < n
            and src[i + 1] == '"'
            and (i == 0 or not (src[i - 1].isalnum() or src[i - 1] == "_"))
        ):
            j = skip_normal_string(i + 1)
            for k in range(i, j):
                if code_chars[k] != "\n":
                    code_chars[k] = " "
            i = j
            continue
        if ch == '"':
            j = skip_normal_string(i)
            for k in range(i, j):
                if code_chars[k] != "\n":
                    code_chars[k] = " "
            i = j
            continue
        char_end = try_char_literal(i)
        if char_end is not None:
            for k in range(i, char_end):
                if code_chars[k] != "\n":
                    code_chars[k] = " "
            i = char_end
            continue
        i += 1

    return "".join(no_comment_chars), "".join(code_chars)


def _walk_back_preceding_outer_attrs(code_only: str, attr_start: int) -> int:
    """Include any outer `#[...]` attributes immediately preceding `#[cfg(test)]`."""
    cur = attr_start
    while True:
        j = cur - 1
        while j >= 0 and code_only[j].isspace():
            j -= 1
        if j < 1 or code_only[j] != "]":
            return cur
        depth = 0
        k = j
        while k >= 0:
            if code_only[k] == "]":
                depth += 1
            elif code_only[k] == "[":
                depth -= 1
                if depth == 0:
                    break
            k -= 1
        if k < 1 or code_only[k] != "[":
            return cur
        h = k - 1
        while h >= 0 and code_only[h].isspace():
            h -= 1
        if h >= 0 and code_only[h] == "#" and (h == 0 or code_only[h - 1] != "!"):
            cur = h
            continue
        return cur


def extract_production_rust(src: str) -> tuple[str, str, int, str]:
    """Strip all `#[cfg(test)]` / `#[cfg(all(test, ...))]` items from `src`.

    Returns `(prod_no_comments, prod_code_only, prod_loc, prod_text)` where stripped regions
    keep exact newlines so line numbers remain 1:1 with the original source file;
    `prod_text` keeps comments and strings.
    """
    n = len(src)
    total_lines = len(src.splitlines())
    no_comments, code_only = blank_rust_comments_and_strings(src)

    # File-level `#![cfg(test)]` marks the entire file as test-only.
    for m in INNER_CFG_ATTR_RE.finditer(code_only):
        if is_test_only_cfg(m.group(1)):
            blank_all = "\n" * src.count("\n")
            return blank_all, blank_all, 0, blank_all

    test_spans: list[tuple[int, int]] = []
    pos = 0
    while pos < n:
        m = CFG_ATTR_START_RE.search(code_only, pos)
        if not m:
            break
        p = m.end()
        depth = 1
        while p < n and depth > 0:
            if code_only[p] == "(":
                depth += 1
            elif code_only[p] == ")":
                depth -= 1
            p += 1
        cfg_inner = code_only[m.end() : p - 1]
        q = code_only.find("]", p)
        if q == -1:
            break
        q += 1
        if not is_test_only_cfg(cfg_inner):
            pos = q
            continue

        item_start = _walk_back_preceding_outer_attrs(code_only, m.start())
        cur = q
        # Skip whitespace and any additional outer attributes `#[...]` on the same item.
        while True:
            while cur < n and code_only[cur].isspace():
                cur += 1
            if cur + 1 < n and code_only[cur] == "#" and code_only[cur + 1] == "[":
                bdepth = 0
                cur += 1
                while cur < n:
                    if code_only[cur] == "[":
                        bdepth += 1
                    elif code_only[cur] == "]":
                        bdepth -= 1
                        if bdepth == 0:
                            cur += 1
                            break
                    cur += 1
            else:
                break

        # Detect whether this item is always semicolon-terminated (e.g. `use a::{b, c};` or `static X = ...;`).
        item_head = code_only[cur : min(n, cur + 80)]
        semicolon_only = bool(SEMICOLON_ITEM_RE.match(item_head))

        brace_depth = 0
        paren_depth = 0
        bracket_depth = 0
        saw_top_brace = False
        while cur < n:
            ch = code_only[cur]
            if ch == "(":
                paren_depth += 1
            elif ch == ")":
                paren_depth = max(0, paren_depth - 1)
            elif ch == "[":
                bracket_depth += 1
            elif ch == "]":
                bracket_depth = max(0, bracket_depth - 1)
            elif ch == "{":
                if brace_depth == 0 and paren_depth == 0 and bracket_depth == 0:
                    saw_top_brace = True
                brace_depth += 1
            elif ch == "}":
                brace_depth = max(0, brace_depth - 1)
                if (
                    not semicolon_only
                    and saw_top_brace
                    and brace_depth == 0
                    and paren_depth == 0
                    and bracket_depth == 0
                ):
                    cur += 1
                    break
            elif ch == ";" and brace_depth == 0 and paren_depth == 0 and bracket_depth == 0:
                cur += 1
                break
            cur += 1

        test_spans.append((item_start, cur))
        pos = cur

    if not test_spans:
        return no_comments, code_only, total_lines, src

    nc_list = list(no_comments)
    co_list = list(code_only)
    text_list = list(src)
    line_starts = [0]
    for idx, ch in enumerate(src):
        if ch == "\n":
            line_starts.append(idx + 1)

    test_line_indices: set[int] = set()
    for start, end in test_spans:
        for k in range(start, end):
            if nc_list[k] != "\n":
                nc_list[k] = " "
            if co_list[k] != "\n":
                co_list[k] = " "
            if text_list[k] != "\n":
                text_list[k] = " "
        start_ln = bisect.bisect_right(line_starts, start) - 1
        end_ln = bisect.bisect_right(line_starts, max(start, end - 1)) - 1
        for ln in range(start_ln, end_ln + 1):
            test_line_indices.add(ln)

    prod_lines = max(0, total_lines - len(test_line_indices))
    return "".join(nc_list), "".join(co_list), prod_lines, "".join(text_list)


def load_parsed_rust_files() -> list[ParsedRustFile]:
    parsed: list[ParsedRustFile] = []
    crates_root = REPO_ROOT / "crates"
    for rs_file in sorted(crates_root.rglob("*.rs")):
        rel = rs_file.relative_to(REPO_ROOT).as_posix()
        crate_name = rs_file.relative_to(crates_root).parts[0]
        raw_text = rs_file.read_text(encoding="utf-8", errors="ignore")
        total_loc = len(raw_text.splitlines())
        test_only = is_test_only_rs(rs_file)
        if test_only:
            blank = "\n" * raw_text.count("\n")
            parsed.append(
                ParsedRustFile(
                    path=rs_file,
                    rel=rel,
                    crate_name=crate_name,
                    is_test_only=True,
                    raw_text=raw_text,
                    prod_no_comments=blank,
                    prod_code_only=blank,
                    prod_loc=0,
                    total_loc=total_loc,
                    prod_text=blank,
                )
            )
        else:
            prod_nc, prod_co, prod_loc, prod_text = extract_production_rust(raw_text)
            parsed.append(
                ParsedRustFile(
                    path=rs_file,
                    rel=rel,
                    crate_name=crate_name,
                    is_test_only=False,
                    raw_text=raw_text,
                    prod_no_comments=prod_nc,
                    prod_code_only=prod_co,
                    prod_loc=prod_loc,
                    total_loc=total_loc,
                    prod_text=prod_text,
                )
            )
    return parsed


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Run NeoCraft repository engineering guardrails")
    parser.add_argument(
        "--warn-loc",
        type=int,
        default=1200,
        help="Emit file-size warnings for production `.rs` files exceeding this prod LOC (default: 1200)",
    )
    parser.add_argument(
        "--max-loc",
        type=int,
        default=0,
        help="Optional hard fail threshold for production `.rs` file prod LOC (0 = report only unless --strict-file-size)",
    )
    parser.add_argument(
        "--strict-file-size",
        action="store_true",
        help=f"Warn if production `.rs` file > --warn-loc (1200), FAIL if > --max-loc (default {STRICT_FILE_SIZE_DEFAULT_MAX_LOC}) prod LOC",
    )
    parser.add_argument(
        "--strict-no-panic",
        action="store_true",
        help="Fail if any non-test production Rust code contains `.unwrap(`, `panic!(`, `todo!(`, or `unimplemented!(`",
    )
    parser.add_argument(
        "--strict-too-many-args",
        action="store_true",
        help="Fail if production `#[allow(clippy::too_many_arguments)]` count exceeds --max-too-many-args",
    )
    parser.add_argument(
        "--max-too-many-args",
        type=int,
        default=0,
        help="Maximum allowed production `#[allow(clippy::too_many_arguments)]` sites under --strict-too-many-args (default: 0)",
    )
    parser.add_argument(
        "--strict-no-nsl-backend",
        action="store_true",
        help="Fail if `neocraft-server-app`/`ui`/`history` depends on `neocraft-backend` or `server-app` depends on `neocraft-library`",
    )
    parser.add_argument(
        "--strict-no-nsl-sqlite",
        action="store_true",
        help="Fail if `neocraft-server-app` or `neocraft-server-core` depends on `rusqlite`",
    )
    parser.add_argument(
        "--strict-no-ui-core",
        action="store_true",
        help="Fail if `neo-ui` depends on `neo-mc-core`",
    )
    parser.add_argument(
        "--strict-no-dup-assets",
        action="store_true",
        help="Fail on SHA-256 identical duplicate asset files (Wave 1/2+ gate)",
    )
    parser.add_argument(
        "--strict-no-i18n-bypass",
        action="store_true",
        help="Fail on production `tr_fallback(`, `tr_disc(`, `localized(`, missing `text!()` keys, or hand-written `macro_rules! text!`",
    )
    parser.add_argument(
        "--strict-forbid-unsafe",
        action="store_true",
        help="Fail if any required NCL feature crate, NSL UI/editor crate, or safe shared crate lacks `#![forbid(unsafe_code)]`",
    )
    parser.add_argument(
        "--strict-lf",
        action="store_true",
        help="Fail if any file in `crates/**/*.rs`, `scripts/**/*.py`, `packaging/**/*.sh`, or `.github/**/*` contains CRLF",
    )
    parser.add_argument(
        "--strict-ui-layer",
        action="store_true",
        help="Fail if a UI layer crate depends on a crate outside the UI layer or mentions Minecraft",
    )
    parser.add_argument(
        "--strict-product-names",
        action="store_true",
        help="Fail if production code, a locale file or a manifest under `crates/` names NeoCraft or NeoMC",
    )
    parser.add_argument(
        "--strict-no-kit-in-api",
        action="store_true",
        help=(
            "Fail if a public item's signature, pub field, enum variant or trait item in `crates/ui` names "
            "a kit component, state or event type neo-ui does not re-export"
        ),
    )
    parser.add_argument(
        "--strict-en-style",
        action="store_true",
        help="Fail if an English UI string uses British spelling or a label is in Title Case",
    )
    parser.add_argument(
        "--strict-skills",
        action="store_true",
        help="Fail if a `skills/<name>/SKILL.md` breaks the Agent Skills format or links to a missing file",
    )
    parser.add_argument(
        "--strict-svg",
        action="store_true",
        help="Treat unreferenced `.svg` files under `assets/` as errors rather than warnings",
    )
    parser.add_argument(
        "--all-strict",
        action="store_true",
        help=(
            "Enable all permanent Phase 3 strict gates (--strict-no-nsl-backend --strict-no-nsl-sqlite "
            "--strict-no-ui-core --strict-no-dup-assets --strict-no-i18n-bypass --strict-file-size "
            "--strict-no-panic --strict-too-many-args --strict-forbid-unsafe --strict-lf --strict-ui-layer "
            "--strict-product-names --strict-no-kit-in-api --strict-en-style --strict-skills)"
        ),
    )
    parser.add_argument(
        "--offline",
        action="store_true",
        help="Force offline-only cargo subprocesses (disable network retry on cold Cargo cache)",
    )
    args = parser.parse_args()
    if args.all_strict:
        args.strict_no_nsl_backend = True
        args.strict_no_nsl_sqlite = True
        args.strict_no_ui_core = True
        args.strict_no_dup_assets = True
        args.strict_no_i18n_bypass = True
        args.strict_file_size = True
        args.strict_no_panic = True
        args.strict_too_many_args = True
        args.strict_forbid_unsafe = True
        args.strict_lf = True
        args.strict_ui_layer = True
        args.strict_product_names = True
        args.strict_no_kit_in_api = True
        args.strict_en_style = True
        args.strict_skills = True
    return args


def check_workspace_versions(errors: list[str], warnings: list[str], *, offline_only: bool) -> None:
    cmd_variants = [["cargo", "metadata", "--offline", "--no-deps", "--format-version", "1"]]
    if not offline_only:
        cmd_variants.append(["cargo", "metadata", "--no-deps", "--format-version", "1"])

    last_exc: Exception | None = None
    for cmd in cmd_variants:
        try:
            raw = subprocess.check_output(
                cmd,
                cwd=REPO_ROOT,
                text=True,
                encoding="utf-8",
                stderr=subprocess.PIPE,
            )
            meta = json.loads(raw)
            packages = meta.get("packages", [])
            # Crates released on their own (`publish` not set to false) keep their own
            # version; every other crate ships with the apps and must share
            # `[workspace.package].version`.
            standalone = sorted(p["name"] for p in packages if p.get("publish") != [])
            pkg_versions = {p["name"]: p["version"] for p in packages if p.get("publish") == []}
            unique = sorted(set(pkg_versions.values()))
            if not pkg_versions:
                errors.append("version: `cargo metadata` returned 0 workspace packages")
            elif len(unique) != 1:
                mismatch = ", ".join(f"{k}={v}" for k, v in sorted(pkg_versions.items()))
                errors.append(f"version: mismatched workspace crate versions: {mismatch}")
            else:
                note = f" (+ {len(standalone)} standalone: {', '.join(standalone)})" if standalone else ""
                print(f"[ok] workspace version parity: {len(pkg_versions)} crates @ {unique[0]}{note}")
            check_toolchain_parity(packages, errors)
            return
        except (OSError, subprocess.CalledProcessError, json.JSONDecodeError) as exc:
            last_exc = exc

    warnings.append(f"version: skipped cargo metadata check ({last_exc})")


def check_toolchain_parity(packages: list[dict], errors: list[str]) -> None:
    """Every crate's `rust-version`, and the toolchain CI installs, match `rust-toolchain.toml`."""
    before = len(errors)
    toolchain_file = REPO_ROOT / "rust-toolchain.toml"
    text = toolchain_file.read_text(encoding="utf-8") if toolchain_file.is_file() else ""
    m = re.search(r'^\s*channel\s*=\s*"([0-9][^"]*)"', text, re.MULTILINE)
    if not m:
        errors.append("rust-version: rust-toolchain.toml pins no numbered `channel`")
        return
    channel = m.group(1)
    # `rust-version` may leave out the patch number ("1.100" for channel "1.100.0").
    accepted = {channel, ".".join(channel.split(".")[:2])}
    wrong = sorted(f"{p['name']}={p.get('rust_version')}" for p in packages if p.get("rust_version") not in accepted)
    if wrong:
        errors.append(f"rust-version: crates not stating rust-version {channel} (rust-toolchain.toml): {', '.join(wrong)}")
    ci = REPO_ROOT / ".github" / "workflows" / "ci.yml"
    if ci.is_file():
        ci_m = re.search(r"^\s*RUST_TOOLCHAIN:\s*['\"]?([^'\"\s]+)", ci.read_text(encoding="utf-8"), re.MULTILINE)
        if not ci_m or ci_m.group(1) != channel:
            found = ci_m.group(1) if ci_m else "nothing"
            errors.append(f"rust-version: ci.yml RUST_TOOLCHAIN is {found}, rust-toolchain.toml pins {channel}")
    if len(errors) == before:
        print(f"[ok] toolchain parity: {len(packages)} crates and CI on Rust {channel}")


def unquote_yaml_scalar(raw: str) -> str:
    val = raw.strip()
    if len(val) >= 2 and val[0] == val[-1] and val[0] in ("'", '"'):
        return val[1:-1]
    return val


def parse_locale_yaml(path: pathlib.Path) -> tuple[dict[str, dict[str, str]], list[str], list[str]]:
    """Parse rust-i18n v2 YAML locale file into `{dotted_key: {locale: value}}`."""
    entries: dict[str, dict[str, str]] = {}
    duplicates: list[str] = []
    empties: list[str] = []

    stack: list[tuple[int, str]] = []
    block_indent: int | None = None
    block_target: tuple[str, str] | None = None
    block_lines: list[str] = []

    def flush_block() -> None:
        nonlocal block_indent, block_target, block_lines
        if block_target is not None:
            key_path, loc = block_target
            val = "\n".join(block_lines).strip()
            entries.setdefault(key_path, {})[loc] = val
            if not val:
                empties.append(f"{path.relative_to(REPO_ROOT)}: empty value for {key_path}.{loc}")
        block_indent = None
        block_target = None
        block_lines = []

    lines = path.read_text(encoding="utf-8").splitlines()
    for lineno, raw_line in enumerate(lines, 1):
        stripped = raw_line.strip()
        indent = len(raw_line) - len(raw_line.lstrip(" "))

        if block_indent is not None:
            if not stripped:
                block_lines.append("")
                continue
            if indent > block_indent:
                block_lines.append(raw_line[block_indent + 2 :] if len(raw_line) > block_indent + 2 else stripped)
                continue
            flush_block()

        if not stripped or stripped.startswith("#"):
            continue

        m = re.match(r'^("([^"]+)"|\'([^\']+)\'|([^:#]+?))\s*:(.*)$', stripped)
        if not m:
            continue
        key = m.group(2) or m.group(3) or m.group(4)
        key = key.strip()
        rest = m.group(5).strip()

        if key == "_version" and indent == 0:
            continue

        while stack and stack[-1][0] >= indent:
            stack.pop()

        if not rest or rest.startswith("#"):
            stack.append((indent, key))
            continue

        if rest in ("|", "|-", "|+", ">", ">-", ">+"):
            if stack:
                parent_path = ".".join(part for _, part in stack)
                if key in entries.get(parent_path, {}):
                    duplicates.append(
                        f"{path.relative_to(REPO_ROOT)}:{lineno}: duplicate key {parent_path}.{key}"
                    )
                block_indent = indent
                block_target = (parent_path, key)
                block_lines = []
            continue

        if rest[0] not in ('"', "'") and " #" in rest:
            rest = rest.split(" #", 1)[0].strip()
        scalar = unquote_yaml_scalar(rest)
        if stack:
            parent_path = ".".join(part for _, part in stack)
            if key in entries.get(parent_path, {}):
                duplicates.append(
                    f"{path.relative_to(REPO_ROOT)}:{lineno}: duplicate key {parent_path}.{key}"
                )
            entries.setdefault(parent_path, {})[key] = scalar
            if scalar == "":
                empties.append(f"{path.relative_to(REPO_ROOT)}:{lineno}: empty value for {parent_path}.{key}")

    flush_block()
    return entries, duplicates, empties


_METADATA_CACHE: dict | None = None


def dependency_dir(package: str) -> pathlib.Path | None:
    """Folder of `package`: a crate of this workspace, a sibling checkout or a git dependency."""
    global _METADATA_CACHE
    if _METADATA_CACHE is None:
        try:
            raw = subprocess.check_output(
                ["cargo", "metadata", "--format-version", "1"],
                cwd=REPO_ROOT,
                text=True,
                encoding="utf-8",
                stderr=subprocess.PIPE,
            )
            _METADATA_CACHE = json.loads(raw)
        except (OSError, subprocess.CalledProcessError, json.JSONDecodeError):
            _METADATA_CACHE = {"packages": []}
    for pkg in _METADATA_CACHE.get("packages", []):
        if pkg.get("name") == package:
            return pathlib.Path(pkg["manifest_path"]).parent
    return None


def shared_dictionary(package: str | None) -> dict[str, dict[str, str]]:
    """Every key of the `locales/*.yml` of the crate that serves a shared key prefix."""
    entries: dict[str, dict[str, str]] = {}
    if not package:
        return entries
    folder = dependency_dir(package)
    if folder is None:
        return entries
    for yml in sorted((folder / "locales").glob("*.yml")):
        found, _, _ = parse_locale_yaml(yml)
        entries.update(found)
    return entries


def en_label_capitals(text: str) -> list[str]:
    """The words after the first that a label capitalises and should not, if `text` is a label:
    a short string with no sentence in it."""
    if re.search(r"[.!:;\"“”]\s|[.!:;]$|\n", text) or len(text.split()) > 8:
        return []
    # A placeholder, an aside in brackets and a quoted name or title keep their own case.
    words = re.findall(
        r"[A-Za-z][A-Za-z0-9'’\-]*", re.sub(r"%\{[^}]*\}|\([^)]*\)|“[^”]*”", " ", text)
    )
    words = [re.sub(r"['’]s$", "", w) for w in words[1:]]
    return [w for w in words if w[0].isupper() and w not in EN_LABEL_CAPITALS]


def en_british_spellings(text: str) -> list[str]:
    """The British spellings in `text`, leaving out code names (`ColourPicked`, `theme_colour`) and
    anything in backticks, which keep the API's spelling."""
    prose = re.sub(r"`[^`]*`", " ", text)
    words = []
    for m in EN_BRITISH_SPELLINGS.finditer(prose):
        whole = re.match(r"[\w]+", prose[m.start():]).group(0)
        if "_" in whole or re.search(r"[a-z][A-Z]", whole):
            continue
        words.append(m.group(0))
    return words


def check_en_style(errors: list[str], warnings: list[str], *, strict: bool) -> None:
    """English UI text: American spelling, and labels in sentence case."""
    found: list[str] = []
    scanned = 0
    for yml in sorted((REPO_ROOT / "crates").glob("*/locales/*.yml")):
        entries, _, _ = parse_locale_yaml(yml)
        rel = yml.relative_to(REPO_ROOT)
        for key_path, locs in sorted(entries.items()):
            en = locs.get("en")
            if en is None:
                continue
            scanned += 1
            for word in en_british_spellings(en):
                found.append(f"en-style: {rel}: {key_path}: \"{word}\" is British; write it as American English")
            if not EN_NAMES.match(key_path):
                capitals = en_label_capitals(en)
                if capitals:
                    found.append(
                        f"en-style: {rel}: {key_path}: \"{en}\" is in Title Case ({', '.join(capitals)}); "
                        f"write a label in sentence case"
                    )
    if found:
        (errors if strict else warnings).extend(found)
    else:
        print(f"[ok] en-style check: {scanned} English strings, American spelling, labels in sentence case")


def check_i18n(
    parsed_files: list[ParsedRustFile],
    errors: list[str],
    warnings: list[str],
    *,
    strict_no_bypass: bool,
) -> None:
    common_entries: dict[str, dict[str, str]] = {}
    mc_entries: dict[str, dict[str, str]] = {}
    crate_keys: dict[str, set[str]] = {}
    total_files = 0
    total_keys = 0

    for yml in sorted((REPO_ROOT / "crates").glob("*/locales/*.yml")):
        total_files += 1
        crate_dir = yml.parent.parent.name
        entries, dups, empties = parse_locale_yaml(yml)
        errors.extend(dups)
        errors.extend(empties)
        total_keys += len(entries)

        crate_keys.setdefault(crate_dir, set()).update(entries.keys())

        for key_path, locs in sorted(entries.items()):
            has_en = "en" in locs
            has_zh = "zh-CN" in locs
            if has_zh and not has_en:
                if crate_dir == "tasks" and any(
                    key_path == p or key_path.startswith(p) for p in TASKS_EN_OMISSION_PREFIXES
                ):
                    continue
                errors.append(f"i18n: {yml.relative_to(REPO_ROOT)} missing 'en' translation for '{key_path}'")
            elif has_en and not has_zh:
                errors.append(f"i18n: {yml.relative_to(REPO_ROOT)} missing 'zh-CN' translation for '{key_path}'")

    common_entries.update(shared_dictionary(REPO_CONFIG["common_dictionary"]))
    mc_entries.update(shared_dictionary(REPO_CONFIG["mc_dictionary"]))
    common_key_set = set(common_entries.keys())
    mc_key_set = set(mc_entries.keys())
    server_ui_key_set = crate_keys.get("server-ui", set())
    nsl_allowed = server_ui_key_set | common_key_set

    missing_refs: list[str] = []
    bypass_hits: list[str] = []
    macro_hits: list[str] = []
    macro_counts: collections.Counter[str] = collections.Counter()
    is_zh_ui_branches: list[str] = []

    for pf in parsed_files:
        if pf.is_test_only:
            continue
        crate_dir = pf.crate_name
        local_keys = crate_keys.get(crate_dir)
        uses_shared_nsl = local_keys is None and crate_dir.startswith("server-") and bool(server_ui_key_set)
        effective_local = server_ui_key_set if uses_shared_nsl else local_keys
        allowed = (effective_local | common_key_set) if effective_local is not None else common_key_set
        # `mc.*` keys are served by the `neocraft_mc_widgets` text macro and lookups.
        allowed = allowed | mc_key_set

        # Static key reference checks only inspect `crates/<crate>/src/**` (not build.rs).
        rel_parts = pf.path.relative_to(REPO_ROOT / "crates").parts
        if len(rel_parts) >= 2 and rel_parts[1] == "src":
            prod_src = pf.prod_no_comments
            if effective_local is not None:
                for m in TEXT_CALL_RE.finditer(prod_src):
                    key = m.group(1)
                    if key not in allowed:
                        lineno = prod_src[: m.start()].count("\n") + 1
                        missing_refs.append(f"i18n: missing translation key '{key}' at {pf.rel}:{lineno}")
            for m in NSL_TEXT_FN_CALL_RE.finditer(prod_src):
                key = m.group(1)
                if key not in nsl_allowed:
                    lineno = prod_src[: m.start()].count("\n") + 1
                    missing_refs.append(f"i18n: missing server-ui key '{key}' at {pf.rel}:{lineno}")
            for m in COMMON_TEXT_CALL_RE.finditer(prod_src):
                key = m.group(1)
                if key not in common_key_set:
                    lineno = prod_src[: m.start()].count("\n") + 1
                    missing_refs.append(f"i18n: missing common.yml key '{key}' at {pf.rel}:{lineno}")
            for m in MC_TEXT_CALL_RE.finditer(prod_src):
                key = m.group(1)
                if key not in (mc_key_set | common_key_set):
                    lineno = prod_src[: m.start()].count("\n") + 1
                    missing_refs.append(f"i18n: missing mc-widgets key '{key}' at {pf.rel}:{lineno}")

        # Forbidden bypasses and hand-written `macro_rules! text!` scanned on comment- & string-blanked code.
        for label, rx in FORBIDDEN_I18N_BYPASSES:
            for m in rx.finditer(pf.prod_code_only):
                lineno = pf.prod_code_only[: m.start()].count("\n") + 1
                bypass_hits.append(f"i18n-bypass: forbidden `{label}` at {pf.rel}:{lineno}")

        for m in MACRO_TEXT_DEF_RE.finditer(pf.prod_code_only):
            # `crates/server-ui/src/lib.rs` is the sole authorized shared `#[macro_export] macro_rules! nsl_text`.
            if crate_dir == "server-ui" and m.group(0).endswith("nsl_text"):
                continue
            lineno = pf.prod_code_only[: m.start()].count("\n") + 1
            macro_counts[crate_dir] += 1
            macro_hits.append(f"i18n-macro: hand-written `{m.group(0)}` at {pf.rel}:{lineno}")

        if crate_dir != "i18n":
            lines = pf.prod_no_comments.splitlines()
            code_lines = pf.prod_code_only.splitlines()
            for idx, code_line in enumerate(code_lines):
                if BARE_IS_ZH_RE.search(code_line):
                    window = lines[idx : idx + 4]
                    has_ui_literal = any(
                        m.group(1) not in LOCALE_TAG_LITERALS
                        for seg in window
                        for m in UI_STRING_LITERAL_RE.finditer(seg)
                    )
                    if has_ui_literal:
                        is_zh_ui_branches.append(f"{pf.rel}:{idx + 1}")

    errors.extend(missing_refs)
    if not missing_refs:
        print(f"[ok] i18n check: {total_files} locale files, {total_keys} leaf keys, 0 missing text!() keys")

    if bypass_hits:
        if strict_no_bypass:
            errors.extend(bypass_hits)
        else:
            warnings.append(
                f"i18n-bypass: {len(bypass_hits)} forbidden bypass call(s) found "
                f"(pass --strict-no-i18n-bypass to fail; first: {bypass_hits[0]})"
            )
    else:
        print("[ok] i18n-bypass check: 0 tr_fallback(, 0 tr_disc(, 0 localized( in production code")

    if macro_hits:
        if strict_no_bypass:
            errors.extend(macro_hits)
        else:
            dup_crates = sorted((c, n) for c, n in macro_counts.items() if n > 1)
            dup_summary = ", ".join(f"{c}x{n}" for c, n in dup_crates) if dup_crates else "none"
            warnings.append(
                f"i18n-macro: {len(macro_hits)} hand-written `macro_rules! text!/ui_text!/nsl_text!` "
                f"definition(s) across {len(macro_counts)} crate(s) (multi-copy: {dup_summary}; "
                f"pass --strict-no-i18n-bypass to fail)"
            )
    else:
        print("[ok] i18n macro check: 0 hand-written `macro_rules! text!/ui_text!/nsl_text!` definitions workspace-wide")

    if is_zh_ui_branches:
        preview = ", ".join(is_zh_ui_branches[:8])
        print(
            f"[info] i18n bare is_zh/spoken UI-branch report: {len(is_zh_ui_branches)} site(s) "
            f"(preview: {preview})"
        )
    else:
        print("[ok] i18n bare is_zh/spoken UI-branch report: 0 sites")


def check_assets(
    errors: list[str],
    warnings: list[str],
    *,
    strict_no_dup: bool,
    strict_svg: bool,
) -> None:
    asset_files: list[pathlib.Path] = []
    root_assets = REPO_ROOT / "assets"
    if root_assets.is_dir():
        for p in sorted(root_assets.rglob("*")):
            if p.is_file() and p.suffix.lower() in ASSET_EXTENSIONS:
                asset_files.append(p)
    for crate_assets in sorted((REPO_ROOT / "crates").glob("*/assets")):
        for p in sorted(crate_assets.rglob("*")):
            if p.is_file() and p.suffix.lower() in ASSET_EXTENSIONS:
                asset_files.append(p)

    corpus_parts: list[str] = []
    for base in (
        REPO_ROOT / "crates",
        REPO_ROOT / "packaging",
        REPO_ROOT / ".github",
        REPO_ROOT / "assets" / "catalog",
    ):
        if not base.is_dir():
            continue
        for p in base.rglob("*"):
            if not p.is_file():
                continue
            if p.suffix.lower() in {
                ".rs",
                ".toml",
                ".json",
                ".sh",
                ".nsi",
                ".nsh",
                ".yml",
                ".yaml",
                ".py",
                ".desktop",
                ".template",
            }:
                corpus_parts.append(p.read_text(encoding="utf-8", errors="ignore"))
    corpus = "\n".join(corpus_parts)

    orphan_errors: list[str] = []
    sha_map: dict[str, list[pathlib.Path]] = collections.defaultdict(list)

    for asset in asset_files:
        rel = asset.relative_to(REPO_ROOT).as_posix()
        digest = hashlib.sha256(asset.read_bytes()).hexdigest()
        sha_map[digest].append(asset)

        name = asset.name
        stem = asset.stem
        referenced = (name in corpus) or (rel in corpus)
        if not referenced and "instance-icons" in asset.parts:
            referenced = (f'"{stem}"' in corpus) or (f"{stem}.png" in corpus)

        if not referenced:
            if asset.suffix.lower() in DESIGN_SOURCE_EXTENSIONS and not strict_svg:
                warnings.append(f"asset: unreferenced design-source file '{rel}' ({asset.stat().st_size} B)")
            else:
                orphan_errors.append(f"asset: orphan unreferenced asset '{rel}' ({asset.stat().st_size} B)")

    errors.extend(orphan_errors)

    dup_groups = [paths for paths in sha_map.values() if len(paths) > 1]
    for group in sorted(dup_groups, key=lambda g: str(g[0])):
        rels = ", ".join(p.relative_to(REPO_ROOT).as_posix() for p in group)
        msg = f"asset: SHA-256 duplicate assets ({group[0].stat().st_size} B): {rels}"
        if strict_no_dup:
            errors.append(msg)
        else:
            warnings.append(msg)

    asset_status = "[FAIL]" if orphan_errors or (strict_no_dup and dup_groups) else "[ok]"
    print(
        f"{asset_status} asset check: {len(asset_files)} assets scanned, "
        f"{len(orphan_errors)} orphans, {len(dup_groups)} duplicate hash groups"
    )


def check_forbidden_patterns(parsed_files: list[ParsedRustFile], errors: list[str]) -> None:
    personal_sdk_re = re.compile(r"D:\\\\?SDK\\\\?msvc", re.IGNORECASE)
    private_issues_re = re.compile(r"github\.com/EggFine/NeoCraft/issues", re.IGNORECASE)
    before = len(errors)

    for root in (REPO_ROOT / "packaging", REPO_ROOT / ".github"):
        if not root.is_dir():
            continue
        for p in sorted(root.rglob("*")):
            if not p.is_file():
                continue
            txt = p.read_text(encoding="utf-8", errors="ignore")
            rel = p.relative_to(REPO_ROOT).as_posix()
            for lineno, line in enumerate(txt.splitlines(), 1):
                if personal_sdk_re.search(line):
                    errors.append(f"forbidden: personal SDK path at {rel}:{lineno}")
                if private_issues_re.search(line):
                    errors.append(f"forbidden: private 404 GitHub issues URL at {rel}:{lineno}")

    for pf in parsed_files:
        for lineno, line in enumerate(pf.raw_text.splitlines(), 1):
            if personal_sdk_re.search(line):
                errors.append(f"forbidden: personal SDK path at {pf.rel}:{lineno}")
        if not pf.is_test_only:
            for lineno, line in enumerate(pf.prod_no_comments.splitlines(), 1):
                if private_issues_re.search(line):
                    errors.append(f"forbidden: private 404 GitHub issues URL at {pf.rel}:{lineno}")

    found = len(errors) - before
    if found:
        print(f"[FAIL] forbidden pattern check: {found} personal SDK path(s) or private 404 URL(s)")
    else:
        print("[ok] forbidden pattern check: 0 personal SDK paths, 0 private 404 URLs in active code/packaging")


def check_file_sizes(
    parsed_files: list[ParsedRustFile],
    errors: list[str],
    warnings: list[str],
    *,
    warn_loc: int,
    max_loc: int,
    strict_file_size: bool,
) -> None:
    effective_max = max_loc if max_loc > 0 else (STRICT_FILE_SIZE_DEFAULT_MAX_LOC if strict_file_size else 0)
    hard_violations: list[tuple[int, str]] = []
    warn_oversized: list[tuple[int, str]] = []

    for pf in parsed_files:
        if pf.is_test_only or pf.prod_loc == 0:
            continue
        if effective_max > 0 and pf.prod_loc > effective_max:
            hard_violations.append((pf.prod_loc, pf.rel))
        elif pf.prod_loc > warn_loc:
            warn_oversized.append((pf.prod_loc, pf.rel))

    hard_violations.sort(reverse=True)
    warn_oversized.sort(reverse=True)

    for loc, rel in hard_violations:
        errors.append(f"size: {rel} has {loc} prod LOC (hard limit: {effective_max})")

    if warn_oversized:
        top_preview = ", ".join(f"{rel} ({loc}L)" for loc, rel in warn_oversized[:10])
        warnings.append(
            f"size: {len(warn_oversized)} production `.rs` file(s) exceed {warn_loc} prod LOC "
            f"(top: {top_preview})"
        )

    if effective_max > 0:
        status = "ok" if not hard_violations else "FAIL"
        print(
            f"[{status}] file-size check (prod LOC): {len(hard_violations)} > {effective_max}L (hard limit), "
            f"{len(warn_oversized)} in ({warn_loc}..={effective_max}]L (warn)"
        )
    else:
        print(f"[info] file-size report (prod LOC): {len(warn_oversized)} production `.rs` files > {warn_loc} LOC")


def check_no_panic(
    parsed_files: list[ParsedRustFile],
    errors: list[str],
    warnings: list[str],
    *,
    strict: bool,
) -> None:
    hits: list[str] = []
    for pf in parsed_files:
        if pf.is_test_only:
            continue
        code = pf.prod_code_only
        for label, rx in PANIC_PATTERNS:
            for m in rx.finditer(code):
                lineno = code[: m.start()].count("\n") + 1
                hits.append(f"no-panic: forbidden `{label}` at {pf.rel}:{lineno}")

    if hits:
        if strict:
            errors.extend(hits)
        else:
            warnings.append(
                f"no-panic: {len(hits)} panic/unwrap/todo site(s) in production code "
                f"(pass --strict-no-panic to fail; first: {hits[0]})"
            )
    else:
        print("[ok] no-panic check: 0 .unwrap(/panic!(/todo!(/unimplemented!( in production code")


def check_too_many_args(
    parsed_files: list[ParsedRustFile],
    errors: list[str],
    warnings: list[str],
    *,
    strict: bool,
    max_allowed: int,
) -> None:
    hits: list[str] = []
    for pf in parsed_files:
        if pf.is_test_only:
            continue
        code = pf.prod_code_only
        for m in TOO_MANY_ARGS_RE.finditer(code):
            lineno = code[: m.start()].count("\n") + 1
            hits.append(f"{pf.rel}:{lineno}")

    if len(hits) > max_allowed:
        preview = ", ".join(hits[:12])
        suffix = f" ... (+{len(hits) - 12} more)" if len(hits) > 12 else ""
        msg = (
            f"too-many-args: found {len(hits)} `#[allow(clippy::too_many_arguments)]` "
            f"in production code (limit: {max_allowed}): {preview}{suffix}"
        )
        if strict:
            errors.append(msg)
        else:
            warnings.append(msg + " (pass --strict-too-many-args to fail)")
    else:
        print(
            f"[ok] too-many-args check: {len(hits)} `#[allow(clippy::too_many_arguments)]` "
            f"in production code (limit: {max_allowed})"
        )


def _is_cargo_offline_cache_miss(stderr: str) -> bool:
    lower = stderr.lower()
    return (
        "--offline" in lower
        or "not cached" in lower
        or "failed to get" in lower
        or "attempting to make an http request" in lower
        or "offline mode" in lower
    )


def check_cargo_tree_no_dep(
    errors: list[str],
    pkg: str,
    dep: str,
    reason: str,
    *,
    offline_only: bool,
) -> None:
    cmds = [["cargo", "tree", "--offline", "-p", pkg, "-i", dep]]
    if not offline_only:
        cmds.append(["cargo", "tree", "-p", pkg, "-i", dep])

    for idx, cmd in enumerate(cmds):
        try:
            proc = subprocess.run(
                cmd,
                cwd=REPO_ROOT,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
            )
        except OSError as exc:
            errors.append(f"arch: failed to execute `{' '.join(cmd)}`: {exc}")
            return

        stdout = proc.stdout.strip()
        stderr = proc.stderr.strip()

        if proc.returncode == 0:
            if dep in stdout or stdout:
                errors.append(f"arch: `{pkg}` unexpectedly depends on `{dep}` ({reason})!\n{stdout}")
            else:
                print(f"[ok] arch boundary: `{pkg}` has 0 dependency paths to `{dep}`")
            return

        # `cargo tree -p <pkg> -i <dep>` exits non-zero with `package ID specification `<dep>` did not match any packages`
        # when `<dep>` is completely absent from `<pkg>`'s resolved dependency graph.
        if f"`{dep}` did not match any packages" in stderr and f"`{pkg}` did not match" not in stderr:
            print(f"[ok] arch boundary: `{pkg}` has 0 dependency paths to `{dep}`")
            return

        if idx + 1 < len(cmds) and _is_cargo_offline_cache_miss(stderr):
            continue

        errors.append(f"arch: `{' '.join(cmd)}` failed (exit {proc.returncode}): {stderr or stdout}")
        return


def check_forbid_unsafe(errors: list[str], warnings: list[str], *, strict: bool) -> None:
    missing: list[str] = []
    checked = 0
    for crate_name in FORBID_UNSAFE_REQUIRED_CRATES:
        crate_src = REPO_ROOT / "crates" / crate_name / "src"
        entry = crate_src / "lib.rs"
        if not entry.is_file():
            entry = crate_src / "main.rs"
        if not entry.is_file():
            missing.append(f"{crate_name} (missing src/lib.rs or src/main.rs)")
            continue
        checked += 1
        raw = entry.read_text(encoding="utf-8", errors="ignore")
        no_comments, _ = blank_rust_comments_and_strings(raw)
        if not FORBID_UNSAFE_RE.search(no_comments):
            missing.append(f"{crate_name} ({entry.relative_to(REPO_ROOT).as_posix()})")

    if missing:
        msg = (
            f"forbid-unsafe: {len(missing)}/{len(FORBID_UNSAFE_REQUIRED_CRATES)} required crate(s) "
            f"missing `#![forbid(unsafe_code)]`: {', '.join(missing)}"
        )
        if strict:
            errors.append(msg)
        else:
            warnings.append(msg + " (pass --strict-forbid-unsafe to fail)")
    else:
        print(
            f"[ok] forbid(unsafe_code): {checked}/{len(FORBID_UNSAFE_REQUIRED_CRATES)} required crates "
            f"enforce `#![forbid(unsafe_code)]`"
        )


def check_ui_layer(errors: list[str], warnings: list[str], *, strict: bool) -> None:
    """The UI layer depends only on itself and names nothing from Minecraft."""
    if not UI_LAYER_CRATES:
        print("[ok] ui-layer: no UI layer crates in this repository")
        return
    found: list[str] = []
    ui_packages = set(UI_LAYER_PACKAGES.values())
    dep_line_re = re.compile(r"^((?:neo|neocraft)-[a-z0-9-]+)\s*(?:\.workspace\s*=|=)", re.MULTILINE)
    scanned = 0
    for name in UI_LAYER_CRATES:
        crate = REPO_ROOT / "crates" / name
        manifest = crate / "Cargo.toml"
        if not manifest.is_file():
            found.append(f"ui-layer: missing crate `{name}`")
            continue
        for dep in dep_line_re.findall(manifest.read_text(encoding="utf-8")):
            if dep not in ui_packages:
                found.append(f"ui-layer: `{name}` depends on `{dep}`, which is outside the UI layer")
        for path in sorted(crate.rglob("*")):
            if not path.is_file() or "target" in path.parts:
                continue
            if path.suffix not in {".rs", ".yml", ".yaml", ".toml", ".json"}:
                continue
            scanned += 1
            for lineno, line in enumerate(path.read_text(encoding="utf-8", errors="ignore").splitlines(), 1):
                if UI_LAYER_FORBIDDEN_RE.search(line):
                    rel = path.relative_to(REPO_ROOT).as_posix()
                    found.append(f"ui-layer: Minecraft term at {rel}:{lineno}: {line.strip()[:80]}")
    if found:
        (errors if strict else warnings).extend(found)
    else:
        print(
            f"[ok] ui-layer: {len(UI_LAYER_CRATES)} UI crates depend only on each other; "
            f"{scanned} files name nothing from Minecraft"
        )


def check_product_names(
    parsed_files: list[ParsedRustFile], errors: list[str], warnings: list[str], *, strict: bool
) -> None:
    """Production code, locale files and manifests name none of the products neo-ui came from."""
    found: list[str] = []

    def scan(rel: str, text: str) -> None:
        allowed = PRODUCT_NAME_COMPAT.get(rel, ())
        for lineno, line in enumerate(text.splitlines(), 1):
            for name in allowed:
                line = line.replace(name, "")
            if PRODUCT_NAME_RE.search(line):
                found.append(f"product-name: {rel}:{lineno}: {line.strip()[:80]}")

    scanned = 0
    for pf in parsed_files:
        if pf.is_test_only:
            continue
        scanned += 1
        scan(pf.rel, pf.prod_text)
    crates_root = REPO_ROOT / "crates"
    others = sorted(crates_root.glob("*/locales/*.yml")) + sorted(crates_root.glob("*/Cargo.toml"))
    for path in [*others, REPO_ROOT / "Cargo.toml"]:
        if path.is_file():
            scanned += 1
            scan(path.relative_to(REPO_ROOT).as_posix(), path.read_text(encoding="utf-8", errors="ignore"))
    if found:
        (errors if strict else warnings).extend(found)
    else:
        print(f"[ok] product-name check: {scanned} production files, locale files and manifests name no product")


def pub_item_signature(code: str, start: int) -> str:
    """The signature of the item starting at `start`: up to its body's `{` or its `;`."""
    depth = 0
    for k in range(start, len(code)):
        ch = code[k]
        if ch in "([":
            depth += 1
        elif ch in ")]":
            depth = max(0, depth - 1)
        elif depth == 0 and ch in "{;":
            return code[start:k]
    return code[start:]


def private_tuple_fields_dropped(signature: str) -> str:
    """A tuple struct's signature without its fields when none of them is `pub`: they are not API."""
    open_at = signature.find("(")
    if open_at == -1:
        return signature
    depth = 0
    for k in range(open_at, len(signature)):
        if signature[k] == "(":
            depth += 1
        elif signature[k] == ")":
            depth -= 1
            if depth == 0:
                fields = signature[open_at + 1 : k]
                if re.search(r"(?<![A-Za-z0-9_])pub(?![A-Za-z0-9_])", fields):
                    return signature
                return signature[:open_at] + signature[k + 1 :]
    return signature


def use_tree_leaves(tree: str) -> list[tuple[tuple[str, ...], str]]:
    """The leaves of a `use` tree after `gpui_kit::`, as (path, local name): `a::{b::C, D as E}`."""
    leaves: list[tuple[tuple[str, ...], str]] = []

    def walk(prefix: tuple[str, ...], text: str) -> None:
        text = text.strip()
        if not text:
            return
        brace = text.find("{")
        if brace != -1:
            head = tuple(seg.strip() for seg in text[:brace].split("::") if seg.strip())
            inner = text[brace + 1 : text.rindex("}")]
            depth, begin = 0, 0
            for k, ch in enumerate(inner):
                if ch == "{":
                    depth += 1
                elif ch == "}":
                    depth -= 1
                elif ch == "," and depth == 0:
                    walk(prefix + head, inner[begin:k])
                    begin = k + 1
            walk(prefix + head, inner[begin:])
            return
        parts = text.split()
        path, local = (parts[0], parts[2]) if len(parts) == 3 and parts[1] == "as" else (text, "")
        segs = tuple(seg.strip() for seg in path.split("::") if seg.strip())
        if segs and segs[-1] not in ("*", "self"):
            leaves.append((prefix + segs, local or segs[-1]))

    walk((), tree)
    return leaves


def kit_reexports(parsed_files: list[ParsedRustFile]) -> tuple[set[str], set[str], list[str]]:
    """What neo-ui re-exports kit types as (`pub use gpui_kit::a::B;`, `::{B, C as D}`), the kit's
    names of those types, and the re-exports of a type `KIT_NEVER_REEXPORTED` lists."""
    names: set[str] = set()
    kit_names: set[str] = set()
    refused: list[str] = []
    for pf in parsed_files:
        if pf.is_test_only or pf.crate_name != "ui":
            continue
        code = pf.prod_code_only
        for m in PUB_USE_KIT_RE.finditer(code):
            for path, local in use_tree_leaves(m.group(1)):
                if path[-1] in KIT_NEVER_REEXPORTED:
                    lineno = code.count("\n", 0, m.start()) + 1
                    refused.append(
                        f"kit-in-api: {pf.rel}:{lineno}: re-exports the kit's `{path[-1]}`, which neo-ui "
                        f"wraps; give apps neo-ui's own type instead"
                    )
                    continue
                names.add(local)
                kit_names.add(path[-1])
    return names, kit_names, refused


def kit_types_imported(code: str, reexported_kit: set[str]) -> dict[str, str]:
    """The names a file gives the kit's component-layer types it imports (`BaseButton` for the
    kit's `Button`), by local name, leaving out those neo-ui re-exports and `as _` imports."""
    local_names: dict[str, str] = {}
    for m in USE_KIT_RE.finditer(code):
        for path, local in use_tree_leaves(m.group(1)):
            name = path[-1]
            if path[0] not in KIT_LAYERS or local == "_" or not name[:1].isupper():
                continue
            if name in reexported_kit:
                continue
            local_names[local] = name
    return local_names


def is_deprecated_item(code: str, start: int) -> bool:
    """Whether the item at `start` carries `#[deprecated]` among the attributes right before it."""
    before = max(code.rfind(mark, 0, start) for mark in ";{}")
    return re.search(r"#\s*\[\s*deprecated\b", code[before + 1 : start]) is not None


def item_body(code: str, start: int) -> tuple[int, int] | None:
    """The span between the braces of the item at `start`'s body, when it has one."""
    open_at = start + len(pub_item_signature(code, start))
    if open_at >= len(code) or code[open_at] != "{":
        return None
    depth = 0
    for k in range(open_at, len(code)):
        if code[k] == "{":
            depth += 1
        elif code[k] == "}":
            depth -= 1
            if depth == 0:
                return open_at + 1, k
    return open_at + 1, len(code)


def split_top_level(text: str, base: int) -> list[tuple[int, str]]:
    """`text` split at the commas outside any bracket, each part with its offset (`base` + start)."""
    parts: list[tuple[int, str]] = []
    depth, begin = 0, 0
    for k, ch in enumerate(text):
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        elif ch == "<":
            depth += 1
        elif ch == ">" and (k == 0 or text[k - 1] not in "-="):
            depth -= 1
        elif ch == "," and depth == 0:
            parts.append((base + begin, text[begin:k]))
            begin = k + 1
    parts.append((base + begin, text[begin:]))
    return parts


VARIANT_NAME_RE = re.compile(r"^\s*(?:#\s*\[[^\]]*\]\s*)*([A-Za-z_][A-Za-z0-9_]*)", re.S)
PUB_FIELD_RE = re.compile(r"^\s*(?:#\s*\[[^\]]*\]\s*)*pub\s+([A-Za-z_][A-Za-z0-9_]*)\s*:", re.S)
TRAIT_ITEM_RE = re.compile(r"(?<![A-Za-z0-9_])(fn|type|const)\s+([A-Za-z_][A-Za-z0-9_]*)")


def public_api_texts(code: str) -> list[tuple[int, str, str, str]]:
    """What a file shows of its API, as (offset, what it is, the item it belongs to, its text): the
    signatures of its public items, the `pub` fields of its public structs, the variants of its
    public enums, the items of its public traits, and its `pub type`, `const` and `static`."""
    texts: list[tuple[int, str, str, str]] = []
    for m in PUB_API_ITEM_RE.finditer(code):
        kind, name = m.group(1), m.group(2)
        signature = pub_item_signature(code, m.start())
        if kind == "struct":
            signature = private_tuple_fields_dropped(signature)
        texts.append((m.start(), f"pub {kind} {name}", name, signature))
        body = item_body(code, m.start()) if kind in ("struct", "enum", "trait") else None
        if body is None:
            continue
        inside = code[body[0] : body[1]]
        if kind == "struct":
            for at, field in split_top_level(inside, body[0]):
                fm = PUB_FIELD_RE.match(field)
                if fm:
                    texts.append((at, f"field `{name}::{fm.group(1)}`", name, field[fm.end() :]))
        elif kind == "enum":
            for at, variant in split_top_level(inside, body[0]):
                vm = VARIANT_NAME_RE.match(variant)
                if vm:
                    # What the variant carries, not its name (a `ContextMenu` event is no kit menu).
                    texts.append((at, f"variant `{name}::{vm.group(1)}`", name, variant[vm.end() :]))
        else:
            depth = 0
            last = 0
            for im in TRAIT_ITEM_RE.finditer(inside):
                for ch in inside[last : im.start()]:
                    if ch in "{([":
                        depth += 1
                    elif ch in "})]":
                        depth -= 1
                last = im.start()
                if depth == 0:
                    item = pub_item_signature(code, body[0] + im.start())
                    texts.append((body[0] + im.start(), f"`{name}::{im.group(2)}`", name, item))
    for m in PUB_API_VALUE_RE.finditer(code):
        kind, name = m.group(1), m.group(2)
        text = pub_item_signature(code, m.start())
        if kind != "type":
            # Its type, not the expression that gives its value.
            text = text.split("=", 1)[0]
        texts.append((m.start(), f"pub {kind} {name}", name, text))
    return texts


def kit_types_named(text: str, imported: dict[str, str], reexported: set[str], reexported_kit: set[str]) -> list[str]:
    """The kit types `text` names that neo-ui does not re-export, as the kit calls them."""
    found = set(KIT_API_TYPES_RE.findall(text)) - reexported
    for m in RUST_IDENT_RE.finditer(text):
        kit_name = imported.get(m.group(0))
        if kit_name:
            found.add(kit_name if kit_name == m.group(0) else f"{kit_name} (as {m.group(0)})")
    for m in KIT_LAYER_PATH_RE.finditer(text):
        if m.group(1) not in reexported_kit:
            found.add(m.group(1))
    return sorted(found)


def check_no_kit_in_api(
    parsed_files: list[ParsedRustFile], errors: list[str], warnings: list[str], *, strict: bool
) -> None:
    """neo-ui's public items name none of the kit's component types it does not re-export."""
    reexported, reexported_kit, found = kit_reexports(parsed_files)
    allowed_hits: set[tuple[str, str]] = set()
    scanned = members = 0
    for pf in parsed_files:
        if pf.is_test_only or pf.crate_name != "ui":
            continue
        scanned += 1
        code = pf.prod_code_only
        allowed = KIT_API_ALLOWED.get(pf.rel, ())
        imported = kit_types_imported(code, reexported_kit)
        texts = public_api_texts(code)
        owners = {name: at for at, what, name, _ in texts if what.startswith("pub ")}
        for at, what, owner, text in texts:
            if not what.startswith("pub "):
                members += 1
            kit_types = kit_types_named(text, imported, reexported, reexported_kit)
            if not kit_types:
                continue
            lineno = code.count("\n", 0, at) + 1
            if owner in allowed:
                allowed_hits.add((pf.rel, owner))
                if not is_deprecated_item(code, owners.get(owner, at)):
                    found.append(
                        f"kit-in-api: {pf.rel}:{lineno}: `{owner}` is listed in KIT_API_ALLOWED but not "
                        f"`#[deprecated]`; only deprecated shims may name {', '.join(kit_types)}"
                    )
                continue
            found.append(
                f"kit-in-api: {pf.rel}:{lineno}: {what} names {', '.join(kit_types)}; take neo-ui's own "
                f"types instead, or re-export the kit's under a neo-ui path"
            )
    # An entry whose item no longer names a kit type (or is gone) comes off the list.
    for rel, names in KIT_API_ALLOWED.items():
        for name in names:
            if (rel, name) not in allowed_hits:
                warnings.append(f"kit-in-api: KIT_API_ALLOWED lists `{name}` in {rel}, which names no kit type now")
    if found:
        (errors if strict else warnings).extend(found)
    else:
        print(
            f"[ok] kit-in-api check: {scanned} neo-ui files, no public item, field, variant or trait item "
            f"({members} members read) names a kit type neo-ui does not re-export ({len(reexported)} "
            f"re-exported; {len(allowed_hits)} deprecated shims listed in KIT_API_ALLOWED)"
        )


def check_lf(errors: list[str], warnings: list[str], *, strict: bool) -> None:
    scan_specs = (
        (REPO_ROOT / "crates", "*.rs"),
        (REPO_ROOT / "scripts", "*.py"),
        (REPO_ROOT / "packaging", "*.sh"),
        (REPO_ROOT / ".github", "*"),
    )
    scanned = 0
    crlf_hits: list[str] = []
    for base, pattern in scan_specs:
        if not base.is_dir():
            continue
        for path in sorted(base.rglob(pattern)):
            if not path.is_file():
                continue
            if path.suffix.lower() in LF_BINARY_EXTENSIONS:
                continue
            scanned += 1
            raw = path.read_bytes()
            count = raw.count(b"\r\n")
            if count > 0:
                rel = path.relative_to(REPO_ROOT).as_posix()
                crlf_hits.append(f"line-endings: CRLF ({count} line(s)) in {rel}")

    if crlf_hits:
        if strict:
            errors.extend(crlf_hits)
        else:
            warnings.append(
                f"line-endings: {len(crlf_hits)} file(s) contain CRLF "
                f"(pass --strict-lf to fail; first: {crlf_hits[0]})"
            )
    else:
        print(f"[ok] line-endings check: {scanned} files scanned, 0 CRLF")

SKILL_NAME_RE = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
SKILL_LINK_RE = re.compile(r"\]\(([^)\s]+)\)")
SKILL_MAX_BODY_LINES = 500
SKILL_WARN_BODY_TOKENS = 5000


def skill_frontmatter(text: str) -> tuple[dict[str, object], str] | None:
    """The `---` block at the top of a SKILL.md, as top-level keys (a nested map for
    `metadata`), and the body after it; `None` if there is no such block."""
    lines = text.split("\n")
    if not lines or lines[0].strip() != "---":
        return None
    try:
        end = next(i for i in range(1, len(lines)) if lines[i].strip() == "---")
    except StopIteration:
        return None
    fields: dict[str, object] = {}
    current_map: dict[str, str] | None = None
    for line in lines[1:end]:
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        indented = line[0] in " \t"
        key, sep, value = line.strip().partition(":")
        if not sep:
            fields.setdefault("__invalid__", []).append(line)  # type: ignore[union-attr]
            continue
        value = value.strip()
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1]
        if indented and current_map is not None:
            current_map[key.strip()] = value
            continue
        current_map = None
        if value == "":
            current_map = {}
            fields[key.strip()] = current_map
        else:
            fields[key.strip()] = value
    return fields, "\n".join(lines[end + 1 :])


def check_skills(errors: list[str], warnings: list[str], *, strict: bool) -> None:
    """Every Skill under `skills/` follows the Agent Skills format, and what it links to exists."""
    base = REPO_ROOT / REPO_CONFIG.get("skills_dir", "skills")
    if not base.is_dir():
        print("[ok] skills: no skills folder in this repository")
        return
    found: list[str] = []
    checked = 0
    for folder in sorted(path for path in base.iterdir() if path.is_dir()):
        rel = folder.relative_to(REPO_ROOT).as_posix()
        page = folder / "SKILL.md"
        if not page.is_file():
            found.append(f"skills: {rel} has no SKILL.md")
            continue
        checked += 1
        text = page.read_text(encoding="utf-8")
        parsed = skill_frontmatter(text)
        if parsed is None:
            found.append(f"skills: {rel}/SKILL.md does not start with a `---` frontmatter block")
            continue
        fields, body = parsed
        for line in fields.get("__invalid__", []):  # type: ignore[union-attr]
            found.append(f"skills: {rel}/SKILL.md frontmatter line is not `key: value`: {line.strip()[:60]}")
        name = fields.get("name")
        if not isinstance(name, str) or not name:
            found.append(f"skills: {rel}/SKILL.md has no `name`")
        else:
            if len(name) > 64 or not SKILL_NAME_RE.match(name):
                found.append(
                    f"skills: {rel}/SKILL.md `name` {name!r} must be 1-64 characters of a-z, 0-9 and single hyphens, not at either end"
                )
            if name != folder.name:
                found.append(f"skills: {rel}/SKILL.md `name` {name!r} is not its folder's name {folder.name!r}")
        description = fields.get("description")
        if not isinstance(description, str) or not description.strip():
            found.append(f"skills: {rel}/SKILL.md has no `description`")
        elif len(description) > 1024:
            found.append(f"skills: {rel}/SKILL.md `description` is {len(description)} characters, more than 1024")
        compatibility = fields.get("compatibility")
        if compatibility is not None and (not isinstance(compatibility, str) or not 1 <= len(compatibility) <= 500):
            found.append(f"skills: {rel}/SKILL.md `compatibility` must be 1-500 characters")
        metadata = fields.get("metadata")
        if metadata is not None and not isinstance(metadata, dict):
            found.append(f"skills: {rel}/SKILL.md `metadata` must be a map of strings")
        known = {"name", "description", "license", "compatibility", "metadata", "allowed-tools"}
        for key in sorted(set(fields) - known - {"__invalid__"}):
            found.append(f"skills: {rel}/SKILL.md frontmatter has `{key}`, which the format does not define")
        body_lines = body.strip("\n").count("\n") + 1
        if body_lines >= SKILL_MAX_BODY_LINES:
            found.append(f"skills: {rel}/SKILL.md body is {body_lines} lines; keep it under {SKILL_MAX_BODY_LINES}")
        tokens = len(body) // 4
        if tokens > SKILL_WARN_BODY_TOKENS:
            warnings.append(f"skills: {rel}/SKILL.md body is about {tokens} tokens; about {SKILL_WARN_BODY_TOKENS} is the guide")
        for target in SKILL_LINK_RE.findall(body):
            if re.match(r"^[a-z]+:", target) or target.startswith("#"):
                continue
            path = target.split("#", 1)[0]
            parts = pathlib.PurePosixPath(path).parts
            if path.startswith("/") or ".." in parts:
                found.append(f"skills: {rel}/SKILL.md links outside the Skill: {target}")
                continue
            if len(parts) > 2:
                found.append(f"skills: {rel}/SKILL.md links more than one level down: {target}")
            if not (folder / path).is_file():
                found.append(f"skills: {rel}/SKILL.md links to a missing file: {target}")
    if found:
        (errors if strict else warnings).extend(found)
    else:
        print(f"[ok] skills: {checked} Agent Skill(s) follow the format, and every file they link to exists")


def main() -> int:
    args = parse_args()
    errors: list[str] = []
    warnings: list[str] = []

    parsed_files = load_parsed_rust_files()

    check_workspace_versions(errors, warnings, offline_only=args.offline)
    check_i18n(parsed_files, errors, warnings, strict_no_bypass=args.strict_no_i18n_bypass)
    check_assets(
        errors,
        warnings,
        strict_no_dup=args.strict_no_dup_assets,
        strict_svg=args.strict_svg,
    )
    check_forbidden_patterns(parsed_files, errors)
    check_file_sizes(
        parsed_files,
        errors,
        warnings,
        warn_loc=args.warn_loc,
        max_loc=args.max_loc,
        strict_file_size=args.strict_file_size,
    )
    check_no_panic(parsed_files, errors, warnings, strict=args.strict_no_panic)
    check_too_many_args(
        parsed_files,
        errors,
        warnings,
        strict=args.strict_too_many_args,
        max_allowed=args.max_too_many_args,
    )
    check_forbid_unsafe(errors, warnings, strict=args.strict_forbid_unsafe)
    check_lf(errors, warnings, strict=args.strict_lf)
    check_ui_layer(errors, warnings, strict=args.strict_ui_layer)
    check_product_names(parsed_files, errors, warnings, strict=args.strict_product_names)
    check_no_kit_in_api(parsed_files, errors, warnings, strict=args.strict_no_kit_in_api)
    check_en_style(errors, warnings, strict=args.strict_en_style)
    check_skills(errors, warnings, strict=args.strict_skills)

    if args.strict_no_nsl_backend or args.strict_no_nsl_sqlite or args.strict_no_ui_core:
        for package, forbidden, reason in REPO_CONFIG["arch"]:
            check_cargo_tree_no_dep(errors, package, forbidden, reason, offline_only=args.offline)

    if warnings:
        print(f"\nWarnings ({len(warnings)}):")
        for w in warnings:
            print(f"  [warn] {w}")

    if errors:
        print(f"\nErrors ({len(errors)}):", file=sys.stderr)
        for e in errors:
            print(f"  [FAIL] {e}", file=sys.stderr)
        return 1

    print("\nAll engineering guardrails passed.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
