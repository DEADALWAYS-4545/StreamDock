use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use uuid::Uuid;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2, ICoreWebView2Controller,
    ICoreWebView2Deferral, ICoreWebView2DownloadOperation, ICoreWebView2Environment,
    ICoreWebView2EnvironmentOptions, ICoreWebView2PermissionRequestedEventArgs,
    ICoreWebView2Profile3, ICoreWebView2Profile6, ICoreWebView2Profile7, ICoreWebView2Settings3,
    ICoreWebView2Settings4, ICoreWebView2_10, ICoreWebView2_11, ICoreWebView2_13, ICoreWebView2_2,
    ICoreWebView2_4,
    COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED, COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED,
    COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
    COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ,
    COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION, COREWEBVIEW2_PERMISSION_KIND_LOCAL_FONTS,
    COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS, COREWEBVIEW2_PERMISSION_KIND_OTHER_SENSORS,
    COREWEBVIEW2_PERMISSION_STATE_ALLOW, COREWEBVIEW2_PERMISSION_STATE_DENY,
    COREWEBVIEW2_PHYSICAL_KEY_STATUS, COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_STRICT,
    COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID,
    COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED, COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED,
    COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED,
    COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED, COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT,
    COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN, COREWEBVIEW2_WEB_RESOURCE_CONTEXT,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT,
};
use webview2_com::{
    take_pwstr, AcceleratorKeyPressedEventHandler,
    AddScriptToExecuteOnDocumentCreatedCompletedHandler, BasicAuthenticationRequestedEventHandler,
    BrowserExtensionEnableCompletedHandler, BrowserExtensionRemoveCompletedHandler,
    BytesReceivedChangedEventHandler, ContainsFullScreenElementChangedEventHandler,
    ContextMenuRequestedEventHandler, CoreWebView2EnvironmentOptions,
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    DocumentTitleChangedEventHandler, DownloadStartingEventHandler, FocusChangedEventHandler,
    HistoryChangedEventHandler, NavigationCompletedEventHandler, NavigationStartingEventHandler,
    NewWindowRequestedEventHandler, PermissionRequestedEventHandler, ProcessFailedEventHandler,
    ProfileAddBrowserExtensionCompletedHandler, ProfileGetBrowserExtensionsCompletedHandler,
    SourceChangedEventHandler, StateChangedEventHandler, WebMessageReceivedEventHandler,
    WebResourceRequestedEventHandler, WindowCloseRequestedEventHandler,
    ZoomFactorChangedEventHandler,
};
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::Com::IStream;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, GetStockObject, MonitorFromPoint, BLACK_BRUSH, HBRUSH, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::EventRegistrationToken;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetForegroundWindow, IsWindow,
    IsWindowVisible, RegisterClassExW, SetForegroundWindow, SetWindowPos, ShowWindow, CS_HREDRAW,
    CS_VREDRAW, HWND_TOPMOST, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW, WM_CLOSE,
    WNDCLASSEXW, WS_CAPTION, WS_CLIPCHILDREN, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_OVERLAPPED,
    WS_SYSMENU, WS_THICKFRAME,
};

use crate::adblock::{
    build_shields_cosmetic_script, should_block_request, strip_tracking_query_params,
    ShieldsConfig,
};
use crate::crash_log::{streamdock_base_dir, CrashLogService};
use crate::models::{
    extract_safe_maps_coords, rewrite_maps_safe_url, BrowserErrorState, BrowserProfileModel,
    DownloadItem, DownloadState, DEFAULT_SAFE_MAPS_URL,
};
use crate::services::{open_in_default_browser, unique_download_path};

#[derive(Debug, Clone)]
pub struct BrowserLaunchPrivacyConfig {
    pub profile_path: String,
    pub streamer_mode: bool,
    pub hardware_acceleration: bool,
    pub disable_autofill_and_passwords: bool,
    pub accept_language: String,
    pub timezone_override: String,
    pub proxy_server: Option<String>,
    pub proxy_username: String,
    pub proxy_password: String,
    pub maps_safe_url: String,
    pub extensions: Vec<(String, String, bool, String)>,
}

impl BrowserLaunchPrivacyConfig {
    pub fn from_profile(
        profile: &BrowserProfileModel,
        global_streamer_mode: bool,
        hardware_acceleration: bool,
        maps_safe_url: String,
        extensions: Vec<(String, String, bool, String)>,
    ) -> Self {
        Self {
            profile_path: profile.profile_path.clone(),
            streamer_mode: profile.effective_streamer_mode(global_streamer_mode),
            hardware_acceleration,
            disable_autofill_and_passwords: profile.disable_autofill_and_passwords,
            accept_language: profile.effective_language(),
            timezone_override: profile.timezone_override.trim().to_string(),
            proxy_server: profile.proxy_server_arg(),
            proxy_username: profile.proxy_username.trim().to_string(),
            proxy_password: profile.proxy_password.clone(),
            maps_safe_url,
            extensions,
        }
    }

    pub fn env_cache_key(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}",
            self.profile_path,
            self.streamer_mode,
            self.hardware_acceleration,
            self.disable_autofill_and_passwords,
            self.accept_language,
            self.proxy_server.as_deref().unwrap_or("")
        )
    }
}

pub fn build_chromium_launch_args(cfg: &BrowserLaunchPrivacyConfig) -> String {
    let mut args = Vec::new();
    if !cfg.hardware_acceleration {
        args.push("--disable-gpu".to_string());
        args.push("--disable-gpu-compositing".to_string());
    }
    if cfg.streamer_mode {
        args.push("--force-webrtc-ip-handling-policy=disable_non_proxied_udp".to_string());
        args.push("--disable-features=AutofillServerCommunication,PasswordGeneration".to_string());
    }
    if cfg.disable_autofill_and_passwords || cfg.streamer_mode {
        args.push("--disable-save-password-bubble".to_string());
    }
    let lang = cfg.accept_language.trim();
    if !lang.is_empty() {
        args.push(format!("--lang={lang}"));
    }
    if let Some(proxy) = &cfg.proxy_server {
        args.push(format!("--proxy-server={proxy}"));
    }
    args.join(" ")
}

pub fn should_auto_deny_permission(kind_raw: i32, streamer_mode: bool) -> bool {
    if !streamer_mode {
        return false;
    }
    kind_raw == COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION.0
        || kind_raw == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS.0
        || kind_raw == COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ.0
        || kind_raw == COREWEBVIEW2_PERMISSION_KIND_OTHER_SENSORS.0
        || kind_raw == COREWEBVIEW2_PERMISSION_KIND_LOCAL_FONTS.0
}

pub fn build_anti_dox_init_script(cfg: &BrowserLaunchPrivacyConfig) -> Option<String> {
    if !cfg.streamer_mode {
        return None;
    }
    let lang = cfg.accept_language.trim();
    let tz = cfg.timezone_override.trim();
    let (safe_lat, safe_lng, _) = extract_safe_maps_coords(&cfg.maps_safe_url);

    let lang_json = serde_json::to_string(lang).unwrap_or_else(|_| "\"en-US\"".to_string());
    let tz_json = serde_json::to_string(tz).unwrap_or_else(|_| "\"\"".to_string());

    let script = format!(
        r#"(function() {{
  try {{
    const targetLang = {lang_json};
    const targetTz = {tz_json};
    const safeLat = {safe_lat};
    const safeLng = {safe_lng};
    if (targetLang) {{
      Object.defineProperty(navigator, 'language', {{ get: () => targetLang, configurable: true }});
      Object.defineProperty(navigator, 'languages', {{ get: () => [targetLang], configurable: true }});
    }}
    if (targetTz && typeof Intl !== 'undefined' && Intl.DateTimeFormat) {{
      const OrigDTF = Intl.DateTimeFormat;
      const origResolved = OrigDTF.prototype.resolvedOptions;
      Intl.DateTimeFormat.prototype.resolvedOptions = function() {{
        const res = origResolved.apply(this, arguments);
        try {{ res.timeZone = targetTz; }} catch (_) {{}}
        return res;
      }};
      const computeOffsetMinutes = function(date) {{
        try {{
          const fmt = new OrigDTF('en-US', {{ timeZone: targetTz, timeZoneName: 'shortOffset' }});
          const parts = fmt.formatToParts(date);
          const tzPart = parts.find(p => p.type === 'timeZoneName');
          const m = tzPart && tzPart.value.match(/GMT([+-])(\d{{1,2}})(?::(\d{{2}}))?/);
          if (!m) return 0;
          const sign = m[1] === '-' ? 1 : -1;
          const hrs = parseInt(m[2], 10) || 0;
          const mins = parseInt(m[3] || '0', 10) || 0;
          return sign * (hrs * 60 + mins);
        }} catch (_) {{ return 0; }}
      }};
      Date.prototype.getTimezoneOffset = function() {{
        return computeOffsetMinutes(this);
      }};
    }}
    const host = (location.hostname || '').toLowerCase();
    const path = (location.pathname || '').toLowerCase();
    const isMapSite = /^((www|maps)\.)?google\.[a-z.]+$/.test(host) && (host.startsWith('maps.') || path.startsWith('/maps'))
      || host === 'maps.apple.com' || host === 'beta.maps.apple.com'
      || host === 'waze.com' || host.endsWith('.waze.com')
      || host === 'mappls.com' || host.endsWith('.mappls.com')
      || host.endsWith('mapmyindia.com')
      || host === 'wego.here.com'
      || host === 'osmand.net' || host === 'www.osmand.net';
    if (isMapSite && navigator.geolocation) {{
      const makePos = () => ({{
        coords: {{
          latitude: safeLat,
          longitude: safeLng,
          accuracy: 5000,
          altitude: null,
          altitudeAccuracy: null,
          heading: null,
          speed: null
        }},
        timestamp: Date.now()
      }});
      try {{
        navigator.geolocation.getCurrentPosition = function(ok) {{
          if (typeof ok === 'function') setTimeout(() => ok(makePos()), 0);
        }};
        navigator.geolocation.watchPosition = function(ok) {{
          if (typeof ok === 'function') setTimeout(() => ok(makePos()), 0);
          return 1;
        }};
      }} catch (_) {{}}
    }}
  }} catch (_) {{}}
}})();"#
    );
    Some(script)
}

pub fn build_extension_store_helper_script() -> &'static str {
    r#"(function() {
  try {
    const host = (location.hostname || '').toLowerCase();
    const path = (location.pathname || '').toLowerCase();
    const isCws = host === 'chromewebstore.google.com' || (host === 'chrome.google.com' && path.startsWith('/webstore'));
    const isEdge = host === 'microsoftedge.microsoft.com' && path.startsWith('/addons');
    if (!isCws && !isEdge) return;

    const extIdRe = /\/([a-pA-P]{32})(?:[\/?#]|$)/;
    const isInstallVerb = (txt) => {
      const t = (txt || '').replace(/\s+/g, ' ').trim().toLowerCase();
      if (!t || t.includes('remove') || t.includes('uninstall') || t.includes('installed')) return false;
      return t === 'get'
        || t === 'get extension'
        || t.includes('add to chrome')
        || t.includes('add to edge')
        || t.includes('add extension')
        || t === 'install'
        || t.includes('install extension');
    };

    window.addEventListener('click', function(ev) {
      try {
        const composed = typeof ev.composedPath === 'function' ? ev.composedPath() : [ev.target];
        let matchedBtn = null;
        let cardUrl = null;
        for (const node of composed) {
          if (!node || node.nodeType !== 1) continue;
          const tag = (node.tagName || '').toLowerCase();
          const role = node.getAttribute ? (node.getAttribute('role') || '').toLowerCase() : '';
          if (!matchedBtn && (tag === 'button' || tag === 'a' || tag.endsWith('-button') || role === 'button')) {
            matchedBtn = node;
          }
          if (!cardUrl && node.getAttribute) {
            const href = node.getAttribute('href') || '';
            if (extIdRe.test(href)) {
              try { cardUrl = new URL(href, location.origin).href; } catch (_) {}
            }
          }
        }
        const targetUrl = extIdRe.test(location.href || '') ? location.href : cardUrl;
        if (!targetUrl || !matchedBtn) return;

        const label = (matchedBtn.innerText || matchedBtn.textContent || '') + ' ' +
          (matchedBtn.getAttribute ? (matchedBtn.getAttribute('aria-label') || '') : '');
        if (!isInstallVerb(label)) return;

        ev.preventDefault();
        ev.stopPropagation();
        if (window.chrome && window.chrome.webview && window.chrome.webview.postMessage) {
          window.chrome.webview.postMessage('sd_store_install:' + targetUrl);
        }
      } catch (_) {}
    }, true);
  } catch (_) {}
})();"#
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserShortcut {
    NewTab,
    CloseTab,
    ReopenClosedTab,
    DuplicateTab,
    NextTab,
    PrevTab,
    SelectTabIndex(usize),
    SelectLastTab,
    ToggleTabStrip,
    Back,
    Forward,
    HomeUrl,
    Reload,
    HardReload,
    StopOrDismiss,
    FocusAddressBar,
    FocusAppSwitcher,
    Find,
    FindNext,
    FindPrev,
    ToggleFullscreen,
    ToggleDownloads,
    ToggleExtensions,
    ToggleMoreMenu,
    OpenDevTools,
    ViewPageSource,
    PrintPage,
    BookmarkPage,
    ToggleStreamerMode,
    GoHomeWorkspace,
    OpenSettings,
    OpenClearData,
}

