use crate::adblock::{parse_host_list, ShieldsConfig, ShieldsLevel};
use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppModel {
    pub id: String,
    pub display_name: String,
    pub original_url: String,
    pub resolved_url: String,
    pub description: String,
    pub cover_image_path: String,
    pub icon_path: String,
    pub accent_color_hex: String,
    pub browser_profile_id: Option<String>,
    pub folder_id: Option<String>,
    pub pinned_order_index: Option<i32>,
    pub order_index: i32,
    pub sort_order: i32,
    pub created_date: String,
    pub modified_date: String,
    pub launch_count: i32,
    pub last_launched: Option<String>,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub is_deleted: bool,
    pub is_custom_icon: bool,
    pub is_custom_cover: bool,
    pub is_custom_accent_color: bool,
    pub last_metadata_refresh: Option<String>,
    pub last_artwork_refresh: Option<String>,
}

impl AppModel {
    pub fn friendly_host(&self) -> String {
        if let Ok(parsed) = url::Url::parse(&self.original_url) {
            if let Some(host) = parsed.host_str() {
                return host.strip_prefix("www.").unwrap_or(host).to_string();
            }
        }
        self.original_url.clone()
    }

    pub fn monogram(&self) -> String {
        self.display_name
            .trim()
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "?".to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderModel {
    pub id: String,
    pub name: String,
    pub order_index: i32,
    pub created_date: String,
    pub modified_date: String,
    pub apps: Vec<AppModel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserProfileModel {
    pub id: String,
    pub name: String,
    pub profile_path: String,
    pub created_date: String,
    pub modified_date: String,
    pub last_used: Option<String>,
    pub storage_usage: i64,
    pub is_default: bool,
    pub streamer_mode: bool,
    pub disable_autofill_and_passwords: bool,
    pub accept_language: String,
    pub timezone_override: String,
    pub proxy_type: String,
    pub proxy_host: String,
    pub proxy_port: String,
    pub proxy_username: String,
    pub proxy_password: String,
}

impl BrowserProfileModel {
    pub fn effective_streamer_mode(&self, global_streamer_mode: bool) -> bool {
        self.streamer_mode || global_streamer_mode
    }

    pub fn effective_language(&self) -> String {
        let trimmed = self.accept_language.trim();
        if trimmed.is_empty() {
            "en-US".to_string()
        } else {
            trimmed.to_string()
        }
    }

    /// Formats the optional proxy endpoint as a Chromium `--proxy-server` value (`http://host:port` or `socks5://host:port`).
    pub fn proxy_server_arg(&self) -> Option<String> {
        let scheme = match self.proxy_type.trim() {
            "HTTP" => "http",
            "SOCKS5" => "socks5",
            _ => return None,
        };
        let host = self
            .proxy_host
            .trim()
            .trim_start_matches("http://")
            .trim_start_matches("https://")
            .trim_start_matches("socks5://")
            .trim_end_matches('/');
        let port = self.proxy_port.trim();
        if host.is_empty() || port.is_empty() || port.parse::<u16>().is_err() {
            return None;
        }
        Some(format!("{scheme}://{host}:{port}"))
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserExtensionModel {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub folder_path: String,
    pub is_enabled: bool,
    pub created_date: String,
    #[serde(default)]
    pub runtime_id: String,
    #[serde(default = "default_true")]
    pub is_pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkModel {
    pub id: String,
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub folder_name: String,
    pub app_id: Option<String>,
    pub created_date: String,
}

#[derive(Debug, Clone, Default)]
pub struct ExtensionManifestUi {
    pub popup_path: Option<String>,
    pub options_path: Option<String>,
    pub icon_rel_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataCacheModel {
    pub id: String,
    pub application_id: String,
    pub discovered_title: String,
    pub discovered_description: String,
    pub discovered_cover_image_path: String,
    pub discovered_icon_path: String,
    pub discovered_accent_color_hex: String,
    pub discovery_date: String,
    pub metadata_version: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterListModel {
    pub id: String,
    pub name: String,
    pub url: String,
    pub is_enabled: bool,
    pub is_builtin: bool,
    pub rule_count: usize,
    pub last_updated: Option<String>,
    pub last_error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub show_search_bar: bool,
    pub show_recently_used: bool,
    pub recently_used_limit: i32,
    pub show_pinned_apps: bool,
    pub show_app_names: bool,
    pub card_size: String,
    pub sort_mode: String,
    pub default_zoom_level: f64,
    pub search_engine: String,
    pub hardware_acceleration: bool,
    pub enable_debug_logging: bool,
    pub global_streamer_mode: bool,
    pub show_obs_streamer_toast: bool,
    pub maps_location_mode: String,
    pub maps_custom_coords: String,
    pub shields_enabled: bool,
    pub shields_level: String,
    pub shields_cosmetic_filtering: bool,
    pub shields_strip_tracking_params: bool,
    pub shields_block_annoyances: bool,
    pub shields_allowlisted_hosts: String,
    pub shields_custom_block_hosts: String,
    pub shields_auto_update_lists: bool,
    pub shields_update_interval_hours: i32,
    pub updater_check_on_startup: bool,
    pub updater_include_beta: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "System".to_string(),
            show_search_bar: true,
            show_recently_used: true,
            recently_used_limit: 10,
            show_pinned_apps: true,
            show_app_names: true,
            card_size: "Medium".to_string(),
            sort_mode: "Manual".to_string(),
            default_zoom_level: 1.0,
            search_engine: "Google".to_string(),
            hardware_acceleration: true,
            enable_debug_logging: true,
            global_streamer_mode: true,
            show_obs_streamer_toast: true,
            maps_location_mode: "WorldView".to_string(),
            maps_custom_coords: String::new(),
            shields_enabled: true,
            shields_level: "Standard".to_string(),
            shields_cosmetic_filtering: true,
            shields_strip_tracking_params: true,
            shields_block_annoyances: true,
            shields_allowlisted_hosts: String::new(),
            shields_custom_block_hosts: String::new(),
            shields_auto_update_lists: true,
            shields_update_interval_hours: 24,
            updater_check_on_startup: true,
            updater_include_beta: false,
        }
    }
}

impl AppSettings {
    pub fn to_shields_config(&self) -> ShieldsConfig {
        ShieldsConfig {
            enabled: self.shields_enabled,
            level: ShieldsLevel::from_str_lossy(&self.shields_level),
            cosmetic_filtering: self.shields_cosmetic_filtering,
            strip_tracking_params: self.shields_strip_tracking_params,
            block_annoyances: self.shields_block_annoyances,
            allowlisted_hosts: parse_host_list(&self.shields_allowlisted_hosts),
            custom_block_hosts: parse_host_list(&self.shields_custom_block_hosts),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct DiscoveredMetadata {
    pub discovered_url: String,
    pub title: String,
    pub description: String,
    pub icon_url: String,
    pub cover_image_url: String,
    pub accent_color_hex: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrashSeverity {
    Warning,
    Error,
    Crash,
}

impl CrashSeverity {
    pub fn as_str(&self) -> &'static str {
        match self {
            CrashSeverity::Warning => "WARNING",
            CrashSeverity::Error => "ERROR",
            CrashSeverity::Crash => "CRASH",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CrashLogEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub severity: CrashSeverity,
    pub source: String,
    pub message: String,
    pub exception_type: Option<String>,
    pub stack_trace: Option<String>,
    pub inner_exception: Option<String>,
    pub context_data: Option<String>,
    pub app_version: String,
    pub thread_id: u64,
}

impl CrashLogEntry {
    pub fn new(
        severity: CrashSeverity,
        source: impl Into<String>,
        message: impl Into<String>,
        exception_type: Option<String>,
        stack_trace: Option<String>,
        context_data: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            severity,
            source: source.into(),
            message: message.into(),
            exception_type,
            stack_trace,
            inner_exception: None,
            context_data,
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            thread_id: current_thread_num(),
        }
    }

    pub fn short_time_text(&self) -> String {
        self.timestamp
            .with_timezone(&Local)
            .format("%b %d, %H:%M:%S")
            .to_string()
    }

    pub fn local_timestamp_text(&self) -> String {
        self.timestamp
            .with_timezone(&Local)
            .format("%Y-%m-%d %H:%M:%S%.3f")
            .to_string()
    }

    pub fn format_full_report(&self) -> String {
        let mut out = format!(
            "[{}] [{}] [{}] (Thread {})\nVersion: {}\nMessage: {}\n",
            self.local_timestamp_text(),
            self.severity.as_str(),
            self.source,
            self.thread_id,
            self.app_version,
            self.message
        );
        if let Some(ex) = &self.exception_type {
            if !ex.is_empty() {
                out.push_str(&format!("Exception: {ex}\n"));
            }
        }
        if let Some(ctx) = &self.context_data {
            if !ctx.is_empty() {
                out.push_str(&format!("Context: {ctx}\n"));
            }
        }
        if let Some(st) = &self.stack_trace {
            if !st.is_empty() {
                out.push_str("Stack Trace:\n");
                out.push_str(st);
                out.push('\n');
            }
        }
        if let Some(inner) = &self.inner_exception {
            if !inner.is_empty() {
                out.push_str("Inner Exception:\n");
                out.push_str(inner);
                out.push('\n');
            }
        }
        out
    }
}

fn current_thread_num() -> u64 {
    unsafe { windows::Win32::System::Threading::GetCurrentThreadId() as u64 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserErrorState {
    None,
    NavigationFailed,
    Timeout,
    Offline,
    CertificateError,
    ProcessCrashed,
    Unknown,
}

impl BrowserErrorState {
    pub fn title(&self) -> &'static str {
        match self {
            BrowserErrorState::None => "",
            BrowserErrorState::NavigationFailed => "Navigation Failed",
            BrowserErrorState::Timeout => "Connection Timed Out",
            BrowserErrorState::Offline => "You are Offline",
            BrowserErrorState::CertificateError => "Security Error",
            BrowserErrorState::ProcessCrashed => "Browser Process Crashed",
            BrowserErrorState::Unknown => "Browser Page Interrupted",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            BrowserErrorState::None => "",
            BrowserErrorState::NavigationFailed => {
                "We couldn't connect to the requested website. It might be temporarily down or moved."
            }
            BrowserErrorState::Timeout => {
                "The server took too long to respond. Please check your connection and try again."
            }
            BrowserErrorState::Offline => "It looks like you're not connected to the internet.",
            BrowserErrorState::CertificateError => {
                "This website's security certificate is invalid. It might not be safe to proceed."
            }
            BrowserErrorState::ProcessCrashed => {
                "The WebView2 render process crashed. The incident was saved to Crash Logs."
            }
            BrowserErrorState::Unknown => {
                "An unexpected error occurred while loading or initializing this page."
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadState {
    InProgress,
    Completed,
    Interrupted,
}

#[derive(Debug, Clone)]
pub struct DownloadItem {
    pub id: String,
    pub file_name: String,
    pub file_path: String,
    pub bytes_received: i64,
    pub total_bytes: i64,
    pub state: DownloadState,
    pub interrupt_reason: Option<String>,
}

impl DownloadItem {
    pub fn progress(&self) -> f32 {
        if self.total_bytes > 0 {
            ((self.bytes_received as f32) / (self.total_bytes as f32)).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn status_text(&self) -> String {
        match self.state {
            DownloadState::Completed => {
                let sz = if self.total_bytes > 0 {
                    self.total_bytes
                } else {
                    self.bytes_received
                };
                format!("{} • Completed", format_bytes(sz as u64))
            }
            DownloadState::Interrupted => match &self.interrupt_reason {
                Some(r) if !r.is_empty() => format!("Failed: {r}"),
                _ => "Interrupted".to_string(),
            },
            DownloadState::InProgress => {
                if self.total_bytes > 0 {
                    let pct = (self.progress() * 100.0).round();
                    format!(
                        "{} / {} ({pct:.0}%)",
                        format_bytes(self.bytes_received as u64),
                        format_bytes(self.total_bytes as u64)
                    )
                } else {
                    format!("{} downloaded...", format_bytes(self.bytes_received as u64))
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CleanupReport {
    pub files_removed: usize,
    pub bytes_freed: u64,
    pub database_optimized: bool,
    pub storage_before: u64,
    pub storage_after: u64,
}

#[derive(Debug, Clone, Default)]
pub struct StorageSizes {
    pub database: u64,
    pub image_cache: u64,
    pub browser_profiles: u64,
    pub logs: u64,
    pub total: u64,
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut val = bytes as f64;
    let mut idx = 0;
    while val >= 1024.0 && idx < UNITS.len() - 1 {
        val /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{val:.2} {}", UNITS[idx])
    }
}

/// Redacts Windows user-directory usernames (`C:\Users\<RealName>\...`) for safe on-stream UI rendering.
pub fn redact_sensitive_paths(input: &str) -> String {
    let re = regex::Regex::new(r"(?i)([A-Za-z]:\\Users\\)([^\\/\s]+)").ok();
    match re {
        Some(r) => r.replace_all(input, "${1}<User>").into_owned(),
        None => input.to_string(),
    }
}

pub const DEFAULT_SAFE_MAPS_URL: &str = "https://www.google.com/maps/@20.0,0.0,2z";

/// Resolves safe `(lat, lng, zoom)` coordinates from user settings (`WorldView` or `lat,lng,zoom`).
pub fn resolve_safe_maps_coords(mode: &str, custom_coords: &str) -> (f64, f64, f64) {
    if mode != "Custom" {
        return (20.0, 0.0, 2.0);
    }
    let parts: Vec<&str> = custom_coords
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() < 2 {
        return (20.0, 0.0, 2.0);
    }
    let Ok(lat) = parts[0].parse::<f64>() else {
        return (20.0, 0.0, 2.0);
    };
    let Ok(lng) = parts[1].parse::<f64>() else {
        return (20.0, 0.0, 2.0);
    };
    if !lat.is_finite()
        || !lng.is_finite()
        || !(-90.0..=90.0).contains(&lat)
        || !(-180.0..=180.0).contains(&lng)
    {
        return (20.0, 0.0, 2.0);
    }
    let zoom_raw = parts
        .get(2)
        .map(|s| s.trim_end_matches(['z', 'Z']).trim())
        .unwrap_or("10");
    let zoom = zoom_raw
        .parse::<f64>()
        .ok()
        .filter(|z| z.is_finite() && (1.0..=21.0).contains(z))
        .unwrap_or(10.0);
    (lat, lng, zoom)
}

/// Extracts `(lat, lng, zoom)` from a resolved safe Google Maps URL (falling back to World View).
pub fn extract_safe_maps_coords(safe_target_url: &str) -> (f64, f64, f64) {
    if let Some(idx) = safe_target_url.find("/@") {
        let rest = &safe_target_url[idx + 2..];
        let coord_seg = rest.split(['/', '?', '#']).next().unwrap_or("");
        return resolve_safe_maps_coords("Custom", coord_seg);
    }
    (20.0, 0.0, 2.0)
}

/// Resolves the Streamer Mode safe Maps landing URL from user settings (`WorldView` or `lat,lng,zoom`).
pub fn resolve_safe_maps_url(mode: &str, custom_coords: &str) -> String {
    if mode != "Custom" {
        return DEFAULT_SAFE_MAPS_URL.to_string();
    }
    let (lat, lng, zoom) = resolve_safe_maps_coords(mode, custom_coords);
    if (lat - 20.0).abs() < f64::EPSILON && lng.abs() < f64::EPSILON && (zoom - 2.0).abs() < f64::EPSILON {
        return DEFAULT_SAFE_MAPS_URL.to_string();
    }
    format!("https://www.google.com/maps/@{lat},{lng},{zoom}z")
}

fn is_google_domain_root(host_no_www: &str, maps_subdomain: bool) -> bool {
    let prefix = if maps_subdomain { "maps.google." } else { "google." };
    let Some(tld) = host_no_www.strip_prefix(prefix) else {
        return false;
    };
    !tld.is_empty()
        && !tld.starts_with('.')
        && !tld.ends_with('.')
        && tld
            .split('.')
            .all(|seg| !seg.is_empty() && seg.len() <= 12 && seg.chars().all(|c| c.is_ascii_alphanumeric()))
}

fn has_any_nonempty_query(parsed: &url::Url, keys: &[&str]) -> bool {
    parsed.query_pairs().any(|(k, v)| {
        let kl = k.to_ascii_lowercase();
        keys.iter().any(|&t| kl == t) && !v.trim().is_empty()
    })
}

/// Rewrites bare mapping service URLs (Google Maps, Apple Maps, Waze, Mappls/MapmyIndia,
/// HERE WeGo, and OsmAnd) to Streamer Mode safe coordinates when they do not already contain
/// coordinates, searches, places, or routes.
pub fn rewrite_maps_safe_url(raw_url: &str, safe_target_url: &str) -> Option<String> {
    let parsed = url::Url::parse(raw_url.trim()).ok()?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return None;
    }
    let host = parsed.host_str()?.to_ascii_lowercase();
    let host_no_www = host.strip_prefix("www.").unwrap_or(&host);
    let path_lower = parsed.path().to_ascii_lowercase();
    let trimmed_path = path_lower.trim_matches('/');
    let (lat, lng, zoom) = extract_safe_maps_coords(safe_target_url);

    // 1. Google Maps (google.<tld>/maps, maps.google.<tld>)
    let is_maps_sub = is_google_domain_root(host_no_www, true);
    let is_google_root = is_google_domain_root(host_no_www, false);
    if is_maps_sub || is_google_root {
        if path_lower.contains("/@")
            || path_lower.contains("/search/")
            || path_lower.contains("/place/")
            || path_lower.contains("/dir/")
            || path_lower.contains("/contrib/")
            || path_lower.contains("/preview/")
            || path_lower.contains("/embed")
        {
            return None;
        }
        let is_maps_root_path = if is_maps_sub {
            trimmed_path.is_empty() || trimmed_path == "maps"
        } else {
            trimmed_path == "maps"
        };
        if !is_maps_root_path {
            return None;
        }
        if has_any_nonempty_query(
            &parsed,
            &["q", "query", "pb", "ll", "saddr", "daddr", "origin", "destination", "api"],
        ) {
            return None;
        }
        return Some(safe_target_url.to_string());
    }

    // 2. Apple Maps Web (maps.apple.com, beta.maps.apple.com)
    if host == "maps.apple.com" || host == "beta.maps.apple.com" {
        if !(trimmed_path.is_empty() || trimmed_path == "maps" || trimmed_path == "frame") {
            return None;
        }
        if has_any_nonempty_query(
            &parsed,
            &["ll", "center", "q", "query", "address", "saddr", "daddr", "auid", "place-id", "span"],
        ) {
            return None;
        }
        let z = zoom.round().clamp(1.0, 21.0) as i32;
        return Some(format!("https://{host}/?ll={lat},{lng}&z={z}"));
    }

    // 3. Waze Live Map & Embed & Universal Links (waze.com/live-map, embed.waze.com, waze.com/ul)
    if host_no_www == "waze.com" || host == "embed.waze.com" || host == "ul.waze.com" {
        if has_any_nonempty_query(
            &parsed,
            &["lat", "lon", "lng", "ll", "q", "to", "from", "favorite", "venue_id"],
        ) {
            return None;
        }
        let wz = zoom.round().clamp(3.0, 17.0) as i32;
        if host == "embed.waze.com" && (trimmed_path.is_empty() || trimmed_path == "iframe") {
            return Some(format!(
                "https://embed.waze.com/iframe?zoom={wz}&lat={lat}&lon={lng}"
            ));
        }
        if host == "ul.waze.com" || (host_no_www == "waze.com" && trimmed_path == "ul") {
            return Some(format!("https://{host}/ul?ll={lat},{lng}&z={wz}"));
        }
        if host_no_www == "waze.com"
            && (trimmed_path == "live-map" || trimmed_path.ends_with("/live-map"))
        {
            return Some(format!(
                "https://{host}/{trimmed_path}?lat={lat}&lon={lng}&zoom={wz}"
            ));
        }
        return None;
    }

    // 4. Mappls / MapmyIndia (maps.mappls.com, maps.mapmyindia.com, mappls.com/maps)
    if host == "maps.mappls.com"
        || host == "maps.mapmyindia.com"
        || host_no_www == "mappls.com"
    {
        if path_lower.contains("/@")
            || path_lower.contains("/place")
            || path_lower.contains("/search")
            || path_lower.contains("/direction")
            || path_lower.contains("/navigation")
        {
            return None;
        }
        if has_any_nonempty_query(
            &parsed,
            &["q", "places", "center", "lat", "lng", "ll", "pin", "isnav", "destination"],
        ) {
            return None;
        }
        let z = zoom.round().clamp(1.0, 21.0) as i32;
        if (host == "maps.mappls.com" || host == "maps.mapmyindia.com")
            && (trimmed_path.is_empty() || trimmed_path == "maps")
        {
            return Some(format!("https://{host}/@{lat},{lng},{z}z"));
        }
        if host_no_www == "mappls.com" && trimmed_path == "maps" {
            return Some(format!("https://maps.mappls.com/@{lat},{lng},{z}z"));
        }
        return None;
    }

    // 5. HERE WeGo (wego.here.com)
    if host == "wego.here.com" {
        if !(trimmed_path.is_empty() || trimmed_path == "directions") {
            return None;
        }
        if has_any_nonempty_query(&parsed, &["map", "q", "lat", "lon", "lng"]) {
            return None;
        }
        let z = zoom.round().clamp(1.0, 20.0) as i32;
        return Some(format!("https://wego.here.com/?map={lat},{lng},{z},normal"));
    }

    // 6. OsmAnd Web Map (osmand.net/map)
    if host_no_www == "osmand.net" && trimmed_path == "map" {
        if has_any_nonempty_query(&parsed, &["pin", "q"]) {
            return None;
        }
        if let Some(frag) = parsed.fragment() {
            let frag_trim = frag.trim_start_matches('/');
            let mut segs = frag_trim.split('/');
            if segs.next().and_then(|s| s.parse::<f64>().ok()).is_some()
                && segs.next().and_then(|s| s.parse::<f64>().ok()).is_some()
            {
                return None;
            }
        }
        let z = zoom.round().clamp(1.0, 20.0) as i32;
        return Some(format!("https://{host}/map/#{z}/{lat}/{lng}"));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_safe_redirect_protects_all_map_providers_and_preserves_deep_links() {
        let safe = resolve_safe_maps_url("WorldView", "");
        assert_eq!(safe, DEFAULT_SAFE_MAPS_URL);

        // Google Maps
        assert_eq!(
            rewrite_maps_safe_url("https://www.google.com/maps", &safe).as_deref(),
            Some(DEFAULT_SAFE_MAPS_URL)
        );
        assert_eq!(
            rewrite_maps_safe_url("https://maps.google.com/", &safe).as_deref(),
            Some(DEFAULT_SAFE_MAPS_URL)
        );
        assert_eq!(
            rewrite_maps_safe_url("https://www.google.co.in/maps/?hl=en", &safe).as_deref(),
            Some(DEFAULT_SAFE_MAPS_URL)
        );
        assert_eq!(
            rewrite_maps_safe_url("https://maps.google.de/maps", &safe).as_deref(),
            Some(DEFAULT_SAFE_MAPS_URL)
        );
        assert_eq!(rewrite_maps_safe_url(DEFAULT_SAFE_MAPS_URL, &safe), None);
        assert_eq!(
            rewrite_maps_safe_url("https://www.google.com/maps/@35.68,139.76,12z", &safe),
            None
        );
        assert_eq!(
            rewrite_maps_safe_url("https://www.google.com/maps/place/Tokyo+Tower/", &safe),
            None
        );
        assert_eq!(
            rewrite_maps_safe_url("https://www.google.com/maps/search/ramen/", &safe),
            None
        );
        assert_eq!(
            rewrite_maps_safe_url("https://www.google.com/maps/dir/NYC/Boston", &safe),
            None
        );
        assert_eq!(
            rewrite_maps_safe_url("https://www.google.com/maps?q=Seattle", &safe),
            None
        );
        assert_eq!(
            rewrite_maps_safe_url("https://www.google.com/search?q=maps", &safe),
            None
        );
        assert_eq!(
            rewrite_maps_safe_url("https://evil-google.com/maps", &safe),
            None
        );

        // Apple Maps
        assert_eq!(
            rewrite_maps_safe_url("https://maps.apple.com/", &safe).as_deref(),
            Some("https://maps.apple.com/?ll=20,0&z=2")
        );
        assert_eq!(
            rewrite_maps_safe_url("https://maps.apple.com/?ll=35.68,139.76&z=12", &safe),
            None
        );
        assert_eq!(
            rewrite_maps_safe_url("https://maps.apple.com/?q=Shibuya", &safe),
            None
        );

        // Waze
        assert_eq!(
            rewrite_maps_safe_url("https://www.waze.com/live-map", &safe).as_deref(),
            Some("https://www.waze.com/live-map?lat=20&lon=0&zoom=3")
        );
        assert_eq!(
            rewrite_maps_safe_url("https://www.waze.com/live-map?lat=35.68&lon=139.76&zoom=12", &safe),
            None
        );
        assert_eq!(
            rewrite_maps_safe_url("https://embed.waze.com/iframe", &safe).as_deref(),
            Some("https://embed.waze.com/iframe?zoom=3&lat=20&lon=0")
        );

        // Mappls (MapmyIndia)
        assert_eq!(
            rewrite_maps_safe_url("https://maps.mappls.com/", &safe).as_deref(),
            Some("https://maps.mappls.com/@20,0,2z")
        );
        assert_eq!(
            rewrite_maps_safe_url("https://maps.mapmyindia.com/", &safe).as_deref(),
            Some("https://maps.mapmyindia.com/@20,0,2z")
        );
        assert_eq!(
            rewrite_maps_safe_url("https://mappls.com/X5OCK9", &safe),
            None
        );
        assert_eq!(
            rewrite_maps_safe_url("https://maps.mappls.com/@28.61,77.23,12z", &safe),
            None
        );

        // HERE WeGo
        assert_eq!(
            rewrite_maps_safe_url("https://wego.here.com/", &safe).as_deref(),
            Some("https://wego.here.com/?map=20,0,2,normal")
        );
        assert_eq!(
            rewrite_maps_safe_url("https://wego.here.com/?map=52.51604,13.37691,10,normal", &safe),
            None
        );

        // OsmAnd
        assert_eq!(
            rewrite_maps_safe_url("https://osmand.net/map/", &safe).as_deref(),
            Some("https://osmand.net/map/#2/20/0")
        );
        assert_eq!(
            rewrite_maps_safe_url("https://osmand.net/map/#9/52.3924/6.3116", &safe),
            None
        );

        // Custom coordinates applied uniformly across providers
        let custom = resolve_safe_maps_url("Custom", "35.6762, 139.6503, 11");
        assert_eq!(custom, "https://www.google.com/maps/@35.6762,139.6503,11z");
        assert_eq!(
            rewrite_maps_safe_url("https://maps.apple.com/", &custom).as_deref(),
            Some("https://maps.apple.com/?ll=35.6762,139.6503&z=11")
        );
        assert_eq!(
            rewrite_maps_safe_url("https://www.waze.com/live-map", &custom).as_deref(),
            Some("https://www.waze.com/live-map?lat=35.6762&lon=139.6503&zoom=11")
        );
        assert_eq!(
            rewrite_maps_safe_url("https://wego.here.com/", &custom).as_deref(),
            Some("https://wego.here.com/?map=35.6762,139.6503,11,normal")
        );
        assert_eq!(
            rewrite_maps_safe_url("https://osmand.net/map", &custom).as_deref(),
            Some("https://osmand.net/map/#11/35.6762/139.6503")
        );
        assert_eq!(
            resolve_safe_maps_url("Custom", "bad-input"),
            DEFAULT_SAFE_MAPS_URL
        );
    }
}
