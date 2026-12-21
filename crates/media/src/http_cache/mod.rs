// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! SSRF-safe, proxy-aware, runtime-reconfigurable HTTP image cache with
//! bounded memory LRU, optional disk cache, negative failure TTL, in-flight
//! download coalescing, and integrated [`StaleImageQueue`] GPU VRAM cleanup.

mod disk;
mod ssrf;

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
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
///
/// Start from [`HttpImageCacheConfig::default`] and set the fields that
/// differ:
///
/// ```
/// # use neo_media::HttpImageCacheConfig;
/// let mut config = HttpImageCacheConfig::default();
/// config.disk_cache_dir = Some(std::env::temp_dir().join("images"));
/// config.max_concurrent_fetches = 4;
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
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
    /// How many requests one fetch may make, the first one included, so it
    /// follows at most one fewer redirects (as [`ssrf_redirect_policy`] counts).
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

/// Where the active client came from, which decides what the cache checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClientKind {
    /// Built by [`HttpImageCache::with_default_client`]: its [`SsrfResolver`]
    /// refuses a forbidden address before any connection it makes itself.
    Own,
    /// Passed in, with a resolver, proxy and redirect policy the cache can't see.
    Supplied,
}

/// The client downloads use, and where it came from.
struct ActiveClient {
    client: Client,
    kind: ClientKind,
}

/// How the cache looks a host up for its check before each request.
enum HostLookup {
    /// The system's resolver, through [`validate_resolved_host`].
    System,
    /// Fixed answers, for tests on a machine with no DNS.
    #[cfg(test)]
    Fixed(HashMap<String, Vec<IpAddr>>),
}

impl HostLookup {
    /// Refuses `url` if its host resolves to any forbidden address.
    async fn check(&self, url: &Url) -> Result<(), UrlValidationError> {
        match self {
            Self::System => validate_resolved_host(url).await.map(drop),
            #[cfg(test)]
            Self::Fixed(answers) => {
                let ips = match url.host() {
                    Some(url::Host::Domain(name)) => answers.get(name).cloned().unwrap_or_default(),
                    Some(url::Host::Ipv4(ip)) => vec![IpAddr::V4(ip)],
                    Some(url::Host::Ipv6(ip)) => vec![IpAddr::V6(ip)],
                    None => return Err(UrlValidationError::MissingHost),
                };
                let port = url.port_or_known_default().unwrap_or(443);
                ssrf::allowed_addrs(ips.into_iter().map(|ip| SocketAddr::new(ip, port))).map(drop)
            }
        }
    }
}

/// The forbidden address a response came from, when that tells anything
/// about where the request went.
///
/// The cache's own client needs no such check: its [`SsrfResolver`] refuses a
/// forbidden address before connecting. A client passed in may lack that
/// resolver, so its connection is checked after the fact, but only one that
/// went straight to the target. A connection through a proxy ends at the
/// proxy, often on a loopback or LAN address, and says nothing about the
/// target. A straight one uses the target's port, as DNS answers carry none,
/// so a connection on another port went to a proxy. (So does one that a
/// resolver or `ClientBuilder::resolve` override of the caller's sends to a
/// port of its own.) A proxy on the target's own port still trips the
/// check: mark such a client with
/// [`HttpImageCache::reconfigure_client_with_proxy`].
fn forbidden_remote(kind: ClientKind, remote: Option<SocketAddr>, target: &Url) -> Option<IpAddr> {
    let remote = remote.filter(|_| kind == ClientKind::Supplied)?;
    let straight = target.port_or_known_default() == Some(remote.port());
    (straight && is_forbidden_ip(remote.ip())).then_some(remote.ip())
}

/// Where a redirect sends a GET on to: `None` for a response that is no
/// redirect a client follows, or has no usable `Location`.
fn redirect_location(resp: &reqwest::Response) -> Option<Url> {
    use reqwest::StatusCode;
    let follows = [
        StatusCode::MOVED_PERMANENTLY,
        StatusCode::FOUND,
        StatusCode::SEE_OTHER,
        StatusCode::TEMPORARY_REDIRECT,
        StatusCode::PERMANENT_REDIRECT,
    ];
    if !follows.contains(&resp.status()) {
        return None;
    }
    let location = resp
        .headers()
        .get(reqwest::header::LOCATION)?
        .to_str()
        .ok()?;
    resp.url().join(location).ok()
}

