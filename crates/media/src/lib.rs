// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Images for an app built on neo-ui: decoding within limits, caches, and
//! releasing GPU images once nothing draws them.
//!
//! Four pieces:
//! - [`lru::BoundedLru`]: `O(1)` entry- and byte-budgeted LRU cache backed by `lru::LruCache`.
//! - [`stale::StaleImageQueue`]: Thread-safe GPU [`gpui_kit::RenderImage`] drop queue that
//!   re-queues shared handles (`Arc::strong_count > 1`) with pointer dedupe and bounded cap.
//! - [`raster`]: Bomb-safe bounded image decoding, `OnceLock`-cached `96x96` Gaussian halos,
//!   card banners, crisp pixel-icon scaling, and BGRA `RenderImage` conversion.
//! - [`http_cache`]: SSRF-hardened, proxy-aware, runtime-reconfigurable [`http_cache::HttpImageCache`]
//!   with memory LRU, optional disk cache, negative-failure TTL, and in-flight coalescing.

#![forbid(unsafe_code)]

pub mod http_cache;
pub mod lru;
pub mod raster;
pub mod stale;

pub use http_cache::{
    HttpImageCache, HttpImageCacheConfig, MAX_REMOTE_IMAGE_URL_LEN, ReadBoundedError, SsrfResolver,
    UrlPolicy, UrlValidationError, build_http_client, is_forbidden_ip, read_stream_bounded,
    ssrf_redirect_policy, validate_remote_image_url, validate_remote_image_url_with_policy,
    validate_resolved_host,
};
pub use lru::BoundedLru;
pub use raster::{
    BANNER_HEIGHT, BANNER_WIDTH, CardBannerStyle, HALO_BLUR_RADIUS, HALO_BLUR_SIGMA,
    HALO_CANVAS_SIZE, HALO_ICON_SIZE, HALO_SATURATION_DEFAULT, IconWithHalo, ImageDecodeError,
    ImageDecodeLimits, MASONRY_MAX_HEIGHT, MASONRY_MAX_WIDTH, MAX_ICON_EDGE_PX, MAX_PIXEL_SCALE,
    banner_mask_alpha, boost_saturation_rgb, crop_cover, decode_crisp_icon_render_image,
    decode_favicon_render_image, decode_icon_render_image, decode_icon_with_halo,
    decode_image_bounded, halo_gaussian_kernel, has_valid_image_header, looks_like_markup,
    looks_like_svg_url, rasterize_card_banner, rasterize_card_banner_rgba, rasterize_card_halo,
    rasterize_halo_bgra, rasterize_halo_bgra_with_saturation, rasterize_halo_from_rgba,
    rgba_to_render_image,
};
pub use stale::{DEFAULT_STALE_QUEUE_CAP, StaleImageQueue};
