use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, IsChild,
};

use crate::adblock::{
    dynamic_filter_rule_count, fetch_and_cache_filter_list, filter_list_needs_update,
    reload_dynamic_filters_from_disk,
};
use crate::crash_log::CrashLogService;
use crate::db::Database;
use crate::models::{
    format_bytes, resolve_safe_maps_url, rewrite_maps_safe_url, AppModel, AppSettings,
    BookmarkModel, BrowserErrorState, BrowserExtensionModel, BrowserProfileModel, CrashLogEntry,
    DiscoveredMetadata, ExtensionManifestUi, FilterListModel, FolderModel, MetadataCacheModel,
    StorageSizes,
};
use crate::services::{
    cache_local_image, clean_up_storage, clear_browser_cache, clear_cookies_and_site_data,
    create_application, delete_extension_files, discover_metadata, duplicate_application,
    export_app_package, export_workspace_backup, extension_abs_path, get_absolute_cache_path,
    import_app_package, import_workspace_backup, normalize_url, prepare_extension_from_archive,
    prepare_extension_from_folder, prepare_extension_from_store_input, read_extension_manifest_ui,
    refresh_app_metadata, reset_browser_profiles, resolve_navigation_target,
};
use crate::theme::{
    apply_dwm_dark_mode, apply_fluent_theme, install_windows_fonts, resolve_is_dark,
};
use crate::ui_browser::render_browser;
use crate::ui_home::render_home;
use crate::ui_settings::{render_modals, render_settings, render_toast_notifications};
use crate::updater::{
    check_for_update_with_channel, download_and_verify_update, launch_silent_update_and_relaunch,
    AvailableUpdate,
};
use crate::webview::{BrowserLaunchPrivacyConfig, BrowserShortcut, WebViewEvent, WebViewManager};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivePage {
    Home,
    Browser,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Browser,
    Privacy,
    Shields,
    Bookmarks,
    Diagnostics,
    About,
}

