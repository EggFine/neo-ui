// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! SSRF-safe, proxy-aware, runtime-reconfigurable HTTP image cache with
//! bounded memory LRU, optional disk cache, negative failure TTL, in-flight
//! download coalescing, and integrated [`StaleImageQueue`] GPU VRAM cleanup.

mod disk;
mod ssrf;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use gpui_kit::{RenderImage, Window};
use parking_lot::{Mutex, RwLock};
use reqwest::Client;
use tokio::sync::{Semaphore, watch};
use url::Url;

use crate::lru::BoundedLru;
use crate::raster::{
    CardBannerStyle, MAX_ICON_EDGE_PX, decode_icon_render_image, looks_like_markup,
    looks_like_svg_url, rasterize_card_banner, rasterize_card_halo,
};
use crate::stale::{DEFAULT_STALE_QUEUE_CAP, StaleImageQueue};

pub use ssrf::{
    MAX_REMOTE_IMAGE_URL_LEN, ReadBoundedError, SsrfResolver, UrlPolicy, UrlValidationError,
    build_http_client, is_forbidden_ip, read_stream_bounded, ssrf_redirect_policy,
    validate_remote_image_url, validate_remote_image_url_with_policy, validate_resolved_host,
};

/// Configuration for [`HttpImageCache`].
#[derive(Debug, Clone)]
pub struct HttpImageCacheConfig {
    pub url_policy: UrlPolicy,
    pub validate_dns_ips: bool,
    pub disk_cache_dir: Option<PathBuf>,
    pub max_disk_cache_bytes: u64,
    pub max_memory_byte_entries: usize,
    pub max_memory_bytes: usize,
    pub max_single_cache_bytes: usize,
    pub max_download_bytes: usize,
    pub max_icon_entries: usize,
    pub max_halo_entries: usize,
    pub max_banner_entries: usize,
    pub max_failed_entries: usize,
    pub failed_ttl: Duration,
    pub request_timeout: Duration,
    pub max_concurrent_fetches: usize,
    pub max_concurrent_decodes: usize,
    pub max_redirect_hops: usize,
    pub max_icon_edge_px: u32,
    pub stale_queue_cap: usize,
}

impl Default for HttpImageCacheConfig {
    fn default() -> Self {
        Self {
            url_policy: UrlPolicy::standard(),
            validate_dns_ips: true,
            disk_cache_dir: None,
            max_disk_cache_bytes: 128 * 1024 * 1024,
            max_memory_byte_entries: 256,
            max_memory_bytes: 32 * 1024 * 1024,
            max_single_cache_bytes: 8 * 1024 * 1024,
            max_download_bytes: 16 * 1024 * 1024,
            max_icon_entries: 256,
            max_halo_entries: 128,
            max_banner_entries: 96,
            max_failed_entries: 256,
            failed_ttl: Duration::from_secs(60),
            request_timeout: Duration::from_secs(25),
            max_concurrent_fetches: 16,
            max_concurrent_decodes: 6,
            max_redirect_hops: 4,
            max_icon_edge_px: MAX_ICON_EDGE_PX,
            stale_queue_cap: DEFAULT_STALE_QUEUE_CAP,
        }
    }
}

type InFlightBytes = Option<Option<Arc<[u8]>>>;

#[derive(Clone, Copy)]
enum RasterTarget {
    Icon,
    Halo,
    Banner(CardBannerStyle),
}

impl RasterTarget {
    fn job_key(self, key: &str) -> String {
        match self {
            Self::Icon => format!("icon|{key}"),
            Self::Halo => format!("halo|{key}"),
            Self::Banner(style) => format!("banner-{}|{key}", style.cache_tag()),
        }
    }

    fn lookup(self, inner: &HttpImageCacheInner, key: &str) -> Option<Arc<RenderImage>> {
        match self {
            Self::Icon => inner.icons.lock().get(key).cloned(),
            Self::Halo => inner.halos.lock().get(key).cloned(),
            Self::Banner(style) => inner.banners.lock().get(&(key.to_string(), style)).cloned(),
        }
    }

