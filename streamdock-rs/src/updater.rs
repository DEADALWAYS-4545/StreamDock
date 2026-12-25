use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::time::Duration;

use reqwest::blocking::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::crash_log::streamdock_base_dir;

const CHECK_TIMEOUT_SECS: u64 = 12;
const DOWNLOAD_TIMEOUT_SECS: u64 = 120;

/// Built-in GitHub Releases API endpoint for stable releases.
pub const DEFAULT_UPDATER_MANIFEST_URL: &str =
    "https://api.github.com/repos/DEADALWAYS-4545/StreamDock/releases/latest";

/// Built-in GitHub Releases API list endpoint (used when Beta / Pre-release updates are enabled).
pub const DEFAULT_UPDATER_RELEASES_LIST_URL: &str =
    "https://api.github.com/repos/DEADALWAYS-4545/StreamDock/releases?per_page=20";

/// Public Releases page opened in browser if user wants to inspect all builds manually.
pub const RELEASES_PAGE_URL: &str =
    "https://github.com/DEADALWAYS-4545/StreamDock/releases";

/// Release notes displayed in **Settings -> About & Shortcuts** for the current build.
pub const CURRENT_RELEASE_NOTES: &str = "\
• Built-in GitHub Releases auto-updater (Stable & Beta channels) with SHA-256 verification and silent Update & Restart.\n\
• Native Windows installer (Install, Update preserving apps/profiles/bookmarks, Repair, Uninstall) & single-instance guard.\n\
• Split Settings into clean sections with Developer & Crash Logs and About & Shortcuts.\n\
• Live online Brave-style Ad & Tracker Shields filter lists (HaGeZi, Peter Lowe, Dan Pollock) with scheduled auto-updates.\n\
• Hardware acceleration toggle (GPU on/off) with one-click Restart Now.\n\
• Inline Brave Shields & Eye URL peek inside the browser address pill, plus one-click OBS Windows 10+ Capture Setup toast & guide.\n\
• Isolated per-profile WebView2 workspaces with Streamer Mode anti-doxing (WebRTC protection, safe map redirects, Chrome/Edge extensions, Bookmark folders).";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableUpdate {
    pub version: String,
    pub notes: String,
    pub download_url: String,
    pub sha256: Option<String>,
    pub published_at: Option<String>,
}

/// Resolve the path to `update.log` inside `%LOCALAPPDATA%\StreamDock`.
pub fn update_log_path() -> PathBuf {
    streamdock_base_dir().join("update.log")
}

/// Append a timestamped line to `%LOCALAPPDATA%\StreamDock\update.log`.
pub fn append_update_log(message: &str) {
    let path = update_log_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        use std::io::Write;
        let ts = chrono::Utc::now().to_rfc3339();
        let _ = writeln!(file, "[{ts}] {message}");
    }
}

/// Resolve the active update URL for either Stable or Beta channel.
pub fn resolve_manifest_url_for_channel(custom: &str, include_beta: bool) -> String {
    let trimmed = custom.trim();
    if !trimmed.is_empty() {
        return trimmed.to_string();
    }
    if include_beta {
        DEFAULT_UPDATER_RELEASES_LIST_URL.to_string()
    } else {
        DEFAULT_UPDATER_MANIFEST_URL.to_string()
    }
}

/// Compare two version strings (`major.minor.patch[-prerelease]`, optional leading `v`/`V`).
/// Returns `true` if `candidate` is strictly newer than `current`.
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(cur), Some(cand)) => compare_semver(&cand, &cur) == Ordering::Greater,
        _ => false,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Option<String>,
}

fn parse_semver(raw: &str) -> Option<SemVer> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let without_build = trimmed.split('+').next()?;
    let (core, pre) = match without_build.split_once('-') {
        Some((c, p)) => (
            c,
            Some(p.trim().to_ascii_lowercase()).filter(|s| !s.is_empty()),
        ),
        None => (without_build, None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some(SemVer {
        major,
        minor,
        patch,
        pre,
    })
}

fn compare_semver(a: &SemVer, b: &SemVer) -> Ordering {
    let core = (a.major, a.minor, a.patch).cmp(&(b.major, b.minor, b.patch));
    if core != Ordering::Equal {
        return core;
    }
    match (&a.pre, &b.pre) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(pa), Some(pb)) => compare_prerelease(pa, pb),
    }
}

