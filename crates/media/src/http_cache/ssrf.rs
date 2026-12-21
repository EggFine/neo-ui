// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! SSRF-hardened remote image URL validation, resolved-IP filtering, redirect
//! policies, HTTP client construction, and bounded response stream reading.

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use anyhow::{Context as _, Result};
use futures::TryStreamExt as _;
use reqwest::Client;
use url::{Host, Url};

/// Maximum URL length accepted by remote image validation.
pub const MAX_REMOTE_IMAGE_URL_LEN: usize = 2048;

/// Validation rules applied to remote image URLs and redirect targets.
///
/// Built with [`UrlPolicy::standard`] or [`UrlPolicy::strict_https`] and the
/// `with_*` setters, all `const fn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct UrlPolicy {
    /// Whether plaintext `http://` URLs are accepted alongside `https://`.
    pub allow_http: bool,
    /// Whether non-standard ports (other than `443` / `80`) are accepted.
    pub allow_non_standard_ports: bool,
    /// Whether public raw IPv4/IPv6 literals are accepted (private/loopback/metadata IPs are always blocked).
    pub allow_public_ip_literals: bool,
    /// Maximum URL character length.
    pub max_url_len: usize,
}

impl UrlPolicy {
    /// Default policy for shared NCL/NSL image fetches (`https://` and `http://`,
    /// standard ports only, no raw IP literals, all internal/metadata targets blocked).
    pub const fn standard() -> Self {
        Self {
            allow_http: true,
            allow_non_standard_ports: false,
            allow_public_ip_literals: false,
            max_url_len: MAX_REMOTE_IMAGE_URL_LEN,
        }
    }

    /// Strict HTTPS-only policy (rejects `http://`, non-443 ports, and all raw IPs).
    pub const fn strict_https() -> Self {
        Self {
            allow_http: false,
            allow_non_standard_ports: false,
            allow_public_ip_literals: false,
            max_url_len: MAX_REMOTE_IMAGE_URL_LEN,
        }
    }

    /// Whether plaintext `http://` URLs are accepted alongside `https://`.
    pub const fn with_allow_http(mut self, allow: bool) -> Self {
        self.allow_http = allow;
        self
    }

    /// Whether ports other than `443` and `80` are accepted.
    pub const fn with_allow_non_standard_ports(mut self, allow: bool) -> Self {
        self.allow_non_standard_ports = allow;
        self
    }

    /// Whether public raw IP literals are accepted; private, loopback and
    /// metadata addresses are refused all the same.
    pub const fn with_allow_public_ip_literals(mut self, allow: bool) -> Self {
        self.allow_public_ip_literals = allow;
        self
    }

    /// The longest URL accepted, in characters.
    pub const fn with_max_url_len(mut self, max_url_len: usize) -> Self {
        self.max_url_len = max_url_len;
        self
    }
}

impl Default for UrlPolicy {
    fn default() -> Self {
        Self::standard()
    }
}

/// Reason why a remote image URL or resolved target IP was rejected by SSRF validation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum UrlValidationError {
    Empty,
    TooLong { actual: usize, max: usize },
    InvalidUrl(String),
    UnsupportedScheme(String),
    EmbeddedCredentials,
    DisallowedPort(u16),
    MissingHost,
    ForbiddenIp(IpAddr),
    IpLiteralNotAllowed(IpAddr),
    ForbiddenHost(String),
    DnsLookupFailed(String),
}

impl fmt::Display for UrlValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "remote image URL is empty"),
            Self::TooLong { actual, max } => write!(f, "URL length {actual} exceeds limit {max}"),
            Self::InvalidUrl(err) => write!(f, "invalid URL: {err}"),
            Self::UnsupportedScheme(scheme) => write!(f, "unsupported URL scheme '{scheme}'"),
            Self::EmbeddedCredentials => write!(f, "URLs with embedded credentials are forbidden"),
            Self::DisallowedPort(port) => write!(f, "non-standard port {port} is forbidden"),
            Self::MissingHost => write!(f, "URL has no host"),
            Self::ForbiddenIp(ip) => write!(f, "forbidden internal/private IP address {ip}"),
            Self::IpLiteralNotAllowed(ip) => write!(f, "raw IP literal {ip} is not allowed"),
            Self::ForbiddenHost(host) => write!(f, "forbidden internal hostname '{host}'"),
            Self::DnsLookupFailed(msg) => write!(f, "DNS resolution failed: {msg}"),
        }
    }
}

impl std::error::Error for UrlValidationError {}