#[derive(Debug, Clone)]
pub enum FilterUpdateEvent {
    ListDone {
        id: String,
        result: Result<(usize, String), String>,
    },
    Finished {
        updated: usize,
        failed: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserToolbarPopup {
    Apps,
    ObsHelp,
    Bookmark,
    Shields,
    Extensions,
    Downloads,
    More,
}

#[derive(Debug, Clone)]
pub enum HomeAction {
    LaunchApp(AppModel),
    CopyUrl(AppModel),
    RefreshMetadata(AppModel),
    PinToggle(AppModel),
    OpenMoveToFolder(AppModel),
    DuplicateApp(AppModel),
    OpenEditApp(AppModel),
    ExportApp(AppModel),
    OpenAppDataFolder(AppModel),
    PromptDeleteApp(AppModel),
    OpenFolder(FolderModel),
    OpenRenameFolder(FolderModel),
    PromptDeleteFolder(FolderModel),
    AddApp { initial_url: Option<String>, folder_id: Option<String> },
    ImportApp,
    OpenCreateFolder,
    SetSortMode(String),
    ReorderApp { dragged_id: String, target_id: String, insert_after: bool },
    ResetHomeLayout,
    OpenCrashLogs,
    OpenSettings,
    OpenExtensions,
    ToggleStreamerMode,
    OpenObsHelp,
    GoBackFromFolder,
}

pub struct AppDialogState {
    pub is_open: bool,
    pub is_edit_mode: bool,
    pub editing_app: Option<AppModel>,
    pub target_folder_id: Option<String>,
    pub website_url: String,
    pub display_name: String,
    pub description: String,
    pub icon_url: String,
    pub cover_image_url: String,
    pub accent_color_hex: String,
    pub selected_profile_id: String,
    pub is_loading: bool,
    pub progress_text: String,
    pub error_message: String,
    pub metadata_cache: Option<MetadataCacheModel>,
    pub pending_debounce_url: Option<(String, Instant)>,
    pub discovery_rx: Option<Receiver<Result<DiscoveredMetadata, String>>>,
}

impl Default for AppDialogState {
    fn default() -> Self {
        Self {
            is_open: false,
            is_edit_mode: false,
            editing_app: None,
            target_folder_id: None,
            website_url: String::new(),
            display_name: String::new(),
            description: String::new(),
            icon_url: String::new(),
            cover_image_url: String::new(),
            accent_color_hex: String::new(),
            selected_profile_id: String::new(),
            is_loading: false,
            progress_text: String::new(),
            error_message: String::new(),
            metadata_cache: None,
            pending_debounce_url: None,
            discovery_rx: None,
        }
    }
}

pub struct ProfileDialogState {
    pub is_open: bool,
    pub selected_profile_id: Option<String>,
    pub new_name: String,
    pub linked_count: i64,
    pub error_message: String,
    pub status_message: String,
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

impl Default for ProfileDialogState {
    fn default() -> Self {
        Self {
            is_open: false,
            selected_profile_id: None,
            new_name: String::new(),
            linked_count: 0,
            error_message: String::new(),
            status_message: String::new(),
            streamer_mode: true,
            disable_autofill_and_passwords: true,
            accept_language: "en-US".to_string(),
            timezone_override: String::new(),
            proxy_type: "None".to_string(),
            proxy_host: String::new(),
            proxy_port: String::new(),
            proxy_username: String::new(),
            proxy_password: String::new(),
        }
    }
}

pub struct StreamDockApp {
    pub db: Database,
    pub webview: WebViewManager,
    pub parent_hwnd: Option<HWND>,
    pub is_dark: bool,
    pub applied_theme: String,

    pub active_page: ActivePage,
    pub settings: AppSettings,
    pub startup_hardware_acceleration: bool,
    pub apps: Vec<AppModel>,
    pub folders: Vec<FolderModel>,
    pub profiles: Vec<BrowserProfileModel>,
    pub extensions: Vec<BrowserExtensionModel>,
    pub bookmarks: Vec<BookmarkModel>,
    pub bookmark_folders: Vec<String>,
    pub bookmark_folder_filter: Option<String>,
    pub bookmark_sort_mode: String,
    pub bookmark_search_query: String,
    pub bookmark_new_title: String,
    pub bookmark_new_url: String,
    pub bookmark_new_folder_target: String,
    pub bookmark_new_folder: String,
    pub bookmark_popup_id: String,
    pub bookmark_popup_title: String,
    pub bookmark_popup_url: String,
    pub bookmark_popup_folder: String,
    pub bookmark_popup_new_folder: String,
    pub current_folder_id: Option<String>,
    pub search_query: String,
    pub home_search_open: bool,
    pub focus_home_search: bool,
    pub home_search_anim: f32,
    pub home_search_anim_from: f32,
    pub home_search_anim_target: f32,
    pub home_search_anim_start: Option<Instant>,
    pub home_search_typing_until: Option<Instant>,
    pub dragging_app_id: Option<String>,

    pub status_message: String,
    pub error_message: String,
    pub last_status_text: String,
    pub status_expires_at: Option<Instant>,
    pub last_error_text: String,
    pub error_expires_at: Option<Instant>,
    pub obs_toast_message: String,
    pub obs_toast_expires_at: Option<Instant>,

    // Browser state
    pub current_browser_app: Option<AppModel>,
    pub browser_address_open: bool,
    pub browser_url_revealed: bool,
    pub browser_address_input: String,
    pub focus_browser_address: bool,
    pub browser_address_just_focused: bool,
    pub active_browser_popup: Option<BrowserToolbarPopup>,
    pub browser_popup_revealed: bool,
    pub browser_waffle_search: String,
    pub browser_popup_was_focused: bool,
    pub browser_find_open: bool,
    pub browser_find_query: String,
    pub focus_browser_find: bool,
    pub browser_tab_bar_pinned: bool,
    pub closed_tabs: Vec<String>,
    pub is_fullscreen: bool,
    pub applied_fullscreen: bool,
    pub fullscreen_entered_at: Option<Instant>,
    pub fullscreen_pill_revealed: bool,

    // Settings & Crash Logs
    pub settings_tab: SettingsTab,
    pub filter_lists: Vec<FilterListModel>,
    pub dynamic_filter_rule_count: usize,
    pub new_filter_list_name: String,
    pub new_filter_list_url: String,
    pub is_updating_filters: bool,
    pub filter_update_status: String,
    pub filter_update_rx: Option<Receiver<FilterUpdateEvent>>,
    pub crash_logs: Vec<CrashLogEntry>,
    pub selected_crash_id: Option<String>,
    pub crash_search_query: String,
    pub crash_severity_filter: String,
    pub storage_sizes: StorageSizes,
    pub scroll_to_crash_logs: bool,
    pub scroll_to_privacy: bool,
    pub confirm_action: Option<ConfirmAction>,

    // App Updates
    pub is_checking_updates: bool,
    pub update_check_status: Option<Result<Option<AvailableUpdate>, String>>,
    pub available_update: Option<AvailableUpdate>,
    pub dismissed_update_version: Option<String>,
    pub is_updating_app: bool,
    pub update_check_rx: Option<Receiver<(bool, Result<Option<AvailableUpdate>, String>)>>,
    pub update_install_rx: Option<Receiver<Result<(std::path::PathBuf, String), String>>>,

    // Dialogs
    pub app_dialog: AppDialogState,
    pub profile_dialog: ProfileDialogState,
    pub extensions_dialog_open: bool,
    pub obs_help_dialog_open: bool,
    pub extension_dialog_message: String,
    pub extension_dialog_error: String,
    pub extension_store_input: String,
    pub is_installing_extension: bool,
    pub extension_install_stage: String,
    pub extension_activating_until: Option<(String, Instant)>,
    pub extension_install_rx: Option<Receiver<Result<BrowserExtensionModel, String>>>,
    pub extension_manifest_cache: HashMap<String, ExtensionManifestUi>,
    pub expanded_extension_ids: HashSet<String>,
    pub max_pinned_extensions: usize,
    pub folder_dialog_open: bool,
    pub folder_dialog_rename_id: Option<String>,
    pub folder_dialog_name: String,
    pub folder_dialog_error: String,
    pub move_dialog_app: Option<AppModel>,
    pub move_dialog_target_folder_id: Option<String>,
    pub delete_folder_target: Option<FolderModel>,
    pub delete_app_target: Option<AppModel>,

    // Textures
    pub textures: HashMap<String, Option<egui::TextureHandle>>,
}

#[derive(Debug, Clone)]
pub enum ConfirmAction {
    ClearBrowserCache,
    ClearCookies,
    ResetProfiles,
    ResetHomeLayout,
    ClearCrashLogs,
}

impl StreamDockApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let logger = CrashLogService::shared();
        let parent_hwnd = extract_hwnd(cc);

        let db = match Database::open_default() {
            Ok(d) => d,
            Err(e) => {
                logger.record_crash("Startup.Database", &e, Some("DatabaseInitError"), None);
                panic!("Failed to initialize StreamDock database: {e}");
            }
        };

        let settings = db.get_settings();
        logger.set_debug_enabled(settings.enable_debug_logging);
        let is_dark = resolve_is_dark(&settings.theme);
        install_windows_fonts(&cc.egui_ctx);
        apply_fluent_theme(&cc.egui_ctx, is_dark);
        if let Some(hwnd) = parent_hwnd {
            apply_dwm_dark_mode(hwnd, is_dark);
        }

        let startup_hardware_acceleration = settings.hardware_acceleration;
        let mut app = Self {
            db,
            webview: WebViewManager::new(parent_hwnd),
            parent_hwnd,
            is_dark,
            applied_theme: settings.theme.clone(),
            active_page: ActivePage::Home,
            settings,
            startup_hardware_acceleration,
            apps: Vec::new(),
            folders: Vec::new(),
            profiles: Vec::new(),
            extensions: Vec::new(),
            bookmarks: Vec::new(),
            bookmark_folders: vec!["General".to_string()],
            bookmark_folder_filter: None,
            bookmark_sort_mode: "Newest".to_string(),
            bookmark_search_query: String::new(),
            bookmark_new_title: String::new(),
            bookmark_new_url: String::new(),
            bookmark_new_folder_target: "General".to_string(),
            bookmark_new_folder: String::new(),
            bookmark_popup_id: String::new(),
            bookmark_popup_title: String::new(),
            bookmark_popup_url: String::new(),
            bookmark_popup_folder: "General".to_string(),
            bookmark_popup_new_folder: String::new(),
            current_folder_id: None,
            search_query: String::new(),
            home_search_open: false,
            focus_home_search: false,
            home_search_anim: 0.0,
            home_search_anim_from: 0.0,
            home_search_anim_target: 0.0,
            home_search_anim_start: None,
            home_search_typing_until: None,
            dragging_app_id: None,
            status_message: String::new(),
            error_message: String::new(),
            last_status_text: String::new(),
            status_expires_at: None,
            last_error_text: String::new(),
            error_expires_at: None,
            obs_toast_message: String::new(),
            obs_toast_expires_at: None,
            current_browser_app: None,
            browser_address_open: false,
            browser_url_revealed: false,
            browser_address_input: String::new(),
            focus_browser_address: false,
            browser_address_just_focused: false,
            active_browser_popup: None,
            browser_popup_revealed: false,
            browser_waffle_search: String::new(),
            browser_popup_was_focused: false,
            browser_find_open: false,
            browser_find_query: String::new(),
            focus_browser_find: false,
            browser_tab_bar_pinned: false,
            closed_tabs: Vec::new(),
            is_fullscreen: false,
            applied_fullscreen: false,
            fullscreen_entered_at: None,
            fullscreen_pill_revealed: false,
            settings_tab: SettingsTab::General,
            filter_lists: Vec::new(),
            dynamic_filter_rule_count: 0,
            new_filter_list_name: String::new(),
            new_filter_list_url: String::new(),
            is_updating_filters: false,
            filter_update_status: String::new(),
            filter_update_rx: None,
            crash_logs: Vec::new(),
            selected_crash_id: None,
            crash_search_query: String::new(),
            crash_severity_filter: "All".to_string(),
            storage_sizes: StorageSizes::default(),
            scroll_to_crash_logs: false,
            scroll_to_privacy: false,
            confirm_action: None,
            is_checking_updates: false,
            update_check_status: None,
            available_update: None,
            dismissed_update_version: None,
            is_updating_app: false,
            update_check_rx: None,
            update_install_rx: None,
            app_dialog: AppDialogState::default(),
            profile_dialog: ProfileDialogState::default(),
            extensions_dialog_open: false,
            obs_help_dialog_open: false,
            extension_dialog_message: String::new(),
            extension_dialog_error: String::new(),
            extension_store_input: String::new(),
            is_installing_extension: false,
            extension_install_stage: String::new(),
            extension_activating_until: None,
            extension_install_rx: None,
            extension_manifest_cache: HashMap::new(),
            expanded_extension_ids: HashSet::new(),
            max_pinned_extensions: 6,
            folder_dialog_open: false,
            folder_dialog_rename_id: None,
            folder_dialog_name: String::new(),
            folder_dialog_error: String::new(),
            move_dialog_app: None,
            move_dialog_target_folder_id: None,
            delete_folder_target: None,
            delete_app_target: None,
            textures: HashMap::new(),
        };

        app.webview.set_repaint_ctx(cc.egui_ctx.clone());
        app.webview.set_shields_config(app.settings.to_shields_config());
        app.reload_library();
        app.refresh_diagnostics();
        if app.settings.shields_enabled && app.settings.shields_auto_update_lists {
            let interval = app.settings.shields_update_interval_hours;
            if app
                .filter_lists
                .iter()
                .any(|l| filter_list_needs_update(l, interval))
            {
                app.start_filter_list_update(false);
            }
        }
        if app.settings.global_streamer_mode {
            app.trigger_obs_tip_toast();
        }
        if app.settings.updater_check_on_startup {
            app.start_check_for_updates(false);
        }
        logger.log_info("Startup", "StreamDock initialized successfully.");
        app
    }

    pub fn start_check_for_updates(&mut self, manual: bool) {
        if self.is_checking_updates || self.is_updating_app {
            return;
        }
        let include_beta = self.settings.updater_include_beta;
        let (tx, rx) = mpsc::channel();
        self.is_checking_updates = true;
        self.update_check_rx = Some(rx);

        std::thread::spawn(move || {
            let res = check_for_update_with_channel("", env!("CARGO_PKG_VERSION"), include_beta);
            let _ = tx.send((manual, res));
        });
    }

    pub fn start_download_and_install_update(&mut self, update: AvailableUpdate) {
        if self.is_updating_app {
            return;
        }
        let dest_dir = crate::crash_log::streamdock_base_dir().join("Updates");
        let download_url = update.download_url.clone();
        let (tx, rx) = mpsc::channel();
        self.is_updating_app = true;
        self.update_install_rx = Some(rx);

        std::thread::spawn(move || {
            let res = download_and_verify_update(&update, &dest_dir)
                .map(|path| (path, download_url));
            let _ = tx.send(res);
        });
    }

    pub fn reload_library(&mut self) {
        match self.db.get_all_apps() {
            Ok(a) => self.apps = a,
            Err(e) => {
                CrashLogService::shared().record_error("Home.LoadApps", &e, None, None);
                self.error_message = format!("Failed to load applications: {e}");
            }
        }
        match self.db.get_folders_with_apps() {
            Ok(f) => self.folders = f,
            Err(e) => {
                CrashLogService::shared().record_error("Home.LoadFolders", &e, None, None);
                self.error_message = format!("Failed to load folders: {e}");
            }
        }
        match self.db.get_all_profiles() {
            Ok(p) => self.profiles = p,
            Err(e) => {
                CrashLogService::shared().record_error("Profiles.Load", &e, None, None);
            }
        }
        if self.profiles.is_empty() {
            if let Ok(def) = self.db.get_or_create_default_profile() {
                self.profiles.push(def);
            }
        }
        match self.db.get_all_extensions() {
            Ok(exts) => {
                self.extension_manifest_cache.clear();
                for ext in &exts {
                    self.extension_manifest_cache.insert(
                        ext.folder_path.clone(),
                        read_extension_manifest_ui(&ext.folder_path),
                    );
                }
                self.extensions = exts;
            }
            Err(e) => {
                CrashLogService::shared().record_error("Extensions.Load", &e, None, None);
            }
        }
        match self.db.get_all_bookmarks() {
            Ok(bms) => self.bookmarks = bms,
            Err(e) => {
                CrashLogService::shared().record_error("Bookmarks.Load", &e, None, None);
            }
        }
        match self.db.get_bookmark_folders() {
            Ok(folders) => self.bookmark_folders = folders,
            Err(e) => {
                CrashLogService::shared().record_error("Bookmarks.Folders.Load", &e, None, None);
            }
        }
        if !self
            .bookmark_folders
            .iter()
            .any(|f| f.eq_ignore_ascii_case(&self.bookmark_new_folder_target))
        {
            self.bookmark_new_folder_target = "General".to_string();
        }
        if let Some(ref flt) = self.bookmark_folder_filter {
            if !self
                .bookmark_folders
                .iter()
                .any(|f| f.eq_ignore_ascii_case(flt))
            {
                self.bookmark_folder_filter = None;
            }
        }
        match self.db.get_all_filter_lists() {
            Ok(lists) => {
                self.dynamic_filter_rule_count = reload_dynamic_filters_from_disk(&lists);
                self.filter_lists = lists;
            }
            Err(e) => {
                CrashLogService::shared().record_error("Shields.LoadFilterLists", &e, None, None);
            }
        }
    }

    pub fn start_filter_list_update(&mut self, force_all_enabled: bool) {
        if self.is_updating_filters {
            return;
        }
        let interval = self.settings.shields_update_interval_hours;
        let targets: Vec<FilterListModel> = self
            .filter_lists
            .iter()
            .filter(|l| l.is_enabled && (force_all_enabled || filter_list_needs_update(l, interval)))
            .cloned()
            .collect();
        if targets.is_empty() {
            self.filter_update_status = "All enabled filter lists are already up to date.".to_string();
            return;
        }

        let (tx, rx) = mpsc::channel();
        self.is_updating_filters = true;
        self.filter_update_status = format!("Updating {} filter list(s)...", targets.len());
        self.filter_update_rx = Some(rx);

        std::thread::spawn(move || {
            let mut updated = 0usize;
            let mut failed = 0usize;
            for list in targets {
                let id = list.id.clone();
                let res = fetch_and_cache_filter_list(&list);
                if res.is_ok() {
                    updated += 1;
                } else {
                    failed += 1;
                }
                let _ = tx.send(FilterUpdateEvent::ListDone { id, result: res });
            }
            let _ = tx.send(FilterUpdateEvent::Finished { updated, failed });
        });
    }

    pub fn toggle_filter_list(&mut self, id: &str, enabled: bool) {
        if let Err(e) = self.db.set_filter_list_enabled(id, enabled) {
            self.error_message = e;
            return;
        }
        self.reload_library();
        if enabled {
            if let Some(list) = self.filter_lists.iter().find(|l| l.id == id) {
                if !crate::adblock::filter_list_cache_path(&list.id).exists() {
                    self.start_filter_list_update(false);
                }
            }
        }
    }

    pub fn add_custom_filter_list(&mut self, name_raw: &str, url_raw: &str) {
        let normalized_url = normalize_url(url_raw);
        let Ok(parsed) = url::Url::parse(&normalized_url) else {
            self.error_message = "Enter a valid filter list URL (https://...).".to_string();
            return;
        };
        if parsed.scheme() != "https" && parsed.scheme() != "http" {
            self.error_message = "Filter list URL must start with https:// or http://.".to_string();
            return;
        }
        let name = if name_raw.trim().is_empty() {
            parsed
                .host_str()
                .map(|h| h.trim_start_matches("www.").to_string())
                .unwrap_or_else(|| "Custom Filter List".to_string())
        } else {
            name_raw.trim().to_string()
        };
        match self.db.add_custom_filter_list(&name, &normalized_url) {
            Ok(_) => {
                self.new_filter_list_name.clear();
                self.new_filter_list_url.clear();
                self.reload_library();
                self.start_filter_list_update(false);
            }
            Err(e) => self.error_message = e,
        }
    }

    pub fn remove_custom_filter_list(&mut self, id: &str) {
        let _ = std::fs::remove_file(crate::adblock::filter_list_cache_path(id));
        if let Err(e) = self.db.delete_filter_list(id) {
            self.error_message = e;
            return;
        }
        self.reload_library();
    }

    pub fn refresh_diagnostics(&mut self) {
        self.crash_logs = CrashLogService::shared().get_entries();
        if self.selected_crash_id.is_none() {
            self.selected_crash_id = self.crash_logs.first().map(|c| c.id.clone());
        }
        self.storage_sizes = crate::services::calculate_storage_sizes();
    }

    pub fn save_settings(&mut self, ctx: &egui::Context) {
        CrashLogService::shared().set_debug_enabled(self.settings.enable_debug_logging);
        let safe_maps_url = resolve_safe_maps_url(
            &self.settings.maps_location_mode,
            &self.settings.maps_custom_coords,
        );
        self.webview.set_safe_maps_url(&safe_maps_url);
        self.webview.set_shields_config(self.settings.to_shields_config());
        if self.applied_theme != self.settings.theme {
            self.applied_theme = self.settings.theme.clone();
            self.is_dark = resolve_is_dark(&self.settings.theme);
            apply_fluent_theme(ctx, self.is_dark);
            if let Some(hwnd) = self.parent_hwnd {
                apply_dwm_dark_mode(hwnd, self.is_dark);
            }
        }
        if let Err(e) = self.db.save_settings(&self.settings) {
            CrashLogService::shared().record_error("Settings.Save", &e, None, None);
            self.error_message = format!("Failed to save settings: {e}");
        }
    }

    pub fn get_icon_texture(
        &mut self,
        ctx: &egui::Context,
        rel_or_url: &str,
    ) -> Option<egui::TextureHandle> {
        let key = rel_or_url.trim();
        if key.is_empty() {
            return None;
        }
        if let Some(cached) = self.textures.get(key) {
            return cached.clone();
        }

        let path = if Path::new(key).is_file() {
            Some(Path::new(key).to_path_buf())
        } else {
            get_absolute_cache_path(key)
        };

        let tex = path.and_then(|p| load_texture_from_file(ctx, &p, key));
        self.textures.insert(key.to_string(), tex.clone());
        tex
    }

    pub fn resolve_profile_for_app(&self, app: &AppModel) -> BrowserProfileModel {
        app.browser_profile_id
            .as_ref()
            .and_then(|pid| {
                self.profiles
                    .iter()
                    .find(|p| p.id.eq_ignore_ascii_case(pid))
                    .cloned()
            })
            .or_else(|| self.profiles.iter().find(|p| p.is_default).cloned())
            .unwrap_or_else(|| BrowserProfileModel {
                id: "Default".to_string(),
                name: "Default".to_string(),
                profile_path: "Default".to_string(),
                created_date: String::new(),
                modified_date: String::new(),
                last_used: None,
                storage_usage: 0,
                is_default: true,
                streamer_mode: true,
                disable_autofill_and_passwords: true,
                accept_language: "en-US".to_string(),
                timezone_override: String::new(),
                proxy_type: "None".to_string(),
                proxy_host: String::new(),
                proxy_port: String::new(),
                proxy_username: String::new(),
                proxy_password: String::new(),
            })
    }

    pub fn is_active_browser_streamer_mode(&self) -> bool {
        if let Some(app) = &self.current_browser_app {
            let prof = self.resolve_profile_for_app(app);
            prof.effective_streamer_mode(self.settings.global_streamer_mode)
        } else {
            self.settings.global_streamer_mode
        }
    }

    pub fn load_profile_into_dialog(&mut self, profile_id: &str) {
        if let Some(p) = self.profiles.iter().find(|x| x.id == profile_id).cloned() {
            self.profile_dialog.selected_profile_id = Some(p.id.clone());
            self.profile_dialog.new_name = p.name.clone();
            self.profile_dialog.linked_count = self.db.linked_app_count(&p.id).unwrap_or(0);
            self.profile_dialog.streamer_mode = p.streamer_mode;
            self.profile_dialog.disable_autofill_and_passwords = p.disable_autofill_and_passwords;
            self.profile_dialog.accept_language = p.accept_language.clone();
            self.profile_dialog.timezone_override = p.timezone_override.clone();
            self.profile_dialog.proxy_type = p.proxy_type.clone();
            self.profile_dialog.proxy_host = p.proxy_host.clone();
            self.profile_dialog.proxy_port = p.proxy_port.clone();
            self.profile_dialog.proxy_username = p.proxy_username.clone();
            self.profile_dialog.proxy_password = p.proxy_password.clone();
            self.profile_dialog.error_message.clear();
            self.profile_dialog.status_message.clear();
        }
    }

    pub fn launch_app(&mut self, app: AppModel) {
        self.launch_app_inner(app, true);
    }

    pub fn launch_app_inner(&mut self, app: AppModel, record_history: bool) {
        if record_history {
            if let Err(e) = self.db.record_launch(&app.id) {
                CrashLogService::shared().record_error("Home.RecordLaunch", &e, None, None);
            }
        }

        let profile = self.resolve_profile_for_app(&app);
        let safe_maps_url = resolve_safe_maps_url(
            &self.settings.maps_location_mode,
            &self.settings.maps_custom_coords,
        );
        let privacy = BrowserLaunchPrivacyConfig::from_profile(
            &profile,
            self.settings.global_streamer_mode,
            self.settings.hardware_acceleration,
            safe_maps_url,
            self.extension_configs(),
        );

        let initial_url = if app.resolved_url.trim().is_empty() {
            app.original_url.clone()
        } else {
            app.resolved_url.clone()
        };

        // Keep an existing compatible WebView2 environment warm across app switches so closing
        // the previous tab never forces an unnecessary browser-process teardown (0x8007139F).
        let old_tabs = self.webview.tabs_snapshot();
        let can_swap_warm = !old_tabs.is_empty()
            && old_tabs.iter().any(|t| {
                t.privacy
                    .as_ref()
                    .map(|p| p.env_cache_key() == privacy.env_cache_key())
                    .unwrap_or(false)
            });

        self.closed_tabs.clear();
        self.webview.set_shields_config(self.settings.to_shields_config());
        if can_swap_warm {
            self.webview.close_extension_popup();
            self.webview.create_tab(
                &privacy,
                &initial_url,
                &app.display_name,
                self.settings.default_zoom_level,
            );
            for old in old_tabs {
                self.webview.close_tab(&old.id);
            }
        } else {
            self.webview.close_all_tabs();
            self.webview.create_tab(
                &privacy,
                &initial_url,
                &app.display_name,
                self.settings.default_zoom_level,
            );
        }
        self.current_browser_app = Some(app);
        self.browser_address_open = false;
        self.browser_url_revealed = false;
        self.close_browser_popup();
        self.browser_find_open = false;
        self.active_page = ActivePage::Browser;
        self.reload_library();
    }

    pub fn close_browser_popup(&mut self) {
        self.active_browser_popup = None;
        self.browser_popup_revealed = false;
        self.browser_popup_was_focused = false;
    }

    pub fn toggle_browser_popup(&mut self, which: BrowserToolbarPopup) {
        if self.active_browser_popup == Some(which) {
            self.close_browser_popup();
        } else {
            self.active_browser_popup = Some(which);
            self.browser_popup_revealed = false;
            self.browser_popup_was_focused = false;
            self.browser_address_open = false;
            self.focus_parent_window();
        }
    }

    pub fn focus_parent_window(&self) {
        if let Some(hwnd) = self.parent_hwnd {
            unsafe {
                let _ = SetFocus(hwnd);
            }
        }
    }

    pub fn toggle_shields_for_host(&mut self, host: &str, ctx: &egui::Context) {
        let norm = crate::adblock::normalize_host(host);
        if norm.is_empty() {
            self.settings.shields_enabled = !self.settings.shields_enabled;
            self.save_settings(ctx);
            self.webview.reload_active();
            return;
        }
        let mut list = crate::adblock::parse_host_list(&self.settings.shields_allowlisted_hosts);
        if let Some(pos) = list
            .iter()
            .position(|entry| crate::adblock::host_matches_rule(&norm, entry))
        {
            list.remove(pos);
        } else {
            list.push(norm);
        }
        self.settings.shields_allowlisted_hosts = list.join(", ");
        self.save_settings(ctx);
        self.webview.reload_active();
    }

    pub fn is_url_bookmarked(&self, url: &str) -> bool {
        self.bookmark_for_url(url).is_some()
    }

    pub fn bookmark_for_url(&self, url: &str) -> Option<&BookmarkModel> {
        let target = normalize_bookmark_match_key(url);
        if target.is_empty() {
            return None;
        }
        self.bookmarks
            .iter()
            .find(|b| normalize_bookmark_match_key(&b.url) == target)
    }

    pub fn open_or_toggle_bookmark_popup(&mut self) {
        if self.active_browser_popup == Some(BrowserToolbarPopup::Bookmark) {
            self.close_browser_popup();
            return;
        }
        let Some(tab) = self.webview.active_tab() else {
            return;
        };
        let url = tab.url.trim().to_string();
        if url.is_empty() {
            return;
        }

        if let Some(existing) = self.bookmark_for_url(&url).cloned() {
            self.bookmark_popup_id = existing.id;
            self.bookmark_popup_title = existing.title;
            self.bookmark_popup_url = existing.url;
            self.bookmark_popup_folder = if existing.folder_name.trim().is_empty() {
                "General".to_string()
            } else {
                existing.folder_name
            };
            self.bookmark_popup_new_folder.clear();
        } else {
            let title = if tab.title.trim().is_empty() {
                url.clone()
            } else {
                tab.title.trim().to_string()
            };
            let folder = if self
                .bookmark_folders
                .iter()
                .any(|f| f.eq_ignore_ascii_case(&self.bookmark_popup_folder))
            {
                self.bookmark_popup_folder.clone()
            } else {
                "General".to_string()
            };
            let id = uuid::Uuid::new_v4().to_string();
            let bm = BookmarkModel {
                id: id.clone(),
                title: title.clone(),
                url: url.clone(),
                folder_name: folder.clone(),
                app_id: self
                    .current_browser_app
                    .as_ref()
                    .filter(|a| !a.id.starts_with("bm-"))
                    .map(|a| a.id.clone()),
                created_date: chrono::Utc::now().to_rfc3339(),
            };
            match self.db.add_bookmark(&bm) {
                Ok(()) => {
                    self.bookmark_popup_id = id;
                    self.bookmark_popup_title = title;
                    self.bookmark_popup_url = url;
                    self.bookmark_popup_folder = folder;
                    self.bookmark_popup_new_folder.clear();
                    self.reload_library();
                }
                Err(e) => {
                    self.error_message = e;
                    return;
                }
            }
        }
        self.toggle_browser_popup(BrowserToolbarPopup::Bookmark);
    }

    pub fn save_bookmark_popup(&mut self) {
        let id = self.bookmark_popup_id.trim().to_string();
        if id.is_empty() {
            return;
        }
        let title = if self.bookmark_popup_title.trim().is_empty() {
            self.bookmark_popup_url.trim().to_string()
        } else {
            self.bookmark_popup_title.trim().to_string()
        };
        let folder = if self.bookmark_popup_folder.trim().is_empty() {
            "General".to_string()
        } else {
            self.bookmark_popup_folder.trim().to_string()
        };
        match self.db.update_bookmark(&id, &title, &folder) {
            Ok(()) => {
                self.status_message = format!("Bookmark saved in \"{folder}\".");
                self.reload_library();
            }
            Err(e) => self.error_message = e,
        }
    }

    pub fn remove_active_bookmark_popup(&mut self) {
        let id = self.bookmark_popup_id.trim().to_string();
        let res = if !id.is_empty() {
            self.db.delete_bookmark(&id)
        } else {
            self.db
                .delete_bookmark_by_url(&self.bookmark_popup_url)
                .map(|_| ())
        };
        match res {
            Ok(()) => {
                self.bookmark_popup_id.clear();
                self.bookmark_popup_title.clear();
                self.bookmark_popup_url.clear();
                self.bookmark_popup_new_folder.clear();
                self.close_browser_popup();
                self.status_message = "Bookmark removed.".to_string();
                self.reload_library();
            }
            Err(e) => self.error_message = e,
        }
    }

    pub fn create_bookmark_folder(&mut self, name_raw: &str) -> Option<String> {
        let trimmed = name_raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        match self.db.add_bookmark_folder(trimmed) {
            Ok(()) => {
                self.reload_library();
                let canonical = self
                    .bookmark_folders
                    .iter()
                    .find(|f| f.eq_ignore_ascii_case(trimmed))
                    .cloned()
                    .unwrap_or_else(|| trimmed.to_string());
                Some(canonical)
            }
            Err(e) => {
                self.error_message = e;
                None
            }
        }
    }

    pub fn delete_bookmark_folder(&mut self, name: &str) {
        if name.trim().eq_ignore_ascii_case("General") {
            return;
        }
        match self.db.delete_bookmark_folder(name) {
            Ok(()) => {
                if self
                    .bookmark_folder_filter
                    .as_deref()
                    .map(|f| f.eq_ignore_ascii_case(name))
                    .unwrap_or(false)
                {
                    self.bookmark_folder_filter = None;
                }
                if self.bookmark_popup_folder.eq_ignore_ascii_case(name) {
                    self.bookmark_popup_folder = "General".to_string();
                }
                self.status_message = format!("Deleted bookmark folder \"{name}\".");
                self.reload_library();
            }
            Err(e) => self.error_message = e,
        }
    }

    pub fn update_bookmark_folder(&mut self, id: &str, title: &str, folder_name: &str) {
        match self.db.update_bookmark(id, title, folder_name) {
            Ok(()) => self.reload_library(),
            Err(e) => self.error_message = e,
        }
    }

    pub fn add_manual_bookmark(&mut self, title_raw: &str, url_raw: &str, folder_raw: &str) {
        let normalized = normalize_url(url_raw);
        if url::Url::parse(&normalized).is_err() {
            self.error_message = "Enter a valid website URL (e.g. https://example.com).".to_string();
            return;
        }
        let title = if title_raw.trim().is_empty() {
            url::Url::parse(&normalized)
                .ok()
                .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
                .unwrap_or_else(|| normalized.clone())
        } else {
            title_raw.trim().to_string()
        };
        let folder_name = if folder_raw.trim().is_empty() {
            "General".to_string()
        } else {
            folder_raw.trim().to_string()
        };
        let bm = BookmarkModel {
            id: uuid::Uuid::new_v4().to_string(),
            title,
            url: normalized,
            folder_name,
            app_id: None,
            created_date: chrono::Utc::now().to_rfc3339(),
        };
        match self.db.add_bookmark(&bm) {
            Ok(()) => {
                self.bookmark_new_title.clear();
                self.bookmark_new_url.clear();
                self.status_message = "Bookmark saved.".to_string();
                self.reload_library();
            }
            Err(e) => self.error_message = e,
        }
    }

    pub fn remove_bookmark(&mut self, id: &str) {
        match self.db.delete_bookmark(id) {
            Ok(()) => {
                self.status_message = "Bookmark removed.".to_string();
                self.reload_library();
            }
            Err(e) => self.error_message = e,
        }
    }

    pub fn open_bookmark(&mut self, bm: &BookmarkModel) {
        if let Some(aid) = &bm.app_id {
            if let Some(mut app) = self.apps.iter().find(|a| &a.id == aid).cloned() {
                app.resolved_url = bm.url.clone();
                self.launch_app_inner(app, false);
                return;
            }
        }
        let now = chrono::Utc::now().to_rfc3339();
        let temp_app = AppModel {
            id: format!("bm-{}", bm.id),
            display_name: bm.title.clone(),
            original_url: bm.url.clone(),
            resolved_url: bm.url.clone(),
            description: String::new(),
            cover_image_path: String::new(),
            icon_path: String::new(),
            accent_color_hex: String::new(),
            browser_profile_id: self
                .profiles
                .iter()
                .find(|p| p.is_default)
                .or_else(|| self.profiles.first())
                .map(|p| p.id.clone()),
            folder_id: None,
            pinned_order_index: None,
            order_index: 0,
            sort_order: 0,
            created_date: now.clone(),
            modified_date: now,
            launch_count: 0,
            last_launched: None,
            is_favorite: false,
            is_pinned: false,
            is_deleted: false,
            is_custom_icon: false,
            is_custom_cover: false,
            is_custom_accent_color: false,
            last_metadata_refresh: None,
            last_artwork_refresh: None,
        };
        self.launch_app_inner(temp_app, false);
    }

    pub fn open_browser_new_tab(&mut self, url: &str) {
        let Some(app) = self.current_browser_app.clone() else {
            return;
        };
        let profile = self.resolve_profile_for_app(&app);
        let safe_maps_url = resolve_safe_maps_url(
            &self.settings.maps_location_mode,
            &self.settings.maps_custom_coords,
        );
        let privacy = BrowserLaunchPrivacyConfig::from_profile(
            &profile,
            self.settings.global_streamer_mode,
            self.settings.hardware_acceleration,
            safe_maps_url,
            self.extension_configs(),
        );

        let target = if url.trim().is_empty() {
            if app.resolved_url.trim().is_empty() {
                app.original_url.clone()
            } else {
                app.resolved_url.clone()
            }
        } else {
            url.to_string()
        };

        self.webview.create_tab(
            &privacy,
            &target,
            &app.display_name,
            self.settings.default_zoom_level,
        );
    }

    pub fn close_browser_tab(&mut self, tab_id: &str) {
        if let Some(tab) = self
            .webview
            .tabs_snapshot()
            .into_iter()
            .find(|t| t.id == tab_id)
        {
            if !tab.url.trim().is_empty() {
                if self.closed_tabs.len() >= 25 {
                    self.closed_tabs.remove(0);
                }
                self.closed_tabs.push(tab.url);
            }
        }
        if self.webview.close_tab(tab_id) {
            self.current_browser_app = None;
            self.active_page = ActivePage::Home;
        }
    }

    pub fn reopen_last_closed_tab(&mut self) {
        if let Some(url) = self.closed_tabs.pop() {
            self.open_browser_new_tab(&url);
        }
    }

    pub fn execute_browser_shortcut(&mut self, shortcut: BrowserShortcut, ctx: &egui::Context) {
        let active_tab = self.webview.active_tab();
        let streamer_mode = self.is_active_browser_streamer_mode();

        match shortcut {
            BrowserShortcut::NewTab => {
                self.close_browser_popup();
                self.open_browser_new_tab("");
            }
            BrowserShortcut::CloseTab => {
                self.close_browser_popup();
                if let Some(id) = self.webview.active_tab_id().map(|s| s.to_string()) {
                    self.close_browser_tab(&id);
                }
            }
            BrowserShortcut::ReopenClosedTab => {
                self.close_browser_popup();
                self.reopen_last_closed_tab();
            }
            BrowserShortcut::DuplicateTab => {
                self.close_browser_popup();
                let url = active_tab.map(|t| t.url).unwrap_or_default();
                self.open_browser_new_tab(&url);
            }
            BrowserShortcut::NextTab => {
                self.close_browser_popup();
                self.webview.select_next_tab();
            }
            BrowserShortcut::PrevTab => {
                self.close_browser_popup();
                self.webview.select_prev_tab();
            }
            BrowserShortcut::SelectTabIndex(idx) => {
                self.close_browser_popup();
                self.webview.select_tab_index(idx);
            }
            BrowserShortcut::SelectLastTab => {
                self.close_browser_popup();
                self.webview.select_last_tab();
            }
            BrowserShortcut::ToggleTabStrip => {
                self.browser_tab_bar_pinned = !self.browser_tab_bar_pinned;
            }
            BrowserShortcut::Back => {
                self.webview.go_back_active();
            }
            BrowserShortcut::Forward => {
                self.webview.go_forward_active();
            }
            BrowserShortcut::HomeUrl => {
                self.close_browser_popup();
                if let Some(app) = self.current_browser_app.clone() {
                    let home_url = if app.resolved_url.trim().is_empty() {
                        app.original_url
                    } else {
                        app.resolved_url
                    };
                    self.navigate_browser_input(&home_url);
                }
            }
            BrowserShortcut::Reload => {
                self.webview.reload_active();
            }
            BrowserShortcut::HardReload => {
                self.webview.hard_reload_active();
            }
            BrowserShortcut::StopOrDismiss => {
                if self.browser_find_open {
                    self.browser_find_open = false;
                    self.webview.clear_find_active();
                } else if self.browser_address_open {
                    self.browser_address_open = false;
                } else if self.active_browser_popup.is_some() {
                    self.close_browser_popup();
                } else if self.webview.is_extension_popup_visible() {
                    self.webview.hide_active_extension_popup();
                } else if active_tab.as_ref().map(|t| t.is_loading).unwrap_or(false) {
                    self.webview.stop_active();
                } else if self.is_fullscreen {
                    self.set_fullscreen(false);
                }
            }
            BrowserShortcut::FocusAddressBar => {
                if !streamer_mode || self.browser_url_revealed {
                    self.close_browser_popup();
                    self.browser_address_input =
                        active_tab.map(|t| t.url).unwrap_or_default();
                    self.browser_address_open = true;
                    self.focus_browser_address = true;
                    self.focus_parent_window();
                }
            }
            BrowserShortcut::FocusAppSwitcher => {
                self.toggle_browser_popup(BrowserToolbarPopup::Apps);
            }
            BrowserShortcut::Find => {
                self.close_browser_popup();
                self.browser_find_open = true;
                self.focus_browser_find = true;
                self.focus_parent_window();
            }
            BrowserShortcut::FindNext => {
                self.close_browser_popup();
                if !self.browser_find_open {
                    self.browser_find_open = true;
                    self.focus_browser_find = true;
                    self.focus_parent_window();
                }
                if !self.browser_find_query.trim().is_empty() {
                    self.webview.find_in_page_active(&self.browser_find_query, true);
                }
            }
            BrowserShortcut::FindPrev => {
                self.close_browser_popup();
                if !self.browser_find_open {
                    self.browser_find_open = true;
                    self.focus_browser_find = true;
                    self.focus_parent_window();
                }
                if !self.browser_find_query.trim().is_empty() {
                    self.webview.find_in_page_active(&self.browser_find_query, false);
                }
            }
            BrowserShortcut::ToggleFullscreen => {
                self.toggle_fullscreen();
            }
            BrowserShortcut::ToggleDownloads => {
                self.toggle_browser_popup(BrowserToolbarPopup::Downloads);
            }
            BrowserShortcut::ToggleExtensions => {
                self.toggle_browser_popup(BrowserToolbarPopup::Extensions);
            }
            BrowserShortcut::ToggleMoreMenu => {
                self.toggle_browser_popup(BrowserToolbarPopup::More);
            }
            BrowserShortcut::OpenDevTools => {
                self.webview.open_devtools_active();
            }
            BrowserShortcut::ViewPageSource => {
                self.close_browser_popup();
                if let Some(tab) = active_tab {
                    let u = tab.url.trim();
                    if !u.is_empty() {
                        let vs = if u.starts_with("view-source:") {
                            u.to_string()
                        } else {
                            format!("view-source:{u}")
                        };
                        self.open_browser_new_tab(&vs);
                    }
                }
            }
            BrowserShortcut::PrintPage => {
                self.close_browser_popup();
                self.webview.print_active();
            }
            BrowserShortcut::BookmarkPage => {
                self.open_or_toggle_bookmark_popup();
            }
            BrowserShortcut::ToggleStreamerMode => {
                self.toggle_active_streamer_mode(ctx);
            }
            BrowserShortcut::GoHomeWorkspace => {
                self.close_browser_popup();
                self.browser_address_open = false;
                self.active_page = ActivePage::Home;
            }
            BrowserShortcut::OpenSettings => {
                self.close_browser_popup();
                self.browser_address_open = false;
                self.refresh_diagnostics();
                self.scroll_to_crash_logs = false;
                self.scroll_to_privacy = false;
                self.active_page = ActivePage::Settings;
            }
            BrowserShortcut::OpenClearData => {
                self.close_browser_popup();
                self.browser_address_open = false;
                self.refresh_diagnostics();
                self.scroll_to_crash_logs = false;
                self.scroll_to_privacy = true;
                self.active_page = ActivePage::Settings;
            }
        }
    }

    pub fn navigate_browser_input(&mut self, input: &str) {
        let mut target = resolve_navigation_target(input, &self.settings.search_engine);
        if !target.is_empty() {
            if self.is_active_browser_streamer_mode() {
                let safe_maps_url = resolve_safe_maps_url(
                    &self.settings.maps_location_mode,
                    &self.settings.maps_custom_coords,
                );
                if let Some(safe_redirect) = rewrite_maps_safe_url(&target, &safe_maps_url) {
                    target = safe_redirect;
                }
            }
            self.webview.navigate_active(&target);
            self.browser_address_open = false;
        }
    }

    pub fn set_fullscreen(&mut self, enable: bool) {
        if self.is_fullscreen == enable {
            return;
        }
        self.is_fullscreen = enable;
        self.fullscreen_pill_revealed = false;
        self.fullscreen_entered_at = if enable { Some(Instant::now()) } else { None };
        if enable {
            self.close_browser_popup();
            self.browser_address_open = false;
        }
    }

    pub fn toggle_fullscreen(&mut self) {
        let next = !self.is_fullscreen;
        self.set_fullscreen(next);
    }

    pub fn handle_home_action(&mut self, action: HomeAction, ctx: &egui::Context) {
        match action {
            HomeAction::LaunchApp(app) => self.launch_app(app),
            HomeAction::CopyUrl(app) => {
                ctx.copy_text(app.original_url.clone());
                self.status_message = format!("Copied URL for '{}'.", app.display_name);
            }
            HomeAction::RefreshMetadata(app) => match refresh_app_metadata(&self.db, &app) {
                Ok(updated) => {
                    self.textures.remove(&app.icon_path);
                    self.textures.remove(&updated.icon_path);
                    self.textures.remove(&app.cover_image_path);
                    self.textures.remove(&updated.cover_image_path);
                    self.status_message = format!("Refreshed metadata for '{}'.", updated.display_name);
                    self.reload_library();
                }
                Err(e) => {
                    CrashLogService::shared().record_error("Home.RefreshMetadata", &e, None, None);
                    self.error_message = format!("Failed to refresh metadata: {e}");
                }
            },
            HomeAction::PinToggle(app) => {
                if let Err(e) = self.db.toggle_pin_app(&app.id, !app.is_pinned) {
                    CrashLogService::shared().record_error("Home.PinToggle", &e, None, None);
                    self.error_message = e;
                } else {
                    self.reload_library();
                }
            }
            HomeAction::OpenMoveToFolder(app) => {
                self.move_dialog_target_folder_id = app.folder_id.clone();
                self.move_dialog_app = Some(app);
            }
            HomeAction::DuplicateApp(app) => match duplicate_application(&self.db, &app) {
                Ok(clone) => {
                    self.status_message = format!("Duplicated '{}' with a new profile.", clone.display_name);
                    self.reload_library();
                }
                Err(e) => {
                    CrashLogService::shared().record_error("Home.DuplicateApp", &e, None, None);
                    self.error_message = format!("Failed to duplicate app: {e}");
                }
            },
            HomeAction::OpenEditApp(app) => {
                let mut dlg = AppDialogState::default();
                dlg.is_open = true;
                dlg.is_edit_mode = true;
                dlg.website_url = app.original_url.clone();
                dlg.display_name = app.display_name.clone();
                dlg.description = app.description.clone();
                dlg.icon_url = app.icon_path.clone();
                dlg.cover_image_url = app.cover_image_path.clone();
                dlg.accent_color_hex = app.accent_color_hex.clone();
                dlg.selected_profile_id = app
                    .browser_profile_id
                    .clone()
                    .or_else(|| self.profiles.first().map(|p| p.id.clone()))
                    .unwrap_or_default();
                dlg.target_folder_id = app.folder_id.clone();
                dlg.metadata_cache = self.db.get_metadata_cache(&app.id).ok().flatten();
                dlg.editing_app = Some(app);
                self.app_dialog = dlg;
            }
            HomeAction::ExportApp(app) => {
                let clean_name: String = app
                    .display_name
                    .chars()
                    .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
                    .collect();
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{clean_name}.streamdockapp"))
                    .add_filter("StreamDock App", &["streamdockapp"])
                    .save_file()
                {
                    match export_app_package(&app, &path) {
                        Ok(()) => {
                            self.status_message = format!("Exported '{}'.", app.display_name);
                        }
                        Err(e) => {
                            CrashLogService::shared().record_error("Home.ExportApp", &e, None, None);
                            self.error_message = e;
                        }
                    }
                }
            }
            HomeAction::OpenAppDataFolder(app) => {
                let profile_path = app
                    .browser_profile_id
                    .as_ref()
                    .and_then(|pid| {
                        self.profiles
                            .iter()
                            .find(|p| p.id.eq_ignore_ascii_case(pid))
                            .map(|p| p.profile_path.clone())
                    })
                    .unwrap_or_else(|| "Default".to_string());
                let dir = crate::crash_log::streamdock_base_dir()
                    .join("Profiles")
                    .join(profile_path);
                crate::services::open_folder_in_explorer(&dir);
            }
            HomeAction::PromptDeleteApp(app) => {
                self.delete_app_target = Some(app);
            }
            HomeAction::OpenFolder(folder) => {
                self.current_folder_id = Some(folder.id);
            }
            HomeAction::OpenRenameFolder(folder) => {
                self.folder_dialog_rename_id = Some(folder.id);
                self.folder_dialog_name = folder.name;
                self.folder_dialog_error.clear();
                self.folder_dialog_open = true;
            }
            HomeAction::PromptDeleteFolder(folder) => {
                self.delete_folder_target = Some(folder);
            }
            HomeAction::AddApp {
                initial_url,
                folder_id,
            } => {
                let mut dlg = AppDialogState::default();
                dlg.is_open = true;
                dlg.target_folder_id = folder_id;
                dlg.selected_profile_id = self
                    .profiles
                    .iter()
                    .find(|p| p.is_default)
                    .or_else(|| self.profiles.first())
                    .map(|p| p.id.clone())
                    .unwrap_or_default();
                if let Some(u) = initial_url {
                    dlg.website_url = u.clone();
                    if !u.trim().is_empty() {
                        dlg.pending_debounce_url = Some((u, Instant::now()));
                    }
                }
                self.app_dialog = dlg;
            }
            HomeAction::ImportApp => self.import_app_from_picker(),
            HomeAction::OpenCreateFolder => {
                self.folder_dialog_rename_id = None;
                self.folder_dialog_name.clear();
                self.folder_dialog_error.clear();
                self.folder_dialog_open = true;
            }
            HomeAction::SetSortMode(mode) => {
                self.settings.sort_mode = mode;
                self.save_settings(ctx);
            }
            HomeAction::ReorderApp {
                dragged_id,
                target_id,
                insert_after,
            } => {
                let root_refs: Vec<&AppModel> =
                    self.apps.iter().filter(|a| a.folder_id.is_none()).collect();
                let mut ordered_ids: Vec<String> = self
                    .sorted_apps(root_refs)
                    .into_iter()
                    .map(|a| a.id.clone())
                    .collect();
                if let Some(from_idx) = ordered_ids.iter().position(|id| id == &dragged_id) {
                    ordered_ids.remove(from_idx);
                    if let Some(to_idx) = ordered_ids.iter().position(|id| id == &target_id) {
                        let insert_idx = if insert_after { to_idx + 1 } else { to_idx };
                        ordered_ids.insert(insert_idx.min(ordered_ids.len()), dragged_id);
                        self.settings.sort_mode = "Manual".to_string();
                        self.save_settings(ctx);
                        if let Err(e) = self.db.update_app_orders(&ordered_ids) {
                            CrashLogService::shared().record_error("Home.ReorderApp", &e, None, None);
                            self.error_message = e;
                        } else {
                            self.reload_library();
                        }
                    }
                }
            }
            HomeAction::ResetHomeLayout => {
                self.confirm_action = Some(ConfirmAction::ResetHomeLayout);
            }
            HomeAction::OpenCrashLogs => {
                self.refresh_diagnostics();
                self.scroll_to_crash_logs = true;
                self.active_page = ActivePage::Settings;
            }
            HomeAction::OpenSettings => {
                self.refresh_diagnostics();
                self.scroll_to_crash_logs = false;
                self.active_page = ActivePage::Settings;
            }
            HomeAction::OpenExtensions => {
                self.extension_dialog_error.clear();
                self.extension_dialog_message.clear();
                self.extensions_dialog_open = true;
            }
            HomeAction::ToggleStreamerMode => {
                self.settings.global_streamer_mode = !self.settings.global_streamer_mode;
                self.save_settings(ctx);
                if self.settings.global_streamer_mode {
                    self.trigger_obs_tip_toast();
                } else {
                    self.obs_toast_message.clear();
                    self.obs_toast_expires_at = None;
                }
            }
            HomeAction::OpenObsHelp => {
                self.obs_help_dialog_open = true;
            }
            HomeAction::GoBackFromFolder => {
                self.current_folder_id = None;
            }
        }
    }

    pub fn trigger_obs_tip_toast(&mut self) {
        if !self.settings.show_obs_streamer_toast {
            return;
        }
        self.obs_toast_message =
            "OBS Tip: Use Window Capture -> Capture Method: Windows 10 (1903 and up)".to_string();
        self.obs_toast_expires_at = if self.active_page == ActivePage::Home {
            Some(Instant::now() + Duration::from_secs(5))
        } else {
            None
        };
    }

    pub fn disable_obs_tips(&mut self, ctx: &egui::Context) {
        self.settings.show_obs_streamer_toast = false;
        self.save_settings(ctx);
        self.obs_toast_message.clear();
        self.obs_toast_expires_at = None;
        self.obs_help_dialog_open = false;
    }

    pub fn tick_background_tasks(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        sync_toast_timer(
            &mut self.status_message,
            &mut self.last_status_text,
            &mut self.status_expires_at,
            now,
        );
        sync_toast_timer(
            &mut self.error_message,
            &mut self.last_error_text,
            &mut self.error_expires_at,
            now,
        );
        if !self.obs_toast_message.is_empty() && self.active_page == ActivePage::Home {
            match self.obs_toast_expires_at {
                None => {
                    self.obs_toast_expires_at = Some(now + Duration::from_secs(5));
                }
                Some(exp) if now >= exp => {
                    self.obs_toast_message.clear();
                    self.obs_toast_expires_at = None;
                }
                _ => {}
            }
        }

        if let Some(rx) = &self.filter_update_rx {
            let mut finished_ev: Option<(usize, usize)> = None;
            let mut any_updated = false;
            while let Ok(ev) = rx.try_recv() {
                match ev {
                    FilterUpdateEvent::ListDone { id, result } => {
                        match result {
                            Ok((count, ts)) => {
                                let _ = self
                                    .db
                                    .update_filter_list_sync_status(&id, count, Some(&ts), "");
                                any_updated = true;
                            }
                            Err(err) => {
                                let _ = self.db.update_filter_list_sync_status(&id, 0, None, &err);
                            }
                        }
                    }
                    FilterUpdateEvent::Finished { updated, failed } => {
                        finished_ev = Some((updated, failed));
                    }
                }
            }
            if any_updated {
                self.reload_library();
            }
            if let Some((updated, failed)) = finished_ev {
                self.is_updating_filters = false;
                self.filter_update_rx = None;
                self.reload_library();
                self.dynamic_filter_rule_count = dynamic_filter_rule_count();
                self.filter_update_status = if failed == 0 {
                    format!(
                        "Updated {updated} list(s) • {} domain rules active",
                        self.dynamic_filter_rule_count
                    )
                } else {
                    format!(
                        "Updated {updated} list(s), {failed} failed • {} domain rules active",
                        self.dynamic_filter_rule_count
                    )
                };
            }
        }

        if let Some(rx) = &self.update_check_rx {
            if let Ok((manual, res)) = rx.try_recv() {
                self.is_checking_updates = false;
                self.update_check_rx = None;
                match &res {
                    Ok(Some(upd)) => {
                        self.available_update = Some(upd.clone());
                        self.update_check_status = Some(res);
                    }
                    Ok(None) => {
                        self.available_update = None;
                        self.update_check_status = Some(res);
                    }
                    Err(_) => {
                        if manual {
                            self.update_check_status = Some(res);
                        }
                    }
                }
            }
        }

        if let Some(rx) = &self.update_install_rx {
            if let Ok(res) = rx.try_recv() {
                self.is_updating_app = false;
                self.update_install_rx = None;
                match res {
                    Ok((asset_path, download_url)) => {
                        match launch_silent_update_and_relaunch(&asset_path, &download_url) {
                            Ok(()) => {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            Err(err) => {
                                CrashLogService::shared().record_error(
                                    "Updater.Launch",
                                    &err,
                                    None,
                                    None,
                                );
                                self.error_message = format!("Update failed: {err}");
                            }
                        }
                    }
                    Err(err) => {
                        CrashLogService::shared().record_error("Updater.Download", &err, None, None);
                        self.error_message = format!("Update failed: {err}");
                    }
                }
            }
        }

        // Debounced metadata discovery for Add App dialog
        if self.app_dialog.is_open && !self.app_dialog.is_edit_mode {
            if let Some((url, changed_at)) = &self.app_dialog.pending_debounce_url {
                if changed_at.elapsed() >= Duration::from_millis(650) {
                    let url_clone = url.clone();
                    self.app_dialog.pending_debounce_url = None;
                    self.start_metadata_discovery(&url_clone);
                }
            }
        }

        if let Some(rx) = &self.app_dialog.discovery_rx {
            if let Ok(result) = rx.try_recv() {
                self.app_dialog.discovery_rx = None;
                self.app_dialog.is_loading = false;
                match result {
                    Ok(meta) => {
                        self.app_dialog.display_name = meta.title;
                        self.app_dialog.description = meta.description;
                        self.app_dialog.icon_url = meta.icon_url;
                        self.app_dialog.cover_image_url = meta.cover_image_url;
                        self.app_dialog.accent_color_hex = meta.accent_color_hex;
                        self.app_dialog.progress_text = "Discovery completed.".to_string();
                        self.app_dialog.error_message.clear();
                    }
                    Err(err) => {
                        self.app_dialog.error_message = err;
                        self.app_dialog.progress_text = "Manual entry ready.".to_string();
                    }
                }
            }
        }

        if let Some((_, until)) = &self.extension_activating_until {
            if Instant::now() >= *until {
                self.extension_activating_until = None;
            }
        }

        if let Some(rx) = &self.extension_install_rx {
            if let Ok(result) = rx.try_recv() {
                self.extension_install_rx = None;
                self.is_installing_extension = false;
                self.extension_install_stage.clear();
                match result {
                    Ok(mut ext) => {
                        let cur_pinned = self.extensions.iter().filter(|e| e.is_pinned).count();
                        if cur_pinned >= self.max_pinned_extensions {
                            ext.is_pinned = false;
                        }
                        match self.db.add_extension(&ext) {
                            Ok(()) => {
                                self.extension_dialog_error.clear();
                                self.extension_dialog_message =
                                    format!("Installed '{}' v{}.", ext.name, ext.version);
                                self.status_message = format!("Installed extension '{}'.", ext.name);
                                if self.active_page == ActivePage::Browser {
                                    self.extension_activating_until = Some((
                                        ext.name.clone(),
                                        Instant::now() + Duration::from_secs(2),
                                    ));
                                }
                                self.reload_library();
                                self.apply_extensions_to_open_tabs();
                            }
                            Err(e) => {
                                delete_extension_files(&ext.folder_path);
                                self.extension_dialog_message.clear();
                                self.extension_dialog_error = e;
                            }
                        }
                    }
                    Err(e) => {
                        self.extension_dialog_message.clear();
                        self.extension_dialog_error = e;
                    }
                }
            }
        }

        // Drain WebView2 COM events
        let events = self.webview.drain_events();
        for ev in events {
            match ev {
                WebViewEvent::NewTabRequested { url } => {
                    self.open_browser_new_tab(&url);
                }
                WebViewEvent::StoreExtensionInstallRequested { url } => {
                    self.extension_store_input = url.clone();
                    self.start_install_extension_from_store(&url);
                    if self.active_page == ActivePage::Browser
                        && self.active_browser_popup != Some(BrowserToolbarPopup::Extensions)
                    {
                        self.active_browser_popup = Some(BrowserToolbarPopup::Extensions);
                        self.browser_popup_revealed = false;
                        self.browser_popup_was_focused = false;
                        self.browser_address_open = false;
                        self.focus_parent_window();
                    }
                }
                WebViewEvent::CrxDownloaded { file_path } => {
                    self.start_install_extension_from_archive_path(std::path::PathBuf::from(file_path));
                }
                WebViewEvent::ExtensionRegistered {
                    folder_path,
                    runtime_id,
                } => {
                    self.extension_activating_until = None;
                    let matched_id = self
                        .extensions
                        .iter()
                        .find(|e| {
                            extension_abs_path(&e.folder_path)
                                .to_string_lossy()
                                .eq_ignore_ascii_case(&folder_path)
                        })
                        .map(|e| e.id.clone());
                    if let Some(ext_id) = matched_id {
                        let _ = self.db.update_extension_runtime_id(&ext_id, &runtime_id);
                        if let Some(item) = self.extensions.iter_mut().find(|e| e.id == ext_id) {
                            item.runtime_id = runtime_id;
                        }
                    }
                }
                WebViewEvent::ExtensionLoadError { error } => {
                    self.extension_activating_until = None;
                    self.extension_dialog_error = error;
                }
                WebViewEvent::WebViewFocused => {
                    self.browser_address_open = false;
                    self.close_browser_popup();
                }
                WebViewEvent::ShortcutPressed { shortcut } => {
                    self.execute_browser_shortcut(shortcut, ctx);
                }
                WebViewEvent::ExitFullscreenRequested => {
                    if self.is_fullscreen {
                        self.set_fullscreen(false);
                    }
                }
                WebViewEvent::FullScreenChanged { is_fullscreen } => {
                    self.set_fullscreen(is_fullscreen);
                }
                WebViewEvent::ProcessFailed { .. } | WebViewEvent::InitFailed { .. } => {
                    self.refresh_diagnostics();
                }
                _ => {}
            }
        }

        // Native child-HWND focus / external foreground guard: if the user clicked into the
        // embedded WebView2 or switched to an external window, dismiss open popups and blur
        // expanded address editing back to display mode.
        if self.active_page == ActivePage::Browser
            && (self.browser_address_open || self.active_browser_popup.is_some())
        {
            if let Some(hwnd) = self.parent_hwnd {
                unsafe {
                    let focused = GetFocus();
                    if !focused.0.is_null() && focused != hwnd && IsChild(hwnd, focused).as_bool() {
                        self.browser_address_open = false;
                        self.close_browser_popup();
                    } else {
                        let fg = GetForegroundWindow();
                        if !fg.0.is_null() {
                            let mut fg_pid = 0u32;
                            GetWindowThreadProcessId(fg, Some(&mut fg_pid));
                            if fg_pid != 0 && fg_pid != std::process::id() {
                                self.browser_address_open = false;
                                self.close_browser_popup();
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn start_metadata_discovery(&mut self, raw_url: &str) {
        if raw_url.trim().is_empty() {
            return;
        }
        self.app_dialog.is_loading = true;
        self.app_dialog.progress_text = "Discovering site metadata & artwork...".to_string();
        self.app_dialog.error_message.clear();

        let (tx, rx) = mpsc::channel();
        self.app_dialog.discovery_rx = Some(rx);
        let url_owned = raw_url.to_string();

        std::thread::spawn(move || {
            let res = discover_metadata(&url_owned);
            let _ = tx.send(res);
        });
    }

    pub fn save_app_dialog(&mut self) {
        let normalized = normalize_url(&self.app_dialog.website_url);
        if url::Url::parse(&normalized).is_err() {
            self.app_dialog.error_message =
                "Please enter a valid HTTP or HTTPS URL (e.g., https://youtube.com).".to_string();
            return;
        }
        if self.app_dialog.display_name.trim().is_empty() {
            self.app_dialog.error_message = "Application name cannot be empty.".to_string();
            return;
        }

        let res = if self.app_dialog.is_edit_mode {
            if let Some(orig) = &self.app_dialog.editing_app {
                let mut updated = orig.clone();
                updated.original_url = normalized.clone();
                if orig.original_url != normalized {
                    updated.resolved_url = normalized;
                }
                updated.display_name = self.app_dialog.display_name.trim().to_string();
                updated.description = self.app_dialog.description.trim().to_string();
                updated.accent_color_hex = self.app_dialog.accent_color_hex.trim().to_string();
                updated.browser_profile_id = if self.app_dialog.selected_profile_id.is_empty() {
                    orig.browser_profile_id.clone()
                } else {
                    Some(self.app_dialog.selected_profile_id.clone())
                };

                if self.app_dialog.icon_url != orig.icon_path {
                    updated.icon_path = crate::services::cache_remote_or_local_image(
                        &self.app_dialog.icon_url,
                        "Icons",
                    )
                    .unwrap_or_else(|| self.app_dialog.icon_url.clone());
                    updated.is_custom_icon = true;
                }
                if self.app_dialog.cover_image_url != orig.cover_image_path {
                    updated.cover_image_path = crate::services::cache_remote_or_local_image(
                        &self.app_dialog.cover_image_url,
                        "Covers",
                    )
                    .unwrap_or_else(|| self.app_dialog.cover_image_url.clone());
                    updated.is_custom_cover = true;
                }
                updated.modified_date = chrono::Utc::now().to_rfc3339();
                self.textures.remove(&orig.icon_path);
                self.textures.remove(&updated.icon_path);
                self.textures.remove(&orig.cover_image_path);
                self.textures.remove(&updated.cover_image_path);
                self.db.update_app(&updated)
            } else {
                Err("Missing application reference.".to_string())
            }
        } else {
            create_application(
                &self.db,
                &normalized,
                &self.app_dialog.display_name,
                &self.app_dialog.description,
                &self.app_dialog.icon_url,
                &self.app_dialog.cover_image_url,
                &self.app_dialog.accent_color_hex,
                Some(&self.app_dialog.selected_profile_id),
                self.app_dialog.target_folder_id.as_deref(),
            )
            .map(|_| ())
        };

        match res {
            Ok(()) => {
                self.app_dialog.is_open = false;
                self.reload_library();
            }
            Err(e) => {
                CrashLogService::shared().record_error("AppDialog.Save", &e, None, None);
                self.app_dialog.error_message = e;
            }
        }
    }

    pub fn execute_confirmed_action(&mut self) {
        let Some(action) = self.confirm_action.take() else {
            return;
        };
        match action {
            ConfirmAction::ClearBrowserCache => {
                clear_browser_cache();
                self.status_message = "Browser cache cleared.".to_string();
                self.refresh_diagnostics();
            }
            ConfirmAction::ClearCookies => {
                clear_cookies_and_site_data();
                self.status_message = "Cookies and site data cleared.".to_string();
                self.refresh_diagnostics();
            }
            ConfirmAction::ResetProfiles => {
                self.webview.close_all_tabs();
                reset_browser_profiles();
                self.status_message = "All browser profiles reset.".to_string();
                self.refresh_diagnostics();
            }
            ConfirmAction::ResetHomeLayout => {
                if let Err(e) = self.db.reset_home_layout() {
                    CrashLogService::shared().record_error("Settings.ResetLayout", &e, None, None);
                    self.error_message = e;
                } else {
                    self.settings.sort_mode = "Alphabetical".to_string();
                    let _ = self.db.save_settings(&self.settings);
                    self.current_folder_id = None;
                    self.status_message = "Home layout reset.".to_string();
                    self.reload_library();
                }
            }
            ConfirmAction::ClearCrashLogs => {
                CrashLogService::shared().clear();
                self.selected_crash_id = None;
                self.refresh_diagnostics();
                self.status_message = "Crash logs cleared.".to_string();
            }
        }
    }

    pub fn run_cleanup_storage(&mut self) {
        match clean_up_storage(&self.db) {
            Ok(report) => {
                self.status_message = format!(
                    "Cleanup complete: removed {} file(s), freed {} ({} -> {}).",
                    report.files_removed,
                    format_bytes(report.bytes_freed),
                    format_bytes(report.storage_before),
                    format_bytes(report.storage_after)
                );
                self.refresh_diagnostics();
            }
            Err(e) => {
                CrashLogService::shared().record_error("Settings.Cleanup", &e, None, None);
                self.error_message = e;
            }
        }
    }

    pub fn export_workspace(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!(
                "StreamDock_Backup_{}.zip",
                chrono::Local::now().format("%Y%m%d")
            ))
            .add_filter("ZIP Backup", &["zip"])
            .save_file()
        {
            match export_workspace_backup(&self.db, &path) {
                Ok(()) => self.status_message = "Workspace backup exported.".to_string(),
                Err(e) => {
                    CrashLogService::shared().record_error("Settings.ExportBackup", &e, None, None);
                    self.error_message = e;
                }
            }
        }
    }

    pub fn import_app_from_picker(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("StreamDock App", &["streamdockapp", "zip"])
            .pick_file()
        {
            match import_app_package(&self.db, &path) {
                Ok(imported) => {
                    self.status_message = format!("Imported '{}'.", imported.display_name);
                    self.reload_library();
                }
                Err(e) => {
                    CrashLogService::shared().record_error("Home.ImportApp", &e, None, None);
                    self.error_message = e;
                }
            }
        }
    }

    pub fn import_workspace(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("ZIP Backup", &["zip"])
            .pick_file()
        {
            match import_workspace_backup(&self.db, &path) {
                Ok(n) => {
                    self.status_message = format!("Restored {n} application(s) from backup.");
                    self.reload_library();
                    self.refresh_diagnostics();
                }
                Err(e) => {
                    CrashLogService::shared().record_error("Settings.ImportBackup", &e, None, None);
                    self.error_message = e;
                }
            }
        }
    }

    pub fn any_modal_or_overlay_open(&self) -> bool {
        self.app_dialog.is_open
            || self.profile_dialog.is_open
            || self.extensions_dialog_open
            || self.obs_help_dialog_open
            || self.folder_dialog_open
            || self.move_dialog_app.is_some()
            || self.delete_folder_target.is_some()
            || self.delete_app_target.is_some()
            || self.confirm_action.is_some()
            || self
                .webview
                .active_tab()
                .map(|t| t.error_state != BrowserErrorState::None)
                .unwrap_or(false)
    }

    pub fn sorted_apps<'a>(&self, list: Vec<&'a AppModel>) -> Vec<&'a AppModel> {
        sort_apps_by_mode(list, &self.settings.sort_mode)
    }

    pub fn search_ranked_apps(&self, query: &str) -> Vec<AppModel> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.apps.clone();
        }

        let mut ranked: Vec<(u8, AppModel)> = self
            .apps
            .iter()
            .filter_map(|app| {
                let name = app.display_name.to_lowercase();
                let url = app.original_url.to_lowercase();
                let desc = app.description.to_lowercase();
                let rank = if name == q {
                    0
                } else if name.starts_with(&q) {
                    1
                } else if name.contains(&q) {
                    2
                } else if url.contains(&q) {
                    3
                } else if desc.contains(&q) {
                    4
                } else {
                    return None;
                };
                Some((rank, app.clone()))
            })
            .collect();

        ranked.sort_by(|a, b| {
            a.0.cmp(&b.0).then_with(|| {
                a.1.display_name
                    .to_lowercase()
                    .cmp(&b.1.display_name.to_lowercase())
            })
        });
        ranked.into_iter().map(|(_, a)| a).collect()
    }

    pub fn launcher_apps(&self, query: &str) -> Vec<AppModel> {
        if !query.trim().is_empty() {
            return self.search_ranked_apps(query);
        }
        let mut pinned: Vec<AppModel> = self.apps.iter().filter(|a| a.is_pinned).cloned().collect();
        pinned.sort_by_key(|a| a.pinned_order_index.unwrap_or(i32::MAX));
        let mut rest: Vec<AppModel> = self.apps.iter().filter(|a| !a.is_pinned).cloned().collect();
        rest.sort_by(|a, b| {
            b.launch_count
                .cmp(&a.launch_count)
                .then_with(|| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()))
        });
        pinned.extend(rest);
        pinned
    }

    pub fn extension_configs(&self) -> Vec<(String, String, bool, String)> {
        self.extensions
            .iter()
            .map(|e| {
                (
                    e.name.clone(),
                    extension_abs_path(&e.folder_path).to_string_lossy().to_string(),
                    e.is_enabled,
                    e.runtime_id.clone(),
                )
            })
            .collect()
    }

    pub fn apply_extensions_to_open_tabs(&self) {
        self.webview.sync_extensions_on_tabs(&self.extension_configs());
    }

    pub fn extension_ui(&mut self, ext: &BrowserExtensionModel) -> ExtensionManifestUi {
        if let Some(cached) = self.extension_manifest_cache.get(&ext.folder_path) {
            return cached.clone();
        }
        let parsed = read_extension_manifest_ui(&ext.folder_path);
        self.extension_manifest_cache
            .insert(ext.folder_path.clone(), parsed.clone());
        parsed
    }

    pub fn open_extension_action(
        &mut self,
        ctx: &egui::Context,
        ext: &BrowserExtensionModel,
        anchor_rect: Option<egui::Rect>,
        open_in_tab: bool,
    ) {
        if !ext.is_enabled {
            self.extension_dialog_error = format!("Enable '{}' first to use it.", ext.name);
            return;
        }
        let ui_meta = self.extension_ui(ext);
        let runtime_id_opt = self
            .webview
            .runtime_extension_id(&ext.name)
            .map(|s| s.to_string())
            .or_else(|| {
                if !ext.runtime_id.trim().is_empty() {
                    Some(ext.runtime_id.clone())
                } else {
                    None
                }
            });
        let Some(runtime_id) = runtime_id_opt else {
            self.apply_extensions_to_open_tabs();
            self.extension_dialog_error = if self.active_page == ActivePage::Browser {
                format!("'{}' is still loading in WebView2 — try again in a second.", ext.name)
            } else {
                format!("Launch any web app first so '{}' can run in its browser profile.", ext.name)
            };
            return;
        };

        let rel_page = if open_in_tab {
            ui_meta
                .options_path
                .clone()
                .or_else(|| ui_meta.popup_path.clone())
        } else {
            ui_meta
                .popup_path
                .clone()
                .or_else(|| ui_meta.options_path.clone())
        };

        let Some(page) = rel_page else {
            self.extension_dialog_error.clear();
            self.extension_dialog_message =
                format!("'{}' runs automatically on web pages (no popup/settings page).", ext.name);
            if self.active_page == ActivePage::Browser {
                self.toggle_browser_popup(BrowserToolbarPopup::Extensions);
            }
            return;
        };

        let ext_url = format!("chrome-extension://{runtime_id}/{page}");
        self.extension_dialog_error.clear();
        self.close_browser_popup();

        if open_in_tab {
            self.open_browser_new_tab(&ext_url);
        } else {
            let ppp = ctx.pixels_per_point();
            let vr = ctx.input(|i| i.viewport().inner_rect).unwrap_or(ctx.screen_rect());
            let (ax, ay) = if let Some(r) = anchor_rect {
                (
                    ((vr.left() + r.right()) * ppp).round() as i32,
                    ((vr.top() + r.bottom()) * ppp).round() as i32,
                )
            } else {
                (
                    ((vr.right() - 24.0) * ppp).round() as i32,
                    ((vr.top() + 52.0) * ppp).round() as i32,
                )
            };
            if let Err(e) = self
                .webview
                .open_extension_popup(&ext.id, &ext_url, &ext.name, ax, ay, self.is_dark)
            {
                self.extension_dialog_error = e;
            }
        }
    }

    pub fn start_install_extension_from_store(&mut self, store_input: &str) {
        let target = store_input.trim().to_string();
        if target.is_empty() || self.is_installing_extension {
            return;
        }
        self.is_installing_extension = true;
        self.extension_install_stage = "Downloading & extracting extension from store...".to_string();
        self.extension_dialog_error.clear();
        self.extension_dialog_message.clear();

        let (tx, rx) = mpsc::channel();
        self.extension_install_rx = Some(rx);
        std::thread::spawn(move || {
            let res = prepare_extension_from_store_input(&target);
            let _ = tx.send(res);
        });
    }

    pub fn start_install_extension_from_archive_path(&mut self, path: std::path::PathBuf) {
        if self.is_installing_extension {
            return;
        }
        let fname = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("extension package")
            .to_string();
        self.is_installing_extension = true;
        self.extension_install_stage = format!("Unpacking '{fname}' & reading manifest...");
        self.extension_dialog_error.clear();
        self.extension_dialog_message.clear();

        let (tx, rx) = mpsc::channel();
        self.extension_install_rx = Some(rx);
        std::thread::spawn(move || {
            let res = prepare_extension_from_archive(&path);
            let _ = tx.send(res);
        });
    }

    pub fn install_extension_from_folder_picker(&mut self) {
        if self.is_installing_extension {
            return;
        }
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            let fname = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("extension folder")
                .to_string();
            self.is_installing_extension = true;
            self.extension_install_stage = format!("Copying '{fname}' & verifying manifest...");
            self.extension_dialog_error.clear();
            self.extension_dialog_message.clear();

            let (tx, rx) = mpsc::channel();
            self.extension_install_rx = Some(rx);
            std::thread::spawn(move || {
                let res = prepare_extension_from_folder(&path);
                let _ = tx.send(res);
            });
        }
    }

    pub fn install_extension_from_archive_picker(&mut self) {
        if self.is_installing_extension {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Browser Extension (.crx, .zip)", &["crx", "zip"])
            .pick_file()
        {
            self.start_install_extension_from_archive_path(path);
        }
    }

    pub fn toggle_active_streamer_mode(&mut self, ctx: &egui::Context) {
        let currently_on = self.is_active_browser_streamer_mode();
        if currently_on {
            self.settings.global_streamer_mode = false;
            if let Some(app_model) = &self.current_browser_app {
                let mut prof = self.resolve_profile_for_app(app_model);
                if prof.streamer_mode {
                    prof.streamer_mode = false;
                    let _ = self.db.update_profile_settings(&prof);
                }
            }
        } else {
            self.settings.global_streamer_mode = true;
            if let Some(app_model) = &self.current_browser_app {
                let mut prof = self.resolve_profile_for_app(app_model);
                if !prof.streamer_mode {
                    prof.streamer_mode = true;
                    let _ = self.db.update_profile_settings(&prof);
                }
            }
        }
        self.browser_address_open = false;
        self.browser_url_revealed = false;
        self.save_settings(ctx);
        self.reload_library();
        if !currently_on {
            self.trigger_obs_tip_toast();
        } else {
            self.obs_toast_message.clear();
            self.obs_toast_expires_at = None;
        }
    }

    pub fn try_toggle_extension_pin(&mut self, id: &str) {
        let Some(ext) = self.extensions.iter().find(|e| e.id == id).cloned() else {
            return;
        };
        if !ext.is_pinned {
            let cur_pinned = self.extensions.iter().filter(|e| e.is_pinned).count();
            if cur_pinned >= self.max_pinned_extensions {
                self.extension_dialog_message.clear();
                self.extension_dialog_error = format!(
                    "Pin limit reached ({cur_pinned}/{} pinned fit on the toolbar). Unpin another extension first.",
                    self.max_pinned_extensions
                );
                return;
            }
        }
        match self.db.toggle_extension_pin(id, !ext.is_pinned) {
            Ok(()) => {
                self.extension_dialog_error.clear();
                self.reload_library();
            }
            Err(e) => {
                self.extension_dialog_error = e;
            }
        }
    }

    pub fn remove_extension(&mut self, id: &str) {
        self.webview.invalidate_extension_popup(id);
        match self.db.delete_extension(id) {
            Ok(Some(folder)) => {
                delete_extension_files(&folder);
                self.extension_dialog_error.clear();
                self.extension_dialog_message = "Extension removed.".to_string();
                self.reload_library();
                self.apply_extensions_to_open_tabs();
            }
            Ok(None) => self.reload_library(),
            Err(e) => {
                self.extension_dialog_error = e;
            }
        }
    }

    pub fn pick_local_image_for_dialog(&mut self, is_icon: bool) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "webp", "ico"])
            .pick_file()
        {
            let sub = if is_icon { "Icons" } else { "Covers" };
            match cache_local_image(&path, sub) {
                Ok(rel) => {
                    if is_icon {
                        self.app_dialog.icon_url = rel;
                    } else {
                        self.app_dialog.cover_image_url = rel;
                    }
                    self.app_dialog.error_message.clear();
                }
                Err(e) => {
                    self.app_dialog.error_message = e;
                }
            }
        }
    }
}