fn compare_prerelease(a: &str, b: &str) -> Ordering {
    let mut ia = a.split('.');
    let mut ib = b.split('.');
    loop {
        match (ia.next(), ib.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(sa), Some(sb)) => {
                let ord = match (sa.parse::<u64>(), sb.parse::<u64>()) {
                    (Ok(na), Ok(nb)) => na.cmp(&nb),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => sa.cmp(sb),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

/// Parse either a simple custom JSON manifest OR a single GitHub Release API response.
pub fn parse_update_manifest(json: &str) -> Result<AvailableUpdate, String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("Invalid update manifest JSON: {e}"))?;

    if value.get("version").is_some() && value.get("download_url").is_some() {
        let custom: CustomManifest = serde_json::from_value(value)
            .map_err(|e| format!("Invalid custom update manifest: {e}"))?;
        let version = custom.version.trim().trim_start_matches(['v', 'V']).to_string();
        if version.is_empty() || custom.download_url.trim().is_empty() {
            return Err("Update manifest is missing version or download_url".to_string());
        }
        return Ok(AvailableUpdate {
            version,
            notes: custom.notes.unwrap_or_default(),
            download_url: custom.download_url.trim().to_string(),
            sha256: custom
                .sha256
                .map(|s| s.trim().to_lowercase())
                .filter(|s| !s.is_empty()),
            published_at: custom.published_at,
        });
    }

    if value.get("tag_name").is_some() {
        let gh: GitHubRelease = serde_json::from_value(value)
            .map_err(|e| format!("Invalid GitHub release JSON: {e}"))?;
        return release_to_update(gh);
    }

    Err(
        "Unrecognized update manifest format (expected custom JSON or GitHub Releases API)"
            .to_string(),
    )
}

/// Parse a GitHub Releases API array (`.../releases`), honoring `include_beta`.
pub fn parse_github_releases_list(
    json: &str,
    include_beta: bool,
) -> Result<Option<AvailableUpdate>, String> {
    let releases: Vec<GitHubRelease> =
        serde_json::from_str(json).map_err(|e| format!("Invalid GitHub releases list: {e}"))?;

    let mut best: Option<AvailableUpdate> = None;
    for rel in releases {
        if rel.draft {
            continue;
        }
        if rel.prerelease && !include_beta {
            continue;
        }
        let Ok(candidate) = release_to_update(rel) else {
            continue;
        };
        let replace = match &best {
            None => true,
            Some(prev) => is_newer_version(&prev.version, &candidate.version),
        };
        if replace {
            best = Some(candidate);
        }
    }
    Ok(best)
}

fn release_to_update(gh: GitHubRelease) -> Result<AvailableUpdate, String> {
    let version = gh.tag_name.trim().trim_start_matches(['v', 'V']).to_string();
    let asset = gh
        .assets
        .iter()
        .find(|a| {
            let name = a.name.to_ascii_lowercase();
            name.contains("setup") && name.ends_with(".exe")
        })
        .or_else(|| {
            gh.assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
        })
        .ok_or_else(|| "GitHub release contains no Windows .exe installer asset".to_string())?;

    let sha256 = gh.body.as_deref().and_then(extract_sha256_from_notes);

    Ok(AvailableUpdate {
        version,
        notes: gh.body.unwrap_or_default(),
        download_url: asset.browser_download_url.clone(),
        sha256,
        published_at: gh.published_at,
    })
}

fn extract_sha256_from_notes(notes: &str) -> Option<String> {
    for line in notes.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(pos) = lower.find("sha256") {
            let tail = &line[pos + 6..];
            let candidate = tail
                .trim_start_matches(|c: char| c == ':' || c == '-' || c.is_whitespace() || c == '`')
                .split(|c: char| !c.is_ascii_hexdigit())
                .next()
                .unwrap_or("");
            if candidate.len() == 64 {
                return Some(candidate.to_ascii_lowercase());
            }
        }
    }
    None
}

fn bytes_to_lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Verify that `bytes` match an expected lowercase/uppercase hex SHA-256 digest.
pub fn verify_sha256(bytes: &[u8], expected_hex: &str) -> Result<(), String> {
    let expected = expected_hex.trim().to_ascii_lowercase();
    if expected.len() != 64 || !expected.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Expected SHA-256 digest is not valid 64-character hex".to_string());
    }
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let actual = bytes_to_lower_hex(&hasher.finalize());
    if actual != expected {
        return Err(format!(
            "Update SHA-256 mismatch (expected {expected}, got {actual})"
        ));
    }
    Ok(())
}

