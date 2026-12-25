use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use chrono::Utc;
use regex::Regex;
use sha2::{Digest, Sha256};
use url::Url;
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::crash_log::{streamdock_base_dir, CrashLogService};
use crate::db::Database;
use crate::models::{
    AppModel, AppSettings, BrowserExtensionModel, CleanupReport, DiscoveredMetadata,
    ExtensionManifestUi, MetadataCacheModel, StorageSizes,
};

pub fn normalize_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.to_lowercase().starts_with("http://")
        || trimmed.to_lowercase().starts_with("https://")
    {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    }
}

pub fn is_search_query(input: &str) -> bool {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.contains(' ') || !trimmed.contains('.') {
        return true;
    }
    if let Ok(parsed) = Url::parse(trimmed) {
        if parsed.scheme() == "http" || parsed.scheme() == "https" {
            return false;
        }
    }
    if let Ok(parsed) = Url::parse(&format!("https://{trimmed}")) {
        if parsed.host_str().map(|h| h.contains('.')).unwrap_or(false) {
            return false;
        }
    }
    true
}

pub fn resolve_navigation_target(input: &str, search_engine: &str) -> String {
    if is_search_query(input) {
        let encoded = encode_query(input.trim());
        match search_engine {
            "Brave" => format!("https://search.brave.com/search?q={encoded}"),
            "Bing" => format!("https://www.bing.com/search?q={encoded}"),
            "DuckDuckGo" => format!("https://duckduckgo.com/?q={encoded}"),
            _ => format!("https://www.google.com/search?q={encoded}"),
        }
    } else {
        normalize_url(input)
    }
}

fn encode_query(q: &str) -> String {
    url::form_urlencoded::byte_serialize(q.as_bytes()).collect()
}

pub fn discover_metadata(raw_url: &str) -> Result<DiscoveredMetadata, String> {
    let normalized = normalize_url(raw_url);
    let parsed = Url::parse(&normalized).map_err(|_| "Please enter a valid HTTP or HTTPS URL.".to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("URL must use HTTP or HTTPS.".to_string());
    }

    let host = parsed.host_str().unwrap_or("app").to_string();
    let origin = format!("{}://{}", parsed.scheme(), parsed.authority());

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) StreamDock/0.1")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = match client.get(&normalized).send() {
        Ok(r) => r,
        Err(e) => {
            CrashLogService::shared().record_warning(
                "MetadataDiscovery.Fetch",
                &format!("Could not fetch {host}: {e}"),
                None,
            );
            return Ok(DiscoveredMetadata {
                discovered_url: normalized,
                title: host.clone(),
                description: format!("Application saved for {host}."),
                icon_url: format!("{origin}/favicon.ico"),
                cover_image_url: String::new(),
                accent_color_hex: String::new(),
            });
        }
    };

    let final_url = resp.url().clone();
    let final_origin = format!("{}://{}", final_url.scheme(), final_url.authority());
    let final_host = final_url.host_str().unwrap_or(&host).to_string();

    let html = resp.text().unwrap_or_default();

    let title = extract_meta(&html, "property", "og:title")
        .or_else(|| extract_meta(&html, "name", "twitter:title"))
        .or_else(|| extract_meta(&html, "property", "og:site_name"))
        .or_else(|| extract_title_tag(&html))
        .unwrap_or_else(|| final_host.clone());

    let description = extract_meta(&html, "property", "og:description")
        .or_else(|| extract_meta(&html, "name", "twitter:description"))
        .or_else(|| extract_meta(&html, "name", "description"))
        .unwrap_or_default();

    let accent_color_hex = extract_meta(&html, "name", "theme-color")
        .map(|s| s.trim().to_uppercase())
        .filter(|s| s.starts_with('#') && s.len() <= 7)
        .unwrap_or_default();

    let icon_url = extract_link_rel(&html, "apple-touch-icon")
        .or_else(|| extract_link_rel(&html, "icon"))
        .or_else(|| extract_link_rel(&html, "shortcut icon"))
        .and_then(|u| resolve_relative_url(&u, &final_url))
        .unwrap_or_else(|| format!("{final_origin}/favicon.ico"));

    let cover_image_url = extract_meta(&html, "property", "og:image")
        .or_else(|| extract_meta(&html, "name", "twitter:image"))
        .and_then(|u| resolve_relative_url(&u, &final_url))
        .unwrap_or_default();

    Ok(DiscoveredMetadata {
        discovered_url: final_url.to_string(),
        title: decode_html_entities(&title),
        description: decode_html_entities(&description),
        icon_url,
        cover_image_url,
        accent_color_hex,
    })
}

