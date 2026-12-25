use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::crash_log::streamdock_base_dir;
use crate::models::FilterListModel;

#[derive(Debug, Default)]
pub struct DynamicFilterEngine {
    pub blocked_domains: HashSet<String>,
    pub exception_domains: HashSet<String>,
    pub total_rules: usize,
}

fn dynamic_filter_lock() -> &'static RwLock<DynamicFilterEngine> {
    static ENGINE: OnceLock<RwLock<DynamicFilterEngine>> = OnceLock::new();
    ENGINE.get_or_init(|| RwLock::new(DynamicFilterEngine::default()))
}

pub fn dynamic_filter_rule_count() -> usize {
    dynamic_filter_lock()
        .read()
        .map(|g| g.total_rules)
        .unwrap_or(0)
}

pub fn filter_lists_cache_dir() -> PathBuf {
    streamdock_base_dir().join("FilterLists")
}

pub fn filter_list_cache_path(id: &str) -> PathBuf {
    let safe_id: String = id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    filter_lists_cache_dir().join(format!("{safe_id}.txt"))
}

fn is_valid_filter_domain(s: &str) -> bool {
    if s.len() < 4 || s.len() > 253 || !s.contains('.') || s.starts_with('.') || s.ends_with('.') || s.contains("..") {
        return false;
    }
    if !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.') {
        return false;
    }
    if s == "localhost" || s.ends_with(".localhost") || s.ends_with(".local") {
        return false;
    }
    // Reject IPv4 literals
    if s.split('.').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())) {
        return false;
    }
    true
}

/// Parses hosts-format (`0.0.0.0 domain`), plain domain lists, and Adblock/uBlock domain rules (`||domain^`, `@@||domain^`).
pub fn parse_filter_list_rules(raw: &str) -> (HashSet<String>, HashSet<String>) {
    let mut blocked = HashSet::new();
    let mut exceptions = HashSet::new();

    for orig_line in raw.lines() {
        let mut line = orig_line.trim();
        if line.is_empty()
            || line.starts_with('!')
            || line.starts_with('#')
            || line.starts_with('[')
        {
            continue;
        }
        // Skip cosmetic/element-hiding/scriptlet filters cleanly
        if line.contains("##")
            || line.contains("#@#")
            || line.contains("#?#")
            || line.contains("#@$#")
            || line.contains("#$#")
        {
            continue;
        }

        // Adblock exception rule (`@@||domain.com^` / `@@||domain.com^$...`)
        if let Some(rest) = line.strip_prefix("@@||") {
            let before_mod = rest.split('$').next().unwrap_or("");
            if !before_mod.contains('/') && !before_mod.contains('*') {
                let host = normalize_host(before_mod.trim_end_matches('^'));
                if is_valid_filter_domain(&host) {
                    exceptions.insert(host);
                }
            }
            continue;
        }

        // Adblock pure domain rule (`||domain.com^` / `||domain.com^$third-party`)
        if let Some(rest) = line.strip_prefix("||") {
            let before_mod = rest.split('$').next().unwrap_or("");
            // Only extract host-level rules (skip path rules like `||example.com/ads.js`)
            if let Some(caret_pos) = before_mod.find('^') {
                let after_caret = &before_mod[caret_pos + 1..];
                if after_caret.is_empty() {
                    let host = normalize_host(&before_mod[..caret_pos]);
                    if is_valid_filter_domain(&host) {
                        blocked.insert(host);
                    }
                }
            } else if !before_mod.contains('/') && !before_mod.contains('*') {
                let host = normalize_host(before_mod);
                if is_valid_filter_domain(&host) {
                    blocked.insert(host);
                }
            }
            continue;
        }

        // Strip trailing inline hosts comment
        if let Some((before_comment, _)) = line.split_once('#') {
            line = before_comment.trim();
        }
        if line.is_empty() {
            continue;
        }

        // Hosts-file format (`0.0.0.0 ads.example.com` / `127.0.0.1 tracker.com`) or plain domain line
        let mut tokens = line.split_whitespace();
        let Some(first) = tokens.next() else { continue };
        let candidate = if matches!(first, "0.0.0.0" | "127.0.0.1" | "::" | "::1") {
            match tokens.next() {
                Some(h) => h,
                None => continue,
            }
        } else if tokens.next().is_none() && !first.contains('/') && !first.contains('*') && !first.contains('$') {
            first
        } else {
            continue;
        };

        let host = normalize_host(candidate);
        if is_valid_filter_domain(&host) {
            blocked.insert(host);
        }
    }

    (blocked, exceptions)
}