/// Check GitHub Releases (Stable or Beta channel) for a newer StreamDock release.
pub fn check_for_update_with_channel(
    manifest_url_override: &str,
    current_version: &str,
    include_beta: bool,
) -> Result<Option<AvailableUpdate>, String> {
    let url = resolve_manifest_url_for_channel(manifest_url_override, include_beta);
    append_update_log(&format!(
        "CHECK start: current=v{current_version} beta={include_beta} url={url}"
    ));
    if !url.starts_with("https://") {
        let msg = "Update manifest URL must use https://".to_string();
        append_update_log(&format!("CHECK error: {msg}"));
        return Err(msg);
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(CHECK_TIMEOUT_SECS))
        .user_agent(concat!("StreamDock/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| {
            let msg = format!("Failed to build update HTTP client: {e}");
            append_update_log(&format!("CHECK error: {msg}"));
            msg
        })?;

    let resp = client
        .get(&url)
        .header("Accept", "application/json")
        .send()
        .map_err(|e| {
            let msg = format!("Update check request failed: {e}");
            append_update_log(&format!("CHECK error: {msg}"));
            msg
        })?;

    if !resp.status().is_success() {
        let status = resp.status();
        let msg = if status == reqwest::StatusCode::NOT_FOUND {
            "No published release found on GitHub yet.".to_string()
        } else {
            format!("Update server returned HTTP {status}")
        };
        append_update_log(&format!("CHECK error: HTTP {status} ({msg})"));
        return Err(msg);
    }

    let body = resp.text().map_err(|e| {
        let msg = format!("Failed to read update manifest: {e}");
        append_update_log(&format!("CHECK error: {msg}"));
        msg
    })?;

    let trimmed = body.trim_start();
    let candidate = if trimmed.starts_with('[') {
        parse_github_releases_list(&body, include_beta)?
    } else {
        Some(parse_update_manifest(&body)?)
    };

    match candidate {
        Some(update) if is_newer_version(current_version, &update.version) => {
            append_update_log(&format!(
                "CHECK found update: v{} (url={})",
                update.version, update.download_url
            ));
            Ok(Some(update))
        }
        Some(other) => {
            append_update_log(&format!(
                "CHECK up to date: current=v{current_version} latest=v{}",
                other.version
            ));
            Ok(None)
        }
        None => {
            append_update_log("CHECK up to date: no matching release found");
            Ok(None)
        }
    }
}