struct HttpImageCacheInner {
    config: HttpImageCacheConfig,
    client: RwLock<ActiveClient>,
    lookup: HostLookup,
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
    ///
    /// The cache follows redirects itself, so that it can check each hop
    /// before requesting it: its URL, and where its name resolves unless DNS
    /// checks are off or the client [is marked as using a
    /// proxy](Self::reconfigure_client_with_proxy). It gets each redirect from
    /// a client built with [`ssrf_redirect_policy`] or
    /// `reqwest::redirect::Policy::none()`. A client with another redirect
    /// policy follows redirects itself, with none of those checks; the cache
    /// can then only check where it ended up.
    ///
    /// While DNS checks are on, the cache also refuses a response that came
    /// straight from a forbidden address, as one can when a name's DNS answer
    /// changes between the cache's lookup and the client's. A connection
    /// through a proxy ends at the proxy, so the cache judges only one on the
    /// target's own port (80 or 443 unless the URL names one): through a
    /// proxy on a loopback or LAN address that listens on that port, every
    /// image is refused unless the client is marked as using a proxy.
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
                client: RwLock::new(ActiveClient {
                    client,
                    kind: ClientKind::Supplied,
                }),
                lookup: HostLookup::System,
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

    /// Creates a new cache with a default SSRF-hardened HTTP client ([`build_http_client`]).
    ///
    /// Like any `reqwest` client, it goes through a proxy named in the
    /// environment (or, with `reqwest`'s `system-proxy` feature, in the
    /// system's settings). The cache still checks where each hop's name
    /// resolves before requesting it, and loads images through a proxy on a
    /// loopback or LAN address, if the proxy is given by its address (see
    /// [`build_http_client`]).
    pub fn with_default_client(user_agent: &str, config: HttpImageCacheConfig) -> Result<Self> {
        let client = build_http_client(
            user_agent,
            config.request_timeout,
            config.url_policy,
            config.max_redirect_hops,
        )?;
        let cache = Self::new(client, config);
        cache.inner.client.write().kind = ClientKind::Own;
        Ok(cache)
    }

    /// Clones the currently active `reqwest::Client`.
    pub fn http_client(&self) -> Client {
        self.inner.client.read().client.clone()
    }

    /// Hot-swaps the underlying HTTP client at runtime and clears the negative
    /// failure cache so previously unreachable URLs retry immediately.
    ///
    /// The cache treats `client` as described in [`Self::new`].
    pub fn reconfigure_client(&self, client: Client) {
        *self.inner.client.write() = ActiveClient {
            client,
            kind: ClientKind::Supplied,
        };
        self.clear_failed();
    }