/// Returns `true` if `ip` belongs to a loopback, private, link-local, metadata,
/// CGNAT, multicast, unspecified, documentation, or reserved address range.
pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_forbidden_ipv4(v4),
        IpAddr::V6(v6) => is_forbidden_ipv6(v6),
    }
}

fn is_forbidden_ipv4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || o[0] == 0
        || (o[0] == 100 && (o[1] & 0b1100_0000) == 64)
        || (o[0] == 192 && o[1] == 0 && o[2] == 0)
        || (o[0] == 198 && (o[1] & 0xfe) == 18)
        || o[0] >= 240
}

fn is_forbidden_ipv6(ip: Ipv6Addr) -> bool {
    if let Some(mapped) = ip.to_ipv4_mapped() {
        return is_forbidden_ipv4(mapped);
    }
    let seg = ip.segments();
    // 6to4 (2002::/16) carries an IPv4 address in its next 32 bits.
    if seg[0] == 0x2002 {
        let v4 = Ipv4Addr::new(
            (seg[1] >> 8) as u8,
            (seg[1] & 0xff) as u8,
            (seg[2] >> 8) as u8,
            (seg[2] & 0xff) as u8,
        );
        return is_forbidden_ipv4(v4);
    }
    // NAT64 for local use (64:ff9b:1::/48), Teredo (2001::/32, whose
    // client address is hidden), discard-only (100::/64) and IPv4-translated
    // addresses (::ffff:0:0:0/96): none is an image host's.
    if (seg[0] == 0x0064 && seg[1] == 0xff9b && seg[2] == 0x0001)
        || (seg[0] == 0x2001 && seg[1] == 0)
        || (seg[0] == 0x0100 && seg[1..4] == [0; 3])
        || (seg[0..4] == [0; 4] && seg[4] == 0xffff && seg[5] == 0)
    {
        return true;
    }
    let embedded_v4 = (seg[0..6] == [0; 6] && !(seg[6] == 0 && seg[7] <= 1))
        || (seg[0] == 0x0064 && seg[1] == 0xff9b && seg[2..6] == [0; 4]);
    if embedded_v4 {
        let v4 = Ipv4Addr::new(
            (seg[6] >> 8) as u8,
            (seg[6] & 0xff) as u8,
            (seg[7] >> 8) as u8,
            (seg[7] & 0xff) as u8,
        );
        return is_forbidden_ipv4(v4);
    }
    ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (seg[0] & 0xfe00) == 0xfc00
        || (seg[0] & 0xffc0) == 0xfe80
        || (seg[0] & 0xffc0) == 0xfec0
        || (seg[0] == 0x2001 && seg[1] == 0x0db8)
}

/// Validates a remote image URL against [`UrlPolicy::standard`] (HTTPS/HTTP,
/// rejecting loopback, RFC1918, link-local, metadata IPs, internal hostnames,
/// credentials, and non-standard ports).
pub fn validate_remote_image_url(raw_url: &str) -> Result<Url, UrlValidationError> {
    validate_remote_image_url_with_policy(raw_url, UrlPolicy::standard())
}

/// Validates a remote image URL against an explicit [`UrlPolicy`].
pub fn validate_remote_image_url_with_policy(
    raw_url: &str,
    policy: UrlPolicy,
) -> Result<Url, UrlValidationError> {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        return Err(UrlValidationError::Empty);
    }
    if trimmed.len() > policy.max_url_len {
        return Err(UrlValidationError::TooLong {
            actual: trimmed.len(),
            max: policy.max_url_len,
        });
    }

    let parsed = Url::parse(trimmed).map_err(|err| UrlValidationError::InvalidUrl(err.to_string()))?;
    match parsed.scheme() {
        "https" => {}
        "http" if policy.allow_http => {}
        other => return Err(UrlValidationError::UnsupportedScheme(other.to_string())),
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(UrlValidationError::EmbeddedCredentials);
    }
    if !policy.allow_non_standard_ports
        && let Some(port) = parsed.port()
    {
        let expected = if parsed.scheme() == "https" { 443 } else { 80 };
        if port != expected {
            return Err(UrlValidationError::DisallowedPort(port));
        }
    }

    match parsed.host() {
        None => Err(UrlValidationError::MissingHost),
        Some(Host::Ipv4(v4)) => check_ip_literal(IpAddr::V4(v4), policy, parsed),
        Some(Host::Ipv6(v6)) => check_ip_literal(IpAddr::V6(v6), policy, parsed),
        Some(Host::Domain(domain)) => {
            let lower = domain.trim_end_matches('.').to_ascii_lowercase();
            if lower.is_empty()
                || lower == "localhost"
                || !lower.contains('.')
                || lower.ends_with(".localhost")
                || lower.ends_with(".local")
                || lower.ends_with(".internal")
                || lower.ends_with(".arpa")
                || lower.ends_with(".lan")
                || lower.ends_with(".localdomain")
            {
                Err(UrlValidationError::ForbiddenHost(lower))
            } else {
                Ok(parsed)
            }
        }
    }
}