    fn decode(self, bytes: &[u8], max_icon_edge: u32) -> Option<Arc<RenderImage>> {
        match self {
            Self::Icon => decode_icon_render_image(bytes, max_icon_edge),
            Self::Halo => rasterize_card_halo(bytes),
            Self::Banner(style) => rasterize_card_banner(bytes, style),
        }
    }

    fn insert(self, inner: &HttpImageCacheInner, key: String, img: Arc<RenderImage>) {
        match self {
            Self::Icon => {
                let evicted = inner.icons.lock().put(key, img);
                inner.stale.enqueue_many(evicted.into_iter().map(|(_, v)| v));
            }
            Self::Halo => {
                let evicted = inner.halos.lock().put(key, img);
                inner.stale.enqueue_many(evicted.into_iter().map(|(_, v)| v));
            }
            Self::Banner(style) => {
                let evicted = inner.banners.lock().put((key, style), img);
                inner.stale.enqueue_many(evicted.into_iter().map(|(_, v)| v));
            }
        }
    }
}

struct HttpImageCacheInner {
    config: HttpImageCacheConfig,
    client: RwLock<Client>,
    uses_proxy: AtomicBool,
    bytes: Mutex<BoundedLru<String, Arc<[u8]>>>,
    icons: Mutex<BoundedLru<String, Arc<RenderImage>>>,
    halos: Mutex<BoundedLru<String, Arc<RenderImage>>>,
    banners: Mutex<BoundedLru<(String, CardBannerStyle), Arc<RenderImage>>>,
    failed: Mutex<BoundedLru<String, Instant>>,
    in_flight: Mutex<HashMap<String, watch::Receiver<InFlightBytes>>>,
    stale: StaleImageQueue,
    fetch_permits: Arc<Semaphore>,
    decode_permits: Arc<Semaphore>,
    generation: AtomicU64,
    disk_write_seq: AtomicU64,
}

struct InFlightGuard {
    inner: Arc<HttpImageCacheInner>,
    key: String,
    tx: Option<watch::Sender<InFlightBytes>>,
}

impl InFlightGuard {
    fn finish(mut self, result: Option<Arc<[u8]>>) {
        self.inner.in_flight.lock().remove(&self.key);
        if let Some(tx) = self.tx.take() {
            let _ = tx.send(Some(result));
        }
    }
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        if self.tx.is_some() {
            self.inner.in_flight.lock().remove(&self.key);
            self.tx.take();
        }
    }
}

/// Unified SSRF-safe, proxy-aware, runtime-reconfigurable HTTP image & raster cache.
#[derive(Clone)]
pub struct HttpImageCache {
    inner: Arc<HttpImageCacheInner>,
}

impl HttpImageCache {
    /// Creates a new cache using a caller-supplied (e.g. proxy-configured) `reqwest::Client`.
    pub fn new(client: Client, config: HttpImageCacheConfig) -> Self {
        let bytes = BoundedLru::with_byte_budget(
            config.max_memory_byte_entries,
            config.max_memory_bytes,
        )
        .with_max_entry_bytes(config.max_single_cache_bytes);
        let stale = StaleImageQueue::with_capacity(config.stale_queue_cap);
        let fetch_permits = Arc::new(Semaphore::new(config.max_concurrent_fetches.max(1)));
        let decode_permits = Arc::new(Semaphore::new(config.max_concurrent_decodes.max(1)));

        Self {
            inner: Arc::new(HttpImageCacheInner {
                icons: Mutex::new(BoundedLru::new(config.max_icon_entries)),
                halos: Mutex::new(BoundedLru::new(config.max_halo_entries)),
                banners: Mutex::new(BoundedLru::new(config.max_banner_entries)),
                failed: Mutex::new(BoundedLru::new(config.max_failed_entries)),
                bytes: Mutex::new(bytes),
                in_flight: Mutex::new(HashMap::new()),
                client: RwLock::new(client),
                uses_proxy: AtomicBool::new(false),
                stale,
                fetch_permits,
                decode_permits,
                generation: AtomicU64::new(0),
                disk_write_seq: AtomicU64::new(0),
                config,
            }),
        }
    }