/// Maps Win32 virtual key + modifier state inside WebView2 to a host-level `BrowserShortcut`.
/// Zoom (`Ctrl++`/`-`/`0`), Print (`Ctrl+P`), and Save (`Ctrl+S`) are left for Chromium inside WebView2
/// when WebView2 itself has focus, while all tab/navigation/menu/tool shortcuts route cleanly to StreamDock.
pub fn map_win32_accelerator(vk: u32, ctrl: bool, shift: bool, alt: bool) -> Option<BrowserShortcut> {
    // Never treat AltGr (Ctrl+Alt together) as a browser shortcut
    if ctrl && alt {
        return None;
    }

    match vk {
        // Tab management
        0x54 if ctrl && !shift && !alt => Some(BrowserShortcut::NewTab), // Ctrl+T
        0x54 if ctrl && shift && !alt => Some(BrowserShortcut::ReopenClosedTab), // Ctrl+Shift+T
        0x57 if ctrl && !shift && !alt => Some(BrowserShortcut::CloseTab), // Ctrl+W
        0x73 if ctrl && !shift && !alt => Some(BrowserShortcut::CloseTab), // Ctrl+F4
        0x44 if ctrl && shift && !alt => Some(BrowserShortcut::DuplicateTab), // Ctrl+Shift+D
        0x4B if ctrl && shift && !alt => Some(BrowserShortcut::DuplicateTab), // Ctrl+Shift+K
        0x09 if ctrl && !shift && !alt => Some(BrowserShortcut::NextTab), // Ctrl+Tab
        0x09 if ctrl && shift && !alt => Some(BrowserShortcut::PrevTab),  // Ctrl+Shift+Tab
        0x22 if ctrl && !shift && !alt => Some(BrowserShortcut::NextTab), // Ctrl+PageDown
        0x21 if ctrl && !shift && !alt => Some(BrowserShortcut::PrevTab), // Ctrl+PageUp
        0x31..=0x38 if ctrl && !shift && !alt => {
            Some(BrowserShortcut::SelectTabIndex((vk - 0x31) as usize)) // Ctrl+1..8
        }
        0x61..=0x68 if ctrl && !shift && !alt => {
            Some(BrowserShortcut::SelectTabIndex((vk - 0x61) as usize)) // Ctrl+Numpad 1..8
        }
        0x39 | 0x69 if ctrl && !shift && !alt => Some(BrowserShortcut::SelectLastTab), // Ctrl+9
        0x42 if ctrl && shift && !alt => Some(BrowserShortcut::ToggleTabStrip), // Ctrl+Shift+B

        // Navigation & Reload
        0x25 if alt && !ctrl && !shift => Some(BrowserShortcut::Back),      // Alt+Left
        0x27 if alt && !ctrl && !shift => Some(BrowserShortcut::Forward),   // Alt+Right
        0x24 if alt && !ctrl && !shift => Some(BrowserShortcut::HomeUrl),   // Alt+Home
        0x74 if !ctrl && !shift && !alt => Some(BrowserShortcut::Reload),   // F5
        0x52 if ctrl && !shift && !alt => Some(BrowserShortcut::Reload),    // Ctrl+R
        0x74 if (ctrl || shift) && !alt => Some(BrowserShortcut::HardReload), // Ctrl+F5 / Shift+F5
        0x52 if ctrl && shift && !alt => Some(BrowserShortcut::HardReload), // Ctrl+Shift+R

        // Address bar & Switcher
        0x4C if ctrl && !shift && !alt => Some(BrowserShortcut::FocusAddressBar), // Ctrl+L
        0x44 if alt && !ctrl && !shift => Some(BrowserShortcut::FocusAddressBar), // Alt+D
        0x75 if !ctrl && !shift && !alt => Some(BrowserShortcut::FocusAddressBar), // F6
        0x4B if ctrl && !shift && !alt => Some(BrowserShortcut::FocusAppSwitcher), // Ctrl+K
        0x45 if ctrl && !shift && !alt => Some(BrowserShortcut::FocusAppSwitcher), // Ctrl+E
        0x44 if ctrl && !shift && !alt => Some(BrowserShortcut::BookmarkPage),     // Ctrl+D

        // Find in page (intercepted so StreamDock's integrated Find Bar opens & steps matches)
        0x46 if ctrl && !shift && !alt => Some(BrowserShortcut::Find),      // Ctrl+F
        0x72 if !ctrl && !shift && !alt => Some(BrowserShortcut::FindNext), // F3
        0x47 if ctrl && !shift && !alt => Some(BrowserShortcut::FindNext),  // Ctrl+G
        0x72 if !ctrl && shift && !alt => Some(BrowserShortcut::FindPrev),  // Shift+F3
        0x47 if ctrl && shift && !alt => Some(BrowserShortcut::FindPrev),   // Ctrl+Shift+G

        // Menus, Views, Privacy & DevTools
        0x7A if !ctrl && !shift && !alt => Some(BrowserShortcut::ToggleFullscreen), // F11
        0x4A if ctrl && !shift && !alt => Some(BrowserShortcut::ToggleDownloads),   // Ctrl+J
        0x45 | 0x58 if ctrl && shift && !alt => Some(BrowserShortcut::ToggleExtensions), // Ctrl+Shift+E / Ctrl+Shift+X
        0x45 | 0x46 if alt && !ctrl && !shift => Some(BrowserShortcut::ToggleMoreMenu), // Alt+E / Alt+F
        0x79 if !ctrl && !shift && !alt => Some(BrowserShortcut::ToggleMoreMenu), // F10
        0x4D if ctrl && shift && !alt => Some(BrowserShortcut::ToggleStreamerMode), // Ctrl+Shift+M
        0x48 if ctrl && shift && !alt => Some(BrowserShortcut::GoHomeWorkspace), // Ctrl+Shift+H
        0xBC if ctrl && !shift && !alt => Some(BrowserShortcut::OpenSettings), // Ctrl+,
        0x2E if ctrl && shift && !alt => Some(BrowserShortcut::OpenClearData), // Ctrl+Shift+Delete
        0x7B if !ctrl && !shift && !alt => Some(BrowserShortcut::OpenDevTools), // F12
        0x49 | 0x4A | 0x43 if ctrl && shift && !alt => Some(BrowserShortcut::OpenDevTools), // Ctrl+Shift+I/J/C
        0x55 if ctrl && !shift && !alt => Some(BrowserShortcut::ViewPageSource), // Ctrl+U
        _ => None,
    }
}

#[derive(Debug, Clone)]
pub enum WebViewEvent {
    SourceChanged { tab_id: String, url: String },
    TitleChanged { tab_id: String, title: String },
    HistoryChanged { tab_id: String, can_back: bool, can_forward: bool },
    NavigationStarting { tab_id: String, nav_id: u64 },
    NavigationCompleted {
        tab_id: String,
        nav_id: u64,
        error: Option<BrowserErrorState>,
        details: Option<String>,
        defer_transient: bool,
    },
    ProcessFailed { tab_id: String, details: String },
    NewTabRequested { url: String },
    StoreExtensionInstallRequested { url: String },
    CrxDownloaded { file_path: String },
    LoadedExtensionsUpdated { items: Vec<(String, String, bool)> },
    ExtensionRegistered { folder_path: String, runtime_id: String },
    ExtensionLoadError { error: String },
    WebViewFocused,
    ShortcutPressed { shortcut: BrowserShortcut },
    AdBlocked { tab_id: String, host: String },
    RetryInitTab {
        tab_id: String,
        privacy: BrowserLaunchPrivacyConfig,
        initial_url: String,
        zoom_factor: f64,
        next_attempt: u8,
    },
    ExitFullscreenRequested,
    FullScreenChanged { is_fullscreen: bool },
    ZoomFactorChanged { tab_id: String, zoom_factor: f64 },
    InitFailed { tab_id: String, reason: String },
}

pub struct PendingPermission {
    pub kind: String,
    pub uri: String,
    args: ICoreWebView2PermissionRequestedEventArgs,
    deferral: ICoreWebView2Deferral,
}

#[derive(Clone)]
pub struct TabRuntime {
    pub id: String,
    pub title: String,
    pub url: String,
    pub is_loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub zoom_factor: f64,
    pub blocked_ads_count: usize,
    pub blocked_domains: Vec<(String, usize)>,
    pub error_state: BrowserErrorState,
    pub error_details: Option<String>,
    pub latest_nav_id: u64,
    pub pending_error: Option<(BrowserErrorState, String, Instant)>,
    pub controller: Option<ICoreWebView2Controller>,
    pub webview: Option<ICoreWebView2>,
    pub privacy: Option<BrowserLaunchPrivacyConfig>,
    cosmetic_script_id: Rc<RefCell<Option<String>>>,
}

#[derive(Clone)]
struct PendingTabRetry {
    tab_id: String,
    privacy: BrowserLaunchPrivacyConfig,
    initial_url: String,
    zoom_factor: f64,
    attempt: u8,
    due_at: Instant,
}

fn is_recoverable_state_error(hr: windows::core::HRESULT) -> bool {
    let code = hr.0 as u32;
    code == 0x8007139F || code == 0x800700AA
}

struct ExtensionPopupState {
    hwnd: HWND,
    controller: Rc<RefCell<Option<ICoreWebView2Controller>>>,
    last_bounds: RECT,
    visible: bool,
    shown_at: Instant,
    was_focused: bool,
}

#[derive(Clone, Default)]
pub struct EventBus {
    inner: Arc<Mutex<(Vec<WebViewEvent>, Option<eframe::egui::Context>)>>,
}

impl EventBus {
    pub fn set_repaint_ctx(&self, ctx: eframe::egui::Context) {
        if let Ok(mut g) = self.inner.lock() {
            g.1 = Some(ctx);
        }
    }

    pub fn push(&self, ev: WebViewEvent) {
        if let Ok(mut g) = self.inner.lock() {
            g.0.push(ev);
            if let Some(ctx) = &g.1 {
                ctx.request_repaint();
            }
        }
    }

    pub fn drain(&self) -> Vec<WebViewEvent> {
        self.inner
            .lock()
            .map(|mut g| g.0.drain(..).collect())
            .unwrap_or_default()
    }
}

pub struct WebViewManager {
    parent_hwnd: Option<HWND>,
    environments: Rc<RefCell<HashMap<String, ICoreWebView2Environment>>>,
    tabs: Rc<RefCell<Vec<TabRuntime>>>,
    active_tab_id: Option<String>,
    events: EventBus,
    downloads: Arc<Mutex<Vec<DownloadItem>>>,
    safe_maps_url: Arc<Mutex<String>>,
    shields_config: Arc<Mutex<ShieldsConfig>>,
    pending_permission: Rc<RefCell<Option<PendingPermission>>>,
    pending_retries: Vec<PendingTabRetry>,
    loaded_extension_ids: HashMap<String, String>,
    extension_popups: HashMap<String, ExtensionPopupState>,
    active_extension_popup_key: Option<String>,
    last_bounds: RECT,
    last_visible: bool,
}

impl WebViewManager {
    pub fn new(parent_hwnd: Option<HWND>) -> Self {
        Self {
            parent_hwnd,
            environments: Rc::new(RefCell::new(HashMap::new())),
            tabs: Rc::new(RefCell::new(Vec::new())),
            active_tab_id: None,
            events: EventBus::default(),
            downloads: Arc::new(Mutex::new(Vec::new())),
            safe_maps_url: Arc::new(Mutex::new(DEFAULT_SAFE_MAPS_URL.to_string())),
            shields_config: Arc::new(Mutex::new(ShieldsConfig::default())),
            pending_permission: Rc::new(RefCell::new(None)),
            pending_retries: Vec::new(),
            loaded_extension_ids: HashMap::new(),
            extension_popups: HashMap::new(),
            active_extension_popup_key: None,
            last_bounds: RECT::default(),
            last_visible: false,
        }
    }

    pub fn set_repaint_ctx(&self, ctx: eframe::egui::Context) {
        self.events.set_repaint_ctx(ctx);
    }

    pub fn set_safe_maps_url(&self, url: &str) {
        if let Ok(mut g) = self.safe_maps_url.lock() {
            *g = url.to_string();
        }
    }

    pub fn set_shields_config(&self, cfg: ShieldsConfig) {
        if let Ok(mut g) = self.shields_config.lock() {
            *g = cfg.clone();
        }
        for tab in self.tabs.borrow().iter() {
            if let Some(core) = &tab.webview {
                install_cosmetic_script_for_tab(core, &cfg, tab.cosmetic_script_id.clone());
            }
        }
    }

    pub fn tabs_snapshot(&self) -> Vec<TabRuntime> {
        self.tabs.borrow().clone()
    }

    pub fn active_tab_id(&self) -> Option<&str> {
        self.active_tab_id.as_deref()
    }

    pub fn active_tab(&self) -> Option<TabRuntime> {
        let id = self.active_tab_id.as_ref()?;
        self.tabs.borrow().iter().find(|t| &t.id == id).cloned()
    }

    pub fn downloads_snapshot(&self) -> Vec<DownloadItem> {
        self.downloads
            .lock()
            .map(|d| d.clone())
            .unwrap_or_default()
    }

    pub fn active_download_count(&self) -> usize {
        self.downloads
            .lock()
            .map(|d| d.iter().filter(|x| x.state == DownloadState::InProgress).count())
            .unwrap_or(0)
    }

    pub fn clear_completed_downloads(&self) {
        if let Ok(mut guard) = self.downloads.lock() {
            guard.retain(|d| d.state == DownloadState::InProgress);
        }
    }

    pub fn pending_permission_info(&self) -> Option<(String, String)> {
        self.pending_permission
            .borrow()
            .as_ref()
            .map(|p| (p.kind.clone(), p.uri.clone()))
    }

