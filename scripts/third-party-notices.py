#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
# Licensed under GPL-3.0; see LICENSE.
"""Finish THIRD-PARTY-NOTICES.md from what cargo-about wrote.

Run by `scripts/third-party-notices.sh`; not meant to be run by hand.

    third-party-notices.py RAW.md OUT.md

It turns every line ending into LF and drops trailing spaces, then adds the
section "Bundled data and code": what some crates carry inside them under
notices of their own, which cargo-about does not see. Each part is added only
when its crate is in the list cargo-about wrote:

- gpui-kit-assets: the Lucide and Feather icons (their texts come from about.toml);
- freetype-sys: the FreeType credit line the FreeType License asks for;
- two-face: the licences of the syntax definitions it embeds, read from the
  crate's own `generated/acknowledgements_full.bin`.

Only the Python standard library is used.
"""

from __future__ import annotations

import json
import pathlib
import re
import struct
import subprocess
import sys
import zlib

REPO_ROOT = pathlib.Path(__file__).resolve().parent.parent

# `- name version: <https://crates.io/crates/name/version>`, as about.hbs writes it.
CRATE_LINE = re.compile(r"^- (\S+) (\S+): <https://crates\.io/crates/")

# two-face's `LicenseType`, in declaration order (bincode writes the index).
TWO_FACE_LICENCES = [
    "Sublime Text package licence",
    "MIT License",
    "BSD 2-Clause License",
    "BSD 2-Clause FreeBSD License",
    "The Unlicense",
    "BSD 3-Clause License",
    "Apache License 2.0",
    "WTFPL",
]

FENCE = "``````"


def fail(message: str) -> None:
    print(f"third-party-notices.py: {message}", file=sys.stderr)
    sys.exit(1)


def normalise(text: str) -> str:
    text = text.replace("\r\n", "\n").replace("\r", "\n")
    lines = [line.rstrip() for line in text.split("\n")]
    return "\n".join(lines).rstrip("\n") + "\n"


def listed_crates(text: str) -> dict[str, list[str]]:
    crates: dict[str, list[str]] = {}
    for line in text.splitlines():
        m = CRATE_LINE.match(line)
        if m:
            versions = crates.setdefault(m.group(1), [])
            if m.group(2) not in versions:
                versions.append(m.group(2))
    if not crates:
        fail("found no crate lines in cargo-about's output; did about.hbs change?")
    return crates


def crate_dirs() -> dict[tuple[str, str], pathlib.Path]:
    out = subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1"],
        cwd=REPO_ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    packages = json.loads(out)["packages"]
    return {(p["name"], p["version"]): pathlib.Path(p["manifest_path"]).parent for p in packages}


def one_version(crates: dict[str, list[str]], name: str) -> str | None:
    versions = crates.get(name)
    if not versions:
        return None
    if len(versions) > 1:
        fail(f"{name} is listed in more than one version ({', '.join(versions)}); extend this script")
    return versions[0]


def icons_part(version: str) -> str:
    return (
        "### Icons\n\n"
        f"gpui-kit-assets {version} embeds icons from Lucide (ISC License, Copyright (c)\n"
        "Lucide Icons and Contributors), some of which are derived from Feather (MIT License,\n"
        "Copyright (c) Cole Bemis). Both texts are above, under the ISC and MIT licences used\n"
        "by gpui-kit-assets.\n"
    )


def freetype_part(version: str, root: pathlib.Path) -> str:
    header = root / "freetype2" / "include" / "freetype" / "freetype.h"
    try:
        text = header.read_text(encoding="utf-8", errors="replace")
    except OSError as e:
        fail(f"cannot read {header}: {e}")
    parts = [re.search(rf"#define FREETYPE_{p}\s+(\d+)", text) for p in ("MAJOR", "MINOR", "PATCH")]
    years = re.search(r"Copyright \(C\) (\d{4}(?:-\d{4})?) by", text)
    if not all(parts) or not years:
        fail(f"cannot read FreeType's version or copyright years from {header}")
    ft_version = ".".join(m.group(1) for m in parts if m)
    zlib_header = root / "freetype2" / "src" / "gzip" / "zlib.h"
    try:
        zlib = re.search(r"Copyright \(C\) (\d{4}-\d{4}) (Jean-loup Gailly and Mark Adler)", zlib_header.read_text(encoding="utf-8", errors="replace"))
    except OSError as e:
        fail(f"cannot read {zlib_header}: {e}")
    if not zlib:
        fail(f"cannot read zlib's copyright line from {zlib_header}")
    return (
        "### FreeType (Linux package)\n\n"
        f"freetype-sys {version} compiles the FreeType {ft_version} it bundles into the program\n"
        "when the build machine's own FreeType is older than it needs, as on the Ubuntu\n"
        "machine the Linux package is built on. FreeType is used under the FreeType License,\n"
        "and parts of it (the BDF and PCF drivers, the hash table) under MIT licences and The\n"
        "Open Group's; the texts are above, used by freetype-sys. As the FreeType License asks:\n\n"
        f"Portions of this software are copyright © {years.group(1)} The FreeType Project\n"
        "(www.freetype.org). All rights reserved.\n\n"
        "FreeType's gzip support includes parts of zlib (zlib License, Copyright (C)\n"
        f"{zlib.group(1)} {zlib.group(2)}).\n"
    )