    /// Hot-swaps the HTTP client and records whether requests traverse a proxy
    /// (when `uses_proxy` is `true`, local pre-connect DNS IP checks are skipped so
    /// fake-IP / proxy-side DNS configurations work cleanly).
    ///
    /// With `uses_proxy` `false`, a client that goes through a proxy keeps
    /// every DNS check, on each redirect hop too. Pass `true` for a proxy
    /// whose DNS hands out forbidden addresses (fake-IP), or one on a
    /// loopback or LAN address that listens on the targets' own port (see
    /// [`Self::new`]).
    pub fn reconfigure_client_with_proxy(&self, client: Client, uses_proxy: bool) {
        *self.inner.client.write() = ActiveClient {
            client,
            kind: ClientKind::Supplied,
        };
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
        let (client, kind) = {
            let active = self.inner.client.read();
            (active.client.clone(), active.kind)
        };
        let config = &self.inner.config;
        // Done before every request of the chain, redirects included. Through a
        // proxy, from the environment or the system's settings too, the client
        // never resolves a hop's name, so this lookup is all that checks it.
        let check_dns = config.validate_dns_ips && !self.uses_proxy();
        let deadline = Instant::now() + config.request_timeout;
        let _permit = self.inner.fetch_permits.clone().acquire_owned().await.ok()?;

        let mut url = parsed.clone();
        let mut requested = 0;
        let resp = loop {
            if check_dns && let Err(err) = self.inner.lookup.check(&url).await {
                tracing::debug!("SSRF DNS validation rejected {url}: {err}");
                return None;
            }
            let timeout = deadline.saturating_duration_since(Instant::now());
            let request = client.get(url.as_str()).timeout(timeout).send();
            requested += 1;
            let resp = match ssrf::hand_redirects_back(request).await {
                Ok(resp) => resp,
                Err(err) => {
                    tracing::debug!("image fetch failed for {url}: {err}");
                    return None;
                }
            };
            // A client whose redirect policy is neither `ssrf_redirect_policy` nor
            // `Policy::none()` follows redirects itself: only where it ended up
            // can be checked.
            let followed_itself = resp.url() != &url;
            if self.validate_url(resp.url().as_str()).is_err() {
                tracing::warn!("blocked post-redirect SSRF target: {}", resp.url());
                return None;
            }
            if check_dns && let Some(ip) = forbidden_remote(kind, resp.remote_addr(), resp.url()) {
                tracing::warn!("blocked connection to forbidden IP {ip}");
                return None;
            }
            if followed_itself
                && check_dns
                && let Err(err) = self.inner.lookup.check(resp.url()).await
            {
                tracing::warn!("blocked post-redirect SSRF target {}: {err}", resp.url());
                return None;
            }
            let Some(next) = redirect_location(&resp) else {
                break resp;
            };
            if followed_itself || requested >= config.max_redirect_hops {
                tracing::debug!("image fetch for {parsed} stopped at redirect to {next}");
                return None;
            }
            url = match self.validate_url(next.as_str()) {
                Ok(next) => next,
                Err(err) => {
                    tracing::warn!("blocked SSRF redirect target {next}: {err}");
                    return None;
                }
            };
        };

        if !resp.status().is_success() {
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
        let cache = HttpImageCache::with_default_client("NeoUiTest/1.0", Default::default())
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
        let cache = HttpImageCache::with_default_client("NeoUiTest/1.0", cfg).expect("cache");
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

    /// Redirect hops and proxies, against servers on 127.0.0.1 and DNS
    /// answers the test fixes, since the machine may have no DNS.
    mod hops {
        use std::io::{Read as _, Write as _};

        use super::*;

        const BODY: &str = "GIF89a-test-image";

        /// Where the test's names point, for the cache's own check.
        const NAMES: &[(&str, &str)] = &[
            ("cdn.example.com", "93.184.215.14"),
            ("img.example.org", "93.184.215.15"),
            ("files.inside.example", "10.0.0.7"),
        ];

        fn image() -> String {
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{BODY}",
                BODY.len()
            )
        }

        fn redirect(to: &str) -> String {
            let head = "HTTP/1.1 302 Found\r\nContent-Length: 0\r\nConnection: close";
            format!("{head}\r\nLocation: {to}\r\n\r\n")
        }

        /// A server on 127.0.0.1 that answers each request with what `answer`
        /// gives for its target, and logs the targets: whole URLs when it is
        /// asked as a proxy, paths when it is asked straight.
        struct Server {
            port: u16,
            asked: Arc<Mutex<Vec<String>>>,
        }

        impl Server {
            fn start(answer: impl Fn(&str) -> String + Send + 'static) -> Self {
                let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener");
                let port = listener.local_addr().expect("address").port();
                let asked = Arc::new(Mutex::new(Vec::new()));
                let log = Arc::clone(&asked);
                std::thread::spawn(move || {
                    for stream in listener.incoming() {
                        let Ok(mut stream) = stream else { return };
                        let Some(target) = read_target(&mut stream) else {
                            continue;
                        };
                        log.lock().push(target.clone());
                        let _ = stream.write_all(answer(&target).as_bytes());
                    }
                });
                Self { port, asked }
            }

            fn proxy(&self) -> reqwest::Proxy {
                reqwest::Proxy::http(format!("http://127.0.0.1:{}", self.port)).expect("proxy")
            }

            fn asked(&self) -> Vec<String> {
                self.asked.lock().clone()
            }
        }

        /// The target in a request's first line.
        fn read_target(stream: &mut std::net::TcpStream) -> Option<String> {
            stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
            let mut head = Vec::new();
            let mut buf = [0u8; 1024];
            while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                let read = stream.read(&mut buf).ok()?;
                if read == 0 {
                    return None;
                }
                head.extend_from_slice(&buf[..read]);
            }
            let head = String::from_utf8_lossy(&head);
            head.split(' ').nth(1).map(str::to_owned)
        }

        fn block_on<F: Future>(future: F) -> F::Output {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("runtime")
                .block_on(future)
        }

        /// The client [`HttpImageCache::with_default_client`] builds, with a
        /// proxy as it would take one from the environment.
        fn own_client(proxy: reqwest::Proxy) -> Client {
            let timeout = Duration::from_secs(5);
            ssrf::http_client_builder("neo-media-test", timeout, UrlPolicy::standard(), 4)
                .proxy(proxy)
                .build()
                .expect("client")
        }

        /// A cache whose DNS check reads `answers` instead of the system's resolver.
        fn cache_with(
            client: Client,
            kind: ClientKind,
            config: HttpImageCacheConfig,
            answers: &[(&str, &str)],
        ) -> HttpImageCache {
            let mut cache = HttpImageCache::new(client, config);
            cache.inner.client.write().kind = kind;
            let answers = answers
                .iter()
                .map(|&(name, ip)| (name.to_owned(), vec![ip.parse().expect("an address")]))
                .collect();
            Arc::get_mut(&mut cache.inner).expect("one handle").lookup = HostLookup::Fixed(answers);
            cache
        }

        fn fetch(cache: &HttpImageCache, url: &str) -> Option<Vec<u8>> {
            block_on(cache.fetch_bytes(url)).map(|bytes| bytes.to_vec())
        }

        #[test]
        fn behind_a_proxy_a_redirect_to_a_name_inside_is_refused_before_it_is_requested() {
            let server = Server::start(|target| {
                if target == "http://cdn.example.com/start.png" {
                    redirect("http://files.inside.example/secret.png")
                } else {
                    image()
                }
            });
            let client = own_client(server.proxy());
            let cache = cache_with(client, ClientKind::Own, Default::default(), NAMES);
            assert_eq!(fetch(&cache, "http://cdn.example.com/start.png"), None);
            assert_eq!(server.asked(), ["http://cdn.example.com/start.png"]);
        }

        #[test]
        fn a_client_with_the_ssrf_redirect_policy_hands_each_redirect_to_the_cache() {
            let server = Server::start(|target| match target {
                "http://cdn.example.com/start.png" => {
                    redirect("http://files.inside.example/secret.png")
                }
                "http://cdn.example.com/moved.png" => redirect("http://img.example.org/icon.png"),
                _ => image(),
            });
            let client = || {
                Client::builder()
                    .redirect(ssrf_redirect_policy(UrlPolicy::standard(), 4))
                    .proxy(server.proxy())
                    .build()
                    .expect("client")
            };
            // Outside the cache, the policy still follows a redirect itself.
            let moved = client().get("http://cdn.example.com/moved.png");
            let moved = block_on(async { moved.send().await.map(|resp| resp.url().clone()) });
            assert_eq!(
                moved.expect("response").as_str(),
                "http://img.example.org/icon.png"
            );

            let cache = cache_with(client(), ClientKind::Supplied, Default::default(), NAMES);
            assert_eq!(fetch(&cache, "http://cdn.example.com/start.png"), None);
            assert_eq!(
                server.asked(),
                [
                    "http://cdn.example.com/moved.png",
                    "http://img.example.org/icon.png",
                    "http://cdn.example.com/start.png",
                ]
            );
        }

        #[test]
        fn the_cache_follows_redirects_a_client_hands_back_checking_each_hop() {
            let server = Server::start(|target| match target {
                "http://cdn.example.com/a.png" => redirect("/b.png"),
                "http://cdn.example.com/b.png" => redirect("http://img.example.org/b.png"),
                "http://cdn.example.com/c.png" => redirect("http://files.inside.example/c.png"),
                _ => image(),
            });
            let client = Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .proxy(server.proxy())
                .build()
                .expect("client");
            let cache = cache_with(client, ClientKind::Supplied, Default::default(), NAMES);
            let got = fetch(&cache, "http://cdn.example.com/a.png");
            assert_eq!(got.as_deref(), Some(BODY.as_bytes()));
            assert_eq!(fetch(&cache, "http://cdn.example.com/c.png"), None);
            assert_eq!(
                server.asked(),
                [
                    "http://cdn.example.com/a.png",
                    "http://cdn.example.com/b.png",
                    "http://img.example.org/b.png",
                    "http://cdn.example.com/c.png",
                ]
            );
        }

        #[test]
        fn a_chain_longer_than_the_hop_limit_is_refused_at_the_limit() {
            let server = Server::start(|target| {
                let hop = target.trim_start_matches("http://cdn.example.com/");
                match hop {
                    "1.png" => redirect("/2.png"),
                    "2.png" => redirect("/3.png"),
                    "x1.png" => redirect("/x2.png"),
                    "x2.png" => redirect("/x3.png"),
                    "x3.png" => redirect("/x4.png"),
                    _ => image(),
                }
            });
            let client = Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .proxy(server.proxy())
                .build()
                .expect("client");
            let config = HttpImageCacheConfig {
                max_redirect_hops: 3,
                ..HttpImageCacheConfig::default()
            };
            let cache = cache_with(client, ClientKind::Supplied, config, NAMES);
            let got = fetch(&cache, "http://cdn.example.com/1.png");
            assert_eq!(
                got.as_deref(),
                Some(BODY.as_bytes()),
                "three requests are allowed"
            );
            assert_eq!(fetch(&cache, "http://cdn.example.com/x1.png"), None);
            let asked = server.asked();
            assert_eq!(asked.len(), 6, "no fourth request: {asked:?}");
        }

        #[test]
        fn the_hops_of_one_fetch_share_its_timeout() {
            let server = Server::start(|target| {
                std::thread::sleep(Duration::from_millis(400));
                match target {
                    "http://cdn.example.com/a.png" => redirect("/b.png"),
                    "http://cdn.example.com/b.png" => redirect("/c.png"),
                    "http://cdn.example.com/c.png" => redirect("/d.png"),
                    _ => image(),
                }
            });
            let client = Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .proxy(server.proxy())
                .build()
                .expect("client");
            let config = HttpImageCacheConfig {
                request_timeout: Duration::from_secs(1),
                ..HttpImageCacheConfig::default()
            };
            let cache = cache_with(client, ClientKind::Supplied, config, NAMES);
            assert_eq!(fetch(&cache, "http://cdn.example.com/a.png"), None);
        }

        #[test]
        fn the_default_client_loads_images_through_a_proxy_on_a_loopback_address() {
            let server = Server::start(|_| image());
            // All the old check after the response saw: the proxy's own address.
            let request = own_client(server.proxy()).get("http://cdn.example.com/icon.png");
            let remote = block_on(async { request.send().await.map(|resp| resp.remote_addr()) });
            let proxy = SocketAddr::from(([127, 0, 0, 1], server.port));
            assert_eq!(remote.expect("response"), Some(proxy));

            let client = own_client(server.proxy());
            let cache = cache_with(client, ClientKind::Own, Default::default(), NAMES);
            let got = fetch(&cache, "http://cdn.example.com/icon.png");
            assert_eq!(got.as_deref(), Some(BODY.as_bytes()));
        }

        #[test]
        fn a_caller_client_through_a_proxy_loads_images_with_dns_checks_still_on() {
            let server = Server::start(|target| match target {
                "http://cdn.example.com/start.png" => {
                    redirect("http://files.inside.example/secret.png")
                }
                _ => image(),
            });
            // `reqwest`'s own redirect policy: the client follows redirects itself.
            let client = Client::builder()
                .proxy(server.proxy())
                .build()
                .expect("client");
            let cache = cache_with(client, ClientKind::Supplied, Default::default(), NAMES);
            let got = fetch(&cache, "http://cdn.example.com/icon.png");
            assert_eq!(got.as_deref(), Some(BODY.as_bytes()));
            // It went on to a name inside unchecked; the cache refuses what came back.
            assert_eq!(fetch(&cache, "http://cdn.example.com/start.png"), None);
        }

        #[test]
        fn fake_ip_setups_behind_a_marked_proxy_load_and_follow_redirects() {
            let server = Server::start(|target| match target {
                "http://cdn.example.com/a.png" => redirect("http://img.example.org/b.png"),
                _ => image(),
            });
            // A fake-IP DNS hands out 198.18.0.0/15, which is forbidden.
            let fake_ip = &[
                ("cdn.example.com", "198.18.0.5"),
                ("img.example.org", "198.18.0.6"),
            ];
            let client = own_client(server.proxy());
            let cache = cache_with(client, ClientKind::Own, Default::default(), fake_ip);
            assert_eq!(
                fetch(&cache, "http://cdn.example.com/a.png"),
                None,
                "not marked"
            );
            assert!(server.asked().is_empty());

            cache.reconfigure_client_with_proxy(own_client(server.proxy()), true);
            let got = fetch(&cache, "http://cdn.example.com/a.png");
            assert_eq!(got.as_deref(), Some(BODY.as_bytes()));
            assert_eq!(
                server.asked(),
                [
                    "http://cdn.example.com/a.png",
                    "http://img.example.org/b.png"
                ]
            );
        }

        #[test]
        fn a_straight_connection_of_a_caller_client_to_an_inside_address_is_refused() {
            let server = Server::start(|_| image());
            // The client's lookup gives a loopback address where the cache's gave a
            // public one, as when a name's DNS answer changes between the two.
            let local = SocketAddr::from(([127, 0, 0, 1], server.port));
            let client = Client::builder()
                .no_proxy()
                .resolve("cdn.example.com", local)
                .build()
                .expect("client");
            let config = HttpImageCacheConfig {
                url_policy: UrlPolicy {
                    allow_non_standard_ports: true,
                    ..UrlPolicy::standard()
                },
                ..HttpImageCacheConfig::default()
            };
            let cache = cache_with(client, ClientKind::Supplied, config, NAMES);
            let url = format!("http://cdn.example.com:{}/icon.png", server.port);
            assert_eq!(fetch(&cache, &url), None);
            assert_eq!(server.asked(), ["/icon.png"]);
        }

        #[test]
        fn only_a_straight_connection_of_a_caller_client_is_judged_by_its_address() {
            let http = Url::parse("http://cdn.example.com/icon.png").expect("url");
            let https = Url::parse("https://cdn.example.com/icon.png").expect("url");
            let loopback = |port| Some(SocketAddr::from(([127, 0, 0, 1], port)));
            let public = Some(SocketAddr::from(([93, 184, 215, 14], 80)));
            let refused = Some(IpAddr::from([127, 0, 0, 1]));
            let supplied = ClientKind::Supplied;
            assert_eq!(forbidden_remote(supplied, loopback(80), &http), refused);
            assert_eq!(forbidden_remote(supplied, loopback(443), &https), refused);
            assert_eq!(
                forbidden_remote(supplied, loopback(7890), &http),
                None,
                "a proxy"
            );
            assert_eq!(forbidden_remote(supplied, public, &http), None);
            assert_eq!(forbidden_remote(supplied, None, &http), None);
            let own = forbidden_remote(ClientKind::Own, loopback(80), &http);
            assert_eq!(own, None, "its resolver checks every connection it makes");
        }
    }
}
