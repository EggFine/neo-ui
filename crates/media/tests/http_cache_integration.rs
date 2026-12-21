// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Integration tests for `neo_media::http_cache` covering disk caching,
//! disk pruning, bounded stream reading, SSRF redirect blocking, DNS IP validation,
//! and end-to-end async icon/halo/banner pipelines.

use std::io::Cursor;
use std::sync::Arc;
use std::time::Duration;

use image::{ImageFormat, Rgba, RgbaImage};
use neo_media::{
    CardBannerStyle, HALO_CANVAS_SIZE, HttpImageCache, HttpImageCacheConfig, ImageDecodeLimits,
    ReadBoundedError, UrlPolicy, UrlValidationError, read_stream_bounded, ssrf_redirect_policy,
    validate_remote_image_url_with_policy, validate_resolved_host,
};
use sha2::{Digest as _, Sha256};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

fn encode_png(w: u32, h: u32, rgba: [u8; 4]) -> Vec<u8> {
    let img = RgbaImage::from_pixel(w, h, Rgba(rgba));
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png)
        .expect("encode test png");
    buf.into_inner()
}

fn test_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("build tokio runtime")
}

#[test]
fn read_stream_bounded_enforces_exact_and_overflow_limits() {
    let rt = test_runtime();
    rt.block_on(async {
        let overflow: Vec<Result<Vec<u8>, &'static str>> = vec![
            Ok(vec![1u8; 50]),
            Ok(vec![2u8; 50]),
            Ok(vec![3u8; 50]),
        ];
        assert!(matches!(
            read_stream_bounded(futures::stream::iter(overflow), None, 120).await,
            Err(ReadBoundedError::TooLarge { max: 120, .. })
        ));

        let header_overflow: Vec<Result<Vec<u8>, &'static str>> = vec![Ok(vec![1u8; 10])];
        assert!(matches!(
            read_stream_bounded(futures::stream::iter(header_overflow), Some(500), 120).await,
            Err(ReadBoundedError::TooLarge { actual: 500, max: 120 })
        ));

        let exact: Vec<Result<Vec<u8>, &'static str>> =
            vec![Ok(vec![7u8; 60]), Ok(vec![8u8; 60])];
        let body = read_stream_bounded(futures::stream::iter(exact), Some(120), 120)
            .await
            .expect("exact limit succeeds");
        assert_eq!(body.len(), 120);
    });
}

#[test]
fn disk_cache_serves_icon_halo_banner_and_prunes_oldest_entries() {
    let rt = test_runtime();
    let tmp = tempfile::tempdir().expect("tempdir");
    let cache_dir = tmp.path().join("img-cache");
    std::fs::create_dir_all(&cache_dir).expect("create cache dir");

    let url = "https://cdn.example.com/data/test/icon.png";
    let png = encode_png(64, 64, [30, 190, 90, 255]);
    let digest = hex::encode(Sha256::digest(url.as_bytes()));
    std::fs::write(cache_dir.join(format!("{digest}.img")), &png).expect("seed disk cache");

    let mut cfg = HttpImageCacheConfig::default();
    cfg.disk_cache_dir = Some(cache_dir.clone());
    cfg.max_disk_cache_bytes = 100;
    let cache = HttpImageCache::with_default_client("NeoUiTest/1.0", cfg).expect("build cache");

    rt.block_on(async {
        // Fetching bytes loads from disk cache into memory LRU without hitting network.
        let raw = cache.fetch_bytes(url).await.expect("disk cache hit");
        assert_eq!(raw.as_ref(), png.as_slice());
        assert!(cache.cached_bytes(url).is_some());

        // Icon, halo, and banner pipelines all share those cached bytes cleanly.
        let icon = cache.fetch_icon(url).await.expect("icon decoded");
        assert_eq!((icon.size(0).width.0, icon.size(0).height.0), (64, 64));

        let halo = cache.fetch_halo(url).await.expect("halo rasterized");
        assert_eq!(
            (halo.size(0).width.0, halo.size(0).height.0),
            (HALO_CANVAS_SIZE as i32, HALO_CANVAS_SIZE as i32)
        );

        let banner = cache
            .fetch_banner(url, CardBannerStyle::Grid)
            .await
            .expect("banner rasterized");
        assert_eq!((banner.size(0).width.0, banner.size(0).height.0), (480, 270));
        assert!(cache.generation() >= 3);

        // Pruning disk cache removes files exceeding max_disk_cache_bytes.
        std::fs::write(cache_dir.join("older.img"), vec![0u8; 256]).expect("seed extra file");
        let pruned = cache.prune_disk_cache().await.expect("prune disk cache");
        assert!(pruned >= 1, "expected at least one file pruned");

        // SSRF URLs are rejected immediately without touching disk or network.
        assert!(cache.fetch_bytes("http://127.0.0.1/secret.png").await.is_none());
        assert!(cache.fetch_icon("http://169.254.169.254/latest/meta-data/").await.is_none());
        assert!(cache.fetch_halo("http://[::1]/icon.png").await.is_none());
        assert!(cache.fetch_banner("http://10.0.0.5/a.png", CardBannerStyle::List).await.is_none());
    });

    // Clearing render caches enqueues all 3 rendered GPU textures into the stale queue.
    cache.clear_render_caches();
    let ready = cache.take_evicted_for_drop();
    assert_eq!(ready.len(), 3);
    assert!(ready.iter().all(|img| Arc::strong_count(img) == 1));
}