fn check_ip_literal(
    ip: IpAddr,
    policy: UrlPolicy,
    parsed: Url,
) -> Result<Url, UrlValidationError> {
    if is_forbidden_ip(ip) {
        Err(UrlValidationError::ForbiddenIp(ip))
    } else if policy.allow_public_ip_literals {
        Ok(parsed)
    } else {
        Err(UrlValidationError::IpLiteralNotAllowed(ip))
    }
}

/// Resolves `url`'s host via DNS and rejects if any resolved IP is forbidden by SSRF rules.
pub async fn validate_resolved_host(url: &Url) -> Result<Vec<SocketAddr>, UrlValidationError> {
    let host = url.host_str().ok_or(UrlValidationError::MissingHost)?;
    let port = url.port_or_known_default().unwrap_or(443);
    let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host, port))
        .await
        .map_err(|err| UrlValidationError::DnsLookupFailed(err.to_string()))?
        .collect();
    if addrs.is_empty() {
        return Err(UrlValidationError::DnsLookupFailed(
            "no addresses returned".to_string(),
        ));
    }
    for addr in &addrs {
        if is_forbidden_ip(addr.ip()) {
            return Err(UrlValidationError::ForbiddenIp(addr.ip()));
        }
    }
    Ok(addrs)
}

/// A DNS resolver for `reqwest` that never hands back an address
/// [`is_forbidden_ip`] rejects. `reqwest` asks it for every connection it
/// makes itself, so it covers each redirect hop, and a name whose DNS answer
/// changes between [`validate_resolved_host`] and the connection (DNS
/// rebinding): the connection goes only to an address checked here.
///
/// Through a proxy, `reqwest` asks it only for the proxy's own name: the
/// proxy resolves the target's, and this resolver checks nothing of it.
///
/// [`build_http_client`] installs it. Install it on a client of your own
/// with `ClientBuilder::dns_resolver(Arc::new(SsrfResolver))`, unless the
/// client goes through a proxy: the proxy resolves names itself, and a proxy
/// named `localhost` would be refused.
#[derive(Debug, Clone, Copy, Default)]
pub struct SsrfResolver;

