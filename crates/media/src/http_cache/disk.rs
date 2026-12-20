// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! SHA-256 keyed on-disk image byte cache persistence and oldest-first pruning.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use anyhow::{Context as _, Result};
use sha2::{Digest as _, Sha256};

pub(super) fn disk_path_for_key(dir: &Path, key: &str) -> PathBuf {
    let digest = hex::encode(Sha256::digest(key.as_bytes()));
    dir.join(format!("{digest}.img"))
}

pub(super) async fn read_disk_cache(dir: &Path, key: &str, max_bytes: usize) -> Option<Vec<u8>> {
    let path = disk_path_for_key(dir, key);
    let max_u64 = max_bytes as u64;
    let meta = tokio::fs::metadata(&path).await.ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > max_u64 {
        return None;
    }
    match tokio::fs::read(&path).await {
        Ok(bytes) if !bytes.is_empty() && bytes.len() <= max_bytes => Some(bytes),
        Ok(_) => None,
        Err(err) => {
            tracing::debug!("failed reading image disk cache {}: {err}", path.display());
            None
        }
    }
}

pub(super) async fn write_disk_cache(
    dir: &Path,
    key: &str,
    bytes: Arc<[u8]>,
    max_single_bytes: usize,
    seq_counter: &AtomicU64,
) {
    if bytes.is_empty() || bytes.len() > max_single_bytes {
        return;
    }
    let target = disk_path_for_key(dir, key);
    if let Err(err) = tokio::fs::create_dir_all(dir).await {
        tracing::warn!("failed to create image cache dir {}: {err}", dir.display());
        return;
    }
    let seq = seq_counter.fetch_add(1, Ordering::Relaxed);
    let tmp_path = dir.join(format!(".tmp.{}.{}.img", std::process::id(), seq));
    if let Err(err) = tokio::fs::write(&tmp_path, bytes.as_ref()).await {
        tracing::warn!(
            "failed writing temp image cache {}: {err}",
            tmp_path.display()
        );
        return;
    }
    if let Err(err) = replace_file_async(&tmp_path, &target).await {
        tracing::warn!(
            "failed committing image cache {} -> {}: {err}",
            tmp_path.display(),
            target.display()
        );
        if let Err(rm_err) = tokio::fs::remove_file(&tmp_path).await {
            tracing::debug!("failed cleaning temp file {}: {rm_err}", tmp_path.display());
        }
    }
}

async fn replace_file_async(tmp: &Path, target: &Path) -> std::io::Result<()> {
    match tokio::fs::rename(tmp, target).await {
        Ok(()) => Ok(()),
        Err(first_err) if cfg!(windows) => {
            if let Err(rm_err) = tokio::fs::remove_file(target).await
                && rm_err.kind() != std::io::ErrorKind::NotFound
            {
                tracing::debug!(
                    "failed removing existing cache target {}: {rm_err}",
                    target.display()
                );
            }
            tokio::fs::rename(tmp, target).await.or(Err(first_err))
        }
        Err(first_err) => Err(first_err),
    }
}

pub(super) fn prune_disk_dir_sync(dir: &Path, max_bytes: u64) -> Result<usize> {
    if !dir.is_dir() {
        return Ok(0);
    }
    let mut entries: Vec<(PathBuf, u64, SystemTime)> = Vec::new();
    let mut total: u64 = 0;
    for entry in std::fs::read_dir(dir).with_context(|| format!("read_dir {}", dir.display()))? {
        let Ok(entry) = entry else {
            continue;
        };
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("img") {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        let len = meta.len();
        let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        total = total.saturating_add(len);
        entries.push((path, len, mtime));
    }
    if total <= max_bytes {
        return Ok(0);
    }
    entries.sort_by_key(|(_, _, mtime)| *mtime);
    let mut removed = 0usize;
    for (path, len, _) in entries {
        if total <= max_bytes {
            break;
        }
        match std::fs::remove_file(&path) {
            Ok(()) => {
                total = total.saturating_sub(len);
                removed += 1;
            }
            Err(err) => {
                tracing::warn!("failed pruning cached image {}: {err}", path.display());
            }
        }
    }
    Ok(removed)
}