    pub fn resolve_permission(&self, allow: bool) {
        if let Some(pending) = self.pending_permission.borrow_mut().take() {
            unsafe {
                let state = if allow {
                    COREWEBVIEW2_PERMISSION_STATE_ALLOW
                } else {
                    COREWEBVIEW2_PERMISSION_STATE_DENY
                };
                let _ = pending.args.SetState(state);
                let _ = pending.deferral.Complete();
            }
        }
    }

    pub fn create_tab(
        &mut self,
        privacy: &BrowserLaunchPrivacyConfig,
        initial_url: &str,
        initial_title: &str,
        zoom_factor: f64,
    ) -> String {
        self.set_safe_maps_url(&privacy.maps_safe_url);
        let safe_initial = if privacy.streamer_mode {
            rewrite_maps_safe_url(initial_url, &privacy.maps_safe_url)
                .unwrap_or_else(|| initial_url.to_string())
        } else {
            initial_url.to_string()
        };

        let tab_id = Uuid::new_v4().to_string();
        let tab = TabRuntime {
            id: tab_id.clone(),
            title: initial_title.to_string(),
            url: safe_initial.clone(),
            is_loading: true,
            can_go_back: false,
            can_go_forward: false,
            zoom_factor,
            blocked_ads_count: 0,
            blocked_domains: Vec::new(),
            error_state: BrowserErrorState::None,
            error_details: None,
            latest_nav_id: 0,
            pending_error: None,
            controller: None,
            webview: None,
            privacy: Some(privacy.clone()),
            cosmetic_script_id: Rc::new(RefCell::new(None)),
        };
        self.tabs.borrow_mut().push(tab);
        self.active_tab_id = Some(tab_id.clone());

        self.init_tab_controller(tab_id.clone(), privacy.clone(), safe_initial, zoom_factor, 0);
        tab_id
    }

    pub fn has_pending_retries(&self) -> bool {
        !self.pending_retries.is_empty()
            || self
                .tabs
                .borrow()
                .iter()
                .any(|t| t.pending_error.is_some())
    }

    pub fn retry_active_tab(&mut self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        if tab.webview.is_some() {
            self.reload_active();
            return;
        }
        let Some(privacy) = tab.privacy.clone() else {
            return;
        };
        let tid = tab.id.clone();
        let url = tab.url.clone();
        let zoom = tab.zoom_factor;
        if let Some(t) = self.tabs.borrow_mut().iter_mut().find(|t| t.id == tid) {
            t.is_loading = true;
            t.error_state = BrowserErrorState::None;
            t.error_details = None;
        }
        self.pending_retries.retain(|r| r.tab_id != tid);
        self.invalidate_profile_environment(&privacy.profile_path);
        self.init_tab_controller(tid, privacy, url, zoom, 0);
    }

    pub fn invalidate_profile_environment(&mut self, profile_path: &str) {
        let prefix = format!("{profile_path}|");
        self.environments
            .borrow_mut()
            .retain(|k, _| !k.starts_with(&prefix));
    }

    pub fn select_tab(&mut self, tab_id: &str) {
        if self.tabs.borrow().iter().any(|t| t.id == tab_id) {
            self.active_tab_id = Some(tab_id.to_string());
            self.sync_visibility_and_bounds(self.last_bounds, self.last_visible);
        }
    }

    pub fn select_next_tab(&mut self) {
        let ids: Vec<String> = self.tabs.borrow().iter().map(|t| t.id.clone()).collect();
        if ids.len() <= 1 {
            return;
        }
        let cur = self
            .active_tab_id
            .as_deref()
            .and_then(|id| ids.iter().position(|x| x == id))
            .unwrap_or(0);
        let next = (cur + 1) % ids.len();
        self.select_tab(&ids[next]);
    }

    pub fn select_prev_tab(&mut self) {
        let ids: Vec<String> = self.tabs.borrow().iter().map(|t| t.id.clone()).collect();
        if ids.len() <= 1 {
            return;
        }
        let cur = self
            .active_tab_id
            .as_deref()
            .and_then(|id| ids.iter().position(|x| x == id))
            .unwrap_or(0);
        let prev = if cur == 0 { ids.len() - 1 } else { cur - 1 };
        self.select_tab(&ids[prev]);
    }

    pub fn select_tab_index(&mut self, index: usize) {
        let target = self.tabs.borrow().get(index).map(|t| t.id.clone());
        if let Some(id) = target {
            self.select_tab(&id);
        }
    }

    pub fn select_last_tab(&mut self) {
        let target = self.tabs.borrow().last().map(|t| t.id.clone());
        if let Some(id) = target {
            self.select_tab(&id);
        }
    }

    pub fn close_tab(&mut self, tab_id: &str) -> bool {
        self.pending_retries.retain(|r| r.tab_id != tab_id);
        let is_empty = {
            let mut tabs = self.tabs.borrow_mut();
            if let Some(pos) = tabs.iter().position(|t| t.id == tab_id) {
                let removed = tabs.remove(pos);
                if let Some(ctrl) = removed.controller {
                    unsafe {
                        let _ = ctrl.Close();
                    }
                }
                if self.active_tab_id.as_deref() == Some(tab_id) {
                    self.active_tab_id = tabs
                        .get(pos.saturating_sub(1))
                        .or_else(|| tabs.first())
                        .map(|t| t.id.clone());
                }
            }
            tabs.is_empty()
        };
        if is_empty {
            // Last controller closed: WebView2 tears down the environment process, so never reuse stale env handles.
            self.environments.borrow_mut().clear();
        }
        is_empty
    }

    pub fn close_all_tabs(&mut self) {
        self.close_extension_popup();
        self.pending_retries.clear();
        let drained: Vec<TabRuntime> = self.tabs.borrow_mut().drain(..).collect();
        for tab in drained {
            if let Some(ctrl) = tab.controller {
                unsafe {
                    let _ = ctrl.Close();
                }
            }
        }
        self.environments.borrow_mut().clear();
        self.active_tab_id = None;
        let _ = self.pending_permission.borrow_mut().take();
    }

    pub fn sync_visibility_and_bounds(&mut self, bounds: RECT, visible: bool) {
        self.poll_extension_popup();
        self.poll_pending_retries();
        self.last_bounds = bounds;
        self.last_visible = visible;
        let active_id = self.active_tab_id.clone();

        for tab in self.tabs.borrow().iter() {
            if let Some(ctrl) = &tab.controller {
                let is_active = visible && active_id.as_deref() == Some(tab.id.as_str());
                unsafe {
                    let _ = ctrl.SetIsVisible(BOOL::from(is_active));
                    if is_active {
                        let _ = ctrl.SetBounds(bounds);
                    }
                }
            }
        }
    }

    pub fn navigate_active(&self, url: &str) {
        let Some(active_id) = &self.active_tab_id else {
            return;
        };
        if let Some(tab) = self.tabs.borrow().iter().find(|t| &t.id == active_id) {
            if let Some(wv) = &tab.webview {
                let w = HSTRING::from(url);
                unsafe {
                    if let Err(e) = wv.Navigate(&w) {
                        CrashLogService::shared().record_error(
                            "Browser.Navigate",
                            &format!("WebView2 Navigate failed: {e}"),
                            None,
                            None,
                        );
                    }
                }
            }
        }
    }

    pub fn go_back_active(&self) {
        if let Some(tab) = self.active_tab() {
            if let Some(wv) = tab.webview {
                unsafe {
                    let _ = wv.GoBack();
                }
            }
        }
    }

    pub fn go_forward_active(&self) {
        if let Some(tab) = self.active_tab() {
            if let Some(wv) = tab.webview {
                unsafe {
                    let _ = wv.GoForward();
                }
            }
        }
    }

    pub fn reload_active(&self) {
        if let Some(tab) = self.active_tab() {
            if let Some(wv) = tab.webview {
                unsafe {
                    let _ = wv.Reload();
                }
            }
        }
    }

    pub fn hard_reload_active(&self) {
        if let Some(tab) = self.active_tab() {
            if let Some(wv) = tab.webview {
                let method = HSTRING::from("Page.reload");
                let params = HSTRING::from("{\"ignoreCache\": true}");
                let res = unsafe { wv.CallDevToolsProtocolMethod(&method, &params, None) };
                if res.is_err() {
                    let js = HSTRING::from("location.reload();");
                    unsafe {
                        let _ = wv.ExecuteScript(&js, None);
                    }
                }
            }
        }
    }

    pub fn print_active(&self) {
        if let Some(tab) = self.active_tab() {
            if let Some(wv) = tab.webview {
                let js = HSTRING::from("window.print();");
                unsafe {
                    let _ = wv.ExecuteScript(&js, None);
                }
            }
        }
    }

    pub fn stop_active(&self) {
        if let Some(tab) = self.active_tab() {
            if let Some(wv) = tab.webview {
                unsafe {
                    let _ = wv.Stop();
                }
            }
        }
    }

    pub fn open_devtools_active(&self) {
        if let Some(tab) = self.active_tab() {
            if let Some(wv) = tab.webview {
                unsafe {
                    let _ = wv.OpenDevToolsWindow();
                }
            }
        }
    }

    pub fn set_zoom_active(&self, zoom: f64) {
        let clamped = zoom.clamp(0.25, 3.0);
        let Some(active_id) = &self.active_tab_id else {
            return;
        };
        if let Some(tab) = self.tabs.borrow_mut().iter_mut().find(|t| &t.id == active_id) {
            tab.zoom_factor = clamped;
            if let Some(ctrl) = &tab.controller {
                unsafe {
                    let _ = ctrl.SetZoomFactor(clamped);
                }
            }
        }
    }

    pub fn find_in_page_active(&self, query: &str, forward: bool) {
        if query.trim().is_empty() {
            return;
        }
        if let Some(tab) = self.active_tab() {
            if let Some(wv) = tab.webview {
                let q_json = serde_json::to_string(query).unwrap_or_else(|_| "\"\"".to_string());
                let backwards = if forward { "false" } else { "true" };
                let script = format!("window.find({q_json}, false, {backwards}, true, false, false, false);");
                let h = HSTRING::from(script);
                unsafe {
                    let _ = wv.ExecuteScript(&h, None);
                }
            }
        }
    }

    pub fn clear_find_active(&self) {
        if let Some(tab) = self.active_tab() {
            if let Some(wv) = tab.webview {
                let h = HSTRING::from("window.getSelection()?.removeAllRanges();");
                unsafe {
                    let _ = wv.ExecuteScript(&h, None);
                }
            }
        }
    }

    pub fn drain_events(&mut self) -> Vec<WebViewEvent> {
        let drained: Vec<WebViewEvent> = self.events.drain();

        for ev in &drained {
            match ev {
                WebViewEvent::SourceChanged { tab_id, url } => {
                    if let Some(t) = self.tabs.borrow_mut().iter_mut().find(|t| &t.id == tab_id) {
                        t.url = url.clone();
                        t.pending_error = None;
                    }
                }
                WebViewEvent::TitleChanged { tab_id, title } => {
                    if let Some(t) = self.tabs.borrow_mut().iter_mut().find(|t| &t.id == tab_id) {
                        if !title.trim().is_empty() {
                            t.title = title.clone();
                        }
                    }
                }
                WebViewEvent::HistoryChanged { tab_id, can_back, can_forward } => {
                    if let Some(t) = self.tabs.borrow_mut().iter_mut().find(|t| &t.id == tab_id) {
                        t.can_go_back = *can_back;
                        t.can_go_forward = *can_forward;
                    }
                }
                WebViewEvent::NavigationStarting { tab_id, nav_id } => {
                    if let Some(t) = self.tabs.borrow_mut().iter_mut().find(|t| &t.id == tab_id) {
                        t.is_loading = true;
                        if *nav_id != 0 {
                            t.latest_nav_id = *nav_id;
                        }
                        t.blocked_ads_count = 0;
                        t.blocked_domains.clear();
                        t.pending_error = None;
                        t.error_state = BrowserErrorState::None;
                        t.error_details = None;
                    }
                }
                WebViewEvent::AdBlocked { tab_id, host } => {
                    if let Some(t) = self.tabs.borrow_mut().iter_mut().find(|t| &t.id == tab_id) {
                        t.blocked_ads_count = t.blocked_ads_count.saturating_add(1);
                        if let Some(entry) = t.blocked_domains.iter_mut().find(|(h, _)| h == host) {
                            entry.1 = entry.1.saturating_add(1);
                        } else if t.blocked_domains.len() < 80 {
                            t.blocked_domains.push((host.clone(), 1));
                        }
                        t.blocked_domains.sort_by(|a, b| b.1.cmp(&a.1));
                    }
                }
                WebViewEvent::RetryInitTab {
                    tab_id,
                    privacy,
                    initial_url,
                    zoom_factor,
                    next_attempt,
                } => {
                    if self.tabs.borrow().iter().any(|t| &t.id == tab_id)
                        && !self.pending_retries.iter().any(|r| &r.tab_id == tab_id)
                    {
                        self.pending_retries.push(PendingTabRetry {
                            tab_id: tab_id.clone(),
                            privacy: privacy.clone(),
                            initial_url: initial_url.clone(),
                            zoom_factor: *zoom_factor,
                            attempt: *next_attempt,
                            due_at: Instant::now() + Duration::from_millis(120),
                        });
                    }
                }
                WebViewEvent::NavigationCompleted {
                    tab_id,
                    nav_id,
                    error,
                    details,
                    defer_transient,
                } => {
                    if let Some(t) = self.tabs.borrow_mut().iter_mut().find(|t| &t.id == tab_id) {
                        let superseded =
                            *nav_id != 0 && t.latest_nav_id != 0 && *nav_id != t.latest_nav_id;
                        if superseded {
                            continue;
                        }
                        t.is_loading = false;
                        if let Some(err) = error {
                            let detail_str = details.clone().unwrap_or_default();
                            if *defer_transient {
                                // Hold transient connection aborts briefly so redirects/fallbacks
                                // don't flash a false error overlay on screen.
                                t.pending_error = Some((
                                    *err,
                                    detail_str,
                                    Instant::now() + Duration::from_millis(950),
                                ));
                            } else {
                                t.pending_error = None;
                                if !detail_str.is_empty() {
                                    CrashLogService::shared().record_warning(
                                        "Browser.Navigation",
                                        &format!("Navigation failed ({detail_str})"),
                                        None,
                                    );
                                }
                                t.error_state = *err;
                                t.error_details = details.clone();
                            }
                        } else {
                            t.pending_error = None;
                            t.error_state = BrowserErrorState::None;
                            t.error_details = None;
                        }
                    }
                }
                WebViewEvent::ProcessFailed { tab_id, details } => {
                    if let Some(t) = self.tabs.borrow_mut().iter_mut().find(|t| &t.id == tab_id) {
                        t.is_loading = false;
                        t.error_state = BrowserErrorState::ProcessCrashed;
                        t.error_details = Some(details.clone());
                    }
                }
                WebViewEvent::InitFailed { tab_id, reason } => {
                    if let Some(t) = self.tabs.borrow_mut().iter_mut().find(|t| &t.id == tab_id) {
                        t.is_loading = false;
                        t.error_state = BrowserErrorState::Unknown;
                        t.error_details = Some(reason.clone());
                    }
                }
                WebViewEvent::ZoomFactorChanged { tab_id, zoom_factor } => {
                    if let Some(t) = self.tabs.borrow_mut().iter_mut().find(|t| &t.id == tab_id) {
                        t.zoom_factor = *zoom_factor;
                    }
                }
                WebViewEvent::LoadedExtensionsUpdated { items } => {
                    for (name, runtime_id, _) in items {
                        if !runtime_id.is_empty() {
                            self.loaded_extension_ids
                                .insert(name.to_ascii_lowercase(), runtime_id.clone());
                        }
                    }
                }
                WebViewEvent::NewTabRequested { .. }
                | WebViewEvent::StoreExtensionInstallRequested { .. }
                | WebViewEvent::CrxDownloaded { .. }
                | WebViewEvent::ExtensionRegistered { .. }
                | WebViewEvent::ExtensionLoadError { .. }
                | WebViewEvent::WebViewFocused
                | WebViewEvent::ShortcutPressed { .. }
                | WebViewEvent::ExitFullscreenRequested
                | WebViewEvent::FullScreenChanged { .. } => {}
            }
        }
        drained
    }