impl reqwest::dns::Resolve for SsrfResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            // The port is a placeholder: `reqwest` puts the URL's own in.
            let found = tokio::net::lookup_host((host.as_str(), 0))
                .await
                .map_err(|err| UrlValidationError::DnsLookupFailed(err.to_string()))?;
            let allowed = allowed_addrs(found)?;
            Ok(Box::new(allowed.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

/// The addresses a lookup found, if none of them is forbidden. A name that
/// resolves to a public address and a private one at once is refused whole:
/// that is how a rebinding name looks.
pub(super) fn allowed_addrs(
    found: impl IntoIterator<Item = SocketAddr>,
) -> Result<Vec<SocketAddr>, UrlValidationError> {
    let addrs: Vec<SocketAddr> = found.into_iter().collect();
    if addrs.is_empty() {
        return Err(UrlValidationError::DnsLookupFailed(
            "no addresses returned".to_string(),
        ));
    }
    if let Some(forbidden) = addrs.iter().find(|addr| is_forbidden_ip(addr.ip())) {
        return Err(UrlValidationError::ForbiddenIp(forbidden.ip()));
    }
    Ok(addrs)
}

tokio::task_local! {
    /// Set while [`HttpImageCache`](super::HttpImageCache) sends one request
    /// of a redirect chain that it follows itself.
    static REDIRECTS_HANDED_BACK: ();
}

/// Runs `request` so that a client whose redirect policy is
/// [`ssrf_redirect_policy`] stops at a redirect and returns it, for the
/// image cache to check and follow itself. `reqwest` asks the policy while
/// it polls `request`, so the policy sees this task's value.
pub(super) async fn hand_redirects_back<F: Future>(request: F) -> F::Output {
    REDIRECTS_HANDED_BACK.scope((), request).await
}

/// Builds a `reqwest` redirect policy that validates every hop against `policy`.
///
/// `max_hops` counts requests, the first one included, so a chain follows at
/// most `max_hops - 1` redirects. The URL check is all a hop gets here: a
/// client asks its resolver about a hop's name only when it connects without
/// a proxy, and the proxy may come from the environment (see
/// [`build_http_client`]). Inside [`HttpImageCache`](super::HttpImageCache),
/// the policy hands every redirect back to the cache, which also checks where
/// the hop's name resolves before requesting it.
pub fn ssrf_redirect_policy(policy: UrlPolicy, max_hops: usize) -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(move |attempt| {
        let handed_back = REDIRECTS_HANDED_BACK.try_with(|_| ()).is_ok();
        if handed_back || attempt.previous().len() >= max_hops {
            attempt.stop()
        } else if validate_remote_image_url_with_policy(attempt.url().as_str(), policy).is_ok() {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

/// Builds a default SSRF-hardened `reqwest::Client` using `user_agent`, `timeout`, and `policy`.
///
/// Like any `reqwest` client, it goes through a proxy named in `HTTP_PROXY`,
/// `HTTPS_PROXY` or `ALL_PROXY` (and, where `reqwest`'s `system-proxy`
/// feature is on, in the system's settings). Through a proxy, its
/// [`SsrfResolver`] is not asked about the target's name, and a proxy given
/// by a name that resolves to a private address is refused: give the proxy's
/// address instead. [`HttpImageCache`](super::HttpImageCache) checks every
/// hop's name itself, but a request you send with this client outside the
/// cache gets only [`ssrf_redirect_policy`]'s URL check on each redirect.
pub fn build_http_client(
    user_agent: &str,
    timeout: Duration,
    policy: UrlPolicy,
    max_redirect_hops: usize,
) -> Result<Client> {
    http_client_builder(user_agent, timeout, policy, max_redirect_hops)
        .build()
        .context("failed to build SSRF-hardened HTTP image client")
}

pub(super) fn http_client_builder(
    user_agent: &str,
    timeout: Duration,
    policy: UrlPolicy,
    max_redirect_hops: usize,
) -> reqwest::ClientBuilder {
    Client::builder()
        .user_agent(user_agent)
        .connect_timeout(Duration::from_secs(10))
        .timeout(timeout)
        .redirect(ssrf_redirect_policy(policy, max_redirect_hops))
        .dns_resolver(std::sync::Arc::new(SsrfResolver))
}

/// Error returned by [`read_stream_bounded`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReadBoundedError {
    TooLarge { actual: usize, max: usize },
    Transport(String),
}

impl fmt::Display for ReadBoundedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { actual, max } => {
                write!(f, "response body {actual} bytes exceeds limit {max}")
            }
            Self::Transport(msg) => write!(f, "response stream failed: {msg}"),
        }
    }
}

impl std::error::Error for ReadBoundedError {}

/// Reads an async byte stream into memory while enforcing a hard `max_bytes` cap.
pub async fn read_stream_bounded<S, B, E>(
    mut stream: S,
    content_length: Option<u64>,
    max_bytes: usize,
) -> Result<Vec<u8>, ReadBoundedError>
where
    S: futures::Stream<Item = Result<B, E>> + Unpin,
    B: AsRef<[u8]>,
    E: fmt::Display,
{
    if let Some(len) = content_length
        && len > max_bytes as u64
    {
        return Err(ReadBoundedError::TooLarge {
            actual: len.min(usize::MAX as u64) as usize,
            max: max_bytes,
        });
    }
    let initial_cap = content_length
        .map(|len| len as usize)
        .unwrap_or(0)
        .min(64 * 1024);
    let mut out = Vec::with_capacity(initial_cap);
    while let Some(chunk) = stream
        .try_next()
        .await
        .map_err(|err| ReadBoundedError::Transport(err.to_string()))?
    {
        let slice = chunk.as_ref();
        let next_len = out.len().saturating_add(slice.len());
        if next_len > max_bytes {
            return Err(ReadBoundedError::TooLarge {
                actual: next_len,
                max: max_bytes,
            });
        }
        out.extend_from_slice(slice);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssrf_validation_rejects_loopback_private_metadata_and_bypass_forms() {
        assert!(validate_remote_image_url("https://cdn.example.com/data/abc/icon.png").is_ok());
        assert!(validate_remote_image_url("http://images.example.net/texture/123").is_ok());
        assert!(
            validate_remote_image_url_with_policy(
                "https://media.example.org:443/avatars/1.webp",
                UrlPolicy::strict_https()
            )
            .is_ok()
        );
        assert!(matches!(
            validate_remote_image_url_with_policy(
                "http://cdn.example.com/icon.png",
                UrlPolicy::strict_https()
            ),
            Err(UrlValidationError::UnsupportedScheme(_))
        ));

        for blocked in [
            "http://127.0.0.1/icon.png",
            "https://127.0.0.1/icon.png",
            "http://10.0.0.1/icon.png",
            "https://10.255.255.254/icon.png",
            "http://172.16.0.1/icon.png",
            "http://192.168.1.10/icon.png",
            "http://169.254.169.254/latest/meta-data/",
            "https://169.254.169.254/latest/meta-data/",
            "http://100.100.100.200/latest/meta-data/",
            "http://0.0.0.0/icon.png",
            "http://2130706433/icon.png",
            "http://0x7f000001/icon.png",
            "http://[::1]/icon.png",
            "https://[::1]/icon.png",
            "http://[::ffff:127.0.0.1]/icon.png",
            "http://[::ffff:169.254.169.254]/latest/",
            "http://[fe80::1]/icon.png",
            "http://[fc00::1]/icon.png",
        ] {
            assert!(
                matches!(
                    validate_remote_image_url(blocked),
                    Err(UrlValidationError::ForbiddenIp(_))
                ),
                "expected ForbiddenIp for {blocked}, got {:?}",
                validate_remote_image_url(blocked)
            );
        }

        for blocked in [
            "",
            "file:///C:/Windows/win.ini",
            "data:image/png;base64,AAAA",
            "ftp://cdn.example.com/icon.png",
            "https://localhost/icon.png",
            "https://sub.localhost/icon.png",
            "https://printer.local/icon.png",
            "https://metadata.google.internal/computeMetadata",
            "https://intranet/icon.png",
            "https://user:pass@cdn.example.com/icon.png",
            "https://cdn.example.com:8443/icon.png",
        ] {
            assert!(
                validate_remote_image_url(blocked).is_err(),
                "expected rejection for {blocked}"
            );
        }
    }

    #[test]
    fn ipv6_forms_that_carry_or_reach_an_internal_address_are_forbidden() {
        for blocked in [
            // 6to4 around 127.0.0.1, 10.0.0.1 and 169.254.169.254.
            "2002:7f00:1::1",
            "2002:a00:1::",
            "2002:a9fe:a9fe::1",
            // NAT64 for local use (RFC 8215), whatever follows.
            "64:ff9b:1::808:808",
            // The well-known NAT64 prefix around a private address.
            "64:ff9b::a00:1",
            // Teredo, whose client address is hidden in the last bits.
            "2001:0:4136:e378:8000:63bf:3fff:fdd2",
            // Discard-only (RFC 6666).
            "100::1",
            // IPv4-translated (SIIT) loopback.
            "::ffff:0:7f00:1",
        ] {
            let ip: IpAddr = blocked.parse().expect("an IPv6 address");
            assert!(is_forbidden_ip(ip), "{blocked} should be forbidden");
        }
        for allowed in [
            // 6to4 and NAT64 around a public address stay usable.
            "2002:808:808::1",
            "64:ff9b::808:808",
            "2606:4700:4700::1111",
        ] {
            let ip: IpAddr = allowed.parse().expect("an IPv6 address");
            assert!(!is_forbidden_ip(ip), "{allowed} should be allowed");
        }
    }

    #[test]
    fn a_lookup_with_any_forbidden_address_is_refused_whole() {
        let public: SocketAddr = "93.184.215.14:0".parse().expect("address");
        let private: SocketAddr = "10.0.0.7:0".parse().expect("address");
        assert_eq!(allowed_addrs([public]), Ok(vec![public]));
        assert_eq!(
            allowed_addrs([public, private]),
            Err(UrlValidationError::ForbiddenIp(private.ip()))
        );
        assert!(matches!(
            allowed_addrs([]),
            Err(UrlValidationError::DnsLookupFailed(_))
        ));
    }

    #[test]
    fn the_default_client_never_connects_to_a_name_that_resolves_inside() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener");
        listener.set_nonblocking(true).expect("nonblocking");
        let port = listener.local_addr().expect("address").port();
        // No proxy: with one, the proxy resolves the name and this would test
        // the proxy, not the resolver.
        let client = http_client_builder(
            "neo-media-test",
            Duration::from_secs(5),
            UrlPolicy::standard(),
            3,
        )
        .no_proxy()
        .build()
        .expect("client");
        let sent = runtime.block_on(async {
            client
                .get(format!("http://localhost:{port}/icon.png"))
                .send()
                .await
        });
        assert!(sent.is_err(), "the request was refused before connecting");
        assert!(
            matches!(listener.accept(), Err(err) if err.kind() == std::io::ErrorKind::WouldBlock),
            "nothing connected to the local server"
        );
    }
}