fn extract_meta(html: &str, attr_name: &str, attr_val: &str) -> Option<String> {
    let pattern = format!(
        r#"(?is)<meta[^>]*\b{attr_name}\s*=\s*["']{attr_val}["'][^>]*\bcontent\s*=\s*["']([^"']*)["'][^>]*>"#,
        attr_name = regex::escape(attr_name),
        attr_val = regex::escape(attr_val),
    );
    if let Ok(re) = Regex::new(&pattern) {
        if let Some(cap) = re.captures(html) {
            let val = cap.get(1)?.as_str().trim();
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    let reverse = format!(
        r#"(?is)<meta[^>]*\bcontent\s*=\s*["']([^"']*)["'][^>]*\b{attr_name}\s*=\s*["']{attr_val}["'][^>]*>"#,
        attr_name = regex::escape(attr_name),
        attr_val = regex::escape(attr_val),
    );
    if let Ok(re) = Regex::new(&reverse) {
        if let Some(cap) = re.captures(html) {
            let val = cap.get(1)?.as_str().trim();
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

fn extract_title_tag(html: &str) -> Option<String> {
    let re = Regex::new(r"(?is)<title[^>]*>(.*?)</title>").ok()?;
    let cap = re.captures(html)?;
    let val = cap.get(1)?.as_str().trim();
    if val.is_empty() {
        None
    } else {
        Some(val.to_string())
    }
}

fn extract_link_rel(html: &str, rel_match: &str) -> Option<String> {
    let re = Regex::new(r#"(?is)<link\b[^>]*>"#).ok()?;
    let rel_re = Regex::new(r#"(?is)\brel\s*=\s*["']([^"']+)["']"#).ok()?;
    let href_re = Regex::new(r#"(?is)\bhref\s*=\s*["']([^"']+)["']"#).ok()?;

    for m in re.find_iter(html) {
        let tag = m.as_str();
        let Some(rel_cap) = rel_re.captures(tag) else {
            continue;
        };
        let rel_val = rel_cap.get(1)?.as_str().to_lowercase();
        if rel_val.contains(rel_match) {
            if let Some(href_cap) = href_re.captures(tag) {
                let href = href_cap.get(1)?.as_str().trim();
                if !href.is_empty() {
                    return Some(href.to_string());
                }
            }
        }
    }
    None
}

fn resolve_relative_url(raw: &str, base: &Url) -> Option<String> {
    if let Ok(abs) = Url::parse(raw) {
        return Some(abs.to_string());
    }
    base.join(raw).ok().map(|u| u.to_string())
}

fn decode_html_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .trim()
        .to_string()
}

pub fn cache_remote_or_local_image(source: &str, subfolder: &str) -> Option<String> {
    let trimmed = source.trim();
    if trimmed.is_empty() {
        return None;
    }

    if !trimmed.to_lowercase().starts_with("http://")
        && !trimmed.to_lowercase().starts_with("https://")
    {
        let candidate = Path::new(trimmed);
        if candidate.is_file() {
            return cache_local_image(candidate, subfolder).ok();
        }
        let abs = get_absolute_cache_path(trimmed);
        if abs.map(|p| p.is_file()).unwrap_or(false) {
            return Some(trimmed.replace('\\', "/"));
        }
        return None;
    }

    let parsed = Url::parse(trimmed).ok()?;
    let mut hasher = Sha256::new();
    hasher.update(trimmed.as_bytes());
    let hash = format!("{:x}", hasher.finalize());

    let ext = Path::new(parsed.path())
        .extension()
        .and_then(|e| e.to_str())
        .filter(|e| !e.is_empty() && e.len() <= 5)
        .unwrap_or("png");

    let rel = format!("Cache/{subfolder}/{hash}.{ext}");
    let abs = streamdock_base_dir()
        .join("Cache")
        .join(subfolder)
        .join(format!("{hash}.{ext}"));

    if abs.is_file() {
        return Some(rel);
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .ok()?;
    match client.get(trimmed).send() {
        Ok(resp) if resp.status().is_success() => {
            if let Ok(bytes) = resp.bytes() {
                if let Some(parent) = abs.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                if fs::write(&abs, &bytes).is_ok() {
                    return Some(rel);
                }
            }
        }
        Ok(resp) => {
            CrashLogService::shared().record_warning(
                "ImageCache.Download",
                &format!("Image HTTP {} for {}", resp.status(), parsed.host_str().unwrap_or("")),
                None,
            );
        }
        Err(e) => {
            CrashLogService::shared().record_warning(
                "ImageCache.Download",
                &format!("Image download failed: {e}"),
                None,
            );
        }
    }
    None
}

pub fn cache_local_image(path: &Path, subfolder: &str) -> Result<String, String> {
    let meta = fs::metadata(path).map_err(|e| format!("Cannot read file: {e}"))?;
    if meta.len() > 5 * 1024 * 1024 {
        return Err("Image exceeds 5 MB limit.".to_string());
    }
    let bytes = fs::read(path).map_err(|e| format!("Failed reading image: {e}"))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let hash = format!("{:x}", hasher.finalize());

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .filter(|e| !e.is_empty() && e.len() <= 5)
        .unwrap_or("png");

    let rel = format!("Cache/{subfolder}/{hash}.{ext}");
    let abs = streamdock_base_dir()
        .join("Cache")
        .join(subfolder)
        .join(format!("{hash}.{ext}"));

    if let Some(parent) = abs.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Create cache dir failed: {e}"))?;
    }
    if !abs.is_file() {
        fs::write(&abs, bytes).map_err(|e| format!("Save cached image failed: {e}"))?;
    }
    Ok(rel)
}

pub fn get_absolute_cache_path(rel_path: &str) -> Option<PathBuf> {
    let trimmed = rel_path.trim();
    if trimmed.is_empty() {
        return None;
    }
    let clean = trimmed
        .replace('/', std::path::MAIN_SEPARATOR_STR)
        .replace('\\', std::path::MAIN_SEPARATOR_STR);
    let clean = clean.trim_start_matches(std::path::MAIN_SEPARATOR);
    let full = streamdock_base_dir().join(clean);
    if full.is_file() {
        Some(full)
    } else {
        None
    }
}

pub fn create_application(
    db: &Database,
    raw_url: &str,
    display_name: &str,
    description: &str,
    icon_input: &str,
    cover_input: &str,
    accent_hex: &str,
    profile_id: Option<&str>,
    folder_id: Option<&str>,
) -> Result<AppModel, String> {
    let normalized = normalize_url(raw_url);
    let parsed = Url::parse(&normalized).map_err(|_| "Invalid URL format.".to_string())?;
    let host = parsed.host_str().unwrap_or("App").to_string();

    let icon_rel = cache_remote_or_local_image(icon_input, "Icons").unwrap_or_default();
    let cover_rel = cache_remote_or_local_image(cover_input, "Covers").unwrap_or_default();

    let resolved_profile = match profile_id {
        Some(id) if !id.is_empty() => id.to_string(),
        _ => db.get_or_create_default_profile()?.id,
    };

    let all_apps = db.get_all_apps()?;
    let next_order = all_apps
        .iter()
        .filter(|a| a.folder_id.as_deref() == folder_id)
        .map(|a| a.order_index)
        .max()
        .map(|m| m + 1)
        .unwrap_or(0);

    let now = Utc::now().to_rfc3339();
    let app = AppModel {
        id: Uuid::new_v4().to_string(),
        display_name: if display_name.trim().is_empty() {
            host
        } else {
            display_name.trim().to_string()
        },
        original_url: normalized.clone(),
        resolved_url: normalized,
        description: description.trim().to_string(),
        cover_image_path: cover_rel.clone(),
        icon_path: icon_rel.clone(),
        accent_color_hex: accent_hex.trim().to_string(),
        browser_profile_id: Some(resolved_profile),
        folder_id: folder_id.map(|s| s.to_string()),
        pinned_order_index: None,
        order_index: next_order,
        sort_order: 0,
        created_date: now.clone(),
        modified_date: now.clone(),
        launch_count: 0,
        last_launched: None,
        is_favorite: false,
        is_pinned: false,
        is_deleted: false,
        is_custom_icon: false,
        is_custom_cover: false,
        is_custom_accent_color: false,
        last_metadata_refresh: Some(now.clone()),
        last_artwork_refresh: Some(now.clone()),
    };

    db.add_app(&app)?;

    let cache = MetadataCacheModel {
        id: Uuid::new_v4().to_string(),
        application_id: app.id.clone(),
        discovered_title: app.display_name.clone(),
        discovered_description: app.description.clone(),
        discovered_cover_image_path: cover_rel,
        discovered_icon_path: icon_rel,
        discovered_accent_color_hex: app.accent_color_hex.clone(),
        discovery_date: now,
        metadata_version: 1,
    };
    let _ = db.upsert_metadata_cache(&cache);
    Ok(app)
}

pub fn duplicate_application(db: &Database, source: &AppModel) -> Result<AppModel, String> {
    let profile_name = format!(
        "{} (Copy {})",
        source.display_name,
        Utc::now().format("%H%M%S")
    );
    let new_profile = db.create_profile(&profile_name)?;
    let now = Utc::now().to_rfc3339();
    let mut clone = source.clone();
    clone.id = Uuid::new_v4().to_string();
    clone.display_name = format!("{} (Copy)", source.display_name);
    clone.browser_profile_id = Some(new_profile.id);
    clone.is_pinned = false;
    clone.pinned_order_index = None;
    clone.launch_count = 0;
    clone.last_launched = None;
    clone.created_date = now.clone();
    clone.modified_date = now;
    clone.order_index += 1;
    db.add_app(&clone)?;
    Ok(clone)
}

pub fn refresh_app_metadata(db: &Database, app: &AppModel) -> Result<AppModel, String> {
    let discovered = discover_metadata(&app.original_url)?;
    let cached_icon = cache_remote_or_local_image(&discovered.icon_url, "Icons");
    let cached_cover = cache_remote_or_local_image(&discovered.cover_image_url, "Covers");

    let mut updated = app.clone();
    if !updated.is_custom_icon {
        if let Some(icon) = &cached_icon {
            updated.icon_path = icon.clone();
        }
    }
    if !updated.is_custom_cover {
        if let Some(cover) = &cached_cover {
            updated.cover_image_path = cover.clone();
        }
    }
    if !updated.is_custom_accent_color && !discovered.accent_color_hex.is_empty() {
        updated.accent_color_hex = discovered.accent_color_hex.clone();
    }
    if updated.description.is_empty() && !discovered.description.is_empty() {
        updated.description = discovered.description.clone();
    }
    if !discovered.discovered_url.is_empty() {
        updated.resolved_url = discovered.discovered_url.clone();
    }
    let now = Utc::now().to_rfc3339();
    updated.modified_date = now.clone();
    updated.last_metadata_refresh = Some(now.clone());
    updated.last_artwork_refresh = Some(now.clone());
    db.update_app(&updated)?;

    let cache = MetadataCacheModel {
        id: Uuid::new_v4().to_string(),
        application_id: updated.id.clone(),
        discovered_title: discovered.title,
        discovered_description: discovered.description,
        discovered_cover_image_path: cached_cover.unwrap_or_default(),
        discovered_icon_path: cached_icon.unwrap_or_default(),
        discovered_accent_color_hex: discovered.accent_color_hex,
        discovery_date: now,
        metadata_version: 2,
    };
    let _ = db.upsert_metadata_cache(&cache);
    Ok(updated)
}

#[derive(serde::Serialize, serde::Deserialize)]
struct PortableAppPackage {
    format_version: i32,
    display_name: String,
    original_url: String,
    resolved_url: String,
    description: String,
    accent_color_hex: String,
    icon_asset: Option<String>,
    cover_asset: Option<String>,
    is_pinned: bool,
    order_index: i32,
    folder_id: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct PortableFolder {
    id: String,
    name: String,
    order_index: i32,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct WorkspaceBackupPackage {
    format_version: i32,
    settings: Option<AppSettings>,
    folders: Vec<PortableFolder>,
    apps: Vec<PortableAppPackage>,
}

pub fn export_app_package(app: &AppModel, dest: &Path) -> Result<(), String> {
    let file = fs::File::create(dest).map_err(|e| format!("Create export file failed: {e}"))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default();

    let mut pkg = PortableAppPackage {
        format_version: 1,
        display_name: app.display_name.clone(),
        original_url: app.original_url.clone(),
        resolved_url: app.resolved_url.clone(),
        description: app.description.clone(),
        accent_color_hex: app.accent_color_hex.clone(),
        icon_asset: None,
        cover_asset: None,
        is_pinned: app.is_pinned,
        order_index: app.order_index,
        folder_id: None,
    };

    if let Some(abs) = get_absolute_cache_path(&app.icon_path) {
        if let Ok(bytes) = fs::read(&abs) {
            let ext = abs.extension().and_then(|e| e.to_str()).unwrap_or("png");
            let entry = format!("assets/icon.{ext}");
            zip.start_file(&entry, opts).map_err(|e| e.to_string())?;
            zip.write_all(&bytes).map_err(|e| e.to_string())?;
            pkg.icon_asset = Some(entry);
        }
    }

    if let Some(abs) = get_absolute_cache_path(&app.cover_image_path) {
        if let Ok(bytes) = fs::read(&abs) {
            let ext = abs.extension().and_then(|e| e.to_str()).unwrap_or("png");
            let entry = format!("assets/cover.{ext}");
            zip.start_file(&entry, opts).map_err(|e| e.to_string())?;
            zip.write_all(&bytes).map_err(|e| e.to_string())?;
            pkg.cover_asset = Some(entry);
        }
    }

    let manifest_json = serde_json::to_vec_pretty(&pkg).map_err(|e| e.to_string())?;
    zip.start_file("manifest.json", opts).map_err(|e| e.to_string())?;
    zip.write_all(&manifest_json).map_err(|e| e.to_string())?;
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn import_app_package(db: &Database, path: &Path) -> Result<AppModel, String> {
    let file = fs::File::open(path).map_err(|e| format!("Open package failed: {e}"))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("Invalid package: {e}"))?;

    let pkg: PortableAppPackage = {
        let mut entry = zip
            .by_name("manifest.json")
            .map_err(|_| "Package missing manifest.json".to_string())?;
        let mut buf = Vec::new();
        entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        serde_json::from_slice(&buf).map_err(|e| format!("Invalid manifest.json: {e}"))?
    };

    let icon_rel = pkg
        .icon_asset
        .as_deref()
        .and_then(|name| extract_zip_asset(&mut zip, name, "Icons"))
        .unwrap_or_default();
    let cover_rel = pkg
        .cover_asset
        .as_deref()
        .and_then(|name| extract_zip_asset(&mut zip, name, "Covers"))
        .unwrap_or_default();

    let default_profile = db.get_or_create_default_profile()?;
    let now = Utc::now().to_rfc3339();
    let app = AppModel {
        id: Uuid::new_v4().to_string(),
        display_name: pkg.display_name,
        original_url: pkg.original_url.clone(),
        resolved_url: if pkg.resolved_url.is_empty() {
            pkg.original_url
        } else {
            pkg.resolved_url
        },
        description: pkg.description,
        cover_image_path: cover_rel,
        icon_path: icon_rel,
        accent_color_hex: pkg.accent_color_hex,
        browser_profile_id: Some(default_profile.id),
        folder_id: None,
        pinned_order_index: if pkg.is_pinned { Some(0) } else { None },
        order_index: pkg.order_index,
        sort_order: 0,
        created_date: now.clone(),
        modified_date: now,
        launch_count: 0,
        last_launched: None,
        is_favorite: false,
        is_pinned: pkg.is_pinned,
        is_deleted: false,
        is_custom_icon: false,
        is_custom_cover: false,
        is_custom_accent_color: false,
        last_metadata_refresh: None,
        last_artwork_refresh: None,
    };
    db.add_app(&app)?;
    Ok(app)
}

pub fn export_workspace_backup(db: &Database, dest: &Path) -> Result<(), String> {
    let apps = db.get_all_apps()?;
    let folders = db.get_folders_with_apps()?;
    let settings = db.get_settings();

    let file = fs::File::create(dest).map_err(|e| format!("Create backup failed: {e}"))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default();

    let mut pkg_apps = Vec::new();
    for app in &apps {
        let mut pkg = PortableAppPackage {
            format_version: 1,
            display_name: app.display_name.clone(),
            original_url: app.original_url.clone(),
            resolved_url: app.resolved_url.clone(),
            description: app.description.clone(),
            accent_color_hex: app.accent_color_hex.clone(),
            icon_asset: None,
            cover_asset: None,
            is_pinned: app.is_pinned,
            order_index: app.order_index,
            folder_id: app.folder_id.clone(),
        };
        if let Some(abs) = get_absolute_cache_path(&app.icon_path) {
            if let Ok(bytes) = fs::read(&abs) {
                let ext = abs.extension().and_then(|e| e.to_str()).unwrap_or("png");
                let entry = format!("assets/{}_icon.{ext}", app.id);
                zip.start_file(&entry, opts).map_err(|e| e.to_string())?;
                zip.write_all(&bytes).map_err(|e| e.to_string())?;
                pkg.icon_asset = Some(entry);
            }
        }
        if let Some(abs) = get_absolute_cache_path(&app.cover_image_path) {
            if let Ok(bytes) = fs::read(&abs) {
                let ext = abs.extension().and_then(|e| e.to_str()).unwrap_or("png");
                let entry = format!("assets/{}_cover.{ext}", app.id);
                zip.start_file(&entry, opts).map_err(|e| e.to_string())?;
                zip.write_all(&bytes).map_err(|e| e.to_string())?;
                pkg.cover_asset = Some(entry);
            }
        }
        pkg_apps.push(pkg);
    }

    let backup = WorkspaceBackupPackage {
        format_version: 1,
        settings: Some(settings),
        folders: folders
            .iter()
            .map(|f| PortableFolder {
                id: f.id.clone(),
                name: f.name.clone(),
                order_index: f.order_index,
            })
            .collect(),
        apps: pkg_apps,
    };

    let json = serde_json::to_vec_pretty(&backup).map_err(|e| e.to_string())?;
    zip.start_file("backup.json", opts).map_err(|e| e.to_string())?;
    zip.write_all(&json).map_err(|e| e.to_string())?;
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn import_workspace_backup(db: &Database, path: &Path) -> Result<usize, String> {
    let file = fs::File::open(path).map_err(|e| format!("Open backup failed: {e}"))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("Invalid backup zip: {e}"))?;

    let backup: WorkspaceBackupPackage = {
        let mut entry = zip
            .by_name("backup.json")
            .map_err(|_| "Backup missing backup.json".to_string())?;
        let mut buf = Vec::new();
        entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        serde_json::from_slice(&buf).map_err(|e| format!("Invalid backup.json: {e}"))?
    };

    let existing_folders = db.get_folders_with_apps()?;
    let mut folder_map = std::collections::HashMap::new();
    for f in &backup.folders {
        if let Some(found) = existing_folders
            .iter()
            .find(|ef| ef.name.eq_ignore_ascii_case(&f.name))
        {
            folder_map.insert(f.id.to_lowercase(), found.id.clone());
        } else if let Ok(created) = db.create_folder(&f.name) {
            folder_map.insert(f.id.to_lowercase(), created.id);
        }
    }

    let existing_apps = db.get_all_apps()?;
    let default_profile = db.get_or_create_default_profile()?;
    let mut imported = 0;
    for item in &backup.apps {
        if existing_apps.iter().any(|a| {
            a.original_url.eq_ignore_ascii_case(&item.original_url)
                && a.display_name.eq_ignore_ascii_case(&item.display_name)
        }) {
            continue;
        }
        let icon_rel = item
            .icon_asset
            .as_deref()
            .and_then(|n| extract_zip_asset(&mut zip, n, "Icons"))
            .unwrap_or_default();
        let cover_rel = item
            .cover_asset
            .as_deref()
            .and_then(|n| extract_zip_asset(&mut zip, n, "Covers"))
            .unwrap_or_default();
        let mapped_folder = item
            .folder_id
            .as_ref()
            .and_then(|fid| folder_map.get(&fid.to_lowercase()).cloned());
        let now = Utc::now().to_rfc3339();
        let app = AppModel {
            id: Uuid::new_v4().to_string(),
            display_name: item.display_name.clone(),
            original_url: item.original_url.clone(),
            resolved_url: if item.resolved_url.is_empty() {
                item.original_url.clone()
            } else {
                item.resolved_url.clone()
            },
            description: item.description.clone(),
            cover_image_path: cover_rel,
            icon_path: icon_rel,
            accent_color_hex: item.accent_color_hex.clone(),
            browser_profile_id: Some(default_profile.id.clone()),
            folder_id: mapped_folder,
            pinned_order_index: if item.is_pinned { Some(0) } else { None },
            order_index: item.order_index,
            sort_order: 0,
            created_date: now.clone(),
            modified_date: now,
            launch_count: 0,
            last_launched: None,
            is_favorite: false,
            is_pinned: item.is_pinned,
            is_deleted: false,
            is_custom_icon: false,
            is_custom_cover: false,
            is_custom_accent_color: false,
            last_metadata_refresh: None,
            last_artwork_refresh: None,
        };
        db.add_app(&app)?;
        imported += 1;
    }

    if let Some(settings) = &backup.settings {
        let _ = db.save_settings(settings);
    }
    Ok(imported)
}

fn extract_zip_asset(
    zip: &mut ZipArchive<fs::File>,
    entry_name: &str,
    subfolder: &str,
) -> Option<String> {
    let mut entry = zip.by_name(entry_name).ok()?;
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes).ok()?;
    let ext = Path::new(entry_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png");
    let temp = std::env::temp_dir().join(format!("streamdock_imp_{}.{ext}", Uuid::new_v4()));
    fs::write(&temp, bytes).ok()?;
    let cached = cache_local_image(&temp, subfolder).ok();
    let _ = fs::remove_file(&temp);
    cached
}

pub fn calculate_storage_sizes() -> StorageSizes {
    let base = streamdock_base_dir();
    let database = dir_size(&base.join("Database"));
    let image_cache = dir_size(&base.join("Cache"));
    let browser_profiles = dir_size(&base.join("Profiles"));
    let logs = CrashLogService::shared().logs_size_bytes();
    let total = database + image_cache + browser_profiles + logs;
    StorageSizes {
        database,
        image_cache,
        browser_profiles,
        logs,
        total,
    }
}

pub fn clear_browser_cache() {
    let profiles_dir = streamdock_base_dir().join("Profiles");
    if let Ok(entries) = fs::read_dir(&profiles_dir) {
        for entry in entries.flatten() {
            let p = entry.path().join("EBWebView").join("Default");
            let _ = fs::remove_dir_all(p.join("Cache"));
            let _ = fs::remove_dir_all(p.join("Code Cache"));
            let _ = fs::remove_dir_all(p.join("GPUCache"));
        }
    }
}

pub fn clear_cookies_and_site_data() {
    let profiles_dir = streamdock_base_dir().join("Profiles");
    if let Ok(entries) = fs::read_dir(&profiles_dir) {
        for entry in entries.flatten() {
            let p = entry.path().join("EBWebView").join("Default");
            for file in [
                p.join("Cookies"),
                p.join("Cookies-journal"),
                p.join("Network").join("Cookies"),
                p.join("Network").join("Cookies-journal"),
                p.join("Web Data"),
            ] {
                let _ = fs::remove_file(file);
            }
            for dir in [
                p.join("Local Storage"),
                p.join("Session Storage"),
                p.join("IndexedDB"),
                p.join("Service Worker"),
            ] {
                let _ = fs::remove_dir_all(dir);
            }
        }
    }
}

pub fn reset_browser_profiles() {
    let profiles_dir = streamdock_base_dir().join("Profiles");
    if let Ok(entries) = fs::read_dir(&profiles_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let _ = fs::remove_dir_all(path);
            } else {
                let _ = fs::remove_file(path);
            }
        }
    }
}

pub fn clean_up_storage(db: &Database) -> Result<CleanupReport, String> {
    let before = calculate_storage_sizes();
    let mut report = CleanupReport {
        storage_before: before.total,
        ..Default::default()
    };

    let active_apps = db.get_all_apps()?;
    let base = streamdock_base_dir();
    let mut valid_files = HashSet::new();
    for app in &active_apps {
        if let Some(p) = get_absolute_cache_path(&app.icon_path) {
            valid_files.insert(p);
        }
        if let Some(p) = get_absolute_cache_path(&app.cover_image_path) {
            valid_files.insert(p);
        }
    }

    let cache_dir = base.join("Cache");
    for file in walk_files(&cache_dir) {
        if !valid_files.contains(&file) {
            let len = fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
            if fs::remove_file(&file).is_ok() {
                report.files_removed += 1;
                report.bytes_freed += len;
            }
        }
    }

    let profiles_dir = base.join("Profiles");
    if let Ok(profiles) = fs::read_dir(&profiles_dir) {
        for profile in profiles.flatten() {
            let def = profile.path().join("EBWebView").join("Default");
            for dir in [
                def.join("Code Cache"),
                def.join("GPUCache"),
                def.join("Cache").join("Cache_Data"),
                def.join("Service Worker").join("CacheStorage"),
                def.join("Service Worker").join("ScriptCache"),
            ] {
                for file in walk_files(&dir) {
                    let len = fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
                    if fs::remove_file(&file).is_ok() {
                        report.files_removed += 1;
                        report.bytes_freed += len;
                    }
                }
            }
        }
    }

    db.vacuum_and_cleanup_db()?;
    report.database_optimized = true;
    report.storage_after = calculate_storage_sizes().total;
    Ok(report)
}

pub fn open_in_default_browser(url: &str) {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return;
    }
    let _ = Command::new("cmd").args(["/C", "start", "", trimmed]).spawn();
}

pub fn open_folder_in_explorer(path: &Path) {
    let _ = fs::create_dir_all(path);
    let _ = Command::new("explorer.exe").arg(path).spawn();
}

pub fn open_file_default(path: &Path) {
    if path.exists() {
        let _ = Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .spawn();
    }
}

pub fn show_file_in_explorer(path: &Path) {
    if path.exists() {
        let _ = Command::new("explorer.exe")
            .arg(format!("/select,\"{}\"", path.to_string_lossy()))
            .spawn();
    } else if let Some(parent) = path.parent() {
        open_folder_in_explorer(parent);
    }
}

pub fn downloads_dir() -> PathBuf {
    let dir = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(streamdock_base_dir)
        .join("Downloads");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn extensions_root_dir() -> PathBuf {
    let dir = streamdock_base_dir().join("Extensions");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn extension_abs_path(folder_path: &str) -> PathBuf {
    extensions_root_dir().join(folder_path)
}

pub fn extension_icon_abs_path(folder_path: &str, icon_rel: &str) -> PathBuf {
    extension_abs_path(folder_path).join(icon_rel)
}

fn clean_ext_rel_path(raw: &str) -> Option<String> {
    let s = raw.trim().trim_start_matches("./").trim_start_matches('/');
    if s.is_empty() {
        None
    } else {
        Some(s.to_string())
    }
}

fn pick_icon_from_value(v: &serde_json::Value) -> Option<String> {
    if let Some(s) = v.as_str() {
        return clean_ext_rel_path(s);
    }
    if let Some(obj) = v.as_object() {
        for pref in ["48", "32", "64", "128", "16", "256"] {
            if let Some(s) = obj.get(pref).and_then(|x| x.as_str()) {
                if let Some(clean) = clean_ext_rel_path(s) {
                    return Some(clean);
                }
            }
        }
        for (_, val) in obj {
            if let Some(s) = val.as_str() {
                if let Some(clean) = clean_ext_rel_path(s) {
                    return Some(clean);
                }
            }
        }
    }
    None
}

pub fn read_extension_manifest_ui(folder_path: &str) -> ExtensionManifestUi {
    read_extension_manifest_ui_at(&extension_abs_path(folder_path))
}

pub fn read_extension_manifest_ui_at(dir: &Path) -> ExtensionManifestUi {
    let mut ui = ExtensionManifestUi::default();
    let Ok(raw) = fs::read_to_string(dir.join("manifest.json")) else {
        return ui;
    };
    let clean = raw.trim_start_matches('\u{feff}');
    let Ok(json) = serde_json::from_str::<serde_json::Value>(clean) else {
        return ui;
    };

    ui.popup_path = json
        .pointer("/action/default_popup")
        .or_else(|| json.pointer("/browser_action/default_popup"))
        .or_else(|| json.pointer("/page_action/default_popup"))
        .and_then(|v| v.as_str())
        .and_then(clean_ext_rel_path);

    ui.options_path = json
        .pointer("/options_ui/page")
        .or_else(|| json.get("options_page"))
        .and_then(|v| v.as_str())
        .and_then(clean_ext_rel_path);

    ui.icon_rel_path = json
        .pointer("/action/default_icon")
        .and_then(pick_icon_from_value)
        .or_else(|| {
            json.pointer("/browser_action/default_icon")
                .and_then(pick_icon_from_value)
        })
        .or_else(|| json.get("icons").and_then(pick_icon_from_value));

    ui
}

fn resolve_manifest_msg(dir: &Path, raw: &str, default_locale: Option<&str>) -> String {
    let trimmed = raw.trim();
    if !trimmed.contains("__MSG_") {
        return trimmed.to_string();
    }

    let mut candidate_locales: Vec<String> = Vec::new();
    if let Some(def) = default_locale {
        candidate_locales.push(def.to_string());
    }
    candidate_locales.extend(["en", "en_US", "en_GB"].iter().map(|s| s.to_string()));
    if let Ok(entries) = fs::read_dir(dir.join("_locales")) {
        for ent in entries.flatten() {
            if ent.path().is_dir() {
                if let Some(name) = ent.file_name().to_str() {
                    if !candidate_locales.iter().any(|c| c.eq_ignore_ascii_case(name)) {
                        candidate_locales.push(name.to_string());
                    }
                }
            }
        }
    }

    let re = Regex::new(r"__MSG_([A-Za-z0-9_@]+)__").ok();
    let Some(re) = re else {
        return trimmed.to_string();
    };

    for loc in candidate_locales {
        let msg_path = dir.join("_locales").join(&loc).join("messages.json");
        if let Ok(raw_msg) = fs::read_to_string(&msg_path) {
            let clean_msg = raw_msg.trim_start_matches('\u{feff}');
            if let Ok(serde_json::Value::Object(map)) = serde_json::from_str(clean_msg) {
                let mut changed = false;
                let replaced = re.replace_all(trimmed, |caps: &regex::Captures<'_>| {
                    let key = &caps[1];
                    if let Some(val) = map
                        .iter()
                        .find(|(k, _)| k.eq_ignore_ascii_case(key))
                        .and_then(|(_, v)| v.get("message"))
                        .and_then(|m| m.as_str())
                    {
                        changed = true;
                        val.trim().to_string()
                    } else {
                        caps[0].to_string()
                    }
                });
                if changed {
                    return replaced.trim().to_string();
                }
            }
        }
    }
    trimmed.to_string()
}

fn parse_manifest_meta(dir: &Path, fallback_name: &str) -> Result<(String, String, String), String> {
    let manifest_path = dir.join("manifest.json");
    if !manifest_path.is_file() {
        return Err("Selected extension does not contain a manifest.json file.".to_string());
    }
    let raw = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Failed to read manifest.json: {e}"))?;
    let clean = raw.trim_start_matches('\u{feff}');
    let json: serde_json::Value = serde_json::from_str(clean)
        .map_err(|e| format!("Invalid manifest.json: {e}"))?;

    let default_locale = json.get("default_locale").and_then(|v| v.as_str());
    let raw_name = json.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
    let resolved_name = resolve_manifest_msg(dir, raw_name, default_locale);
    let name = if resolved_name.is_empty() || resolved_name.starts_with("__MSG_") {
        fallback_name.to_string()
    } else {
        resolved_name
    };
    let version = json
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0")
        .trim()
        .to_string();
    let raw_desc = json
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let resolved_desc = resolve_manifest_msg(dir, raw_desc, default_locale);
    let desc = if resolved_desc.starts_with("__MSG_") {
        String::new()
    } else {
        resolved_desc
    };
    Ok((name, version, desc))
}

fn copy_dir_tree(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("Failed to create dir {}: {e}", dst.display()))?;
    for entry in fs::read_dir(src).map_err(|e| format!("Read dir failed: {e}"))? {
        let entry = entry.map_err(|e| format!("Dir entry error: {e}"))?;
        let p = entry.path();
        let target = dst.join(entry.file_name());
        if p.is_dir() {
            copy_dir_tree(&p, &target)?;
        } else {
            fs::copy(&p, &target).map_err(|e| format!("Copy failed: {e}"))?;
        }
    }
    Ok(())
}

pub fn prepare_extension_from_folder(
    src_folder: &Path,
) -> Result<BrowserExtensionModel, String> {
    prepare_extension_from_folder_in(src_folder, &extensions_root_dir())
}

pub fn prepare_extension_from_folder_in(
    src_folder: &Path,
    ext_root: &Path,
) -> Result<BrowserExtensionModel, String> {
    let fallback = src_folder
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("Extension");
    let (name, version, desc) = parse_manifest_meta(src_folder, fallback)?;
    let id = Uuid::new_v4().to_string();
    let dst = ext_root.join(&id);
    if let Err(e) = copy_dir_tree(src_folder, &dst) {
        let _ = fs::remove_dir_all(&dst);
        return Err(e);
    }
    let meta_dir = dst.join("_metadata");
    if meta_dir.exists() {
        let _ = fs::remove_dir_all(&meta_dir);
    }
    Ok(BrowserExtensionModel {
        id: id.clone(),
        name,
        version,
        description: desc,
        folder_path: id,
        is_enabled: true,
        created_date: Utc::now().to_rfc3339(),
        runtime_id: String::new(),
        is_pinned: true,
    })
}

#[cfg(test)]
pub fn install_extension_from_folder_in(
    db: &Database,
    src_folder: &Path,
    ext_root: &Path,
) -> Result<BrowserExtensionModel, String> {
    let model = prepare_extension_from_folder_in(src_folder, ext_root)?;
    if let Err(e) = db.add_extension(&model) {
        let _ = fs::remove_dir_all(ext_root.join(&model.folder_path));
        return Err(e);
    }
    Ok(model)
}

pub fn prepare_extension_from_archive(
    archive_path: &Path,
) -> Result<BrowserExtensionModel, String> {
    let bytes =
        fs::read(archive_path).map_err(|e| format!("Failed to read extension package: {e}"))?;
    let fallback = archive_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Extension");
    prepare_extension_from_crx_bytes_in(&bytes, fallback, &extensions_root_dir())
}

#[cfg(test)]
pub fn install_extension_from_archive_in(
    db: &Database,
    archive_path: &Path,
    ext_root: &Path,
) -> Result<BrowserExtensionModel, String> {
    let bytes =
        fs::read(archive_path).map_err(|e| format!("Failed to read extension package: {e}"))?;
    let fallback = archive_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Extension");
    install_extension_from_crx_bytes_in(db, &bytes, fallback, ext_root)
}

pub fn prepare_extension_from_store_input(
    store_input: &str,
) -> Result<BrowserExtensionModel, String> {
    let (bytes, fallback) = download_extension_package_from_store(store_input)?;
    prepare_extension_from_crx_bytes_in(&bytes, &fallback, &extensions_root_dir())
}

#[cfg(test)]
pub fn install_extension_from_crx_bytes_in(
    db: &Database,
    bytes: &[u8],
    fallback_name: &str,
    ext_root: &Path,
) -> Result<BrowserExtensionModel, String> {
    let model = prepare_extension_from_crx_bytes_in(bytes, fallback_name, ext_root)?;
    if let Err(e) = db.add_extension(&model) {
        let _ = fs::remove_dir_all(ext_root.join(&model.folder_path));
        return Err(e);
    }
    Ok(model)
}

pub fn prepare_extension_from_crx_bytes_in(
    bytes: &[u8],
    fallback_name: &str,
    ext_root: &Path,
) -> Result<BrowserExtensionModel, String> {
    let zip_start = bytes
        .windows(4)
        .position(|w| w == b"PK\x03\x04")
        .ok_or_else(|| "Package is not a valid .crx or .zip extension archive.".to_string())?;
    let reader = std::io::Cursor::new(&bytes[zip_start..]);
    let mut zip =
        ZipArchive::new(reader).map_err(|e| format!("Invalid extension archive: {e}"))?;

    let id = Uuid::new_v4().to_string();
    let stage_dir = ext_root.join(format!("_stage_{id}"));
    let _ = fs::remove_dir_all(&stage_dir);
    fs::create_dir_all(&stage_dir).map_err(|e| format!("Create stage dir failed: {e}"))?;

    for idx in 0..zip.len() {
        let mut entry = zip
            .by_index(idx)
            .map_err(|e| format!("Archive read failed: {e}"))?;
        let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out_path = stage_dir.join(rel);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&out_path);
        } else {
            if let Some(p) = out_path.parent() {
                let _ = fs::create_dir_all(p);
            }
            let mut out =
                fs::File::create(&out_path).map_err(|e| format!("Extract file failed: {e}"))?;
            std::io::copy(&mut entry, &mut out)
                .map_err(|e| format!("Extract write failed: {e}"))?;
        }
    }

    let mut effective_root = stage_dir.clone();
    if !stage_dir.join("manifest.json").is_file() {
        if let Ok(entries) = fs::read_dir(&stage_dir) {
            let dirs: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            if dirs.len() == 1 && dirs[0].join("manifest.json").is_file() {
                effective_root = dirs[0].clone();
            }
        }
    }
    // Remove reserved Chromium _metadata folder if present from CRX packages so WebView2
    // AddBrowserExtension loads the unpacked directory cleanly without warnings/rejections.
    let meta_dir = effective_root.join("_metadata");
    if meta_dir.exists() {
        let _ = fs::remove_dir_all(&meta_dir);
    }

    let parsed = parse_manifest_meta(&effective_root, fallback_name);
    let (name, version, desc) = match parsed {
        Ok(v) => v,
        Err(e) => {
            let _ = fs::remove_dir_all(&stage_dir);
            return Err(e);
        }
    };

    let dst = ext_root.join(&id);
    if effective_root == stage_dir {
        if fs::rename(&stage_dir, &dst).is_err() {
            copy_dir_tree(&stage_dir, &dst)?;
            let _ = fs::remove_dir_all(&stage_dir);
        }
    } else {
        copy_dir_tree(&effective_root, &dst)?;
        let _ = fs::remove_dir_all(&stage_dir);
    }

    Ok(BrowserExtensionModel {
        id: id.clone(),
        name,
        version,
        description: desc,
        folder_path: id,
        is_enabled: true,
        created_date: Utc::now().to_rfc3339(),
        runtime_id: String::new(),
        is_pinned: true,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionStoreKind {
    ChromeWebStore,
    EdgeAddons,
}

fn is_chromium_ext_id(seg: &str) -> bool {
    seg.len() == 32 && seg.bytes().all(|b| matches!(b, b'a'..=b'p' | b'A'..=b'P'))
}

fn humanize_store_slug(slug: &str) -> String {
    slug.split('-')
        .filter(|s| !s.is_empty())
        .map(|w| {
            let mut ch = w.chars();
            match ch.next() {
                Some(first) => first.to_uppercase().collect::<String>() + ch.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Parses a Chrome Web Store URL, Microsoft Edge Add-ons URL, or bare 32-char extension ID.
/// Returns `(store_kind, lowercase_extension_id, optional_human_fallback_name)`.
pub fn parse_extension_store_url(input: &str) -> Option<(ExtensionStoreKind, String, Option<String>)> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if is_chromium_ext_id(trimmed) {
        return Some((
            ExtensionStoreKind::ChromeWebStore,
            trimmed.to_ascii_lowercase(),
            None,
        ));
    }

    let parsed = reqwest::Url::parse(trimmed).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    let kind = if host == "chromewebstore.google.com"
        || (host == "chrome.google.com" && parsed.path().starts_with("/webstore"))
    {
        ExtensionStoreKind::ChromeWebStore
    } else if host == "microsoftedge.microsoft.com" && parsed.path().starts_with("/addons") {
        ExtensionStoreKind::EdgeAddons
    } else {
        return None;
    };

    let segments: Vec<&str> = parsed
        .path_segments()
        .map(|s| s.filter(|p| !p.is_empty()).collect())
        .unwrap_or_default();

    for (idx, seg) in segments.iter().enumerate() {
        if is_chromium_ext_id(seg) {
            let slug = if idx > 0 && segments[idx - 1] != "detail" && segments[idx - 1] != "webstore" {
                Some(humanize_store_slug(segments[idx - 1]))
            } else {
                None
            };
            return Some((kind, seg.to_ascii_lowercase(), slug.filter(|s| !s.is_empty())));
        }
    }
    None
}

pub fn crx_download_urls_for_store(kind: ExtensionStoreKind, ext_id: &str) -> Vec<String> {
    let id = ext_id.trim().to_ascii_lowercase();
    let cws_chrome = format!(
        "https://clients2.google.com/service/update2/crx?response=redirect&os=win&arch=x64&os_arch=x86_64&nacl_arch=x86-64&prod=chromecrx&prodchannel=unknown&prodversion=131.0.0.0&lang=en-US&acceptformat=crx3&x=id%3D{id}%26installsource%3Dondemand%26uc"
    );
    let cws_chromium = format!(
        "https://clients2.google.com/service/update2/crx?response=redirect&os=win&arch=x64&os_arch=x86_64&nacl_arch=x86-64&prod=chromiumcrx&prodchannel=unknown&prodversion=131.0.0.0&lang=en-US&acceptformat=crx3&x=id%3D{id}%26installsource%3Dondemand%26uc"
    );
    let edge_url = format!(
        "https://edge.microsoft.com/extensionwebstorebase/v1/crx?response=redirect&x=id%3D{id}%26installsource%3Dondemand%26uc"
    );
    match kind {
        ExtensionStoreKind::ChromeWebStore => vec![cws_chrome, cws_chromium, edge_url],
        ExtensionStoreKind::EdgeAddons => vec![edge_url, cws_chrome, cws_chromium],
    }
}

pub fn download_extension_package_from_store(input: &str) -> Result<(Vec<u8>, String), String> {
    let trimmed = input.trim();
    let (kind, ext_id, slug_name) = parse_extension_store_url(trimmed).ok_or_else(|| {
        "Open an extension page on Chrome Web Store or Edge Add-ons, or paste a store URL / 32-character extension ID.".to_string()
    })?;
    let fallback = slug_name.unwrap_or_else(|| ext_id.clone());

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {e}"))?;

    let mut last_err = String::new();
    for url in crx_download_urls_for_store(kind, &ext_id) {
        match client.get(&url).send() {
            Ok(resp) => {
                if !resp.status().is_success() || resp.status().as_u16() == 204 {
                    last_err = format!("Store returned HTTP {} for extension {ext_id}.", resp.status());
                    continue;
                }
                let bytes = match resp.bytes() {
                    Ok(b) => b,
                    Err(e) => {
                        last_err = format!("Failed reading extension download: {e}");
                        continue;
                    }
                };
                if bytes.is_empty() {
                    last_err = format!("Store returned an empty package for {ext_id}.");
                    continue;
                }
                if bytes.windows(4).position(|w| w == b"PK\x03\x04").is_none() {
                    last_err = format!("Store response for {ext_id} was not a valid .crx extension package.");
                    continue;
                }
                return Ok((bytes.to_vec(), fallback));
            }
            Err(e) => {
                last_err = format!("Network error downloading extension: {e}");
            }
        }
    }

    Err(if last_err.is_empty() {
        format!("Could not download extension {ext_id} from store.")
    } else {
        last_err
    })
}

pub fn delete_extension_files(folder_path: &str) {
    let dir = extension_abs_path(folder_path);
    if dir.exists() {
        let _ = fs::remove_dir_all(dir);
    }
}

pub fn unique_download_path(file_name: &str) -> PathBuf {
    let dir = downloads_dir();
    let candidate = dir.join(file_name);
    if !candidate.exists() {
        return candidate;
    }
    let stem = Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download");
    let ext = Path::new(file_name)
        .extension()
        .and_then(|s| s.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    let mut n = 1;
    loop {
        let next = dir.join(format!("{stem} ({n}){ext}"));
        if !next.exists() {
            return next;
        }
        n += 1;
    }
}

fn dir_size(path: &Path) -> u64 {
    walk_files(path)
        .into_iter()
        .filter_map(|p| fs::metadata(p).ok().map(|m| m.len()))
        .sum()
}

fn walk_files(path: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if !path.exists() {
        return out;
    }
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                out.extend(walk_files(&p));
            } else {
                out.push(p);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_normalization_and_search_resolution() {
        assert_eq!(normalize_url("youtube.com"), "https://youtube.com");
        assert_eq!(normalize_url("http://localhost:3000"), "http://localhost:3000");

        assert!(is_search_query("how to build rust desktop app"));
        assert!(!is_search_query("geoguessr.com"));
        assert!(!is_search_query("https://google.com"));

        assert_eq!(
            resolve_navigation_target("github.com/rust-lang", "DuckDuckGo"),
            "https://github.com/rust-lang"
        );
        assert_eq!(
            resolve_navigation_target("rust webview2", "Google"),
            "https://www.google.com/search?q=rust+webview2"
        );
        assert_eq!(
            resolve_navigation_target("streamdock", "Bing"),
            "https://www.bing.com/search?q=streamdock"
        );
    }

    #[test]
    fn app_package_export_and_import_roundtrip() {
        let temp_dir = std::env::temp_dir().join(format!("sd_pkg_test_{}", Uuid::new_v4()));
        let db = Database::open_at(temp_dir.join("streamdock.db")).expect("open temp db");
        let _ = db.get_or_create_default_profile().expect("default profile");

        let now = Utc::now().to_rfc3339();
        let app = AppModel {
            id: Uuid::new_v4().to_string(),
            display_name: "GeoGuesser".to_string(),
            original_url: "https://www.geoguessr.com".to_string(),
            resolved_url: "https://www.geoguessr.com".to_string(),
            description: "Geography game".to_string(),
            cover_image_path: String::new(),
            icon_path: String::new(),
            accent_color_hex: "#E11D48".to_string(),
            browser_profile_id: None,
            folder_id: None,
            pinned_order_index: None,
            order_index: 0,
            sort_order: 0,
            created_date: now.clone(),
            modified_date: now,
            launch_count: 3,
            last_launched: None,
            is_favorite: false,
            is_pinned: true,
            is_deleted: false,
            is_custom_icon: false,
            is_custom_cover: false,
            is_custom_accent_color: true,
            last_metadata_refresh: None,
            last_artwork_refresh: None,
        };
        assert_eq!(app.friendly_host(), "geoguessr.com");

        let pkg_path = temp_dir.join("geoguessr.streamdockapp");
        export_app_package(&app, &pkg_path).expect("export package");
        let imported = import_app_package(&db, &pkg_path).expect("import package");
        assert_eq!(imported.display_name, "GeoGuesser");
        assert_eq!(imported.original_url, "https://www.geoguessr.com");
        assert_eq!(db.get_all_apps().expect("apps").len(), 1);

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn extension_folder_and_crx_archive_install_and_delete() {
        let temp_dir = std::env::temp_dir().join(format!("sd_ext_svc_{}", Uuid::new_v4()));
        let ext_root = temp_dir.join("Extensions");
        fs::create_dir_all(&ext_root).expect("mkdir ext root");
        let db = Database::open_at(temp_dir.join("streamdock.db")).expect("open temp db");

        // 1. Unpacked folder extension
        let src_dir = temp_dir.join("sample_ext");
        fs::create_dir_all(&src_dir).expect("mkdir ext");
        fs::write(
            src_dir.join("manifest.json"),
            r#"{"manifest_version":3,"name":"Test Shield","version":"2.1","description":"Shields up"}"#,
        )
        .expect("write manifest");

        let installed =
            install_extension_from_folder_in(&db, &src_dir, &ext_root).expect("install folder");
        assert_eq!(installed.name, "Test Shield");
        assert_eq!(installed.version, "2.1");
        assert!(ext_root.join(&installed.folder_path).join("manifest.json").is_file());
        let _ = db.delete_extension(&installed.id);

        // 2. Archive (.crx header + zip payload with nested root folder)
        let crx_path = temp_dir.join("sample.crx");
        let mut zip_buf = Vec::new();
        {
            let cursor = std::io::Cursor::new(&mut zip_buf);
            let mut zw = ZipWriter::new(cursor);
            zw.start_file("nested/manifest.json", SimpleFileOptions::default())
                .expect("start file");
            zw.write_all(br#"{"manifest_version":3,"name":"Nested CRX","version":"1.2.3"}"#)
                .expect("write manifest");
            zw.finish().expect("finish zip");
        }
        let mut crx_bytes = b"Cr24\x03\x00\x00\x00\x00\x00\x00\x00".to_vec();
        crx_bytes.extend_from_slice(&zip_buf);
        fs::write(&crx_path, crx_bytes).expect("write crx");

        let installed_crx =
            install_extension_from_archive_in(&db, &crx_path, &ext_root).expect("install crx");
        assert_eq!(installed_crx.name, "Nested CRX");
        assert_eq!(installed_crx.version, "1.2.3");
        assert!(ext_root.join(&installed_crx.folder_path).join("manifest.json").is_file());
        let _ = db.delete_extension(&installed_crx.id);

        // 3. __MSG_ localization resolution from _locales/en/messages.json (with UTF-8 BOM & compound text)
        let loc_dir = temp_dir.join("loc_ext");
        fs::create_dir_all(loc_dir.join("_locales").join("en")).expect("mkdir locales");
        fs::write(
            loc_dir.join("manifest.json"),
            "\u{feff}{\"manifest_version\":3,\"name\":\"__MSG_extName__ Plus\",\"description\":\"__MSG_extDesc__\",\"version\":\"3.0\",\"default_locale\":\"en\"}",
        )
        .expect("write manifest");
        fs::write(
            loc_dir.join("_locales").join("en").join("messages.json"),
            "\u{feff}{\"extName\":{\"message\":\"uBlock Origin\"},\"extDesc\":{\"message\":\"Efficient blocker\"}}",
        )
        .expect("write messages");
        let loc_ext =
            install_extension_from_folder_in(&db, &loc_dir, &ext_root).expect("install loc");
        assert_eq!(loc_ext.name, "uBlock Origin Plus");
        assert_eq!(loc_ext.description, "Efficient blocker");
        let _ = db.delete_extension(&loc_ext.id);

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn parse_extension_store_urls_and_ids() {
        let (kind, id, slug) = parse_extension_store_url(
            "https://chromewebstore.google.com/detail/ublock-origin/cjpalhdlnbpafiamejdnhcphjbkeiagm?hl=en",
        )
        .expect("cws new url");
        assert_eq!(kind, ExtensionStoreKind::ChromeWebStore);
        assert_eq!(id, "cjpalhdlnbpafiamejdnhcphjbkeiagm");
        assert_eq!(slug.as_deref(), Some("Ublock Origin"));

        let (kind2, id2, _) = parse_extension_store_url(
            "https://chrome.google.com/webstore/detail/dark-reader/eimadpbcbfnmbkopoojfekhnkhdbieeh",
        )
        .expect("cws legacy url");
        assert_eq!(kind2, ExtensionStoreKind::ChromeWebStore);
        assert_eq!(id2, "eimadpbcbfnmbkopoojfekhnkhdbieeh");

        let (kind3, id3, slug3) = parse_extension_store_url(
            "https://microsoftedge.microsoft.com/addons/detail/ublock-origin/odfafepnkmbhccpbejgmiehpchacaeak",
        )
        .expect("edge addons url");
        assert_eq!(kind3, ExtensionStoreKind::EdgeAddons);
        assert_eq!(id3, "odfafepnkmbhccpbejgmiehpchacaeak");
        assert_eq!(slug3.as_deref(), Some("Ublock Origin"));

        let (kind4, id4, slug4) =
            parse_extension_store_url("cjpalhdlnbpafiamejdnhcphjbkeiagm").expect("bare id");
        assert_eq!(kind4, ExtensionStoreKind::ChromeWebStore);
        assert_eq!(id4, "cjpalhdlnbpafiamejdnhcphjbkeiagm");
        assert!(slug4.is_none());

        assert!(parse_extension_store_url("https://www.youtube.com").is_none());
    }

    #[test]
    fn reads_extension_popup_options_and_icons_from_manifest() {
        let temp_dir = std::env::temp_dir().join(format!("sd_ext_ui_{}", Uuid::new_v4()));
        fs::create_dir_all(&temp_dir).expect("mkdir");
        fs::write(
            temp_dir.join("manifest.json"),
            r#"{
                "manifest_version": 3,
                "name": "Discord Timestamp Generator",
                "version": "1.0.0",
                "action": { "default_popup": "/popup.html" },
                "options_ui": { "page": "./options.html" },
                "icons": { "16": "icon16.png", "48": "icon48.png", "128": "icon128.png" }
            }"#,
        )
        .expect("write manifest");

        let meta = read_extension_manifest_ui_at(&temp_dir);
        assert_eq!(meta.popup_path.as_deref(), Some("popup.html"));
        assert_eq!(meta.options_path.as_deref(), Some("options.html"));
        assert_eq!(meta.icon_rel_path.as_deref(), Some("icon48.png"));

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