impl eframe::App for StreamDockApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick_background_tasks(ctx);

        self.max_pinned_extensions = compute_max_pinned_extensions(ctx.screen_rect().width());

        // Mouse extra buttons (Button 4 / XBUTTON1 = Back, Button 5 / XBUTTON2 = Forward)
        let mouse_back = ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Extra1));
        let mouse_fwd = ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Extra2));
        if mouse_back {
            match self.active_page {
                ActivePage::Browser => {
                    if self.active_browser_popup.is_some() {
                        self.close_browser_popup();
                    } else if self.webview.is_extension_popup_visible() {
                        self.webview.hide_active_extension_popup();
                    } else if self.browser_find_open {
                        self.browser_find_open = false;
                        self.webview.clear_find_active();
                    } else if self.browser_address_open {
                        self.browser_address_open = false;
                    } else {
                        self.webview.go_back_active();
                    }
                }
                ActivePage::Settings => {
                    if self.extensions_dialog_open {
                        self.extensions_dialog_open = false;
                    } else {
                        self.active_page = ActivePage::Home;
                    }
                }
                ActivePage::Home => {
                    if self.extensions_dialog_open {
                        self.extensions_dialog_open = false;
                    } else if self.current_folder_id.is_some() {
                        self.current_folder_id = None;
                    }
                }
            }
        } else if mouse_fwd && self.active_page == ActivePage::Browser {
            self.webview.go_forward_active();
        }

        // Smooth ease-out search pill expand/collapse animation driven in the frame loop
        let search_target = if self.home_search_open || !self.search_query.is_empty() {
            1.0_f32
        } else {
            0.0_f32
        };
        if (self.home_search_anim_target - search_target).abs() > 0.001 {
            self.home_search_anim_from = self.home_search_anim;
            self.home_search_anim_target = search_target;
            self.home_search_anim_start = Some(Instant::now());
        }
        if let Some(started) = self.home_search_anim_start {
            let u = (started.elapsed().as_secs_f32() / 0.42_f32).clamp(0.0, 1.0);
            let ease_out = 1.0_f32 - (1.0_f32 - u).powi(3);
            self.home_search_anim = self.home_search_anim_from
                + (self.home_search_anim_target - self.home_search_anim_from) * ease_out;
            if u < 1.0 {
                ctx.request_repaint();
            } else {
                self.home_search_anim = self.home_search_anim_target;
                self.home_search_anim_start = None;
            }
        }
        if let Some(until) = self.home_search_typing_until {
            if Instant::now() >= until {
                self.home_search_typing_until = None;
            } else {
                ctx.request_repaint();
            }
        }

        // Keep borderless monitor fullscreen synchronized when entering/exiting or returning Home
        if self.active_page != ActivePage::Browser {
            self.webview.close_extension_popup();
            if self.is_fullscreen {
                self.set_fullscreen(false);
            }
        }
        if self.is_fullscreen != self.applied_fullscreen {
            self.applied_fullscreen = self.is_fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.is_fullscreen));
        }

        // Keep WebView2 bounds synchronized below top chrome (never hidden for OS-level popup viewports!)
        let mut webview_top_logical = 0.0f32;
        let mut webview_visible = false;

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(ctx.style().visuals.window_fill))
            .show(ctx, |ui| match self.active_page {
                ActivePage::Home => {
                    render_home(self, ui);
                }
                ActivePage::Browser => {
                    webview_top_logical = render_browser(self, ui);
                    webview_visible = !self.any_modal_or_overlay_open();
                }
                ActivePage::Settings => {
                    render_settings(self, ui);
                }
            });

        render_modals(self, ctx);
        render_toast_notifications(self, ctx);

        if self.active_page == ActivePage::Browser {
            webview_visible = !self.any_modal_or_overlay_open();
        }

        // Update WebView2 child bounds in physical pixels
        let ppp = ctx.pixels_per_point();
        let screen = ctx.screen_rect();
        let bounds = RECT {
            left: 0,
            top: (webview_top_logical * ppp).round() as i32,
            right: (screen.width() * ppp).round() as i32,
            bottom: (screen.height() * ppp).round() as i32,
        };
        self.webview
            .sync_visibility_and_bounds(bounds, webview_visible);

        // Continuous repaint when async operations, downloads, extension loading/popups, or fullscreen are active
        if self.is_fullscreen {
            ctx.request_repaint_after(Duration::from_millis(80));
        } else if self.app_dialog.is_loading
            || self.app_dialog.pending_debounce_url.is_some()
            || self.is_installing_extension
            || self.is_updating_filters
            || self.is_checking_updates
            || self.is_updating_app
            || self.extension_activating_until.is_some()
            || self.webview.is_extension_popup_visible()
            || self.webview.has_pending_retries()
            || self.status_expires_at.is_some()
            || self.error_expires_at.is_some()
            || self.obs_toast_expires_at.is_some()
            || self.webview.active_download_count() > 0
            || self
                .webview
                .active_tab()
                .map(|t| t.is_loading)
                .unwrap_or(false)
        {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
}