    /// Creates a new cache with a default SSRF-hardened direct HTTP client.
    pub fn with_default_client(user_agent: &str, config: HttpImageCacheConfig) -> Result<Self> {
        let client = build_http_client(
            user_agent,
            config.request_timeout,
            config.url_policy,
            config.max_redirect_hops,
        )?;
        Ok(Self::new(client, config))
    }

    /// Clones the currently active `reqwest::Client`.
    pub fn http_client(&self) -> Client {
        self.inner.client.read().clone()
    }

    /// Hot-swaps the underlying HTTP client at runtime and clears the negative
    /// failure cache so previously unreachable URLs retry immediately.
    pub fn reconfigure_client(&self, client: Client) {
        *self.inner.client.write() = client;
        self.clear_failed();
    }

    /// Hot-swaps the HTTP client and records whether requests traverse a proxy
    /// (when `uses_proxy` is `true`, local pre-connect DNS IP checks are skipped so
    /// fake-IP / proxy-side DNS configurations work cleanly).
    pub fn reconfigure_client_with_proxy(&self, client: Client, uses_proxy: bool) {
        *self.inner.client.write() = client;
        self.inner.uses_proxy.store(uses_proxy, Ordering::Release);
        self.clear_failed();
    }

    /// Returns whether this cache is currently marked as routing through a proxy.
    pub fn uses_proxy(&self) -> bool {
        self.inner.uses_proxy.load(Ordering::Acquire)
    }

    /// Returns this cache's URL validation policy.
    pub fn url_policy(&self) -> UrlPolicy {
        self.inner.config.url_policy
    }

    /// Validates `raw_url` using this cache's configured [`UrlPolicy`].
    pub fn validate_url(&self, raw_url: &str) -> Result<Url, UrlValidationError> {
        validate_remote_image_url_with_policy(raw_url, self.inner.config.url_policy)
    }

    /// Monotonic counter bumped whenever a new rendered image enters a cache.
    pub fn generation(&self) -> u64 {
        self.inner.generation.load(Ordering::Acquire)
    }

    /// Accesses the integrated [`StaleImageQueue`] receiving evicted GPU textures.
    pub fn stale_queue(&self) -> &StaleImageQueue {
        &self.inner.stale
    }

    /// Partitions evicted GPU textures into sole-owner handles ready to drop,
    /// re-queueing shared handles (`Arc::strong_count > 1`).
    pub fn take_evicted_for_drop(&self) -> Vec<Arc<RenderImage>> {
        self.inner.stale.take_ready_for_drop()
    }

    /// Releases ready evicted GPU textures into `window`, re-queueing shared handles.
    pub fn drop_evicted_images(&self, window: &mut Window) -> usize {
        self.inner.stale.drain_into_window(window)
    }

    /// Returns `true` if `key` is within its negative failure cooldown window.
    pub fn is_failed(&self, key: &str) -> bool {
        self.is_failed_at(key, Instant::now())
    }

    fn is_failed_at(&self, key: &str, now: Instant) -> bool {
        let mut failed = self.inner.failed.lock();
        let Some(&recorded_at) = failed.peek(key) else {
            return false;
        };
        if now.saturating_duration_since(recorded_at) >= self.inner.config.failed_ttl {
            failed.remove(key);
            false
        } else {
            true
        }
    }

    /// Records a negative-cache failure timestamp for `key`.
    pub fn record_failed(&self, key: impl Into<String>) {
        self.record_failed_at(key.into(), Instant::now());
    }

    fn record_failed_at(&self, key: String, now: Instant) {
        let _ = self.inner.failed.lock().put(key, now);
    }

    /// Clears all negative-cached URL failures.
    pub fn clear_failed(&self) {
        let _ = self.inner.failed.lock().clear();
    }

    /// Pure in-memory byte-cache lookup (promotes on hit).
    pub fn cached_bytes(&self, url: &str) -> Option<Arc<[u8]>> {
        self.inner.bytes.lock().get(url).cloned()
    }