    pub fn runtime_extension_id(&self, ext_name: &str) -> Option<&str> {
        self.loaded_extension_ids
            .get(&ext_name.to_ascii_lowercase())
            .map(|s| s.as_str())
    }

    pub fn sync_extensions_on_tabs(&self, desired: &[(String, String, bool, String)]) {
        for tab in self.tabs.borrow().iter() {
            if let Some(core) = &tab.webview {
                if let Ok(wv13) = core.cast::<ICoreWebView2_13>() {
                    if let Ok(prof) = unsafe { wv13.Profile() } {
                        if let Ok(p7) = prof.cast::<ICoreWebView2Profile7>() {
                            sync_profile_extensions(&p7, desired, self.events.clone());
                        }
                    }
                }
            }
        }
    }

    pub fn is_extension_popup_visible(&self) -> bool {
        self.active_extension_popup_key.is_some()
    }

    pub fn hide_active_extension_popup(&mut self) {
        if let Some(key) = self.active_extension_popup_key.take() {
            if let Some(popup) = self.extension_popups.get_mut(&key) {
                popup.visible = false;
                if let Some(ctrl) = popup.controller.borrow().as_ref() {
                    unsafe {
                        let _ = ctrl.SetIsVisible(BOOL::from(false));
                    }
                }
                unsafe {
                    if IsWindow(popup.hwnd).as_bool() {
                        let _ = ShowWindow(popup.hwnd, SW_HIDE);
                    }
                }
            }
        }
    }

    pub fn invalidate_extension_popup(&mut self, key: &str) {
        if self.active_extension_popup_key.as_deref() == Some(key) {
            self.active_extension_popup_key = None;
        }
        if let Some(popup) = self.extension_popups.remove(key) {
            if let Some(ctrl) = popup.controller.borrow_mut().take() {
                unsafe {
                    let _ = ctrl.Close();
                }
            }
            unsafe {
                if IsWindow(popup.hwnd).as_bool() {
                    let _ = DestroyWindow(popup.hwnd);
                }
            }
        }
    }

    pub fn close_extension_popup(&mut self) {
        self.active_extension_popup_key = None;
        let drained: Vec<(String, ExtensionPopupState)> = self.extension_popups.drain().collect();
        for (_, popup) in drained {
            if let Some(ctrl) = popup.controller.borrow_mut().take() {
                unsafe {
                    let _ = ctrl.Close();
                }
            }
            unsafe {
                if IsWindow(popup.hwnd).as_bool() {
                    let _ = DestroyWindow(popup.hwnd);
                }
            }
        }
    }

    pub fn poll_extension_popup(&mut self) {
        self.extension_popups
            .retain(|_, p| unsafe { IsWindow(p.hwnd).as_bool() });

        let Some(active_key) = self.active_extension_popup_key.clone() else {
            return;
        };
        let mut should_hide = false;
        if let Some(popup) = self.extension_popups.get_mut(&active_key) {
            if unsafe { !IsWindowVisible(popup.hwnd).as_bool() } {
                should_hide = true;
            } else {
                let mut cr = RECT::default();
                unsafe {
                    let _ = GetClientRect(popup.hwnd, &mut cr);
                }
                if cr != popup.last_bounds {
                    popup.last_bounds = cr;
                    if let Some(ctrl) = popup.controller.borrow().as_ref() {
                        unsafe {
                            let _ = ctrl.SetBounds(cr);
                        }
                    }
                }

                // Close/hide when clicking outside onto another window (main browser, WebView2 tab, or external app)
                let fg = unsafe { GetForegroundWindow() };
                if fg == popup.hwnd {
                    popup.was_focused = true;
                } else if !fg.0.is_null()
                    && (popup.was_focused || popup.shown_at.elapsed() >= Duration::from_millis(320))
                {
                    should_hide = true;
                }
            }
        } else {
            self.active_extension_popup_key = None;
        }

        if should_hide {
            self.hide_active_extension_popup();
        }
    }