pub fn normalize_bookmark_match_key(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Ok(u) = url::Url::parse(trimmed) {
        let scheme = u.scheme().to_ascii_lowercase();
        let host = u
            .host_str()
            .map(|h| h.trim_start_matches("www.").to_ascii_lowercase())
            .unwrap_or_default();
        let port = u.port().map(|p| format!(":{p}")).unwrap_or_default();
        let path = u.path().trim_end_matches('/');
        let query = u
            .query()
            .filter(|q| !q.is_empty())
            .map(|q| format!("?{q}"))
            .unwrap_or_default();
        if !host.is_empty() {
            return format!("{scheme}://{host}{port}{path}{query}");
        }
    }
    trimmed.trim_end_matches('/').to_ascii_lowercase()
}

pub fn compute_max_pinned_extensions(window_width: f32) -> usize {
    ((window_width - 888.0) / 34.0).floor().clamp(2.0, 7.0) as usize
}

pub fn sort_apps_by_mode<'a>(mut list: Vec<&'a AppModel>, sort_mode: &str) -> Vec<&'a AppModel> {
    match sort_mode {
        "Alphabetical" => {
            list.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
        }
        "RecentlyUsed" => {
            list.sort_by(|a, b| {
                b.last_launched
                    .cmp(&a.last_launched)
                    .then_with(|| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()))
            });
        }
        "MostUsed" => {
            list.sort_by(|a, b| {
                b.launch_count
                    .cmp(&a.launch_count)
                    .then_with(|| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()))
            });
        }
        "LastAdded" => {
            list.sort_by(|a, b| {
                b.created_date
                    .cmp(&a.created_date)
                    .then_with(|| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()))
            });
        }
        _ => {
            list.sort_by(|a, b| {
                a.order_index
                    .cmp(&b.order_index)
                    .then_with(|| a.created_date.cmp(&b.created_date))
                    .then_with(|| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()))
            });
        }
    }
    list
}