    /// Inserts raw bytes into the memory byte cache and removes any negative-cache entry.
    pub fn insert_bytes(&self, url: String, bytes: Arc<[u8]>) {
        self.inner.failed.lock().remove(&url);
        if bytes.is_empty() {
            return;
        }
        let weight = bytes.len();
        let _ = self.inner.bytes.lock().put_with_bytes(url, bytes, weight);
    }

    /// Pure synchronous lookup for a cached icon [`RenderImage`].
    pub fn cached_icon(&self, url: &str) -> Option<Arc<RenderImage>> {
        let key = self.validate_url(url).ok()?.to_string();
        RasterTarget::Icon.lookup(&self.inner, &key)
    }

    /// Pure synchronous lookup for a cached `96x96` halo [`RenderImage`].
    pub fn cached_halo(&self, url: &str) -> Option<Arc<RenderImage>> {
        let key = self.validate_url(url).ok()?.to_string();
        RasterTarget::Halo.lookup(&self.inner, &key)
    }

    /// Pure synchronous lookup for a cached banner [`RenderImage`].
    pub fn cached_banner(&self, url: &str, style: CardBannerStyle) -> Option<Arc<RenderImage>> {
        let key = self.validate_url(url).ok()?.to_string();
        RasterTarget::Banner(style).lookup(&self.inner, &key)
    }

    /// Inserts a pre-decoded icon directly into the icon LRU, queueing any evicted handle.
    pub fn insert_icon(&self, url: &str, image: Arc<RenderImage>) -> bool {
        let Ok(parsed) = self.validate_url(url) else {
            return false;
        };
        let key = parsed.to_string();
        self.inner.failed.lock().remove(&key);
        RasterTarget::Icon.insert(&self.inner, key, image);
        self.inner.generation.fetch_add(1, Ordering::Release);
        true
    }

    /// Evicts a cached icon and queues its GPU texture for release.
    pub fn evict_icon(&self, url: &str) {
        if let Ok(parsed) = self.validate_url(url)
            && let Some(img) = self.inner.icons.lock().remove(parsed.as_str())
        {
            self.inner.stale.enqueue(img);
        }
    }

    /// Evicts a cached halo and queues its GPU texture for release.
    pub fn evict_halo(&self, url: &str) {
        if let Ok(parsed) = self.validate_url(url)
            && let Some(img) = self.inner.halos.lock().remove(parsed.as_str())
        {
            self.inner.stale.enqueue(img);
        }
    }

    /// Evicts a cached banner and queues its GPU texture for release.
    pub fn evict_banner(&self, url: &str, style: CardBannerStyle) {
        if let Ok(parsed) = self.validate_url(url)
            && let Some(img) = self
                .inner
                .banners
                .lock()
                .remove(&(parsed.to_string(), style))
        {
            self.inner.stale.enqueue(img);
        }
    }

    /// Moves all cached icon, halo, and banner [`RenderImage`]s into [`Self::stale_queue`].
    pub fn clear_render_caches(&self) {
        let mut evicted = Vec::new();
        evicted.extend(self.inner.icons.lock().clear().into_iter().map(|(_, v)| v));
        evicted.extend(self.inner.halos.lock().clear().into_iter().map(|(_, v)| v));
        evicted.extend(self.inner.banners.lock().clear().into_iter().map(|(_, v)| v));
        self.inner.stale.enqueue_many(evicted);
    }

    /// Clears all rendered GPU caches (enqueueing them for drop), memory byte cache, and failures.
    pub fn clear_all(&self) {
        self.clear_render_caches();
        let _ = self.inner.bytes.lock().clear();
        self.clear_failed();
    }