#[test]
fn ssrf_redirect_policy_blocks_redirect_to_metadata_and_loopback() {
    let rt = test_runtime();
    rt.block_on(async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind local test server");
        let addr = listener.local_addr().expect("local addr");

        let server = tokio::spawn(async move {
            if let Ok((mut stream, _)) = listener.accept().await {
                let mut req_buf = [0u8; 512];
                let _ = stream.read(&mut req_buf).await;
                let resp = concat!(
                    "HTTP/1.1 302 Found\r\n",
                    "Location: http://169.254.169.254/latest/meta-data/\r\n",
                    "Content-Length: 0\r\n",
                    "Connection: close\r\n\r\n"
                );
                let _ = stream.write_all(resp.as_bytes()).await;
                let _ = stream.shutdown().await;
            }
        });

        let client = reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(5))
            .redirect(ssrf_redirect_policy(UrlPolicy::standard(), 4))
            .build()
            .expect("client");

        let resp = client
            .get(format!("http://{addr}/start"))
            .send()
            .await
            .expect("local request");
        // Policy must stop the redirect rather than following to 169.254.169.254!
        assert_eq!(resp.status(), reqwest::StatusCode::FOUND);
        assert_eq!(resp.url().host_str(), Some("127.0.0.1"));

        server.abort();
    });
}

#[test]
fn validate_resolved_host_rejects_loopback_dns_resolution() {
    let rt = test_runtime();
    rt.block_on(async {
        let local = url::Url::parse("http://localhost/icon.png").expect("parse url");
        let err = validate_resolved_host(&local)
            .await
            .expect_err("localhost resolves to loopback and must be rejected");
        assert!(matches!(err, UrlValidationError::ForbiddenIp(_)));
    });
}

#[test]
fn reconfigure_client_clears_negative_cache() {
    let cache = HttpImageCache::with_default_client("NeoUiTest/1.0", Default::default())
        .expect("build cache");
    let url = "https://cdn.example.com/data/reconf/icon.png";
    cache.record_failed(url);
    assert!(cache.is_failed(url));

    let fresh = reqwest::Client::builder().no_proxy().build().expect("fresh client");
    cache.reconfigure_client(fresh);
    assert!(!cache.is_failed(url));
}

#[test]
fn an_app_outside_the_crate_sets_a_policy_and_limits_with_setters() {
    const POLICY: UrlPolicy = UrlPolicy::strict_https()
        .with_allow_non_standard_ports(true)
        .with_max_url_len(40);
    assert!(
        validate_remote_image_url_with_policy("https://cdn.example.com:8443/a.png", POLICY).is_ok()
    );
    assert!(matches!(
        validate_remote_image_url_with_policy("http://cdn.example.com/a.png", POLICY),
        Err(UrlValidationError::UnsupportedScheme(_))
    ));
    assert!(matches!(
        validate_remote_image_url_with_policy(
            &format!("https://cdn.example.com/{}", "a".repeat(40)),
            POLICY
        ),
        Err(UrlValidationError::TooLong { max: 40, .. })
    ));

    const LIMITS: ImageDecodeLimits = ImageDecodeLimits::icon()
        .with_max_input_bytes(1024)
        .with_max_width(16)
        .with_max_height(8)
        .with_max_alloc_bytes(4096);
    assert_eq!(
        (
            LIMITS.max_input_bytes,
            LIMITS.max_width,
            LIMITS.max_height,
            LIMITS.max_alloc_bytes
        ),
        (1024, 16, 8, 4096)
    );
}