/// Download an update installer over HTTPS, verify optional SHA-256, and save into `dest_dir`.
pub fn download_and_verify_update(
    update: &AvailableUpdate,
    dest_dir: &Path,
) -> Result<PathBuf, String> {
    append_update_log(&format!(
        "DOWNLOAD start: v{} url={}",
        update.version, update.download_url
    ));
    if !update.download_url.starts_with("https://") {
        let msg = "Update download URL must use https://".to_string();
        append_update_log(&format!("DOWNLOAD error: {msg}"));
        return Err(msg);
    }
    std::fs::create_dir_all(dest_dir).map_err(|e| {
        let msg = format!("Failed to prepare update directory: {e}");
        append_update_log(&format!("DOWNLOAD error: {msg}"));
        msg
    })?;

    let client = Client::builder()
        .timeout(Duration::from_secs(DOWNLOAD_TIMEOUT_SECS))
        .user_agent(concat!("StreamDock/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| {
            let msg = format!("Failed to build download client: {e}");
            append_update_log(&format!("DOWNLOAD error: {msg}"));
            msg
        })?;

    let resp = client.get(&update.download_url).send().map_err(|e| {
        let msg = format!("Update download failed: {e}");
        append_update_log(&format!("DOWNLOAD error: {msg}"));
        msg
    })?;

    if !resp.status().is_success() {
        let msg = format!("Download failed with HTTP {}", resp.status());
        append_update_log(&format!("DOWNLOAD error: {msg}"));
        return Err(msg);
    }

    let bytes = resp.bytes().map_err(|e| {
        let msg = format!("Failed reading update installer bytes: {e}");
        append_update_log(&format!("DOWNLOAD error: {msg}"));
        msg
    })?;
    append_update_log(&format!("DOWNLOAD received {} bytes", bytes.len()));

    if let Some(expected_sha) = update.sha256.as_deref() {
        if let Err(err) = verify_sha256(&bytes, expected_sha) {
            append_update_log(&format!("VERIFY error: {err}"));
            return Err(err);
        }
        append_update_log(&format!("VERIFY ok: sha256={expected_sha}"));
    } else {
        append_update_log("VERIFY skipped: release notes had no matching SHA-256");
    }

    let safe_version: String = update
        .version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
        .collect();
    let filename = format!("StreamDock-Update-{safe_version}.exe");
    let dest_path = dest_dir.join(filename);

    std::fs::write(&dest_path, &bytes).map_err(|e| {
        let msg = format!("Failed saving update installer: {e}");
        append_update_log(&format!("DOWNLOAD error: {msg}"));
        msg
    })?;
    append_update_log(&format!("DOWNLOAD saved: {}", dest_path.display()));

    Ok(dest_path)
}

/// Returns `true` if `url` points to a Setup installer executable (vs. a standalone portable `.exe`).
pub fn is_setup_installer_url(url: &str) -> bool {
    let filename = url
        .split('?')
        .next()
        .unwrap_or(url)
        .rsplit('/')
        .next()
        .unwrap_or(url)
        .to_ascii_lowercase();
    filename.contains("setup") || filename.contains("installer")
}