    /// Fetches validated image bytes for `raw_url` with memory LRU, optional disk
    /// cache, negative-failure cooldown, and concurrent in-flight coalescing.
    pub async fn fetch_bytes(&self, raw_url: &str) -> Option<Arc<[u8]>> {
        let parsed = self.validate_url(raw_url).ok()?;
        let key = parsed.to_string();
        if looks_like_svg_url(&key) {
            return None;
        }

        loop {
            if let Some(hit) = self.cached_bytes(&key) {
                return Some(hit);
            }
            if self.is_failed(&key) {
                return None;
            }

            let slot = {
                let mut in_flight = self.inner.in_flight.lock();
                if let Some(rx) = in_flight.get(&key) {
                    Err(rx.clone())
                } else {
                    let (tx, rx) = watch::channel(None);
                    in_flight.insert(key.clone(), rx);
                    Ok(InFlightGuard {
                        inner: Arc::clone(&self.inner),
                        key: key.clone(),
                        tx: Some(tx),
                    })
                }
            };

            match slot {
                Err(mut rx) => match rx.wait_for(Option::is_some).await {
                    Ok(done) => return done.as_ref().and_then(Clone::clone),
                    Err(_) => continue,
                },
                Ok(guard) => {
                    let result = self.fetch_bytes_as_leader(&parsed, &key).await;
                    guard.finish(result.clone());
                    return result;
                }
            }
        }
    }

    async fn fetch_bytes_as_leader(&self, parsed: &Url, key: &str) -> Option<Arc<[u8]>> {
        if let Some(dir) = self.inner.config.disk_cache_dir.as_deref()
            && let Some(disk_bytes) =
                disk::read_disk_cache(dir, key, self.inner.config.max_single_cache_bytes).await
        {
            let shared: Arc<[u8]> = disk_bytes.into();
            self.insert_bytes(key.to_string(), Arc::clone(&shared));
            return Some(shared);
        }

        let downloaded = self.download_validated(parsed).await;
        match downloaded {
            Some(raw) if !raw.is_empty() && !looks_like_markup(&raw) => {
                let shared: Arc<[u8]> = raw.into();
                self.insert_bytes(key.to_string(), Arc::clone(&shared));
                if let Some(dir) = self.inner.config.disk_cache_dir.as_deref() {
                    disk::write_disk_cache(
                        dir,
                        key,
                        Arc::clone(&shared),
                        self.inner.config.max_single_cache_bytes,
                        &self.inner.disk_write_seq,
                    )
                    .await;
                }
                Some(shared)
            }
            _ => {
                self.record_failed(key.to_string());
                None
            }
        }
    }

    async fn download_validated(&self, parsed: &Url) -> Option<Vec<u8>> {
        if self.inner.config.validate_dns_ips
            && !self.uses_proxy()
            && let Err(err) = validate_resolved_host(parsed).await
        {
            tracing::debug!("SSRF DNS validation rejected {}: {err}", parsed);
            return None;
        }

        let _permit = self.inner.fetch_permits.clone().acquire_owned().await.ok()?;
        let resp = match self
            .http_client()
            .get(parsed.as_str())
            .timeout(self.inner.config.request_timeout)
            .send()
            .await
        {
            Ok(resp) => resp,
            Err(err) => {
                tracing::debug!("image fetch failed for {}: {err}", parsed);
                return None;
            }
        };

        if !resp.status().is_success() {
            return None;
        }
        if validate_remote_image_url_with_policy(resp.url().as_str(), self.inner.config.url_policy)
            .is_err()
        {
            tracing::warn!("blocked post-redirect SSRF target: {}", resp.url());
            return None;
        }
        if self.inner.config.validate_dns_ips
            && !self.uses_proxy()
            && let Some(remote) = resp.remote_addr()
            && is_forbidden_ip(remote.ip())
        {
            tracing::warn!("blocked connection to forbidden IP {}", remote.ip());
            return None;
        }

        let content_len = resp.content_length();
        match read_stream_bounded(
            resp.bytes_stream(),
            content_len,
            self.inner.config.max_download_bytes,
        )
        .await
        {
            Ok(bytes) if !bytes.is_empty() => Some(bytes),
            Ok(_) => None,
            Err(err) => {
                tracing::debug!("bounded image read rejected {}: {err}", parsed);
                None
            }
        }
    }

    /// Fetches and decodes a bounded icon [`RenderImage`] for `url`.
    pub async fn fetch_icon(&self, url: &str) -> Option<Arc<RenderImage>> {
        self.fetch_raster(url, RasterTarget::Icon).await
    }

    /// Fetches and rasterizes a `96x96` ambient Gaussian halo [`RenderImage`] for `url`.
    pub async fn fetch_halo(&self, url: &str) -> Option<Arc<RenderImage>> {
        self.fetch_raster(url, RasterTarget::Halo).await
    }