pub fn reload_dynamic_filters_from_disk(lists: &[FilterListModel]) -> usize {
    let mut all_blocked = HashSet::new();
    let mut all_exceptions = HashSet::new();

    for list in lists.iter().filter(|l| l.is_enabled) {
        let path = filter_list_cache_path(&list.id);
        if let Ok(content) = fs::read_to_string(&path) {
            let (b, e) = parse_filter_list_rules(&content);
            all_blocked.extend(b);
            all_exceptions.extend(e);
        }
    }

    let total_rules = all_blocked.len();
    if let Ok(mut guard) = dynamic_filter_lock().write() {
        guard.blocked_domains = all_blocked;
        guard.exception_domains = all_exceptions;
        guard.total_rules = total_rules;
    }
    total_rules
}

#[cfg(test)]
pub fn set_dynamic_filter_rules_for_test(blocked: HashSet<String>, exceptions: HashSet<String>) {
    let total_rules = blocked.len();
    if let Ok(mut guard) = dynamic_filter_lock().write() {
        guard.blocked_domains = blocked;
        guard.exception_domains = exceptions;
        guard.total_rules = total_rules;
    }
}

pub fn filter_list_needs_update(list: &FilterListModel, interval_hours: i32) -> bool {
    if !list.is_enabled {
        return false;
    }
    if !filter_list_cache_path(&list.id).exists() {
        return true;
    }
    let Some(ref ts) = list.last_updated else {
        return true;
    };
    let Ok(dt) = DateTime::parse_from_rfc3339(ts) else {
        return true;
    };
    let age_secs = (Utc::now() - dt.with_timezone(&Utc)).num_seconds();
    age_secs >= (interval_hours.max(1) as i64) * 3600
}

