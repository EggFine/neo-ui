// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Dynamic Windows SDK `rc.exe` discovery without any hardcoded machine paths.
//!
//! Search order:
//! 1. Explicit `RC_EXE` environment variable
//! 2. `rc.exe` directly on `PATH`
//! 3. `WindowsSdkVerBinPath` environment variable (`<arch>/rc.exe` or direct)
//! 4. `WindowsSdkDir`, Windows Registry `KitsRoot10`, `ProgramFiles(x86)`/`ProgramFiles`,
//!    and Visual Studio `vswhere.exe` installation roots (newest SDK version first).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const ARCH_DIRS: [&str; 3] = ["x64", "arm64", "x86"];

/// Dynamically locates the Windows Resource Compiler (`rc.exe`), returning `None`
/// if no Windows SDK installation is found.
pub fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(explicit) = env::var("RC_EXE") {
        let candidate = PathBuf::from(explicit);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    if Command::new("rc.exe")
        .arg("/?")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
    {
        return Some(PathBuf::from("rc.exe"));
    }

    if let Ok(ver_bin) = env::var("WindowsSdkVerBinPath") {
        let base = PathBuf::from(ver_bin);
        for arch in ARCH_DIRS {
            let candidate = base.join(arch).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        let direct = base.join("rc.exe");
        if direct.is_file() {
            return Some(direct);
        }
    }

    let mut kits_roots: Vec<PathBuf> = Vec::new();
    if let Ok(sdk_dir) = env::var("WindowsSdkDir") {
        kits_roots.push(PathBuf::from(sdk_dir).join("bin"));
    }
    for root in query_registry_kits_roots() {
        kits_roots.push(root.join("bin"));
    }
    for pf_var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(pf) = env::var(pf_var) {
            kits_roots.push(
                PathBuf::from(pf)
                    .join("Windows Kits")
                    .join("10")
                    .join("bin"),
            );
        }
    }
    for vs_root in query_vswhere_roots() {
        kits_roots.push(vs_root.join("Windows Kits").join("10").join("bin"));
    }

    for kits_root in kits_roots {
        for arch in ARCH_DIRS {
            let direct = kits_root.join(arch).join("rc.exe");
            if direct.is_file() {
                return Some(direct);
            }
        }
        let Ok(entries) = fs::read_dir(&kits_root) else {
            continue;
        };
        let mut versions: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        for dir in versions.into_iter().rev() {
            for arch in ARCH_DIRS {
                let candidate = dir.join(arch).join("rc.exe");
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    None
}

fn query_registry_kits_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for key in [
        r"HKLM\SOFTWARE\Microsoft\Windows Kits\Installed Roots",
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows Kits\Installed Roots",
    ] {
        let Ok(output) = Command::new("reg")
            .args(["query", key, "/v", "KitsRoot10"])
            .output()
        else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if let Some((_, rhs)) = line.split_once("REG_SZ") {
                let value = rhs.trim();
                if !value.is_empty() {
                    let path = PathBuf::from(value);
                    if !roots.contains(&path) {
                        roots.push(path);
                    }
                }
            }
        }
    }
    roots
}

fn query_vswhere_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let Some(pf86) = env::var_os("ProgramFiles(x86)") else {
        return roots;
    };
    let vswhere = PathBuf::from(pf86)
        .join("Microsoft Visual Studio")
        .join("Installer")
        .join("vswhere.exe");
    if !vswhere.is_file() {
        return roots;
    }
    let Ok(output) = Command::new(vswhere)
        .args(["-latest", "-products", "*", "-property", "installationPath"])
        .output()
    else {
        return roots;
    };
    if output.status.success() {
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                roots.push(PathBuf::from(trimmed));
            }
        }
    }
    roots
}
