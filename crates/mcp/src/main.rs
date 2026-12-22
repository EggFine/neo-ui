// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! `neo-ui-mcp`: the MCP server (`serve`, the default) and the generator of
//! the catalog it serves (`generate`).
//!
//!   neo-ui-mcp [serve]
//!   neo-ui-mcp generate [--check] [--root PATH]

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use neo_ui_mcp::generate;

const USAGE: &str = "\
neo-ui-mcp: neo-ui's API for AI coding assistants

Usage:
  neo-ui-mcp [serve]                      Serve the catalog over MCP on stdin and stdout
  neo-ui-mcp generate [--root PATH]       Write ai/catalog.json, skills/neo-ui/ and llms*.txt
  neo-ui-mcp generate --check [--root PATH]
                                          Exit 1, listing what is stale, if any file differs

--root is the neo-ui checkout to read (default: the one this binary was built from,
else the current directory).";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("serve") => match neo_ui_mcp::server::serve_stdio() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("neo-ui-mcp: {err:#}");
                ExitCode::FAILURE
            }
        },
        Some("generate") => generate_command(&args[1..]),
        Some("--version" | "-V") => {
            println!("neo-ui-mcp {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--help" | "-h" | "help") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("neo-ui-mcp: unknown command `{other}`\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn generate_command(args: &[String]) -> ExitCode {
    let mut check = false;
    let mut root: Option<PathBuf> = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--check" => check = true,
            "--root" => match rest.next() {
                Some(path) => root = Some(PathBuf::from(path)),
                None => {
                    eprintln!("neo-ui-mcp: --root needs a path");
                    return ExitCode::from(2);
                }
            },
            other => match other.strip_prefix("--root=") {
                Some(path) => root = Some(PathBuf::from(path)),
                None => {
                    eprintln!("neo-ui-mcp: unknown option `{other}`\n\n{USAGE}");
                    return ExitCode::from(2);
                }
            },
        }
    }
    let root = root.unwrap_or_else(default_root);
    match run_generate(&root, check) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("neo-ui-mcp: {err:#}");
            ExitCode::FAILURE
        }
    }
}

/// The checkout this binary was built from, if it is still there; else the
/// current directory.
fn default_root() -> PathBuf {
    let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    if built
        .join("crates")
        .join("ui")
        .join("src")
        .join("lib.rs")
        .is_file()
    {
        built.canonicalize().unwrap_or(built)
    } else {
        PathBuf::from(".")
    }
}

fn run_generate(root: &Path, check: bool) -> anyhow::Result<ExitCode> {
    let catalog = generate::build(root)?;
    let files = generate::outputs(root, &catalog)?;
    if check {
        let drift = generate::check(root, &files);
        if drift.stale.is_empty() {
            println!(
                "neo-ui-mcp: {} files are up to date ({} items, {} samples, {} tokens, {} guides)",
                files.len(),
                catalog.items.len(),
                catalog.samples.len(),
                catalog.tokens.len(),
                catalog.guides.len()
            );
            return Ok(ExitCode::SUCCESS);
        }
        eprintln!(
            "neo-ui-mcp: {} generated file(s) differ from the source:",
            drift.stale.len()
        );
        for line in &drift.stale {
            eprintln!("  {line}");
        }
        eprintln!("Run `cargo run -p neo-ui-mcp -- generate` and commit what it writes.");
        return Ok(ExitCode::FAILURE);
    }
    let written = generate::write(root, &files)?;
    println!(
        "neo-ui-mcp: {} items, {} samples, {} tokens, {} guides; {} file(s) written",
        catalog.items.len(),
        catalog.samples.len(),
        catalog.tokens.len(),
        catalog.guides.len(),
        written.len()
    );
    for rel in written {
        println!("  {rel}");
    }
    Ok(ExitCode::SUCCESS)
}