fn sync_toast_timer(
    msg: &mut String,
    last: &mut String,
    expires_at: &mut Option<Instant>,
    now: Instant,
) {
    if msg.is_empty() {
        last.clear();
        *expires_at = None;
    } else if *msg != *last {
        *last = msg.clone();
        *expires_at = Some(now + Duration::from_secs(5));
    } else if let Some(exp) = expires_at {
        if now >= *exp {
            msg.clear();
            last.clear();
            *expires_at = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_app(name: &str, order: i32, launches: i32, created: &str, last: Option<&str>) -> AppModel {
        AppModel {
            id: name.to_string(),
            display_name: name.to_string(),
            original_url: "https://example.com".to_string(),
            resolved_url: "https://example.com".to_string(),
            description: String::new(),
            cover_image_path: String::new(),
            icon_path: String::new(),
            accent_color_hex: String::new(),
            browser_profile_id: None,
            folder_id: None,
            pinned_order_index: None,
            order_index: order,
            sort_order: order,
            created_date: created.to_string(),
            modified_date: created.to_string(),
            launch_count: launches,
            last_launched: last.map(|s| s.to_string()),
            is_favorite: false,
            is_pinned: false,
            is_deleted: false,
            is_custom_icon: false,
            is_custom_cover: false,
            is_custom_accent_color: false,
            last_metadata_refresh: None,
            last_artwork_refresh: None,
        }
    }

    #[test]
    fn sort_modes_order_applications_deterministically() {
        let a = mk_app("YouTube", 2, 10, "2026-01-01T00:00:00Z", Some("2026-01-05T00:00:00Z"));
        let b = mk_app("Discord", 0, 2, "2026-01-03T00:00:00Z", None);
        let c = mk_app("Google", 1, 25, "2026-01-02T00:00:00Z", Some("2026-01-04T00:00:00Z"));

        let names = |mode: &str| -> Vec<String> {
            sort_apps_by_mode(vec![&a, &b, &c], mode)
                .into_iter()
                .map(|x| x.display_name.clone())
                .collect()
        };

        assert_eq!(names("Manual"), vec!["Discord", "Google", "YouTube"]);
        assert_eq!(names("Alphabetical"), vec!["Discord", "Google", "YouTube"]);
        assert_eq!(names("MostUsed"), vec!["Google", "YouTube", "Discord"]);
        assert_eq!(names("RecentlyUsed"), vec!["YouTube", "Google", "Discord"]);
        assert_eq!(names("LastAdded"), vec!["Discord", "Google", "YouTube"]);

        assert_eq!(compute_max_pinned_extensions(900.0), 2);
        assert_eq!(compute_max_pinned_extensions(1020.0), 3);
        assert_eq!(compute_max_pinned_extensions(1280.0), 7);

        assert_eq!(
            normalize_bookmark_match_key("https://www.Google.com/"),
            normalize_bookmark_match_key("https://google.com")
        );
        assert_ne!(
            normalize_bookmark_match_key("https://www.youtube.com/watch?v=abc"),
            normalize_bookmark_match_key("https://youtube.com/")
        );

        let t0 = Instant::now();
        let mut msg = "Copied all crash logs.".to_string();
        let mut last = String::new();
        let mut exp = None;
        sync_toast_timer(&mut msg, &mut last, &mut exp, t0);
        assert!(!msg.is_empty());
        assert!(exp.is_some());
        sync_toast_timer(&mut msg, &mut last, &mut exp, t0 + Duration::from_secs(4));
        assert!(!msg.is_empty());
        sync_toast_timer(&mut msg, &mut last, &mut exp, t0 + Duration::from_secs(5));
        assert!(msg.is_empty());
        assert!(exp.is_none());
    }
}

fn extract_hwnd(cc: &eframe::CreationContext<'_>) -> Option<HWND> {
    let handle = cc.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(win32) => Some(HWND(win32.hwnd.get() as *mut _)),
        _ => None,
    }
}

fn load_texture_from_file(
    ctx: &egui::Context,
    path: &Path,
    cache_key: &str,
) -> Option<egui::TextureHandle> {
    let bytes = std::fs::read(path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(cache_key, color_image, egui::TextureOptions::LINEAR))
}