/// Returns `true` if `exe_path` resides in `Program Files` / `Program Files (x86)` (requires UAC elevation).
pub fn install_path_requires_elevation(exe_path: &Path) -> bool {
    let lower = exe_path.to_string_lossy().to_ascii_lowercase();
    lower.contains(r"\program files\") || lower.contains(r"\program files (x86)\")
}

/// Escape a literal string for safe embedding inside a PowerShell single-quoted literal.
pub fn ps_single_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// Build the detached PowerShell helper script (`apply_update.ps1`) for silent updates:
/// 1. Waits up to 20s for the exiting StreamDock PID to close WebView2/SQLite & `AppMutex`.
/// 2. Runs Inno Setup silently (`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /STREAMDOCKUPDATE=1 /CLOSEAPPLICATIONS`)
///    with automatic UAC elevation when installed under `Program Files`, OR performs atomic `.old` portable exe swap.
/// 3. Shows a native popup on failure and ensures StreamDock relaunches cleanly once finished.
pub fn build_silent_update_script(
    asset_path: &Path,
    current_exe: &Path,
    current_pid: u32,
    is_setup_installer: bool,
    log_dir: &Path,
) -> String {
    let asset_q = ps_single_quote(&asset_path.to_string_lossy());
    let exe_q = ps_single_quote(&current_exe.to_string_lossy());
    let log_dir_q = ps_single_quote(&log_dir.to_string_lossy());
    let inno_log_q = ps_single_quote(&log_dir.join("inno_update.log").to_string_lossy());
    let update_log_q = ps_single_quote(&log_dir.join("update.log").to_string_lossy());
    let backup_q = ps_single_quote(&format!("{}.old", current_exe.to_string_lossy()));
    let needs_uac = install_path_requires_elevation(current_exe);

    let apply_block = if is_setup_installer {
        format!(
            r#"    $innoLog = {inno_log_q}
    $setupArgs = @(
        '/VERYSILENT',
        '/SUPPRESSMSGBOXES',
        '/NORESTART',
        '/SP-',
        '/STREAMDOCKUPDATE=1',
        '/CLOSEAPPLICATIONS',
        ('/LOG="' + $innoLog + '"')
    )
    $isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    $useRunAs = ${needs_uac} -and (-not $isAdmin)
    Write-UpdateLog ("Running silent setup: args=" + ($setupArgs -join ' ') + " isAdmin=$isAdmin useRunAs=$useRunAs")
    if ($useRunAs) {{
        $proc = Start-Process -FilePath $asset -ArgumentList $setupArgs -Verb RunAs -PassThru
    }} else {{
        $proc = Start-Process -FilePath $asset -ArgumentList $setupArgs -PassThru
    }}
    if (-not $proc.WaitForExit(120000)) {{
        $updateFailed = $true
        $failureMsg = "StreamDock silent update timed out after 120s.`n`nLogs:`n$updateLog`n$innoLog"
        Write-UpdateLog "Silent setup timed out after 120s (pid=$($proc.Id))"
    }} else {{
        $proc.Refresh()
        $code = $proc.ExitCode
        Write-UpdateLog "Silent setup finished with exit code: $code"
        if ($code -ne 0) {{
            $updateFailed = $true
            $failureMsg = "StreamDock silent update exited with code $code.`n`nLogs:`n$updateLog`n$innoLog"
        }} else {{
            Remove-Item -Path $asset -Force -ErrorAction SilentlyContinue
            foreach ($rk in @(
                'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{{7D9E4C2A-3B51-4F8E-9A14-8C2D6E4F1B90}}_is1',
                'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{{7D9E4C2A-3B51-4F8E-9A14-8C2D6E4F1B90}}_is1'
            )) {{
                if (Test-Path $rk) {{
                    $loc = (Get-ItemProperty -Path $rk -Name InstallLocation -ErrorAction SilentlyContinue).InstallLocation
                    if ($loc) {{
                        $candidate = Join-Path $loc 'streamdock-rs.exe'
                        if (Test-Path $candidate) {{
                            $relaunchExe = $candidate
                            break
                        }}
                    }}
                }}
            }}
            Write-UpdateLog "Silent setup succeeded; relaunch target=$relaunchExe"
        }}
    }}"#
        )
    } else {
        format!(
            r#"    Remove-Item -Path {backup_q} -Force -ErrorAction SilentlyContinue
    Move-Item -Path $exe -Destination {backup_q} -Force
    try {{
        Move-Item -Path $asset -Destination $exe -Force
        Remove-Item -Path {backup_q} -Force -ErrorAction SilentlyContinue
        Write-UpdateLog "Portable exe swapped cleanly"
    }} catch {{
        if (Test-Path {backup_q}) {{
            Move-Item -Path {backup_q} -Destination $exe -Force -ErrorAction SilentlyContinue
        }}
        throw
    }}"#
        )
    };

    format!(
        r#"$ErrorActionPreference = 'Stop'
$logDir = {log_dir_q}
$updateLog = {update_log_q}
$asset = {asset_q}
$exe = {exe_q}
$relaunchExe = $exe
$updateFailed = $false
$failureMsg = ''

New-Item -ItemType Directory -Path $logDir -Force | Out-Null
function Write-UpdateLog([string]$msg) {{
    $ts = (Get-Date).ToUniversalTime().ToString('o')
    Add-Content -Path $updateLog -Value "[$ts] [HELPER] $msg" -Encoding UTF8
}}
function Show-UpdatePopup([string]$msg) {{
    try {{
        $wshell = New-Object -ComObject WScript.Shell
        [void]$wshell.Popup($msg, 0, 'StreamDock Update Error', 16)
    }} catch {{
        Write-UpdateLog ("Popup failed: " + $_.Exception.Message)
    }}
}}

$assetSize = if (Test-Path $asset) {{ (Get-Item $asset).Length }} else {{ -1 }}
Write-UpdateLog "Helper started (ps=$($PSVersionTable.PSVersion) helperPid=$PID waitPid={current_pid} setup={is_setup_installer} assetSize=$assetSize)"
Write-UpdateLog "Asset=$asset TargetExe=$exe"

$deadline = (Get-Date).AddSeconds(20)
$waited = $false
while ((Get-Date) -lt $deadline) {{
    if (-not (Get-Process -Id {current_pid} -ErrorAction SilentlyContinue)) {{ break }}
    $waited = $true
    Start-Sleep -Milliseconds 200
}}
if (Get-Process -Id {current_pid} -ErrorAction SilentlyContinue) {{
    Write-UpdateLog "WARNING: PID {current_pid} still running after 20s wait"
}} else {{
    Write-UpdateLog "Previous PID {current_pid} exited (waited=$waited)"
}}
Start-Sleep -Milliseconds 350

try {{
{apply_block}
}} catch {{
    $updateFailed = $true
    $failureMsg = "StreamDock update failed: $($_.Exception.Message)`n`nLog: $updateLog"
    Write-UpdateLog ("EXCEPTION: " + $_.Exception.Message)
    if ($_.ScriptStackTrace) {{
        Write-UpdateLog ("STACK: " + $_.ScriptStackTrace)
    }}
}} finally {{
    if ($updateFailed -and $failureMsg -ne '') {{
        Show-UpdatePopup $failureMsg
    }}
    $alreadyRunning = $false
    if (${is_setup_installer} -and (-not $updateFailed)) {{
        for ($i = 0; $i -lt 10; $i++) {{
            if (Get-Process -Name 'streamdock-rs' -ErrorAction SilentlyContinue) {{
                $alreadyRunning = $true
                break
            }}
            Start-Sleep -Milliseconds 250
        }}
    }}
    if ($alreadyRunning) {{
        Write-UpdateLog "StreamDock already relaunched by installer"
    }} elseif (Test-Path $relaunchExe) {{
        Write-UpdateLog "Relaunching $relaunchExe"
        Start-Process -FilePath $relaunchExe
    }} else {{
        Write-UpdateLog "ERROR: relaunch target missing: $relaunchExe"
    }}
}}
"#
    )
}

/// Write `apply_update.ps1` and spawn it silently with `CREATE_NO_WINDOW`.
pub fn launch_silent_update_and_relaunch(
    asset_path: &Path,
    download_url: &str,
) -> Result<(), String> {
    if !asset_path.exists() {
        let msg = "Downloaded update file does not exist".to_string();
        append_update_log(&format!("LAUNCH error: {msg}"));
        return Err(msg);
    }
    let current_exe = std::env::current_exe().map_err(|e| {
        let msg = format!("Failed to locate current executable: {e}");
        append_update_log(&format!("LAUNCH error: {msg}"));
        msg
    })?;
    let log_dir = streamdock_base_dir();
    let is_setup = is_setup_installer_url(download_url);

    let script = build_silent_update_script(
        asset_path,
        &current_exe,
        std::process::id(),
        is_setup,
        &log_dir,
    );

    let helper_dir = asset_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| log_dir.join("Updates"));
    let _ = std::fs::create_dir_all(&helper_dir);
    let script_path = helper_dir.join("apply_update.ps1");

    // Write UTF-8 with BOM so Windows PowerShell 5.1 reads Unicode paths cleanly.
    let mut script_bytes = vec![0xEF, 0xBB, 0xBF];
    script_bytes.extend_from_slice(script.as_bytes());
    std::fs::write(&script_path, &script_bytes).map_err(|e| {
        let msg = format!("Failed writing update helper script: {e}");
        append_update_log(&format!("LAUNCH error: {msg}"));
        msg
    })?;

    append_update_log(&format!(
        "LAUNCH helper: pid={} exe={} asset={} is_setup={} needs_uac={} script={}",
        std::process::id(),
        current_exe.display(),
        asset_path.display(),
        is_setup,
        install_path_requires_elevation(&current_exe),
        script_path.display(),
    ));

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Stdio;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let child = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(&script_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| {
                let msg = format!("Failed to start silent updater: {e}");
                append_update_log(&format!("LAUNCH error: {msg}"));
                msg
            })?;

        append_update_log(&format!("LAUNCH spawned helper pid={}", child.id()));
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = script_path;
        Err("Silent self-update is only supported on Windows".to_string())
    }
}