pub fn fetch_and_cache_filter_list(list: &FilterListModel) -> Result<(usize, String), String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("StreamDock-Shields/1.0")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .get(list.url.trim())
        .send()
        .map_err(|e| format!("Download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }
    let body = resp
        .text()
        .map_err(|e| format!("Read body failed: {e}"))?;
    let (blocked, exceptions) = parse_filter_list_rules(&body);
    let rule_count = blocked.len() + exceptions.len();
    if rule_count == 0 {
        return Err("No valid domain rules found in downloaded list.".to_string());
    }

    let dir = filter_lists_cache_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Cache dir error: {e}"))?;
    let cache_path = filter_list_cache_path(&list.id);
    fs::write(&cache_path, body.as_bytes()).map_err(|e| format!("Write cache failed: {e}"))?;

    Ok((rule_count, Utc::now().to_rfc3339()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShieldsLevel {
    Off,
    Standard,
    Aggressive,
}

impl ShieldsLevel {
    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "off" | "disabled" => Self::Off,
            "aggressive" | "strict" => Self::Aggressive,
            _ => Self::Standard,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Standard => "Standard",
            Self::Aggressive => "Aggressive",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ShieldsConfig {
    pub enabled: bool,
    pub level: ShieldsLevel,
    pub cosmetic_filtering: bool,
    pub strip_tracking_params: bool,
    pub block_annoyances: bool,
    pub allowlisted_hosts: Vec<String>,
    pub custom_block_hosts: Vec<String>,
}

impl Default for ShieldsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            level: ShieldsLevel::Standard,
            cosmetic_filtering: true,
            strip_tracking_params: true,
            block_annoyances: true,
            allowlisted_hosts: Vec::new(),
            custom_block_hosts: Vec::new(),
        }
    }
}

impl ShieldsConfig {
    pub fn is_active(&self) -> bool {
        self.enabled && self.level != ShieldsLevel::Off
    }

    pub fn is_host_allowlisted(&self, page_host: &str) -> bool {
        let host = normalize_host(page_host);
        if host.is_empty() {
            return false;
        }
        self.allowlisted_hosts
            .iter()
            .any(|entry| host_matches_rule(&host, entry))
    }

    pub fn is_custom_blocked(&self, req_host: &str) -> bool {
        let host = normalize_host(req_host);
        if host.is_empty() {
            return false;
        }
        self.custom_block_hosts
            .iter()
            .any(|entry| host_matches_rule(&host, entry))
    }
}

pub fn parse_host_list(raw: &str) -> Vec<String> {
    raw.split(|c: char| c == ',' || c == '\n' || c == '\r' || c == ';')
        .map(normalize_host)
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn normalize_host(raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase();
    if let Ok(parsed) = Url::parse(&trimmed) {
        if let Some(h) = parsed.host_str() {
            return h.trim_start_matches("www.").trim_end_matches('.').to_string();
        }
    }
    trimmed
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .trim_start_matches("www.")
        .trim_end_matches('.')
        .to_string()
}

pub fn host_matches_rule(host: &str, rule: &str) -> bool {
    let h = normalize_host(host);
    let r = normalize_host(rule);
    if h.is_empty() || r.is_empty() {
        return false;
    }
    h == r
        || (h.len() > r.len()
            && h.ends_with(&r)
            && h.as_bytes().get(h.len() - r.len() - 1) == Some(&b'.'))
}

/// Returns approximate registrable domain (eTLD+1 heuristic) to differentiate 1st-party vs 3rd-party requests.
pub fn registrable_domain(host: &str) -> String {
    let h = normalize_host(host);
    let parts: Vec<&str> = h.split('.').filter(|p| !p.is_empty()).collect();
    if parts.len() <= 2 {
        return h;
    }
    let last = parts[parts.len() - 1];
    let second = parts[parts.len() - 2];
    if parts.len() >= 3
        && last.len() == 2
        && matches!(second, "co" | "com" | "org" | "net" | "gov" | "edu" | "ac")
    {
        return parts[parts.len() - 3..].join(".");
    }
    parts[parts.len() - 2..].join(".")
}

fn ad_tracker_domain_set() -> &'static HashSet<&'static str> {
    static SET: OnceLock<HashSet<&'static str>> = OnceLock::new();
    SET.get_or_init(|| {
        [
            // Google Ads / DoubleClick / Analytics / Tag Manager
            "doubleclick.net",
            "googleadservices.com",
            "googlesyndication.com",
            "googletagservices.com",
            "googletagmanager.com",
            "google-analytics.com",
            "adservice.google.com",
            "adservice.google.co.in",
            "adservice.google.co.uk",
            "pagead2.googlesyndication.com",
            "tpc.googlesyndication.com",
            "adsensecustomsearchads.com",
            "crashlytics.com",
            "app-measurement.com",
            "firebase-settings.crashlytics.com",
            // Amazon / Retail / Commerce Ads
            "amazon-adsystem.com",
            "aax.amazon-adsystem.com",
            "fls-na.amazon-adsystem.com",
            "fls-eu.amazon-adsystem.com",
            "advertising.com",
            "adsystem.com",
            // Social Tracking Pixels & Ad SDKs
            "connect.facebook.net",
            "pixel.facebook.com",
            "an.facebook.com",
            "analytics.tiktok.com",
            "ads.tiktok.com",
            "business-api.tiktok.com",
            "tr.snapchat.com",
            "sc-static.net",
            "ads-twitter.com",
            "analytics.twitter.com",
            "static.ads-twitter.com",
            "px.ads.linkedin.com",
            "snap.licdn.com",
            "bat.bing.com",
            "c.bing.com",
            "ct.pinterest.com",
            "log.pinterest.com",
            "trk.pinterest.com",
            "alb.reddit.com",
            "events.reddit.com",
            "events.redditmedia.com",
            "ads.yahoo.com",
            "analytics.yahoo.com",
            "udc.yahoo.com",
            // Content Recommendation & Native Ads
            "taboola.com",
            "outbrain.com",
            "mgid.com",
            "revcontent.com",
            "zergnet.com",
            "nativo.com",
            "sharethrough.com",
            "connatix.com",
            // Programmatic Exchanges, SSPs & DSPs
            "criteo.com",
            "criteo.net",
            "rtbhouse.com",
            "adnxs.com",
            "ib.adnxs.com",
            "pubmatic.com",
            "rubiconproject.com",
            "openx.net",
            "casalemedia.com",
            "indexww.com",
            "33across.com",
            "yieldmo.com",
            "triplelift.com",
            "spotxchange.com",
            "spotx.tv",
            "smartadserver.com",
            "teads.tv",
            "sovrn.com",
            "lijit.com",
            "gumgum.com",
            "kargo.com",
            "mediavine.com",
            "adthrive.com",
            "raptive.com",
            "ezoic.net",
            "ezojs.com",
            "buysellads.com",
            "carbonads.com",
            "srv.carbonads.net",
            "bidswitch.net",
            "rlcdn.com",
            "demdex.net",
            "krxd.net",
            "bluekai.com",
            "exelator.com",
            "tapad.com",
            "agkn.com",
            "mathtag.com",
            "contextweb.com",
            "turn.com",
            "adform.net",
            "adtech.de",
            "adtechus.com",
            "zemanta.com",
            "bidr.io",
            "adsrvr.org",
            "crwdcntrl.net",
            "eyeota.net",
            "liadm.com",
            "id5-sync.com",
            "liveintent.com",
            "media.net",
            "prebid.org",
            "adition.com",
            "adobedtm.com",
            "omtrdc.net",
            "2o7.net",
            "everesttech.net",
            "sizmek.com",
            "serving-sys.com",
            "flashtalking.com",
            "innovid.com",
            "springserve.com",
            "tremorhub.com",
            "fwmrm.net",
            "2mdn.net",
            // Analytics, Telemetry, Heatmaps & Session Replay
            "scorecardresearch.com",
            "sb.scorecardresearch.com",
            "quantserve.com",
            "comscore.com",
            "imrworldwide.com",
            "segment.io",
            "segment.com",
            "api.segment.io",
            "cdn.segment.com",
            "mixpanel.com",
            "api.mixpanel.com",
            "mxpnl.com",
            "amplitude.com",
            "api.amplitude.com",
            "api2.amplitude.com",
            "heapanalytics.com",
            "hotjar.com",
            "hotjar.io",
            "fullstory.com",
            "rs.fullstory.com",
            "logrocket.com",
            "r.lr-ingest.io",
            "mouseflow.com",
            "crazyegg.com",
            "clarity.ms",
            "luckyorange.com",
            "inspectlet.com",
            "chartbeat.com",
            "chartbeat.net",
            "newrelic.com",
            "nr-data.net",
            "bam.nr-data.net",
            "js-agent.newrelic.com",
            "bugsnag.com",
            "notify.bugsnag.com",
            "rollbar.com",
            "pendo.io",
            "cdn.pendo.io",
            "appcues.com",
            "posthog.com",
            "app.posthog.com",
            "plausible.io",
            "matomo.cloud",
            // Attribution & Marketing Pixels
            "branch.io",
            "app.link",
            "adjust.com",
            "appsflyer.com",
            "kochava.com",
            "singular.net",
            "moatads.com",
            "doubleverify.com",
            "adsafeprotected.com",
            "integralads.com",
            "marketo.net",
            "mktoresp.com",
            "pardot.com",
            "hs-analytics.net",
            "hs-scripts.com",
            "hsadspixel.net",
            "js.hs-banner.com",
            "track.hubspot.com",
            "braze.com",
            "braze.eu",
            "klaviyo.com",
            "a.klaviyo.com",
            "iterable.com",
            "onesignal.com",
            "spade.twitch.tv",
            // Popunder / Aggressive / Push Ad Networks
            "popads.net",
            "popcash.net",
            "propellerads.com",
            "adsterra.com",
            "highperformanceformat.com",
            "hilltopads.net",
            "exoclick.com",
            "juicyads.com",
            "trafficjunky.net",
            "clickadu.com",
            "pushground.com",
            "richpush.co",
            "monetag.com",
            "onclickalgo.com",
            "acscdn.com",
            "coinhive.com",
            "coin-hive.com",
            "jsecoin.com",
        ]
        .into_iter()
        .collect()
    })
}

fn annoyance_domain_set() -> &'static HashSet<&'static str> {
    static SET: OnceLock<HashSet<&'static str>> = OnceLock::new();
    SET.get_or_init(|| {
        [
            "cookielaw.org",
            "cdn.cookielaw.org",
            "geolocation.onetrust.com",
            "cookiebot.com",
            "consent.cookiebot.com",
            "consentcdn.cookiebot.com",
            "sdk.privacy-center.org",
            "cdn.privacy-mgmt.com",
            "quantcast.mgr.consensu.org",
            "consent.trustarc.com",
            "cookie-script.com",
            "cdn.cookie-script.com",
            "osano.com",
            "cmp.osano.com",
            "usercentrics.eu",
            "app.usercentrics.eu",
            "termly.io",
            "cookieyes.com",
            "cdn-cookieyes.com",
        ]
        .into_iter()
        .collect()
    })
}

fn matches_owned_domain_set(host: &str, set: &HashSet<String>) -> bool {
    if set.is_empty() {
        return false;
    }
    let mut cur = host;
    loop {
        if set.contains(cur) {
            return true;
        }
        match cur.find('.') {
            Some(idx) if idx + 1 < cur.len() => {
                cur = &cur[idx + 1..];
            }
            _ => break,
        }
    }
    false
}

fn matches_domain_set(host: &str, set: &HashSet<&'static str>) -> bool {
    let mut cur = host;
    loop {
        if set.contains(cur) {
            return true;
        }
        match cur.find('.') {
            Some(idx) if idx + 1 < cur.len() => {
                cur = &cur[idx + 1..];
            }
            _ => break,
        }
    }
    false
}

/// Evaluates whether a network request should be blocked by StreamDock Shields.
/// Returns `Some(matched_host)` if blocked, or `None` if allowed.
pub fn should_block_request(
    cfg: &ShieldsConfig,
    request_url: &str,
    page_url: &str,
    is_main_document: bool,
) -> Option<String> {
    if !cfg.is_active() {
        return None;
    }

    let parsed_req = Url::parse(request_url).ok()?;
    let scheme = parsed_req.scheme();
    if scheme != "http" && scheme != "https" {
        return None;
    }

    let req_host_raw = parsed_req.host_str()?;
    let req_host = normalize_host(req_host_raw);
    if req_host.is_empty() {
        return None;
    }

    let page_host = Url::parse(page_url)
        .ok()
        .and_then(|u| u.host_str().map(normalize_host))
        .unwrap_or_default();

    // Per-site Shields Down override
    if !page_host.is_empty() && cfg.is_host_allowlisted(&page_host) {
        return None;
    }

    // Never block navigating to a primary site unless it's explicitly in the custom blocklist
    if is_main_document {
        if cfg.is_custom_blocked(&req_host) {
            return Some(req_host);
        }
        return None;
    }

    // User custom block hosts
    if cfg.is_custom_blocked(&req_host) {
        return Some(req_host);
    }

    // Dynamic online filter lists (with exception rule support)
    let (dyn_excepted, dyn_blocked) = if let Ok(guard) = dynamic_filter_lock().read() {
        (
            matches_owned_domain_set(&req_host, &guard.exception_domains),
            matches_owned_domain_set(&req_host, &guard.blocked_domains),
        )
    } else {
        (false, false)
    };
    if dyn_excepted {
        return None;
    }
    if dyn_blocked {
        return Some(req_host);
    }

    // Built-in known ad & tracker domains
    if matches_domain_set(&req_host, ad_tracker_domain_set()) {
        return Some(req_host);
    }

    // Optional cookie / annoyance CMP scripts
    if cfg.block_annoyances && matches_domain_set(&req_host, annoyance_domain_set()) {
        return Some(req_host);
    }

    let same_site = !page_host.is_empty()
        && registrable_domain(&req_host) == registrable_domain(&page_host);

    // YouTube-specific ad & tracking endpoints (safe while preserving player video streams)
    let path_lower = parsed_req.path().to_ascii_lowercase();
    let query_lower = parsed_req.query().unwrap_or("").to_ascii_lowercase();
    let is_youtube_page = page_host.ends_with("youtube.com") || req_host.ends_with("youtube.com");
    if is_youtube_page
        && (path_lower.starts_with("/pagead/")
            || path_lower.starts_with("/ptracking")
            || path_lower.starts_with("/api/stats/ads")
            || path_lower.starts_with("/get_midroll_info")
            || (path_lower.contains("/youtubei/v1/player/ad_break")))
    {
        return Some(req_host);
    }

    // Third-party EasyList-style URL / path heuristics
    if !same_site {
        if path_lower.contains("/pagead/")
            || path_lower.contains("/gampad/")
            || path_lower.contains("/pcs/activeview")
            || path_lower.contains("/adserver/")
            || path_lower.contains("/adservice/")
            || path_lower.contains("/fbevents.js")
            || path_lower.contains("/gtag/js")
            || path_lower.contains("/gtm.js")
            || path_lower.contains("/analytics.js")
            || path_lower.contains("/prebid")
            || path_lower.ends_with("/ads.js")
            || path_lower.ends_with("/ad.js")
            || path_lower.ends_with("/beacon.js")
            || query_lower.contains("ad_type=")
            || query_lower.contains("adunit=")
        {
            return Some(req_host);
        }
    }

    // Aggressive mode catches dedicated ad/telemetry subdomains even on first-party or obscure CDNs
    if cfg.level == ShieldsLevel::Aggressive {
        let first_label = req_host_raw
            .to_ascii_lowercase()
            .split('.')
            .next()
            .unwrap_or("")
            .to_string();
        if matches!(
            first_label.as_str(),
            "ads"
                | "ad"
                | "adx"
                | "adservice"
                | "adserver"
                | "analytics"
                | "metrics"
                | "telemetry"
                | "pixel"
                | "pixels"
                | "beacon"
                | "tracker"
                | "tracking"
                | "stats"
        ) && !same_site
        {
            return Some(req_host);
        }
        if same_site
            && matches!(
                first_label.as_str(),
                "ads" | "adservice" | "adserver" | "metrics" | "telemetry" | "pixel" | "tracking"
            )
        {
            return Some(req_host);
        }
    }

    None
}

/// Strips Brave-style tracking query parameters (`utm_*`, `fbclid`, `gclid`, etc.) while keeping functional query params.
pub fn strip_tracking_query_params(raw_url: &str) -> Option<String> {
    let mut parsed = Url::parse(raw_url).ok()?;
    let scheme = parsed.scheme();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let orig_query = parsed.query()?;
    if orig_query.is_empty() {
        return None;
    }

    let kept: Vec<(String, String)> = parsed
        .query_pairs()
        .filter(|(k, _)| {
            let kl = k.to_ascii_lowercase();
            !(kl.starts_with("utm_")
                || matches!(
                    kl.as_str(),
                    "fbclid"
                        | "gclid"
                        | "gbraid"
                        | "wbraid"
                        | "dclid"
                        | "msclkid"
                        | "mc_cid"
                        | "mc_eid"
                        | "igshid"
                        | "igsh"
                        | "_hsenc"
                        | "_hsmi"
                        | "yclid"
                        | "vero_id"
                        | "oly_enc_id"
                        | "oly_anon_id"
                        | "trk_contact"
                        | "trk_msg"
                        | "trk_module"
                        | "trk_sid"
                ))
        })
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    let orig_count = parsed.query_pairs().count();
    if kept.len() == orig_count {
        return None;
    }

    if kept.is_empty() {
        parsed.set_query(None);
    } else {
        let mut pairs = parsed.query_pairs_mut();
        pairs.clear();
        for (k, v) in &kept {
            pairs.append_pair(k, v);
        }
        drop(pairs);
    }
    Some(parsed.into())
}

/// Builds the lightweight JS cosmetic filter, beacon blocker & YouTube ad cleaner injected per document.
pub fn build_shields_cosmetic_script(cfg: &ShieldsConfig) -> Option<String> {
    if !cfg.is_active() {
        return None;
    }

    let allow_json = serde_json::to_string(&cfg.allowlisted_hosts).unwrap_or_else(|_| "[]".into());
    let custom_json =
        serde_json::to_string(&cfg.custom_block_hosts).unwrap_or_else(|_| "[]".into());
    let cosmetic = cfg.cosmetic_filtering;
    let annoyances = cfg.block_annoyances;
    let aggressive = cfg.level == ShieldsLevel::Aggressive;

    let script = format!(
        r#"(function() {{
  try {{
    const allowList = {allow_json};
    const customBlocks = {custom_json};
    const cosmeticOn = {cosmetic};
    const annoyancesOn = {annoyances};
    const aggressive = {aggressive};

    const curHost = (location.hostname || '').toLowerCase().replace(/^www\./, '');
    const hostMatches = (h, rule) => {{
      const r = (rule || '').toLowerCase().replace(/^www\./, '');
      return r && (h === r || h.endsWith('.' + r));
    }};
    if (allowList.some(r => hostMatches(curHost, r))) return;

    // 1. Block tracking beacons targeting ad/analytics domains
    if (navigator && typeof navigator.sendBeacon === 'function') {{
      const origBeacon = navigator.sendBeacon.bind(navigator);
      const blockedRe = /(doubleclick\.net|google-analytics\.com|googlesyndication\.com|facebook\.net|clarity\.ms|hotjar\.|mixpanel\.|amplitude\.com|segment\.io|scorecardresearch\.com|\/pagead\/|\/api\/stats\/ads|\/ptracking)/i;
      navigator.sendBeacon = function(url, data) {{
        try {{
          const s = String(url || '');
          if (blockedRe.test(s) || customBlocks.some(r => s.toLowerCase().includes(r))) {{
            return true;
          }}
        }} catch (_) {{}}
        return origBeacon(url, data);
      }};
    }}

    // 2. Cosmetic CSS filter hiding ad slots cleanly without breaking layout
    if (cosmeticOn) {{
      const baseSelectors = [
        'ins.adsbygoogle',
        '[id^="div-gpt-ad"]',
        '[id^="google_ads_iframe"]',
        '[data-google-query-id]',
        '[data-ad-slot]',
        'amp-ad',
        'amp-embed',
        'ytd-ad-slot-renderer',
        'ytd-promoted-sparkles-web-renderer',
        'ytd-promoted-sparkles-text-search-renderer',
        'ytd-display-ad-renderer',
        'ytd-companion-slot-renderer',
        'ytd-in-feed-ad-layout-renderer',
        'ytd-banner-promo-renderer',
        '#masthead-ad',
        '#player-ads',
        '.ytp-ad-overlay-container',
        '.ytp-ad-message-container',
        '.ytp-ad-image-overlay'
      ];
      const aggressiveSelectors = aggressive ? [
        '.ad-banner',
        '.ad-container',
        '.advertisement',
        '[data-testid="ad"]',
        '[aria-label="Advertisement"]',
        '[aria-label="Sponsored"]'
      ] : [];
      const annoyanceSelectors = annoyancesOn ? [
        '#onetrust-consent-sdk',
        '.onetrust-pc-dark-filter',
        '#CybotCookiebotDialog',
        '.fc-consent-root'
      ] : [];
      const css = baseSelectors.concat(aggressiveSelectors, annoyanceSelectors)
        .join(',\n') + ' {{ display: none !important; visibility: hidden !important; }}';

      const injectStyle = () => {{
        const root = document.head || document.documentElement;
        if (!root || document.getElementById('streamdock-shields-css')) return;
        const st = document.createElement('style');
        st.id = 'streamdock-shields-css';
        st.textContent = css;
        root.appendChild(st);
      }};
      if (document.head || document.documentElement) injectStyle();
      else document.addEventListener('DOMContentLoaded', injectStyle, {{ once: true }});
    }}

    // 3. YouTube Player Ad Skipper / Cleanup (runs only on youtube.com)
    if (curHost === 'youtube.com' || curHost.endsWith('.youtube.com')) {{
      const cleanYtAd = () => {{
        try {{
          const skipBtn = document.querySelector(
            '.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern'
          );
          if (skipBtn && typeof skipBtn.click === 'function') skipBtn.click();
          const player = document.querySelector('#movie_player');
          const video = document.querySelector('video.html5-main-video');
          if (player && player.classList.contains('ad-showing') && video) {{
            if (!video.muted) video.muted = true;
            if (isFinite(video.duration) && video.duration > 0 && video.currentTime < video.duration - 0.15) {{
              video.currentTime = video.duration;
            }}
          }}
        }} catch (_) {{}}
      }};
      window.setInterval(cleanYtAd, 350);
    }}
  }} catch (_) {{}}
}})();"#
    );
    Some(script)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_ad_networks_and_respects_site_allowlist() {
        let mut cfg = ShieldsConfig::default();
        assert_eq!(
            should_block_request(
                &cfg,
                "https://securepubads.g.doubleclick.net/gampad/ads?id=1",
                "https://www.youtube.com/watch?v=123",
                false
            ),
            Some("securepubads.g.doubleclick.net".to_string())
        );
        assert_eq!(
            should_block_request(
                &cfg,
                "https://www.youtube.com/youtubei/v1/player/ad_break",
                "https://www.youtube.com/watch?v=123",
                false
            ),
            Some("youtube.com".to_string())
        );
        // Legitimate media CDN stays allowed
        assert_eq!(
            should_block_request(
                &cfg,
                "https://i.ytimg.com/vi/abc/hqdefault.jpg",
                "https://www.youtube.com/watch?v=123",
                false
            ),
            None
        );

        // Allowlisting youtube.com pauses Shields for youtube.com
        cfg.allowlisted_hosts.push("youtube.com".to_string());
        assert_eq!(
            should_block_request(
                &cfg,
                "https://securepubads.g.doubleclick.net/gampad/ads?id=1",
                "https://www.youtube.com/watch?v=123",
                false
            ),
            None
        );
    }

    #[test]
    fn aggressive_level_blocks_first_party_telemetry_subdomains() {
        let mut cfg = ShieldsConfig::default();
        assert_eq!(
            should_block_request(
                &cfg,
                "https://telemetry.example.com/collect",
                "https://example.com/home",
                false
            ),
            None
        );
        cfg.level = ShieldsLevel::Aggressive;
        assert_eq!(
            should_block_request(
                &cfg,
                "https://telemetry.example.com/collect",
                "https://example.com/home",
                false
            ),
            Some("telemetry.example.com".to_string())
        );
    }

    #[test]
    fn strips_tracking_query_parameters_cleanly() {
        let dirty = "https://example.com/article?id=42&utm_source=twitter&utm_medium=social&fbclid=xyz123";
        assert_eq!(
            strip_tracking_query_params(dirty),
            Some("https://example.com/article?id=42".to_string())
        );
        assert_eq!(
            strip_tracking_query_params("https://example.com/page?utm_campaign=launch"),
            Some("https://example.com/page".to_string())
        );
        assert_eq!(
            strip_tracking_query_params("https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
            None
        );
    }

    #[test]
    fn parses_hosts_easylist_and_exception_filter_rules() {
        let sample = r#"
! Title: Sample List
[Adblock Plus 2.0]
# Hosts lines
0.0.0.0 adserver.test.example
127.0.0.1 tracker.sub.example # inline comment
0.0.0.0 localhost
# Plain domains
pixel.metrics.example
# Adblock Plus domain rules & exceptions
||banner-ads.example^$third-party
||cdn.example.org/specific/ad.js
@@||allowed.adserver.test.example^
##.ad-slot
"#;
        let (blocked, exceptions) = parse_filter_list_rules(sample);
        assert!(blocked.contains("adserver.test.example"));
        assert!(blocked.contains("tracker.sub.example"));
        assert!(blocked.contains("pixel.metrics.example"));
        assert!(blocked.contains("banner-ads.example"));
        // Path-only rule should NOT blanket-block whole cdn.example.org
        assert!(!blocked.contains("cdn.example.org"));
        assert!(!blocked.contains("localhost"));
        assert!(exceptions.contains("allowed.adserver.test.example"));

        set_dynamic_filter_rules_for_test(blocked, exceptions);
        let cfg = ShieldsConfig::default();
        assert_eq!(
            should_block_request(
                &cfg,
                "https://sub.banner-ads.example/load.js",
                "https://example.com",
                false
            ),
            Some("sub.banner-ads.example".to_string())
        );
        // Exception overrides domain block
        assert_eq!(
            should_block_request(
                &cfg,
                "https://allowed.adserver.test.example/ok.js",
                "https://example.com",
                false
            ),
            None
        );
        set_dynamic_filter_rules_for_test(HashSet::new(), HashSet::new());
    }
}