def two_face_licences(path: pathlib.Path) -> list[tuple[int, str, str]]:
    """The syntax-definition licences in two-face's acknowledgements dump.

    The dump is syntect's format: zlib around bincode 1 (little-endian, u64
    lengths, u32 enum indices) of `Acknowledgements { for_syntaxes, for_themes }`,
    each a `Vec<License { ty, text, rel_path }>`.
    """
    try:
        data = zlib.decompress(path.read_bytes())
    except (OSError, zlib.error) as e:
        fail(f"cannot read {path}: {e}")
    pos = 0

    def take(fmt: str) -> int:
        nonlocal pos
        (value,) = struct.unpack_from(fmt, data, pos)
        pos += struct.calcsize(fmt)
        return value

    def string() -> str:
        nonlocal pos
        n = take("<Q")
        value = data[pos : pos + n].decode("utf-8")
        pos += n
        return value

    def licences() -> list[tuple[int, str, str]]:
        return [(take("<I"), string(), string()) for _ in range(take("<Q"))]

    try:
        syntaxes = licences()
        licences()  # themes: two-face's themes are not used, so not listed
    except (struct.error, UnicodeDecodeError) as e:
        fail(f"cannot decode {path} ({e}); two-face changed its format, update this script")
    if pos != len(data) or not syntaxes:
        fail(f"unexpected contents in {path}; two-face changed its format, update this script")
    for ty, _, rel in syntaxes:
        if ty >= len(TWO_FACE_LICENCES):
            fail(f"unknown licence kind {ty} for {rel} in {path}; update TWO_FACE_LICENCES")
    return syntaxes


def syntaxes_part(version: str, root: pathlib.Path) -> str:
    syntaxes = two_face_licences(root / "generated" / "acknowledgements_full.bin")
    # Each text once, in two-face's order, with every definition it covers.
    groups: dict[str, tuple[int, list[str]]] = {}
    for ty, text, rel in syntaxes:
        groups.setdefault(normalise(text), (ty, []))[1].append(rel)
    out = [
        "### Syntax definitions\n\n"
        f"neo-ui's code highlighting, which the gallery turns on, embeds the syntax definitions\n"
        f"collected by two-face {version}, most of them curated by the bat project\n"
        "(https://github.com/sharkdp/bat). Their licences follow, each text once with the\n"
        "definitions it covers. two-face's colour themes are not used and not included.\n"
    ]
    for text, (ty, paths) in groups.items():
        # `syntaxes/02_Extra/Crontab/cron_descriptor/LICENSE` is "Crontab/cron_descriptor".
        names = ", ".join("/".join(pathlib.PurePosixPath(p).parts[2:-1]) or p for p in paths)
        files = "\n".join(f"- `{p}`" for p in paths)
        out.append(f"\n#### {names} ({TWO_FACE_LICENCES[ty]})\n\n{files}\n\n{FENCE}text\n{text}{FENCE}\n")
    return "".join(out)


def main() -> None:
    if len(sys.argv) != 3:
        fail("usage: third-party-notices.py RAW.md OUT.md")
    raw, dest = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    text = normalise(raw.read_text(encoding="utf-8"))
    crates = listed_crates(text)
    dirs = crate_dirs()

    def root_of(name: str, version: str) -> pathlib.Path:
        root = dirs.get((name, version))
        if root is None:
            fail(f"cargo metadata does not know {name} {version}")
        return root

    parts = []
    if version := one_version(crates, "gpui-kit-assets"):
        parts.append(icons_part(version))
    if version := one_version(crates, "freetype-sys"):
        parts.append(freetype_part(version, root_of("freetype-sys", version)))
    if version := one_version(crates, "two-face"):
        parts.append(syntaxes_part(version, root_of("two-face", version)))
    if parts:
        text += (
            "\n## Bundled data and code\n\n"
            "Some of the crates above carry data or code from other projects, under notices of\n"
            "their own.\n\n" + "\n".join(parts)
        )
    dest.write_text(normalise(text), encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