#[derive(Deserialize)]
struct CustomManifest {
    version: String,
    download_url: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    sha256: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_ordering_and_channel_parsing_work() {
        assert!(is_newer_version("0.1.0", "0.1.1"));
        assert!(is_newer_version("0.1.0", "v0.2.0"));
        assert!(is_newer_version("0.1.1-beta.1", "0.1.1-beta.2"));
        assert!(is_newer_version("0.1.1-beta.9", "0.1.1"));
        assert!(!is_newer_version("0.1.1", "0.1.1-beta.1"));
        assert!(!is_newer_version("0.2.0", "0.1.9"));

        let list_json = r#"[
            {
                "tag_name": "v0.2.0-beta.3",
                "draft": false,
                "prerelease": true,
                "body": "Beta build\nSHA256: 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "assets": [
                    { "name": "StreamDock-Setup-0.2.0-beta.3.exe", "browser_download_url": "https://example.com/beta.exe" }
                ]
            },
            {
                "tag_name": "v0.1.2",
                "draft": false,
                "prerelease": false,
                "body": "Stable build",
                "assets": [
                    { "name": "StreamDock-Setup-0.1.2.exe", "browser_download_url": "https://example.com/stable.exe" }
                ]
            }
        ]"#;

        let stable_only = parse_github_releases_list(list_json, false)
            .expect("parse list")
            .expect("stable match");
        assert_eq!(stable_only.version, "0.1.2");
        assert_eq!(stable_only.sha256, None);

        let with_beta = parse_github_releases_list(list_json, true)
            .expect("parse list")
            .expect("beta match");
        assert_eq!(with_beta.version, "0.2.0-beta.3");
        assert_eq!(
            with_beta.sha256.as_deref(),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
    }

    #[test]
    fn sha256_verification_and_silent_script_generation_work() {
        let payload = b"streamdock-updater-payload";
        let mut h = Sha256::new();
        h.update(payload);
        let expected = bytes_to_lower_hex(&h.finalize());
        assert!(verify_sha256(payload, &expected).is_ok());
        assert!(verify_sha256(payload, &"0".repeat(64)).is_err());

        assert!(is_setup_installer_url(
            "https://github.com/DEADALWAYS-4545/StreamDock/releases/latest/download/StreamDock-Setup.exe"
        ));
        assert!(!is_setup_installer_url(
            "https://example.com/streamdock-rs.exe"
        ));
        assert!(install_path_requires_elevation(Path::new(
            "C:\\Program Files\\StreamDock\\streamdock-rs.exe"
        )));
        assert!(!install_path_requires_elevation(Path::new(
            "D:\\Portable\\StreamDock\\streamdock-rs.exe"
        )));
        assert_eq!(ps_single_quote("C:\\O'Brien\\App"), "'C:\\O''Brien\\App'");

        let setup_script = build_silent_update_script(
            Path::new("C:\\Temp\\StreamDock-Update-0.2.0.exe"),
            Path::new("C:\\Program Files\\StreamDock\\streamdock-rs.exe"),
            1234,
            true,
            Path::new("C:\\Users\\Test\\AppData\\Local\\StreamDock"),
        );
        assert!(setup_script.contains("'/VERYSILENT'"));
        assert!(setup_script.contains("'/STREAMDOCKUPDATE=1'"));
        assert!(setup_script.contains("-Verb RunAs -PassThru"));
        assert!(setup_script.contains("WaitForExit(120000)"));
        assert!(setup_script.contains("inno_update.log"));

        let portable_script = build_silent_update_script(
            Path::new("C:\\Temp\\StreamDock-Update-0.2.0.exe"),
            Path::new("E:\\Apps\\streamdock-rs.exe"),
            5678,
            false,
            Path::new("C:\\Temp\\logs"),
        );
        assert!(portable_script.contains("Move-Item"));
        assert!(portable_script.contains(".old"));
    }
}