    pub fn open_extension_popup(
        &mut self,
        key: &str,
        url: &str,
        title: &str,
        anchor_screen_x: i32,
        anchor_screen_y: i32,
        is_dark: bool,
    ) -> Result<(), String> {
        if self.active_extension_popup_key.as_deref() == Some(key) {
            self.hide_active_extension_popup();
            return Ok(());
        }

        self.hide_active_extension_popup();

        let (x, y) = compute_extension_popup_pos(anchor_screen_x, anchor_screen_y, 420, 540);
        if let Some(existing) = self.extension_popups.get_mut(key) {
            if unsafe { IsWindow(existing.hwnd).as_bool() } {
                unsafe {
                    let dark_val: BOOL = BOOL::from(is_dark);
                    let _ = DwmSetWindowAttribute(
                        existing.hwnd,
                        DWMWA_USE_IMMERSIVE_DARK_MODE,
                        std::ptr::addr_of!(dark_val) as *const _,
                        std::mem::size_of::<BOOL>() as u32,
                    );
                    let _ = SetWindowPos(
                        existing.hwnd,
                        HWND_TOPMOST,
                        x,
                        y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_SHOWWINDOW,
                    );
                    let _ = ShowWindow(existing.hwnd, SW_SHOW);
                    let _ = SetForegroundWindow(existing.hwnd);
                }
                if let Some(ctrl) = existing.controller.borrow().as_ref() {
                    unsafe {
                        let _ = ctrl.SetIsVisible(BOOL::from(true));
                    }
                }
                existing.visible = true;
                existing.shown_at = Instant::now();
                existing.was_focused = false;
                self.active_extension_popup_key = Some(key.to_string());
                return Ok(());
            }
        }

        let env = self
            .active_tab()
            .and_then(|t| t.webview)
            .and_then(|wv| wv.cast::<ICoreWebView2_2>().ok())
            .and_then(|wv2| unsafe { wv2.Environment().ok() })
            .or_else(|| self.environments.borrow().values().next().cloned())
            .ok_or_else(|| "Open any web application first so the browser engine is active.".to_string())?;

        let hwnd = create_extension_popup_hwnd(title, x, y, is_dark)?;
        let ctrl_slot: Rc<RefCell<Option<ICoreWebView2Controller>>> = Rc::new(RefCell::new(None));
        let ctrl_slot_cb = ctrl_slot.clone();
        let evs = self.events.clone();
        let url_owned = url.to_string();
        let mut init_bounds = RECT::default();
        unsafe {
            let _ = GetClientRect(hwnd, &mut init_bounds);
            let _ = SetForegroundWindow(hwnd);
        }

        let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
            move |res, ctrl_opt| {
                if let (Ok(()), Some(controller)) = (res, ctrl_opt) {
                    let mut cr = RECT::default();
                    unsafe {
                        let _ = GetClientRect(hwnd, &mut cr);
                        let _ = controller.SetBounds(cr);
                        let _ = controller.SetIsVisible(BOOL::from(true));
                    }

                    if let Ok(core) = unsafe { controller.CoreWebView2() } {
                        if let Ok(settings) = unsafe { core.Settings() } {
                            unsafe {
                                let _ = settings.SetAreDefaultContextMenusEnabled(true);
                                let _ = settings.SetAreDevToolsEnabled(true);
                                let _ = settings.SetIsStatusBarEnabled(false);
                                if let Ok(s3) = settings.cast::<ICoreWebView2Settings3>() {
                                    let _ = s3.SetAreBrowserAcceleratorKeysEnabled(true);
                                }
                            }
                        }

                        let mut token = EventRegistrationToken::default();
                        let close_h = WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                            unsafe {
                                if IsWindow(hwnd).as_bool() {
                                    let _ = ShowWindow(hwnd, SW_HIDE);
                                }
                            }
                            Ok(())
                        }));
                        unsafe {
                            let _ = core.add_WindowCloseRequested(&close_h, &mut token);
                        }

                        let evs_nw = evs.clone();
                        let nw_h = NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                            if let Some(args) = args {
                                let mut uri_ptr = windows::core::PWSTR::null();
                                if unsafe { args.Uri(&mut uri_ptr) }.is_ok() {
                                    let target = take_pwstr(uri_ptr);
                                    unsafe {
                                        let _ = args.SetHandled(true);
                                    }
                                    evs_nw.push(WebViewEvent::NewTabRequested { url: target });
                                }
                            }
                            Ok(())
                        }));
                        unsafe {
                            let _ = core.add_NewWindowRequested(&nw_h, &mut token);
                        }

                        let core_for_key = core.clone();
                        let key_h = AcceleratorKeyPressedEventHandler::create(Box::new(
                            move |_, args| {
                                if let Some(args) = args {
                                    let mut kind = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_KEY_EVENT_KIND(0);
                                    let mut vk = 0u32;
                                    let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
                                    unsafe {
                                        let _ = args.KeyEventKind(&mut kind);
                                        let _ = args.VirtualKey(&mut vk);
                                        let _ = args.PhysicalKeyStatus(&mut status);
                                    }
                                    if kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                                        && !status.WasKeyDown.as_bool()
                                    {
                                        if vk == 0x1B {
                                            // Escape: hide popup while preserving its live state
                                            unsafe {
                                                let _ = args.SetHandled(true);
                                                if IsWindow(hwnd).as_bool() {
                                                    let _ = ShowWindow(hwnd, SW_HIDE);
                                                }
                                            }
                                        } else if vk == 0x74 {
                                            // F5: manual reload if requested
                                            unsafe {
                                                let _ = args.SetHandled(true);
                                                let _ = core_for_key.Reload();
                                            }
                                        }
                                    }
                                }
                                Ok(())
                            },
                        ));
                        unsafe {
                            let _ = controller.add_AcceleratorKeyPressed(&key_h, &mut token);
                        }

                        let url_h = HSTRING::from(url_owned.as_str());
                        unsafe {
                            let _ = core.Navigate(&url_h);
                        }
                    }

                    *ctrl_slot_cb.borrow_mut() = Some(controller);
                }
                Ok(())
            },
        ));

        unsafe {
            if let Err(e) = env.CreateCoreWebView2Controller(hwnd, &handler) {
                let _ = DestroyWindow(hwnd);
                return Err(format!("Failed opening extension popup: {e}"));
            }
        }

        self.extension_popups.insert(
            key.to_string(),
            ExtensionPopupState {
                hwnd,
                controller: ctrl_slot,
                last_bounds: init_bounds,
                visible: true,
                shown_at: Instant::now(),
                was_focused: false,
            },
        );
        self.active_extension_popup_key = Some(key.to_string());
        Ok(())
    }

    fn poll_pending_retries(&mut self) {
        let now = Instant::now();
        for tab in self.tabs.borrow_mut().iter_mut() {
            if let Some((err, detail, due)) = &tab.pending_error {
                if *due <= now {
                    if !detail.is_empty() {
                        CrashLogService::shared().record_warning(
                            "Browser.Navigation",
                            &format!("Navigation failed ({detail})"),
                            None,
                        );
                    }
                    tab.error_state = *err;
                    tab.error_details = Some(detail.clone());
                    tab.pending_error = None;
                }
            }
        }
        if self.pending_retries.is_empty() {
            return;
        }
        let mut ready = Vec::new();
        let mut remaining = Vec::new();
        for item in self.pending_retries.drain(..) {
            if item.due_at <= now {
                ready.push(item);
            } else {
                remaining.push(item);
            }
        }
        self.pending_retries = remaining;
        for item in ready {
            if self.tabs.borrow().iter().any(|t| t.id == item.tab_id) {
                self.init_tab_controller(
                    item.tab_id,
                    item.privacy,
                    item.initial_url,
                    item.zoom_factor,
                    item.attempt,
                );
            }
        }
    }

    fn init_tab_controller(
        &self,
        tab_id: String,
        privacy: BrowserLaunchPrivacyConfig,
        initial_url: String,
        zoom_factor: f64,
        attempt: u8,
    ) {
        let Some(hwnd) = self.parent_hwnd else {
            CrashLogService::shared().record_error(
                "Browser.WebView2",
                "Missing Win32 parent HWND for WebView2 initialization",
                None,
                None,
            );
            return;
        };

        let env_key = privacy.env_cache_key();
        let profile_prefix = format!("{}|", privacy.profile_path);
        let has_other_live_tab_for_profile = self.tabs.borrow().iter().any(|t| {
            t.id != tab_id
                && t.controller.is_some()
                && t.privacy
                    .as_ref()
                    .map(|p| p.profile_path == privacy.profile_path)
                    .unwrap_or(false)
        });
        let cached_env = self.environments.borrow().get(&env_key).cloned().or_else(|| {
            if has_other_live_tab_for_profile {
                self.environments
                    .borrow()
                    .iter()
                    .find(|(k, _)| k.starts_with(&profile_prefix))
                    .map(|(_, v)| v.clone())
            } else {
                None
            }
        });
        if let Some(env) = cached_env {
            self.create_controller_with_env(
                env,
                hwnd,
                tab_id,
                privacy,
                env_key,
                initial_url,
                zoom_factor,
                attempt,
            );
            return;
        }

        let user_data_dir = streamdock_base_dir()
            .join("Profiles")
            .join(&privacy.profile_path);
        let _ = std::fs::create_dir_all(&user_data_dir);
        let user_data_h = HSTRING::from(user_data_dir.to_string_lossy().as_ref());

        let args_str = build_chromium_launch_args(&privacy);
        let opts_obj = CoreWebView2EnvironmentOptions::default();
        unsafe {
            opts_obj.set_additional_browser_arguments(args_str);
            opts_obj.set_language(privacy.accept_language.clone());
            opts_obj.set_allow_single_sign_on_using_os_primary_account(false);
            opts_obj.set_enable_tracking_prevention(true);
            opts_obj.set_are_browser_extensions_enabled(true);
        }
        let env_options: ICoreWebView2EnvironmentOptions = opts_obj.into();

        let envs = self.environments.clone();
        let tabs = self.tabs.clone();
        let events = self.events.clone();
        let downloads = self.downloads.clone();
        let safe_maps_url = self.safe_maps_url.clone();
        let shields_config = self.shields_config.clone();
        let pending_perm = self.pending_permission.clone();
        let bounds = self.last_bounds;
        let visible = self.last_visible;

        let tab_id_outer = tab_id.clone();
        let privacy_outer = privacy.clone();
        let url_outer = initial_url.clone();
        let env_handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
            move |result, env_opt| {
                match (result, env_opt) {
                    (Ok(()), Some(env)) => {
                        envs.borrow_mut().insert(env_key.clone(), env.clone());
                        create_controller_inner(
                            env,
                            hwnd,
                            tab_id,
                            privacy,
                            env_key,
                            initial_url,
                            zoom_factor,
                            attempt,
                            tabs,
                            envs,
                            events,
                            downloads,
                            safe_maps_url,
                            shields_config,
                            pending_perm,
                            bounds,
                            visible,
                        );
                    }
                    (Err(e), _) => {
                        if is_recoverable_state_error(e.code()) && attempt < 10 {
                            envs.borrow_mut().remove(&env_key);
                            events.push(WebViewEvent::RetryInitTab {
                                tab_id,
                                privacy,
                                initial_url,
                                zoom_factor,
                                next_attempt: attempt + 1,
                            });
                        } else {
                            let msg = format!("CreateCoreWebView2Environment failed: {e:?}");
                            CrashLogService::shared().record_crash(
                                "Browser.WebView2.Env",
                                &msg,
                                Some("WebView2InitError"),
                                None,
                            );
                            events.push(WebViewEvent::InitFailed { tab_id, reason: msg });
                        }
                    }
                    (Ok(()), None) => {
                        let msg = "CreateCoreWebView2Environment returned empty environment.".to_string();
                        CrashLogService::shared().record_crash(
                            "Browser.WebView2.Env",
                            &msg,
                            Some("WebView2InitError"),
                            None,
                        );
                        events.push(WebViewEvent::InitFailed { tab_id, reason: msg });
                    }
                }
                Ok(())
            },
        ));

        unsafe {
            if let Err(e) = CreateCoreWebView2EnvironmentWithOptions(
                PCWSTR::null(),
                &user_data_h,
                &env_options,
                &env_handler,
            ) {
                if is_recoverable_state_error(e.code()) && attempt < 10 {
                    self.environments.borrow_mut().retain(|k, _| !k.starts_with(&profile_prefix));
                    self.events.push(WebViewEvent::RetryInitTab {
                        tab_id: tab_id_outer,
                        privacy: privacy_outer,
                        initial_url: url_outer,
                        zoom_factor,
                        next_attempt: attempt + 1,
                    });
                } else {
                    let msg = format!("CreateCoreWebView2EnvironmentWithOptions failed: {e}");
                    CrashLogService::shared().record_crash(
                        "Browser.WebView2.Env",
                        &msg,
                        Some("WebView2Error"),
                        None,
                    );
                    self.events.push(WebViewEvent::InitFailed {
                        tab_id: tab_id_outer,
                        reason: msg,
                    });
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn create_controller_with_env(
        &self,
        env: ICoreWebView2Environment,
        hwnd: HWND,
        tab_id: String,
        privacy: BrowserLaunchPrivacyConfig,
        env_key: String,
        initial_url: String,
        zoom_factor: f64,
        attempt: u8,
    ) {
        create_controller_inner(
            env,
            hwnd,
            tab_id,
            privacy,
            env_key,
            initial_url,
            zoom_factor,
            attempt,
            self.tabs.clone(),
            self.environments.clone(),
            self.events.clone(),
            self.downloads.clone(),
            self.safe_maps_url.clone(),
            self.shields_config.clone(),
            self.pending_permission.clone(),
            self.last_bounds,
            self.last_visible,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn create_controller_inner(
    env: ICoreWebView2Environment,
    hwnd: HWND,
    tab_id: String,
    privacy: BrowserLaunchPrivacyConfig,
    env_key: String,
    initial_url: String,
    zoom_factor: f64,
    attempt: u8,
    tabs: Rc<RefCell<Vec<TabRuntime>>>,
    envs: Rc<RefCell<HashMap<String, ICoreWebView2Environment>>>,
    events: EventBus,
    downloads: Arc<Mutex<Vec<DownloadItem>>>,
    safe_maps_url: Arc<Mutex<String>>,
    shields_config: Arc<Mutex<ShieldsConfig>>,
    pending_perm: Rc<RefCell<Option<PendingPermission>>>,
    bounds: RECT,
    visible: bool,
) {
    let tab_id_err = tab_id.clone();
    let privacy_err = privacy.clone();
    let url_err = initial_url.clone();
    let env_key_err = env_key.clone();
    let envs_err = envs.clone();
    let events_err = events.clone();
    let tab_id_sync = tab_id.clone();
    let privacy_sync = privacy.clone();
    let url_sync = initial_url.clone();
    let env_key_sync = env_key;
    let envs_sync = envs;
    let events_sync = events.clone();
    let env_for_hook = env.clone();

    let ctrl_handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
        move |result, ctrl_opt| {
            match (result, ctrl_opt) {
                (Ok(()), Some(controller)) => {
                    unsafe {
                        let _ = controller.SetBounds(bounds);
                        let _ = controller.SetIsVisible(BOOL::from(visible));
                        if (zoom_factor - 1.0).abs() > 0.001 {
                            let _ = controller.SetZoomFactor(zoom_factor);
                        }
                    }

                    let core = match unsafe { controller.CoreWebView2() } {
                        Ok(c) => c,
                        Err(e) => {
                            let msg = format!("CoreWebView2() failed: {e}");
                            CrashLogService::shared().record_error(
                                "Browser.WebView2.Core",
                                &msg,
                                None,
                                None,
                            );
                            return Ok(());
                        }
                    };

                    let disable_autofill = privacy.disable_autofill_and_passwords || privacy.streamer_mode;
                    if let Ok(settings) = unsafe { core.Settings() } {
                        unsafe {
                            let _ = settings.SetAreDefaultContextMenusEnabled(true);
                            let _ = settings.SetAreDevToolsEnabled(true);
                            let _ = settings.SetIsStatusBarEnabled(false);
                            let _ = settings.SetIsWebMessageEnabled(true);
                            let _ = settings.SetIsZoomControlEnabled(true);
                            if privacy.streamer_mode {
                                let _ = settings.SetIsBuiltInErrorPageEnabled(false);
                            }
                            if let Ok(s3) = settings.cast::<ICoreWebView2Settings3>() {
                                let _ = s3.SetAreBrowserAcceleratorKeysEnabled(true);
                            }
                            if let Ok(s4) = settings.cast::<ICoreWebView2Settings4>() {
                                let _ = s4.SetIsPasswordAutosaveEnabled(BOOL::from(!disable_autofill));
                                let _ = s4.SetIsGeneralAutofillEnabled(BOOL::from(!disable_autofill));
                            }
                        }
                    }

                    // Apply profile-level tracking prevention & autofill/password hardening
                    if let Ok(wv13) = core.cast::<ICoreWebView2_13>() {
                        if let Ok(prof) = unsafe { wv13.Profile() } {
                            unsafe {
                                if privacy.streamer_mode {
                                    if let Ok(p3) = prof.cast::<ICoreWebView2Profile3>() {
                                        let _ = p3.SetPreferredTrackingPreventionLevel(
                                            COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_STRICT,
                                        );
                                    }
                                }
                                if let Ok(p6) = prof.cast::<ICoreWebView2Profile6>() {
                                    let _ = p6.SetIsPasswordAutosaveEnabled(BOOL::from(!disable_autofill));
                                    let _ = p6.SetIsGeneralAutofillEnabled(BOOL::from(!disable_autofill));
                                }
                                if let Ok(p7) = prof.cast::<ICoreWebView2Profile7>() {
                                    sync_profile_extensions(&p7, &privacy.extensions, events.clone());
                                }
                            }
                        }
                    }

                    // Inject anti-doxing document init script (Accept-Language & optional Timezone override)
                    if let Some(script) = build_anti_dox_init_script(&privacy) {
                        let js_h = HSTRING::from(script.as_str());
                        unsafe {
                            let _ = core.AddScriptToExecuteOnDocumentCreated(&js_h, None);
                        }
                    }

                    // Inject Chrome Web Store / Edge Add-ons click-to-install helper
                    {
                        let store_js = HSTRING::from(build_extension_store_helper_script());
                        unsafe {
                            let _ = core.AddScriptToExecuteOnDocumentCreated(&store_js, None);
                        }
                    }

                    // Inject Brave-style Shields cosmetic filter & tracker-beacon blocker
                    {
                        let cfg = shields_config
                            .lock()
                            .map(|g| g.clone())
                            .unwrap_or_default();
                        let script_slot = tabs
                            .borrow()
                            .iter()
                            .find(|t| t.id == tab_id)
                            .map(|t| t.cosmetic_script_id.clone())
                            .unwrap_or_else(|| Rc::new(RefCell::new(None)));
                        install_cosmetic_script_for_tab(&core, &cfg, script_slot);
                    }

                    hook_webview_events(
                        &env_for_hook,
                        &core,
                        &tab_id,
                        &privacy,
                        events.clone(),
                        downloads.clone(),
                        safe_maps_url.clone(),
                        shields_config.clone(),
                        pending_perm.clone(),
                    );

                    // Sync ZoomFactorChanged (e.g. Ctrl+Scroll, Ctrl+Plus, Ctrl+Minus, Ctrl+0 inside WebView2)
                    {
                        let tid_z = tab_id.clone();
                        let evs_z = events.clone();
                        let z_h = ZoomFactorChangedEventHandler::create(Box::new(
                            move |sender, _| {
                                if let Some(ctrl) = sender {
                                    let mut zf = 1.0f64;
                                    if unsafe { ctrl.ZoomFactor(&mut zf) }.is_ok() {
                                        evs_z.push(WebViewEvent::ZoomFactorChanged {
                                            tab_id: tid_z.clone(),
                                            zoom_factor: zf,
                                        });
                                    }
                                }
                                Ok(())
                            },
                        ));
                        let mut tok = EventRegistrationToken::default();
                        unsafe {
                            let _ = controller.add_ZoomFactorChanged(&z_h, &mut tok);
                        }
                    }

                    // Notify the UI immediately when pointer/focus enters WebView2 so open toolbar
                    // popups and the expanded address bar dismiss cleanly.
                    {
                        let evs_focus = events.clone();
                        let focus_h = FocusChangedEventHandler::create(Box::new(move |_, _| {
                            evs_focus.push(WebViewEvent::WebViewFocused);
                            Ok(())
                        }));
                        let mut tok = EventRegistrationToken::default();
                        unsafe {
                            let _ = controller.add_GotFocus(&focus_h, &mut tok);
                        }
                    }

                    // Forward Chrome-style keyboard shortcuts from WebView2 so tabs, navigation,
                    // find, menus, fullscreen, and StreamDock actions work seamlessly with page focus.
                    {
                        let evs_key = events.clone();
                        let core_for_key = core.clone();
                        let key_h = AcceleratorKeyPressedEventHandler::create(Box::new(
                            move |_, args| {
                                if let Some(args) = args {
                                    let mut kind = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_KEY_EVENT_KIND(0);
                                    let mut vk = 0u32;
                                    let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
                                    unsafe {
                                        let _ = args.KeyEventKind(&mut kind);
                                        let _ = args.VirtualKey(&mut vk);
                                        let _ = args.PhysicalKeyStatus(&mut status);
                                    }
                                    let is_down = kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                                        || kind == COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN;
                                    if is_down && !status.WasKeyDown.as_bool() {
                                        if vk == 0x1B {
                                            // VK_ESCAPE
                                            let mut html5_fs = BOOL::from(false);
                                            unsafe {
                                                let _ = core_for_key
                                                    .ContainsFullScreenElement(&mut html5_fs);
                                            }
                                            if !html5_fs.as_bool() {
                                                evs_key.push(WebViewEvent::ExitFullscreenRequested);
                                            }
                                        } else {
                                            let (ctrl, shift, alt) = unsafe {
                                                let ctrl_down = ((GetAsyncKeyState(
                                                    VK_CONTROL.0 as i32,
                                                ) as u16)
                                                    & 0x8000)
                                                    != 0
                                                    || ((GetKeyState(VK_CONTROL.0 as i32) as u16)
                                                        & 0x8000)
                                                        != 0;
                                                let shift_down = ((GetAsyncKeyState(
                                                    VK_SHIFT.0 as i32,
                                                ) as u16)
                                                    & 0x8000)
                                                    != 0
                                                    || ((GetKeyState(VK_SHIFT.0 as i32) as u16)
                                                        & 0x8000)
                                                        != 0;
                                                let alt_down = status.IsMenuKeyDown.as_bool()
                                                    || ((GetAsyncKeyState(VK_MENU.0 as i32) as u16)
                                                        & 0x8000)
                                                        != 0
                                                    || ((GetKeyState(VK_MENU.0 as i32) as u16)
                                                        & 0x8000)
                                                        != 0;
                                                (ctrl_down, shift_down, alt_down)
                                            };
                                            if let Some(shortcut) =
                                                map_win32_accelerator(vk, ctrl, shift, alt)
                                            {
                                                unsafe {
                                                    let _ = args.SetHandled(true);
                                                }
                                                evs_key.push(WebViewEvent::ShortcutPressed {
                                                    shortcut,
                                                });
                                            }
                                        }
                                    }
                                }
                                Ok(())
                            },
                        ));
                        let mut tok = EventRegistrationToken::default();
                        unsafe {
                            let _ = controller.add_AcceleratorKeyPressed(&key_h, &mut tok);
                        }
                    }

                    // Sync HTML5 video / element fullscreen (e.g. YouTube player fullscreen button)
                    {
                        let evs_fs = events.clone();
                        let fs_h = ContainsFullScreenElementChangedEventHandler::create(Box::new(
                            move |sender, _| {
                                if let Some(wv) = sender {
                                    let mut is_fs = BOOL::from(false);
                                    unsafe {
                                        let _ = wv.ContainsFullScreenElement(&mut is_fs);
                                    }
                                    evs_fs.push(WebViewEvent::FullScreenChanged {
                                        is_fullscreen: is_fs.as_bool(),
                                    });
                                }
                                Ok(())
                            },
                        ));
                        let mut tok = EventRegistrationToken::default();
                        unsafe {
                            let _ = core.add_ContainsFullScreenElementChanged(&fs_h, &mut tok);
                        }
                    }

                    if let Some(tab) = tabs.borrow_mut().iter_mut().find(|t| t.id == tab_id) {
                        tab.controller = Some(controller);
                        tab.webview = Some(core.clone());
                    }

                    if !initial_url.trim().is_empty() {
                        let url_h = HSTRING::from(initial_url.as_str());
                        unsafe {
                            let _ = core.Navigate(&url_h);
                        }
                    }
                }
                (Err(e), _) => {
                    if is_recoverable_state_error(e.code()) && attempt < 10 {
                        envs_err.borrow_mut().remove(&env_key_err);
                        events_err.push(WebViewEvent::RetryInitTab {
                            tab_id: tab_id_err,
                            privacy: privacy_err,
                            initial_url: url_err,
                            zoom_factor,
                            next_attempt: attempt + 1,
                        });
                    } else {
                        let msg = format!("CreateCoreWebView2Controller failed: {e:?}");
                        CrashLogService::shared().record_crash(
                            "Browser.WebView2.Ctrl",
                            &msg,
                            Some("WebView2ControllerError"),
                            None,
                        );
                        events_err.push(WebViewEvent::InitFailed {
                            tab_id: tab_id_err,
                            reason: msg,
                        });
                    }
                }
                (Ok(()), None) => {
                    let msg = "CreateCoreWebView2Controller returned empty controller.".to_string();
                    CrashLogService::shared().record_crash(
                        "Browser.WebView2.Ctrl",
                        &msg,
                        Some("WebView2ControllerError"),
                        None,
                    );
                    events_err.push(WebViewEvent::InitFailed {
                        tab_id: tab_id_err,
                        reason: msg,
                    });
                }
            }
            Ok(())
        },
    ));

    unsafe {
        if let Err(e) = env.CreateCoreWebView2Controller(hwnd, &ctrl_handler) {
            if is_recoverable_state_error(e.code()) && attempt < 10 {
                envs_sync.borrow_mut().remove(&env_key_sync);
                events_sync.push(WebViewEvent::RetryInitTab {
                    tab_id: tab_id_sync,
                    privacy: privacy_sync,
                    initial_url: url_sync,
                    zoom_factor,
                    next_attempt: attempt + 1,
                });
            } else {
                let msg = format!("CreateCoreWebView2Controller call failed: {e}");
                CrashLogService::shared().record_crash(
                    "Browser.WebView2.Ctrl",
                    &msg,
                    Some("WebView2ControllerError"),
                    None,
                );
                events_sync.push(WebViewEvent::InitFailed {
                    tab_id: tab_id_sync,
                    reason: msg,
                });
            }
        }
    }
}

fn install_cosmetic_script_for_tab(
    core: &ICoreWebView2,
    cfg: &ShieldsConfig,
    script_slot: Rc<RefCell<Option<String>>>,
) {
    if let Some(old_id) = script_slot.borrow_mut().take() {
        let h_old = HSTRING::from(old_id.as_str());
        unsafe {
            let _ = core.RemoveScriptToExecuteOnDocumentCreated(&h_old);
        }
    }
    if let Some(js) = build_shields_cosmetic_script(cfg) {
        let h_js = HSTRING::from(js.as_str());
        let slot_cb = script_slot.clone();
        let cb = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(
            move |res, id| {
                if res.is_ok() && !id.is_empty() {
                    *slot_cb.borrow_mut() = Some(id);
                }
                Ok(())
            },
        ));
        unsafe {
            let _ = core.AddScriptToExecuteOnDocumentCreated(&h_js, &cb);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn hook_webview_events(
    env: &ICoreWebView2Environment,
    core: &ICoreWebView2,
    tab_id: &str,
    privacy: &BrowserLaunchPrivacyConfig,
    events: EventBus,
    downloads: Arc<Mutex<Vec<DownloadItem>>>,
    safe_maps_url: Arc<Mutex<String>>,
    shields_config: Arc<Mutex<ShieldsConfig>>,
    pending_perm: Rc<RefCell<Option<PendingPermission>>>,
) {
    let mut token = EventRegistrationToken::default();

    // WebResourceRequested: Brave-style Shields network-level ad & tracker blocking
    {
        let filter_h = HSTRING::from("*");
        unsafe {
            let _ = core.AddWebResourceRequestedFilter(&filter_h, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
        }
        let tid = tab_id.to_string();
        let evs = events.clone();
        let shields = shields_config.clone();
        let env_res = env.clone();
        let core_res = core.clone();
        let reason_h = HSTRING::from("Blocked by StreamDock Shields");
        let hdrs_h = HSTRING::from("Content-Type: text/plain\r\n");
        let h = WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let Ok(req) = (unsafe { args.Request() }) else {
                    return Ok(());
                };
                let mut uri_ptr = windows::core::PWSTR::null();
                if unsafe { req.Uri(&mut uri_ptr) }.is_err() {
                    return Ok(());
                }
                let req_uri = take_pwstr(uri_ptr);

                let mut ctx_enum = COREWEBVIEW2_WEB_RESOURCE_CONTEXT(0);
                unsafe {
                    let _ = args.ResourceContext(&mut ctx_enum);
                }
                let is_main_doc = ctx_enum == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT;

                let mut src_ptr = windows::core::PWSTR::null();
                let page_uri = if unsafe { core_res.Source(&mut src_ptr) }.is_ok() {
                    take_pwstr(src_ptr)
                } else {
                    String::new()
                };

                let blocked_host = shields
                    .lock()
                    .ok()
                    .and_then(|cfg| should_block_request(&cfg, &req_uri, &page_uri, is_main_doc));

                if let Some(host) = blocked_host {
                    if let Ok(resp) = unsafe {
                        env_res.CreateWebResourceResponse(
                            None::<&IStream>,
                            403,
                            &reason_h,
                            &hdrs_h,
                        )
                    } {
                        unsafe {
                            let _ = args.SetResponse(&resp);
                        }
                    }
                    evs.push(WebViewEvent::AdBlocked {
                        tab_id: tid.clone(),
                        host,
                    });
                }
            }
            Ok(())
        }));
        unsafe {
            let _ = core.add_WebResourceRequested(&h, &mut token);
        }
    }

    // NavigationStarting: rewrite external schemes, strip tracking params & protect map URLs in Streamer Mode
    {
        let tid = tab_id.to_string();
        let evs = events.clone();
        let streamer = privacy.streamer_mode;
        let safe_url_slot = safe_maps_url.clone();
        let shields = shields_config.clone();
        let h = NavigationStartingEventHandler::create(Box::new(move |sender, args| {
            let mut nav_id = 0u64;
            if let Some(args) = args {
                unsafe {
                    let _ = args.NavigationId(&mut nav_id);
                }
                let mut uri_ptr = windows::core::PWSTR::null();
                if unsafe { args.Uri(&mut uri_ptr) }.is_ok() {
                    let uri = take_pwstr(uri_ptr);
                    if let Ok(parsed) = url::Url::parse(&uri) {
                        let scheme = parsed.scheme();
                        if scheme != "http"
                            && scheme != "https"
                            && scheme != "about"
                            && scheme != "blob"
                            && scheme != "data"
                            && scheme != "chrome-extension"
                            && scheme != "extension"
                        {
                            unsafe {
                                let _ = args.SetCancel(true);
                            }
                            open_in_default_browser(&uri);
                            return Ok(());
                        }
                    }
                    if streamer {
                        let target_safe = safe_url_slot
                            .lock()
                            .map(|g| g.clone())
                            .unwrap_or_else(|_| DEFAULT_SAFE_MAPS_URL.to_string());
                        if let Some(safe_redirect) = rewrite_maps_safe_url(&uri, &target_safe) {
                            unsafe {
                                let _ = args.SetCancel(true);
                            }
                            if let Some(wv) = sender {
                                let h_url = HSTRING::from(safe_redirect.as_str());
                                unsafe {
                                    let _ = wv.Navigate(&h_url);
                                }
                            }
                            return Ok(());
                        }
                    }
                    // Brave-style tracking query parameter stripping (utm_*, fbclid, gclid, etc.)
                    let clean_redirect = shields.lock().ok().and_then(|cfg| {
                        if cfg.is_active()
                            && cfg.strip_tracking_params
                            && !cfg.is_host_allowlisted(&uri)
                        {
                            strip_tracking_query_params(&uri)
                        } else {
                            None
                        }
                    });
                    if let Some(cleaned) = clean_redirect {
                        unsafe {
                            let _ = args.SetCancel(true);
                        }
                        if let Some(wv) = sender {
                            let h_url = HSTRING::from(cleaned.as_str());
                            unsafe {
                                let _ = wv.Navigate(&h_url);
                            }
                        }
                        return Ok(());
                    }
                }
            }
            evs.push(WebViewEvent::NavigationStarting {
                tab_id: tid.clone(),
                nav_id,
            });
            Ok(())
        }));
        unsafe {
            let _ = core.add_NavigationStarting(&h, &mut token);
        }
    }

    // SourceChanged
    {
        let tid = tab_id.to_string();
        let evs = events.clone();
        let h = SourceChangedEventHandler::create(Box::new(move |sender, _| {
            if let Some(wv) = sender {
                let mut ptr = windows::core::PWSTR::null();
                if unsafe { wv.Source(&mut ptr) }.is_ok() {
                    let url = take_pwstr(ptr);
                    evs.push(WebViewEvent::SourceChanged {
                        tab_id: tid.clone(),
                        url,
                    });
                }
            }
            Ok(())
        }));
        unsafe {
            let _ = core.add_SourceChanged(&h, &mut token);
        }
    }

    // DocumentTitleChanged
    {
        let tid = tab_id.to_string();
        let evs = events.clone();
        let h = DocumentTitleChangedEventHandler::create(Box::new(move |sender, _| {
            if let Some(wv) = sender {
                let mut ptr = windows::core::PWSTR::null();
                if unsafe { wv.DocumentTitle(&mut ptr) }.is_ok() {
                    let title = take_pwstr(ptr);
                    evs.push(WebViewEvent::TitleChanged {
                        tab_id: tid.clone(),
                        title,
                    });
                }
            }
            Ok(())
        }));
        unsafe {
            let _ = core.add_DocumentTitleChanged(&h, &mut token);
        }
    }

    // HistoryChanged
    {
        let tid = tab_id.to_string();
        let evs = events.clone();
        let h = HistoryChangedEventHandler::create(Box::new(move |sender, _| {
            if let Some(wv) = sender {
                let mut back = BOOL::from(false);
                let mut fwd = BOOL::from(false);
                unsafe {
                    let _ = wv.CanGoBack(&mut back);
                    let _ = wv.CanGoForward(&mut fwd);
                }
                evs.push(WebViewEvent::HistoryChanged {
                    tab_id: tid.clone(),
                    can_back: back.as_bool(),
                    can_forward: fwd.as_bool(),
                });
            }
            Ok(())
        }));
        unsafe {
            let _ = core.add_HistoryChanged(&h, &mut token);
        }
    }

    // NavigationCompleted
    {
        let tid = tab_id.to_string();
        let evs = events.clone();
        let h = NavigationCompletedEventHandler::create(Box::new(move |_, args| {
            let mut nav_id = 0u64;
            let mut err_state = None;
            let mut details = None;
            let mut defer_transient = false;
            if let Some(args) = args {
                let mut ok = BOOL::from(true);
                unsafe {
                    let _ = args.NavigationId(&mut nav_id);
                    let _ = args.IsSuccess(&mut ok);
                }
                if !ok.as_bool() {
                    let mut status = COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN;
                    unsafe {
                        let _ = args.WebErrorStatus(&mut status);
                    }
                    // WebErrorStatus 0 (UNKNOWN / ERR_ABORTED on redirects/204s) and 14 (OPERATION_CANCELED)
                    // are non-fatal navigation aborts in WebView2; don't hide the live webview for them.
                    if status != COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED
                        && status != COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN
                    {
                        let mapped = match status {
                            COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT => BrowserErrorState::Timeout,
                            COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT
                            | COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED
                            | COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED => BrowserErrorState::Offline,
                            COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT
                            | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED
                            | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID
                            | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED => {
                                BrowserErrorState::CertificateError
                            }
                            _ => BrowserErrorState::NavigationFailed,
                        };
                        defer_transient = mapped == BrowserErrorState::NavigationFailed
                            || status.0 == 9
                            || status.0 == 10;
                        err_state = Some(mapped);
                        details = Some(format!("WebErrorStatus={}", status.0));
                    } else if status == COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN {
                        CrashLogService::shared().log_info(
                            "Browser.Navigation",
                            "Superseded/aborted navigation completed with WebErrorStatus=0 (ignored).",
                        );
                    }
                }
            }
            evs.push(WebViewEvent::NavigationCompleted {
                tab_id: tid.clone(),
                nav_id,
                error: err_state,
                details,
                defer_transient,
            });
            Ok(())
        }));
        unsafe {
            let _ = core.add_NavigationCompleted(&h, &mut token);
        }
    }

    // ProcessFailed
    {
        let tid = tab_id.to_string();
        let evs = events.clone();
        let h = ProcessFailedEventHandler::create(Box::new(move |_, args| {
            let details = if let Some(args) = args {
                let mut kind = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PROCESS_FAILED_KIND(0);
                unsafe {
                    let _ = args.ProcessFailedKind(&mut kind);
                }
                format!("ProcessFailedKind={}", kind.0)
            } else {
                "ProcessFailed".to_string()
            };
            CrashLogService::shared().record_crash(
                "Browser.RenderProcess",
                &format!("WebView2 process crashed: {details}"),
                Some("CoreWebView2ProcessFailed"),
                Some(format!("TabId={tid}")),
            );
            evs.push(WebViewEvent::ProcessFailed {
                tab_id: tid.clone(),
                details,
            });
            Ok(())
        }));
        unsafe {
            let _ = core.add_ProcessFailed(&h, &mut token);
        }
    }

    // NewWindowRequested
    {
        let tid_nw = tab_id.to_string();
        let evs = events.clone();
        let streamer = privacy.streamer_mode;
        let safe_url_slot = safe_maps_url.clone();
        let shields = shields_config.clone();
        let h = NewWindowRequestedEventHandler::create(Box::new(move |sender, args| {
            if let Some(args) = args {
                let mut uri_ptr = windows::core::PWSTR::null();
                if unsafe { args.Uri(&mut uri_ptr) }.is_ok() {
                    let mut target_uri = take_pwstr(uri_ptr);
                    unsafe {
                        let _ = args.SetHandled(true);
                    }
                    let cur_page_uri = sender
                        .as_ref()
                        .and_then(|wv| {
                            let mut cur_ptr = windows::core::PWSTR::null();
                            if unsafe { wv.Source(&mut cur_ptr) }.is_ok() {
                                Some(take_pwstr(cur_ptr))
                            } else {
                                None
                            }
                        })
                        .unwrap_or_default();

                    if let Ok(cfg) = shields.lock() {
                        if let Some(blocked_host) =
                            should_block_request(&cfg, &target_uri, &cur_page_uri, false)
                        {
                            evs.push(WebViewEvent::AdBlocked {
                                tab_id: tid_nw.clone(),
                                host: blocked_host,
                            });
                            return Ok(());
                        }
                    }
                    if streamer {
                        let target_safe = safe_url_slot
                            .lock()
                            .map(|g| g.clone())
                            .unwrap_or_else(|_| DEFAULT_SAFE_MAPS_URL.to_string());
                        if let Some(safe_redirect) =
                            rewrite_maps_safe_url(&target_uri, &target_safe)
                        {
                            target_uri = safe_redirect;
                        }
                    }
                    if let Ok(target_parsed) = url::Url::parse(&target_uri) {
                        let scheme = target_parsed.scheme();
                        if scheme == "chrome-extension" || scheme == "extension" {
                            evs.push(WebViewEvent::NewTabRequested { url: target_uri });
                            return Ok(());
                        }
                        if scheme != "http" && scheme != "https" {
                            open_in_default_browser(&target_uri);
                            return Ok(());
                        }
                        let mut same_host = false;
                        if let Some(wv) = sender {
                            let mut cur_ptr = windows::core::PWSTR::null();
                            if unsafe { wv.Source(&mut cur_ptr) }.is_ok() {
                                let cur = take_pwstr(cur_ptr);
                                if let Ok(cur_parsed) = url::Url::parse(&cur) {
                                    if let (Some(ch), Some(th)) = (cur_parsed.host_str(), target_parsed.host_str()) {
                                        same_host = th.ends_with(ch) || ch.ends_with(th);
                                    }
                                }
                            }
                        }
                        if same_host {
                            evs.push(WebViewEvent::NewTabRequested { url: target_uri });
                        } else {
                            open_in_default_browser(&target_uri);
                        }
                    }
                }
            }
            Ok(())
        }));
        unsafe {
            let _ = core.add_NewWindowRequested(&h, &mut token);
        }
    }

    // PermissionRequested: enforce Streamer Mode automatic silent denials (Geolocation, Notifications, Clipboard, Sensors, Local Fonts)
    {
        let perm_slot = pending_perm.clone();
        let streamer_mode = privacy.streamer_mode;
        let h = PermissionRequestedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut kind_enum = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PERMISSION_KIND(0);
                unsafe {
                    let _ = args.PermissionKind(&mut kind_enum);
                }
                if should_auto_deny_permission(kind_enum.0, streamer_mode) {
                    unsafe {
                        let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                    }
                    return Ok(());
                }

                if let Ok(deferral) = unsafe { args.GetDeferral() } {
                    let mut uri_ptr = windows::core::PWSTR::null();
                    let uri = if unsafe { args.Uri(&mut uri_ptr) }.is_ok() {
                        take_pwstr(uri_ptr)
                    } else {
                        String::new()
                    };
                    let kind = match kind_enum.0 {
                        1 => "Microphone",
                        2 => "Camera",
                        3 => "Geolocation",
                        4 => "Notifications",
                        5 => "Other Sensors",
                        6 => "Clipboard Read",
                        _ => "Site Permission",
                    }
                    .to_string();

                    *perm_slot.borrow_mut() = Some(PendingPermission {
                        kind,
                        uri,
                        args,
                        deferral,
                    });
                }
            }
            Ok(())
        }));
        unsafe {
            let _ = core.add_PermissionRequested(&h, &mut token);
        }
    }

    // BasicAuthenticationRequested: supply optional profile proxy credentials cleanly
    if !privacy.proxy_username.is_empty() || !privacy.proxy_password.is_empty() {
        let user_val = privacy.proxy_username.clone();
        let pass_val = privacy.proxy_password.clone();
        let auth_h = BasicAuthenticationRequestedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                if let Ok(resp) = unsafe { args.Response() } {
                    let uh = HSTRING::from(user_val.as_str());
                    let ph = HSTRING::from(pass_val.as_str());
                    unsafe {
                        let _ = resp.SetUserName(&uh);
                        let _ = resp.SetPassword(&ph);
                    }
                }
            }
            Ok(())
        }));
        unsafe {
            if let Ok(wv10) = core.cast::<ICoreWebView2_10>() {
                let _ = wv10.add_BasicAuthenticationRequested(&auth_h, &mut token);
            }
        }
    }

    // WebMessageReceived: handle Chrome Web Store / Edge Add-ons "Add to Chrome" / "Get" clicks
    {
        let evs = events.clone();
        let h = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut msg_ptr = windows::core::PWSTR::null();
                if unsafe { args.TryGetWebMessageAsString(&mut msg_ptr) }.is_ok() {
                    let msg = take_pwstr(msg_ptr);
                    if let Some(store_url) = msg.strip_prefix("sd_store_install:") {
                        evs.push(WebViewEvent::StoreExtensionInstallRequested {
                            url: store_url.to_string(),
                        });
                    }
                }
            }
            Ok(())
        }));
        unsafe {
            let _ = core.add_WebMessageReceived(&h, &mut token);
        }
    }

    // DownloadStarting
    {
        let dl_list = downloads.clone();
        let downloads_evs = events.clone();
        let h = DownloadStartingEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut res_ptr = windows::core::PWSTR::null();
                let original_name = if unsafe { args.ResultFilePath(&mut res_ptr) }.is_ok() {
                    let p = take_pwstr(res_ptr);
                    Path::new(&p)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("download")
                        .to_string()
                } else {
                    "download".to_string()
                };

                let dest_path = unique_download_path(&original_name);
                let dest_str = dest_path.to_string_lossy().to_string();
                let dest_h = HSTRING::from(dest_str.as_str());
                unsafe {
                    let _ = args.SetResultFilePath(&dest_h);
                    let _ = args.SetHandled(true);
                }

                if let Ok(op) = unsafe { args.DownloadOperation() } {
                    attach_download_op(op, dest_str, original_name, dl_list.clone(), downloads_evs.clone());
                }
            }
            Ok(())
        }));
        unsafe {
            if let Ok(wv4) = core.cast::<ICoreWebView2_4>() {
                let _ = wv4.add_DownloadStarting(&h, &mut token);
            }
        }
    }

    // ContextMenuRequested: strip browser clutter
    {
        let h = ContextMenuRequestedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                if let Ok(items) = unsafe { args.MenuItems() } {
                    let mut count = 0u32;
                    unsafe {
                        let _ = items.Count(&mut count);
                    }
                    for i in (0..count).rev() {
                        if let Ok(item) = unsafe { items.GetValueAtIndex(i) } {
                            let mut name_ptr = windows::core::PWSTR::null();
                            if unsafe { item.Name(&mut name_ptr) }.is_ok() {
                                let name = take_pwstr(name_ptr).to_lowercase();
                                if matches!(
                                    name.as_str(),
                                    "saveas" | "print" | "createqrcode" | "cast" | "webselect" | "webcapture" | "share"
                                ) {
                                    unsafe {
                                        let _ = items.RemoveValueAtIndex(i);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Ok(())
        }));
        unsafe {
            if let Ok(wv11) = core.cast::<ICoreWebView2_11>() {
                let _ = wv11.add_ContextMenuRequested(&h, &mut token);
            }
        }
    }
}

fn attach_download_op(
    op: ICoreWebView2DownloadOperation,
    file_path: String,
    file_name: String,
    downloads: Arc<Mutex<Vec<DownloadItem>>>,
    events: EventBus,
) {
    let dl_id = Uuid::new_v4().to_string();
    let file_path_done = file_path.clone();
    let mut total = 0i64;
    let mut received = 0i64;
    unsafe {
        let _ = op.TotalBytesToReceive(&mut total);
        let _ = op.BytesReceived(&mut received);
    }

    if let Ok(mut g) = downloads.lock() {
        g.insert(
            0,
            DownloadItem {
                id: dl_id.clone(),
                file_name,
                file_path,
                bytes_received: received,
                total_bytes: total,
                state: DownloadState::InProgress,
                interrupt_reason: None,
            },
        );
    }

    let mut token = EventRegistrationToken::default();
    {
        let id = dl_id.clone();
        let dls = downloads.clone();
        let h = BytesReceivedChangedEventHandler::create(Box::new(move |sender, _| {
            if let Some(op) = sender {
                let mut rec = 0i64;
                let mut tot = 0i64;
                unsafe {
                    let _ = op.BytesReceived(&mut rec);
                    let _ = op.TotalBytesToReceive(&mut tot);
                }
                if let Ok(mut g) = dls.lock() {
                    if let Some(item) = g.iter_mut().find(|d| d.id == id) {
                        item.bytes_received = rec;
                        item.total_bytes = tot;
                    }
                }
            }
            Ok(())
        }));
        unsafe {
            let _ = op.add_BytesReceivedChanged(&h, &mut token);
        }
    }

    {
        let id = dl_id;
        let dls = downloads;
        let evs = events;
        let h = StateChangedEventHandler::create(Box::new(move |sender, _| {
            if let Some(op) = sender {
                let mut st = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_DOWNLOAD_STATE(0);
                let mut rec = 0i64;
                let mut tot = 0i64;
                unsafe {
                    let _ = op.State(&mut st);
                    let _ = op.BytesReceived(&mut rec);
                    let _ = op.TotalBytesToReceive(&mut tot);
                }
                if let Ok(mut g) = dls.lock() {
                    if let Some(item) = g.iter_mut().find(|d| d.id == id) {
                        item.bytes_received = rec;
                        item.total_bytes = tot;
                        if st == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                            item.state = DownloadState::Completed;
                            let lower = file_path_done.to_ascii_lowercase();
                            if lower.ends_with(".crx") {
                                evs.push(WebViewEvent::CrxDownloaded {
                                    file_path: file_path_done.clone(),
                                });
                            }
                        } else if st == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED {
                            item.state = DownloadState::Interrupted;
                        }
                    }
                }
            }
            Ok(())
        }));
        unsafe {
            let _ = op.add_StateChanged(&h, &mut token);
        }
    }
}

unsafe extern "system" fn ext_popup_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CLOSE {
        // Hide rather than destroy so reopening an extension starts right where the user left off
        let _ = ShowWindow(hwnd, SW_HIDE);
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn ensure_ext_popup_class() -> Result<(), String> {
    static CLASS_INIT: OnceLock<Result<(), String>> = OnceLock::new();
    CLASS_INIT
        .get_or_init(|| {
            let class_name = HSTRING::from("StreamDockExtensionPopupClass");
            unsafe {
                let hinst = GetModuleHandleW(None)
                    .map_err(|e| format!("GetModuleHandleW failed: {e}"))?;
                let black = GetStockObject(BLACK_BRUSH);
                let wc = WNDCLASSEXW {
                    cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(ext_popup_wnd_proc),
                    hInstance: hinst.into(),
                    hbrBackground: HBRUSH(black.0),
                    lpszClassName: PCWSTR(class_name.as_ptr()),
                    ..Default::default()
                };
                let atom = RegisterClassExW(&wc);
                if atom == 0 {
                    return Err("RegisterClassExW failed for extension popup".to_string());
                }
            }
            Ok(())
        })
        .clone()
}

fn compute_extension_popup_pos(anchor_x: i32, anchor_y: i32, width: i32, height: i32) -> (i32, i32) {
    let mut x = anchor_x - width + 24;
    let mut y = anchor_y + 6;
    unsafe {
        let mon = MonitorFromPoint(POINT { x: anchor_x, y: anchor_y }, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(mon, &mut mi).as_bool() {
            let wa = mi.rcWork;
            x = x.clamp(wa.left + 8, (wa.right - width - 8).max(wa.left + 8));
            y = y.clamp(wa.top + 8, (wa.bottom - height - 8).max(wa.top + 8));
        }
    }
    (x, y)
}

fn create_extension_popup_hwnd(
    title: &str,
    x: i32,
    y: i32,
    is_dark: bool,
) -> Result<HWND, String> {
    ensure_ext_popup_class()?;

    let width = 420i32;
    let height = 540i32;

    unsafe {
        let class_h = HSTRING::from("StreamDockExtensionPopupClass");
        let title_h = HSTRING::from(title);
        let hinst = GetModuleHandleW(None)
            .map_err(|e| format!("GetModuleHandleW failed: {e}"))?;
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            &class_h,
            &title_h,
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_CLIPCHILDREN,
            x,
            y,
            width,
            height,
            None,
            None,
            hinst,
            None,
        )
        .map_err(|e| format!("CreateWindowExW failed: {e}"))?;

        let dark_val: BOOL = BOOL::from(is_dark);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            std::ptr::addr_of!(dark_val) as *const _,
            std::mem::size_of::<BOOL>() as u32,
        );
        let _ = ShowWindow(hwnd, SW_SHOW);
        Ok(hwnd)
    }
}

fn sync_profile_extensions(
    p7: &ICoreWebView2Profile7,
    desired: &[(String, String, bool, String)],
    events: EventBus,
) {
    let desired_owned = desired.to_vec();
    let p7_clone = p7.clone();
    let list_handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(
        move |res, list_opt| {
            if res.is_err() {
                return Ok(());
            }
            struct LoadedExt {
                id: String,
                name: String,
                ext: webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2BrowserExtension,
            }
            let mut loaded_list: Vec<LoadedExt> = Vec::new();
            let mut runtime_items: Vec<(String, String, bool)> = Vec::new();
            if let Some(list) = list_opt {
                let mut count = 0u32;
                unsafe {
                    let _ = list.Count(&mut count);
                }
                for idx in 0..count {
                    if let Ok(ext) = unsafe { list.GetValueAtIndex(idx) } {
                        let mut name_ptr = windows::core::PWSTR::null();
                        let mut id_ptr = windows::core::PWSTR::null();
                        let mut cur_en = BOOL::from(false);
                        let raw_name = if unsafe { ext.Name(&mut name_ptr) }.is_ok() {
                            take_pwstr(name_ptr)
                        } else {
                            String::new()
                        };
                        let raw_id = if unsafe { ext.Id(&mut id_ptr) }.is_ok() {
                            take_pwstr(id_ptr)
                        } else {
                            String::new()
                        };
                        unsafe {
                            let _ = ext.IsEnabled(&mut cur_en);
                        }
                        if !raw_id.is_empty() || !raw_name.is_empty() {
                            runtime_items.push((raw_name.clone(), raw_id.clone(), cur_en.as_bool()));
                            loaded_list.push(LoadedExt {
                                id: raw_id,
                                name: raw_name,
                                ext,
                            });
                        }
                    }
                }
            }

            if !runtime_items.is_empty() {
                events.push(WebViewEvent::LoadedExtensionsUpdated {
                    items: runtime_items,
                });
            }

            for (name, folder_path, enabled, known_id) in &desired_owned {
                let matched_idx = loaded_list.iter().position(|item| {
                    (!known_id.is_empty() && item.id.eq_ignore_ascii_case(known_id))
                        || item.name.eq_ignore_ascii_case(name)
                });
                if let Some(idx) = matched_idx {
                    let matched = loaded_list.swap_remove(idx);
                    if known_id.is_empty() && !matched.id.is_empty() {
                        events.push(WebViewEvent::ExtensionRegistered {
                            folder_path: folder_path.clone(),
                            runtime_id: matched.id.clone(),
                        });
                    }
                    let mut cur = BOOL::from(false);
                    unsafe {
                        let _ = matched.ext.IsEnabled(&mut cur);
                    }
                    if cur.as_bool() != *enabled {
                        let cb = BrowserExtensionEnableCompletedHandler::create(Box::new(|_| Ok(())));
                        unsafe {
                            let _ = matched.ext.Enable(BOOL::from(*enabled), &cb);
                        }
                    }
                } else if *enabled && std::path::Path::new(folder_path).is_dir() {
                    let meta_dir = Path::new(folder_path).join("_metadata");
                    if meta_dir.exists() {
                        let _ = std::fs::remove_dir_all(&meta_dir);
                    }
                    let path_h = HSTRING::from(folder_path.as_str());
                    let ext_name_log = name.clone();
                    let folder_owned = folder_path.clone();
                    let evs_add = events.clone();
                    let cb = ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |err, ext_opt| {
                        match (err, ext_opt) {
                            (Ok(()), Some(added_ext)) => {
                                let mut name_ptr = windows::core::PWSTR::null();
                                let mut id_ptr = windows::core::PWSTR::null();
                                let mut en = BOOL::from(true);
                                let n = if unsafe { added_ext.Name(&mut name_ptr) }.is_ok() {
                                    take_pwstr(name_ptr)
                                } else {
                                    ext_name_log.clone()
                                };
                                let rid = if unsafe { added_ext.Id(&mut id_ptr) }.is_ok() {
                                    take_pwstr(id_ptr)
                                } else {
                                    String::new()
                                };
                                unsafe {
                                    let _ = added_ext.IsEnabled(&mut en);
                                }
                                evs_add.push(WebViewEvent::LoadedExtensionsUpdated {
                                    items: vec![
                                        (n, rid.clone(), en.as_bool()),
                                        (ext_name_log.clone(), rid.clone(), en.as_bool()),
                                    ],
                                });
                                if !rid.is_empty() {
                                    evs_add.push(WebViewEvent::ExtensionRegistered {
                                        folder_path: folder_owned.clone(),
                                        runtime_id: rid,
                                    });
                                }
                            }
                            (Err(e), _) => {
                                let msg = format!("Failed loading '{ext_name_log}': {e:?}");
                                CrashLogService::shared().record_warning(
                                    "Browser.Extensions",
                                    &msg,
                                    None,
                                );
                                evs_add.push(WebViewEvent::ExtensionLoadError { error: msg });
                            }
                            _ => {}
                        }
                        Ok(())
                    }));
                    unsafe {
                        let _ = p7_clone.AddBrowserExtension(&path_h, &cb);
                    }
                }
            }

            // Remove any previously loaded extensions that were uninstalled from StreamDock
            for leftover in loaded_list {
                let cb = BrowserExtensionRemoveCompletedHandler::create(Box::new(|_| Ok(())));
                unsafe {
                    let _ = leftover.ext.Remove(&cb);
                }
            }
            Ok(())
        },
    ));
    unsafe {
        let _ = p7.GetBrowserExtensions(&list_handler);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anti_doxing_launch_args_and_permission_rules_work() {
        let cfg = BrowserLaunchPrivacyConfig {
            profile_path: "prof-1".to_string(),
            streamer_mode: true,
            hardware_acceleration: true,
            disable_autofill_and_passwords: true,
            accept_language: "en-US".to_string(),
            timezone_override: "America/New_York".to_string(),
            proxy_server: Some("socks5://127.0.0.1:9050".to_string()),
            proxy_username: String::new(),
            proxy_password: String::new(),
            maps_safe_url: DEFAULT_SAFE_MAPS_URL.to_string(),
            extensions: Vec::new(),
        };

        let args = build_chromium_launch_args(&cfg);
        assert!(!args.contains("--disable-gpu"));
        assert!(args.contains("--force-webrtc-ip-handling-policy=disable_non_proxied_udp"));
        assert!(args.contains("--disable-save-password-bubble"));
        assert!(args.contains("--lang=en-US"));
        assert!(args.contains("--proxy-server=socks5://127.0.0.1:9050"));

        let mut sw_cfg = cfg.clone();
        sw_cfg.hardware_acceleration = false;
        let sw_args = build_chromium_launch_args(&sw_cfg);
        assert!(sw_args.contains("--disable-gpu"));
        assert!(sw_args.contains("--disable-gpu-compositing"));

        assert!(should_auto_deny_permission(COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION.0, true));
        assert!(should_auto_deny_permission(COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS.0, true));
        assert!(should_auto_deny_permission(COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ.0, true));
        assert!(!should_auto_deny_permission(COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION.0, false));

        let js = build_anti_dox_init_script(&cfg).expect("init script");
        assert!(js.contains("America/New_York"));
        assert!(js.contains("en-US"));

        assert_eq!(map_win32_accelerator(0x54, true, false, false), Some(BrowserShortcut::NewTab));
        assert_eq!(map_win32_accelerator(0x54, true, true, false), Some(BrowserShortcut::ReopenClosedTab));
        assert_eq!(map_win32_accelerator(0x57, true, false, false), Some(BrowserShortcut::CloseTab));
        assert_eq!(map_win32_accelerator(0x73, true, false, false), Some(BrowserShortcut::CloseTab));
        assert_eq!(map_win32_accelerator(0x09, true, false, false), Some(BrowserShortcut::NextTab));
        assert_eq!(map_win32_accelerator(0x09, true, true, false), Some(BrowserShortcut::PrevTab));
        assert_eq!(map_win32_accelerator(0x31, true, false, false), Some(BrowserShortcut::SelectTabIndex(0)));
        assert_eq!(map_win32_accelerator(0x39, true, false, false), Some(BrowserShortcut::SelectLastTab));
        assert_eq!(map_win32_accelerator(0x25, false, false, true), Some(BrowserShortcut::Back));
        assert_eq!(map_win32_accelerator(0x27, false, false, true), Some(BrowserShortcut::Forward));
        assert_eq!(map_win32_accelerator(0x46, true, false, false), Some(BrowserShortcut::Find));
        assert_eq!(map_win32_accelerator(0x72, false, true, false), Some(BrowserShortcut::FindPrev));
        assert_eq!(map_win32_accelerator(0x44, true, false, false), Some(BrowserShortcut::BookmarkPage));
        assert_eq!(map_win32_accelerator(0x4C, true, false, true), None); // AltGr guard

        assert!(is_recoverable_state_error(windows::core::HRESULT(0x8007139Fu32 as i32)));
        assert!(is_recoverable_state_error(windows::core::HRESULT(0x800700AAu32 as i32)));
        assert!(!is_recoverable_state_error(windows::core::HRESULT(0)));
    }
}
