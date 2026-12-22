#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
# Licensed under GPL-3.0; see LICENSE.
#
# Regenerates THIRD-PARTY-NOTICES.md, the licence notices of the crates (and the
# data they bundle) in neo-ui Gallery's program, which the release packages ship.
#
#   scripts/third-party-notices.sh          write THIRD-PARTY-NOTICES.md
#   scripts/third-party-notices.sh --check  fail if it is out of date (CI does this)
#
# Needs cargo-about at exactly CARGO_ABOUT_VERSION (CI installs this version
# too, reading it from here) and Python 3. It reads `cargo metadata`, so the
# crates' sources are downloaded the first time; it builds nothing.
set -euo pipefail

CARGO_ABOUT_VERSION=0.9.3

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
out=THIRD-PARTY-NOTICES.md

check=false
case "${1:-}" in
  "") ;;
  --check) check=true ;;
  *)
    echo "usage: scripts/third-party-notices.sh [--check]" >&2
    exit 2
    ;;
esac

have=$(cargo about --version 2>/dev/null || true)
if [ "$have" != "cargo-about $CARGO_ABOUT_VERSION" ]; then
  echo "error: this needs cargo-about $CARGO_ABOUT_VERSION; found: ${have:-none}. Install it with" >&2
  echo "  cargo install cargo-about --locked --features cli --version $CARGO_ABOUT_VERSION" >&2
  exit 1
fi

python=$(command -v python3 || command -v python || true)
if [ -z "$python" ]; then
  echo "error: this needs Python 3 (python3 or python on PATH)" >&2
  exit 1
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# cargo-about colours its log whatever --color says; the colour is taken out.
esc=$(printf '\033')

# The gallery with the features it is released with (its defaults), for the
# targets about.toml names.
if ! cargo about -L warn --color never generate --locked --fail \
  --manifest-path crates/gallery/Cargo.toml --config about.toml \
  --output-file "$tmp/raw.md" about.hbs 2>"$tmp/log"; then
  sed "s/${esc}\[[0-9;]*m//g" "$tmp/log" >&2
  echo "error: cargo-about failed (above)" >&2
  exit 1
fi
# A warning means a clarification in about.toml no longer matches its crate
# (a changed licence file, or a crate that left the build): fix about.toml.
sed "s/${esc}\[[0-9;]*m//g" "$tmp/log" >"$tmp/log.txt"
if grep -Eq '\[(WARN|ERROR)\]|^(warning|error)[:[]' "$tmp/log.txt"; then
  cat "$tmp/log.txt" >&2
  echo "error: cargo-about warned (above); update about.toml, see CONTRIBUTING.md" >&2
  exit 1
fi

"$python" scripts/third-party-notices.py "$tmp/raw.md" "$tmp/notices.md"

if $check; then
  if ! cmp -s "$tmp/notices.md" "$out"; then
    diff -u "$out" "$tmp/notices.md" | head -n 100 >&2 || true
    echo "error: $out is out of date; run scripts/third-party-notices.sh and commit the result" >&2
    exit 1
  fi
  echo "$out is up to date"
else
  cp "$tmp/notices.md" "$out"
  echo "wrote $out ($(wc -c <"$out" | tr -d ' ') bytes)"
fi