    /// Fetches and rasterizes a Discover card banner [`RenderImage`] in `style` for `url`.
    pub async fn fetch_banner(&self, url: &str, style: CardBannerStyle) -> Option<Arc<RenderImage>> {
        self.fetch_raster(url, RasterTarget::Banner(style)).await
    }

    async fn fetch_raster(&self, url: &str, target: RasterTarget) -> Option<Arc<RenderImage>> {
        let parsed = self.validate_url(url).ok()?;
        let key = parsed.to_string();
        if let Some(hit) = target.lookup(&self.inner, &key) {
            return Some(hit);
        }
        let job_key = target.job_key(&key);
        if self.is_failed(&job_key) {
            return None;
        }
        let bytes = self.fetch_bytes(&key).await?;
        let _permit = self.inner.decode_permits.clone().acquire_owned().await.ok()?;
        if let Some(hit) = target.lookup(&self.inner, &key) {
            return Some(hit);
        }
        let max_edge = self.inner.config.max_icon_edge_px;
        let decoded = tokio::task::spawn_blocking(move || target.decode(&bytes, max_edge))
            .await
            .ok()
            .flatten();
        match decoded {
            Some(img) => {
                target.insert(&self.inner, key, Arc::clone(&img));
                self.inner.generation.fetch_add(1, Ordering::Release);
                Some(img)
            }
            None => {
                self.record_failed(job_key);
                None
            }
        }
    }

    /// Prunes oldest cached `.img` files when disk cache exceeds `max_disk_cache_bytes`.
    /// Returns the number of files deleted.
    pub async fn prune_disk_cache(&self) -> Result<usize> {
        let Some(dir) = self.inner.config.disk_cache_dir.clone() else {
            return Ok(0);
        };
        let budget = self.inner.config.max_disk_cache_bytes;
        tokio::task::spawn_blocking(move || disk::prune_disk_dir_sync(&dir, budget))
            .await
            .context("disk cache prune task failed")?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_reconfigure_swaps_client_and_clears_negative_cache() {
        let cache = HttpImageCache::with_default_client("NeoCraftTest/1.0", Default::default())
            .expect("build default cache");
        let url = "https://cdn.example.com/data/retry/icon.png";
        let t0 = Instant::now();
        cache.record_failed_at(url.to_string(), t0);
        assert!(cache.is_failed_at(url, t0 + Duration::from_secs(5)));
        assert!(!cache.is_failed_at(url, t0 + cache.inner.config.failed_ttl));

        cache.record_failed(url);
        assert!(cache.is_failed(url));
        assert!(!cache.uses_proxy());

        let proxy_client = Client::builder().no_proxy().build().expect("proxy client");
        cache.reconfigure_client_with_proxy(proxy_client, true);
        assert!(cache.uses_proxy());
        assert!(
            !cache.is_failed(url),
            "reconfigure_client must clear negative cache immediately"
        );
    }

    #[test]
    fn stale_queue_receives_evicted_icons_on_lru_overflow_and_clear() {
        let cfg = HttpImageCacheConfig {
            max_icon_entries: 1,
            ..HttpImageCacheConfig::default()
        };
        let cache = HttpImageCache::with_default_client("NeoCraftTest/1.0", cfg).expect("cache");
        let img1 = Arc::new(RenderImage::new(Vec::new()));
        let img2 = Arc::new(RenderImage::new(Vec::new()));
        let external_hold = Arc::clone(&img1);

        assert!(cache.insert_icon("https://cdn.example.com/a.png", img1));
        assert!(cache.insert_icon("https://cdn.example.com/b.png", img2));

        assert!(cache.take_evicted_for_drop().is_empty());
        assert_eq!(cache.stale_queue().len(), 1);

        drop(external_hold);
        let ready = cache.take_evicted_for_drop();
        assert_eq!(ready.len(), 1);
        assert_eq!(Arc::strong_count(&ready[0]), 1);

        cache.clear_all();
        assert_eq!(cache.take_evicted_for_drop().len(), 1);
    }
}
