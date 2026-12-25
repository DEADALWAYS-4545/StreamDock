use std::fs;
use std::path::PathBuf;

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::crash_log::{streamdock_base_dir, CrashLogService};
use crate::models::{
    AppModel, AppSettings, BookmarkModel, BrowserExtensionModel, BrowserProfileModel,
    FilterListModel, FolderModel, MetadataCacheModel,
};

pub struct Database {
    db_path: PathBuf,
}

impl Database {
    pub fn open_default() -> Result<Self, String> {
        let db_dir = streamdock_base_dir().join("Database");
        fs::create_dir_all(&db_dir).map_err(|e| format!("Failed to create Database dir: {e}"))?;
        let db_path = db_dir.join("streamdock.db");
        Self::open_at(db_path)
    }

    pub fn open_at(db_path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create db parent dir: {e}"))?;
        }
        let db = Self { db_path };
        db.init_schema()?;
        Ok(db)
    }

    pub fn db_dir(&self) -> PathBuf {
        self.db_path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| streamdock_base_dir().join("Database"))
    }

    fn connect(&self) -> Result<Connection, String> {
        let conn = Connection::open(&self.db_path)
            .map_err(|e| format!("SQLite open failed: {e}"))?;
        let _ = conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;");
        Ok(conn)
    }

    fn init_schema(&self) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS BrowserProfiles (
                Id TEXT PRIMARY KEY NOT NULL,
                Name TEXT NOT NULL UNIQUE,
                ProfilePath TEXT NOT NULL,
                CreatedDate TEXT NOT NULL,
                ModifiedDate TEXT NOT NULL,
                LastUsed TEXT NULL,
                StorageUsage INTEGER NOT NULL DEFAULT 0,
                IsDefault INTEGER NOT NULL DEFAULT 0,
                StreamerMode INTEGER NOT NULL DEFAULT 1,
                DisableAutofill INTEGER NOT NULL DEFAULT 1,
                AcceptLanguage TEXT NOT NULL DEFAULT 'en-US',
                TimezoneOverride TEXT NOT NULL DEFAULT '',
                ProxyType TEXT NOT NULL DEFAULT 'None',
                ProxyHost TEXT NOT NULL DEFAULT '',
                ProxyPort TEXT NOT NULL DEFAULT '',
                ProxyUsername TEXT NOT NULL DEFAULT '',
                ProxyPassword TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS Folders (
                Id TEXT PRIMARY KEY NOT NULL,
                Name TEXT NOT NULL,
                OrderIndex INTEGER NOT NULL DEFAULT 0,
                CreatedDate TEXT NOT NULL,
                ModifiedDate TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS Applications (
                Id TEXT PRIMARY KEY NOT NULL,
                DisplayName TEXT NOT NULL,
                OriginalUrl TEXT NOT NULL,
                ResolvedUrl TEXT NOT NULL,
                Description TEXT NOT NULL DEFAULT '',
                CoverImagePath TEXT NOT NULL DEFAULT '',
                IconPath TEXT NOT NULL DEFAULT '',
                AccentColorHex TEXT NOT NULL DEFAULT '',
                BrowserProfileId TEXT NULL REFERENCES BrowserProfiles(Id) ON DELETE SET NULL,
                FolderId TEXT NULL REFERENCES Folders(Id) ON DELETE SET NULL,
                PinnedOrderIndex INTEGER NULL,
                OrderIndex INTEGER NOT NULL DEFAULT 0,
                SortOrder INTEGER NOT NULL DEFAULT 0,
                CreatedDate TEXT NOT NULL,
                ModifiedDate TEXT NOT NULL,
                LaunchCount INTEGER NOT NULL DEFAULT 0,
                LastLaunched TEXT NULL,
                IsFavorite INTEGER NOT NULL DEFAULT 0,
                IsPinned INTEGER NOT NULL DEFAULT 0,
                IsDeleted INTEGER NOT NULL DEFAULT 0,
                IsCustomIcon INTEGER NOT NULL DEFAULT 0,
                IsCustomCover INTEGER NOT NULL DEFAULT 0,
                IsCustomAccentColor INTEGER NOT NULL DEFAULT 0,
                LastMetadataRefresh TEXT NULL,
                LastArtworkRefresh TEXT NULL
            );

            CREATE TABLE IF NOT EXISTS MetadataCache (
                Id TEXT PRIMARY KEY NOT NULL,
                ApplicationId TEXT NOT NULL UNIQUE REFERENCES Applications(Id) ON DELETE CASCADE,
                DiscoveredTitle TEXT NOT NULL DEFAULT '',
                DiscoveredDescription TEXT NOT NULL DEFAULT '',
                DiscoveredCoverImagePath TEXT NOT NULL DEFAULT '',
                DiscoveredIconPath TEXT NOT NULL DEFAULT '',
                DiscoveredAccentColorHex TEXT NOT NULL DEFAULT '',
                DiscoveryDate TEXT NOT NULL,
                MetadataVersion INTEGER NOT NULL DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS BrowserExtensions (
                Id TEXT PRIMARY KEY NOT NULL,
                Name TEXT NOT NULL,
                Version TEXT NOT NULL DEFAULT '1.0',
                Description TEXT NOT NULL DEFAULT '',
                FolderPath TEXT NOT NULL,
                IsEnabled INTEGER NOT NULL DEFAULT 1,
                CreatedDate TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS Bookmarks (
                Id TEXT PRIMARY KEY NOT NULL,
                Title TEXT NOT NULL,
                Url TEXT NOT NULL,
                FolderName TEXT NOT NULL DEFAULT 'General',
                AppId TEXT NULL,
                CreatedDate TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS BookmarkFolders (
                Name TEXT PRIMARY KEY NOT NULL
            );
            INSERT OR IGNORE INTO BookmarkFolders (Name) VALUES ('General');

            CREATE TABLE IF NOT EXISTS FilterLists (
                Id TEXT PRIMARY KEY NOT NULL,
                Name TEXT NOT NULL,
                Url TEXT NOT NULL UNIQUE,
                IsEnabled INTEGER NOT NULL DEFAULT 1,
                IsBuiltin INTEGER NOT NULL DEFAULT 0,
                RuleCount INTEGER NOT NULL DEFAULT 0,
                LastUpdated TEXT NULL,
                LastError TEXT NOT NULL DEFAULT ''
            );
            INSERT OR IGNORE INTO FilterLists (Id, Name, Url, IsEnabled, IsBuiltin) VALUES
                ('pgl', 'Peter Lowe Ad & Tracking Servers', 'https://pgl.yoyo.org/adservers/serverlist.php?hostformat=hosts&showintro=0&mimetype=plaintext', 1, 1),
                ('hagezi-light', 'HaGeZi Multi Light (Ads & Trackers)', 'https://raw.githubusercontent.com/hagezi/dns-blocklists/main/adblock/light.txt', 1, 1),
                ('easylist', 'EasyList (Web Ad Domains)', 'https://easylist.to/easylist/easylist.txt', 1, 1),
                ('easyprivacy', 'EasyPrivacy (Trackers & Analytics)', 'https://easylist.to/easylist/easyprivacy.txt', 0, 1),
                ('fanboy-annoyance', 'Fanboy Annoyance List', 'https://secure.fanboy.co.nz/fanboy-annoyance.txt', 0, 1);
            UPDATE FilterLists
                SET Url = 'https://raw.githubusercontent.com/hagezi/dns-blocklists/main/adblock/light.txt',
                    LastError = ''
                WHERE Id = 'hagezi-light' AND Url LIKE '%jsdelivr%';

            CREATE TABLE IF NOT EXISTS Settings (
                Id TEXT PRIMARY KEY NOT NULL,
                Category TEXT NOT NULL,
                Key TEXT NOT NULL,
                Value TEXT NOT NULL,
                ValueType TEXT NOT NULL,
                Description TEXT NOT NULL DEFAULT '',
                UNIQUE(Category, Key)
            );
            ",
        )
        .map_err(|e| {
            CrashLogService::shared().record_crash(
                "Database.InitSchema",
                &format!("SQLite schema migration failed: {e}"),
                Some("SqliteError"),
                None,
            );
            format!("Schema initialization failed: {e}")
        })?;

        // Idempotent column migrations for existing databases
        let profile_cols: Vec<(&str, &str)> = vec![
            ("StreamerMode", "INTEGER NOT NULL DEFAULT 1"),
            ("DisableAutofill", "INTEGER NOT NULL DEFAULT 1"),
            ("AcceptLanguage", "TEXT NOT NULL DEFAULT 'en-US'"),
            ("TimezoneOverride", "TEXT NOT NULL DEFAULT ''"),
            ("ProxyType", "TEXT NOT NULL DEFAULT 'None'"),
            ("ProxyHost", "TEXT NOT NULL DEFAULT ''"),
            ("ProxyPort", "TEXT NOT NULL DEFAULT ''"),
            ("ProxyUsername", "TEXT NOT NULL DEFAULT ''"),
            ("ProxyPassword", "TEXT NOT NULL DEFAULT ''"),
        ];
        let mut existing_cols = std::collections::HashSet::new();
        if let Ok(mut stmt) = conn.prepare("PRAGMA table_info(BrowserProfiles)") {
            if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(1)) {
                for c in rows.flatten() {
                    existing_cols.insert(c.to_lowercase());
                }
            }
        }
        for (col, def) in profile_cols {
            if !existing_cols.contains(&col.to_lowercase()) {
                let sql = format!("ALTER TABLE BrowserProfiles ADD COLUMN {col} {def}");
                conn.execute_batch(&sql)
                    .map_err(|e| format!("Migrate BrowserProfiles.{col} failed: {e}"))?;
            }
        }

        let mut ext_cols = std::collections::HashSet::new();
        if let Ok(mut stmt) = conn.prepare("PRAGMA table_info(BrowserExtensions)") {
            if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(1)) {
                for c in rows.flatten() {
                    ext_cols.insert(c.to_lowercase());
                }
            }
        }
        if !ext_cols.contains("runtimeid") {
            conn.execute_batch(
                "ALTER TABLE BrowserExtensions ADD COLUMN RuntimeId TEXT NOT NULL DEFAULT ''",
            )
            .map_err(|e| format!("Migrate BrowserExtensions.RuntimeId failed: {e}"))?;
        }
        if !ext_cols.contains("ispinned") {
            conn.execute_batch(
                "ALTER TABLE BrowserExtensions ADD COLUMN IsPinned INTEGER NOT NULL DEFAULT 1",
            )
            .map_err(|e| format!("Migrate BrowserExtensions.IsPinned failed: {e}"))?;
        }

        let mut bm_cols = std::collections::HashSet::new();
        if let Ok(mut stmt) = conn.prepare("PRAGMA table_info(Bookmarks)") {
            if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(1)) {
                for c in rows.flatten() {
                    bm_cols.insert(c.to_lowercase());
                }
            }
        }
        if !bm_cols.contains("foldername") {
            conn.execute_batch(
                "ALTER TABLE Bookmarks ADD COLUMN FolderName TEXT NOT NULL DEFAULT 'General'",
            )
            .map_err(|e| format!("Migrate Bookmarks.FolderName failed: {e}"))?;
        }
        Ok(())
    }

    pub fn get_all_apps(&self) -> Result<Vec<AppModel>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT Id, DisplayName, OriginalUrl, ResolvedUrl, Description, CoverImagePath, IconPath,
                        AccentColorHex, BrowserProfileId, FolderId, PinnedOrderIndex, OrderIndex, SortOrder,
                        CreatedDate, ModifiedDate, LaunchCount, LastLaunched, IsFavorite, IsPinned, IsDeleted,
                        IsCustomIcon, IsCustomCover, IsCustomAccentColor, LastMetadataRefresh, LastArtworkRefresh
                 FROM Applications
                 WHERE IsDeleted = 0
                 ORDER BY OrderIndex ASC, Id ASC",
            )
            .map_err(|e| format!("Query prepare failed: {e}"))?;

        let rows = stmt
            .query_map([], map_app_row)
            .map_err(|e| format!("Query apps failed: {e}"))?;

        let mut list = Vec::new();
        for row in rows {
            list.push(row.map_err(|e| format!("Row decode failed: {e}"))?);
        }
        Ok(list)
    }

    #[cfg(test)]
    pub fn get_app_by_id(&self, id: &str) -> Result<Option<AppModel>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT Id, DisplayName, OriginalUrl, ResolvedUrl, Description, CoverImagePath, IconPath,
                        AccentColorHex, BrowserProfileId, FolderId, PinnedOrderIndex, OrderIndex, SortOrder,
                        CreatedDate, ModifiedDate, LaunchCount, LastLaunched, IsFavorite, IsPinned, IsDeleted,
                        IsCustomIcon, IsCustomCover, IsCustomAccentColor, LastMetadataRefresh, LastArtworkRefresh
                 FROM Applications
                 WHERE lower(Id) = lower(?1)",
            )
            .map_err(|e| format!("Query prepare failed: {e}"))?;

        stmt.query_row(params![id], map_app_row)
            .optional()
            .map_err(|e| format!("Query app failed: {e}"))
    }

    pub fn add_app(&self, app: &AppModel) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO Applications (
                Id, DisplayName, OriginalUrl, ResolvedUrl, Description, CoverImagePath, IconPath,
                AccentColorHex, BrowserProfileId, FolderId, PinnedOrderIndex, OrderIndex, SortOrder,
                CreatedDate, ModifiedDate, LaunchCount, LastLaunched, IsFavorite, IsPinned, IsDeleted,
                IsCustomIcon, IsCustomCover, IsCustomAccentColor, LastMetadataRefresh, LastArtworkRefresh
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7,
                ?8, ?9, ?10, ?11, ?12, ?13,
                ?14, ?15, ?16, ?17, ?18, ?19, ?20,
                ?21, ?22, ?23, ?24, ?25
            )",
            params![
                app.id,
                app.display_name,
                app.original_url,
                app.resolved_url,
                app.description,
                app.cover_image_path,
                app.icon_path,
                app.accent_color_hex,
                app.browser_profile_id,
                app.folder_id,
                app.pinned_order_index,
                app.order_index,
                app.sort_order,
                app.created_date,
                app.modified_date,
                app.launch_count,
                app.last_launched,
                app.is_favorite as i32,
                app.is_pinned as i32,
                app.is_deleted as i32,
                app.is_custom_icon as i32,
                app.is_custom_cover as i32,
                app.is_custom_accent_color as i32,
                app.last_metadata_refresh,
                app.last_artwork_refresh,
            ],
        )
        .map_err(|e| format!("Insert app failed: {e}"))?;
        Ok(())
    }

    pub fn update_app(&self, app: &AppModel) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "UPDATE Applications SET
                DisplayName = ?2,
                OriginalUrl = ?3,
                ResolvedUrl = ?4,
                Description = ?5,
                CoverImagePath = ?6,
                IconPath = ?7,
                AccentColorHex = ?8,
                BrowserProfileId = ?9,
                FolderId = ?10,
                PinnedOrderIndex = ?11,
                OrderIndex = ?12,
                ModifiedDate = ?13,
                LaunchCount = ?14,
                LastLaunched = ?15,
                IsPinned = ?16,
                IsCustomIcon = ?17,
                IsCustomCover = ?18,
                IsCustomAccentColor = ?19,
                LastMetadataRefresh = ?20,
                LastArtworkRefresh = ?21
             WHERE lower(Id) = lower(?1)",
            params![
                app.id,
                app.display_name,
                app.original_url,
                app.resolved_url,
                app.description,
                app.cover_image_path,
                app.icon_path,
                app.accent_color_hex,
                app.browser_profile_id,
                app.folder_id,
                app.pinned_order_index,
                app.order_index,
                app.modified_date,
                app.launch_count,
                app.last_launched,
                app.is_pinned as i32,
                app.is_custom_icon as i32,
                app.is_custom_cover as i32,
                app.is_custom_accent_color as i32,
                app.last_metadata_refresh,
                app.last_artwork_refresh,
            ],
        )
        .map_err(|e| format!("Update app failed: {e}"))?;
        Ok(())
    }

    pub fn soft_delete_app(&self, id: &str) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "UPDATE Applications SET IsDeleted = 1, ModifiedDate = ?2 WHERE lower(Id) = lower(?1)",
            params![id, Utc::now().to_rfc3339()],
        )
        .map_err(|e| format!("Soft delete app failed: {e}"))?;
        Ok(())
    }

    pub fn record_launch(&self, id: &str) -> Result<(), String> {
        let conn = self.connect()?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE Applications SET LastLaunched = ?2, LaunchCount = LaunchCount + 1 WHERE lower(Id) = lower(?1)",
            params![id, now],
        )
        .map_err(|e| format!("Record launch failed: {e}"))?;
        Ok(())
    }

    pub fn toggle_pin_app(&self, id: &str, pin: bool) -> Result<(), String> {
        let conn = self.connect()?;
        let now = Utc::now().to_rfc3339();
        if pin {
            let max_idx: Option<i32> = conn
                .query_row(
                    "SELECT MAX(PinnedOrderIndex) FROM Applications WHERE IsDeleted = 0",
                    [],
                    |r| r.get(0),
                )
                .unwrap_or(None);
            let next_idx = max_idx.map(|m| m + 1).unwrap_or(0);
            conn.execute(
                "UPDATE Applications SET IsPinned = 1, PinnedOrderIndex = ?2, ModifiedDate = ?3 WHERE lower(Id) = lower(?1)",
                params![id, next_idx, now],
            )
            .map_err(|e| format!("Pin app failed: {e}"))?;
        } else {
            conn.execute(
                "UPDATE Applications SET IsPinned = 0, PinnedOrderIndex = NULL, ModifiedDate = ?2 WHERE lower(Id) = lower(?1)",
                params![id, now],
            )
            .map_err(|e| format!("Unpin app failed: {e}"))?;
        }
        Ok(())
    }

    pub fn get_folders_with_apps(&self) -> Result<Vec<FolderModel>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT Id, Name, OrderIndex, CreatedDate, ModifiedDate
                 FROM Folders
                 ORDER BY OrderIndex ASC, Id ASC",
            )
            .map_err(|e| format!("Query folders failed: {e}"))?;

        let rows = stmt
            .query_map([], |r| {
                Ok(FolderModel {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    order_index: r.get(2)?,
                    created_date: r.get(3)?,
                    modified_date: r.get(4)?,
                    apps: Vec::new(),
                })
            })
            .map_err(|e| format!("Map folders failed: {e}"))?;

        let mut folders = Vec::new();
        for row in rows {
            folders.push(row.map_err(|e| format!("Folder row error: {e}"))?);
        }

        let all_apps = self.get_all_apps()?;
        for folder in &mut folders {
            folder.apps = all_apps
                .iter()
                .filter(|a| {
                    a.folder_id
                        .as_ref()
                        .map(|fid| fid.eq_ignore_ascii_case(&folder.id))
                        .unwrap_or(false)
                })
                .cloned()
                .collect();
        }
        Ok(folders)
    }

    pub fn create_folder(&self, name: &str) -> Result<FolderModel, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("Folder name cannot be empty.".to_string());
        }
        let conn = self.connect()?;
        let existing: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM Folders WHERE lower(Name) = lower(?1)",
                params![trimmed],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if existing > 0 {
            return Err(format!("A folder named '{trimmed}' already exists."));
        }

        let max_order: Option<i32> = conn
            .query_row("SELECT MAX(OrderIndex) FROM Folders", [], |r| r.get(0))
            .unwrap_or(None);
        let now = Utc::now().to_rfc3339();
        let folder = FolderModel {
            id: Uuid::new_v4().to_string(),
            name: trimmed.to_string(),
            order_index: max_order.map(|m| m + 1).unwrap_or(0),
            created_date: now.clone(),
            modified_date: now,
            apps: Vec::new(),
        };
        conn.execute(
            "INSERT INTO Folders (Id, Name, OrderIndex, CreatedDate, ModifiedDate) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![folder.id, folder.name, folder.order_index, folder.created_date, folder.modified_date],
        )
        .map_err(|e| format!("Insert folder failed: {e}"))?;
        Ok(folder)
    }

    pub fn rename_folder(&self, folder_id: &str, new_name: &str) -> Result<(), String> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return Err("Folder name cannot be empty.".to_string());
        }
        let conn = self.connect()?;
        let dup: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM Folders WHERE lower(Name) = lower(?1) AND lower(Id) != lower(?2)",
                params![trimmed, folder_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if dup > 0 {
            return Err(format!("A folder named '{trimmed}' already exists."));
        }
        conn.execute(
            "UPDATE Folders SET Name = ?2, ModifiedDate = ?3 WHERE lower(Id) = lower(?1)",
            params![folder_id, trimmed, Utc::now().to_rfc3339()],
        )
        .map_err(|e| format!("Rename folder failed: {e}"))?;
        Ok(())
    }

    pub fn delete_folder(&self, folder_id: &str, delete_contents: bool) -> Result<(), String> {
        let mut conn = self.connect()?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("Begin tx failed: {e}"))?;
        let now = Utc::now().to_rfc3339();
        if delete_contents {
            tx.execute(
                "UPDATE Applications SET IsDeleted = 1, ModifiedDate = ?2 WHERE lower(FolderId) = lower(?1)",
                params![folder_id, now],
            )
            .map_err(|e| format!("Soft-delete folder apps failed: {e}"))?;
        } else {
            tx.execute(
                "UPDATE Applications SET FolderId = NULL, ModifiedDate = ?2 WHERE lower(FolderId) = lower(?1)",
                params![folder_id, now],
            )
            .map_err(|e| format!("Move folder apps to root failed: {e}"))?;
        }
        tx.execute(
            "DELETE FROM Folders WHERE lower(Id) = lower(?1)",
            params![folder_id],
        )
        .map_err(|e| format!("Delete folder failed: {e}"))?;
        tx.commit().map_err(|e| format!("Commit failed: {e}"))?;
        Ok(())
    }

    pub fn move_app_to_folder(&self, app_id: &str, folder_id: Option<&str>) -> Result<(), String> {
        let conn = self.connect()?;
        let next_order: i32 = match folder_id {
            Some(fid) if !fid.is_empty() => conn
                .query_row(
                    "SELECT COALESCE(MAX(OrderIndex), -1) + 1 FROM Applications WHERE IsDeleted = 0 AND lower(FolderId) = lower(?1)",
                    params![fid],
                    |r| r.get(0),
                )
                .unwrap_or(0),
            _ => conn
                .query_row(
                    "SELECT COALESCE(MAX(OrderIndex), -1) + 1 FROM Applications WHERE IsDeleted = 0 AND FolderId IS NULL",
                    [],
                    |r| r.get(0),
                )
                .unwrap_or(0),
        };

        let target = folder_id.filter(|s| !s.is_empty());
        conn.execute(
            "UPDATE Applications SET FolderId = ?2, OrderIndex = ?3, ModifiedDate = ?4 WHERE lower(Id) = lower(?1)",
            params![app_id, target, next_order, Utc::now().to_rfc3339()],
        )
        .map_err(|e| format!("Move app failed: {e}"))?;
        Ok(())
    }

    pub fn get_all_profiles(&self) -> Result<Vec<BrowserProfileModel>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT Id, Name, ProfilePath, CreatedDate, ModifiedDate, LastUsed, StorageUsage, IsDefault,
                        StreamerMode, DisableAutofill, AcceptLanguage, TimezoneOverride,
                        ProxyType, ProxyHost, ProxyPort, ProxyUsername, ProxyPassword
                 FROM BrowserProfiles
                 ORDER BY IsDefault DESC, Name ASC",
            )
            .map_err(|e| format!("Prepare profiles failed: {e}"))?;
        let rows = stmt
            .query_map([], |r| {
                let is_def: i32 = r.get(7)?;
                let streamer: i32 = r.get(8)?;
                let no_autofill: i32 = r.get(9)?;
                Ok(BrowserProfileModel {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    profile_path: r.get(2)?,
                    created_date: r.get(3)?,
                    modified_date: r.get(4)?,
                    last_used: r.get(5)?,
                    storage_usage: r.get(6)?,
                    is_default: is_def != 0,
                    streamer_mode: streamer != 0,
                    disable_autofill_and_passwords: no_autofill != 0,
                    accept_language: r.get(10)?,
                    timezone_override: r.get(11)?,
                    proxy_type: r.get(12)?,
                    proxy_host: r.get(13)?,
                    proxy_port: r.get(14)?,
                    proxy_username: r.get(15)?,
                    proxy_password: r.get(16)?,
                })
            })
            .map_err(|e| format!("Query profiles failed: {e}"))?;

        let mut list = Vec::new();
        for row in rows {
            list.push(row.map_err(|e| format!("Profile row error: {e}"))?);
        }
        Ok(list)
    }

    pub fn get_or_create_default_profile(&self) -> Result<BrowserProfileModel, String> {
        let profiles = self.get_all_profiles()?;
        if let Some(def) = profiles.iter().find(|p| p.is_default) {
            return Ok(def.clone());
        }
        if let Some(first) = profiles.first() {
            return Ok(first.clone());
        }

        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let profile = BrowserProfileModel {
            id: id.clone(),
            name: "Default".to_string(),
            profile_path: id.clone(),
            created_date: now.clone(),
            modified_date: now,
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
        };
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO BrowserProfiles (
                Id, Name, ProfilePath, CreatedDate, ModifiedDate, LastUsed, StorageUsage, IsDefault,
                StreamerMode, DisableAutofill, AcceptLanguage, TimezoneOverride,
                ProxyType, ProxyHost, ProxyPort, ProxyUsername, ProxyPassword
             ) VALUES (?1, ?2, ?3, ?4, ?5, NULL, 0, 1, 1, 1, 'en-US', '', 'None', '', '', '', '')",
            params![profile.id, profile.name, profile.profile_path, profile.created_date, profile.modified_date],
        )
        .map_err(|e| format!("Create default profile failed: {e}"))?;

        let dir = streamdock_base_dir()
            .join("Profiles")
            .join(&profile.profile_path);
        let _ = fs::create_dir_all(dir);
        Ok(profile)
    }

    pub fn create_profile(&self, name: &str) -> Result<BrowserProfileModel, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("Profile name cannot be empty.".to_string());
        }
        let conn = self.connect()?;
        let dup: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM BrowserProfiles WHERE lower(Name) = lower(?1)",
                params![trimmed],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if dup > 0 {
            return Err(format!("A profile named '{trimmed}' already exists."));
        }
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let profile = BrowserProfileModel {
            id: id.clone(),
            name: trimmed.to_string(),
            profile_path: id.clone(),
            created_date: now.clone(),
            modified_date: now,
            last_used: None,
            storage_usage: 0,
            is_default: false,
            streamer_mode: true,
            disable_autofill_and_passwords: true,
            accept_language: "en-US".to_string(),
            timezone_override: String::new(),
            proxy_type: "None".to_string(),
            proxy_host: String::new(),
            proxy_port: String::new(),
            proxy_username: String::new(),
            proxy_password: String::new(),
        };
        conn.execute(
            "INSERT INTO BrowserProfiles (
                Id, Name, ProfilePath, CreatedDate, ModifiedDate, LastUsed, StorageUsage, IsDefault,
                StreamerMode, DisableAutofill, AcceptLanguage, TimezoneOverride,
                ProxyType, ProxyHost, ProxyPort, ProxyUsername, ProxyPassword
             ) VALUES (?1, ?2, ?3, ?4, ?5, NULL, 0, 0, 1, 1, 'en-US', '', 'None', '', '', '', '')",
            params![profile.id, profile.name, profile.profile_path, profile.created_date, profile.modified_date],
        )
        .map_err(|e| format!("Insert profile failed: {e}"))?;
        let _ = fs::create_dir_all(
            streamdock_base_dir()
                .join("Profiles")
                .join(&profile.profile_path),
        );
        Ok(profile)
    }

    pub fn update_profile_settings(&self, profile: &BrowserProfileModel) -> Result<(), String> {
        let trimmed_name = profile.name.trim();
        if trimmed_name.is_empty() {
            return Err("Profile name cannot be empty.".to_string());
        }
        let conn = self.connect()?;
        let dup: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM BrowserProfiles WHERE lower(Name) = lower(?1) AND lower(Id) != lower(?2)",
                params![trimmed_name, profile.id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if dup > 0 {
            return Err(format!("A profile named '{trimmed_name}' already exists."));
        }
        let lang = profile.effective_language();
        let proxy_type = match profile.proxy_type.trim() {
            "HTTP" => "HTTP",
            "SOCKS5" => "SOCKS5",
            _ => "None",
        };
        conn.execute(
            "UPDATE BrowserProfiles SET
                Name = ?2,
                ModifiedDate = ?3,
                StreamerMode = ?4,
                DisableAutofill = ?5,
                AcceptLanguage = ?6,
                TimezoneOverride = ?7,
                ProxyType = ?8,
                ProxyHost = ?9,
                ProxyPort = ?10,
                ProxyUsername = ?11,
                ProxyPassword = ?12
             WHERE lower(Id) = lower(?1)",
            params![
                profile.id,
                trimmed_name,
                Utc::now().to_rfc3339(),
                profile.streamer_mode as i32,
                profile.disable_autofill_and_passwords as i32,
                lang,
                profile.timezone_override.trim(),
                proxy_type,
                profile.proxy_host.trim(),
                profile.proxy_port.trim(),
                profile.proxy_username.trim(),
                profile.proxy_password.clone(),
            ],
        )
        .map_err(|e| format!("Update profile settings failed: {e}"))?;
        Ok(())
    }

    pub fn rename_profile(&self, profile_id: &str, new_name: &str) -> Result<(), String> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return Err("Profile name cannot be empty.".to_string());
        }
        let conn = self.connect()?;
        let dup: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM BrowserProfiles WHERE lower(Name) = lower(?1) AND lower(Id) != lower(?2)",
                params![trimmed, profile_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if dup > 0 {
            return Err(format!("A profile named '{trimmed}' already exists."));
        }
        conn.execute(
            "UPDATE BrowserProfiles SET Name = ?2, ModifiedDate = ?3 WHERE lower(Id) = lower(?1)",
            params![profile_id, trimmed, Utc::now().to_rfc3339()],
        )
        .map_err(|e| format!("Rename profile failed: {e}"))?;
        Ok(())
    }

    pub fn duplicate_profile(
        &self,
        source_profile: &BrowserProfileModel,
        new_name: &str,
    ) -> Result<BrowserProfileModel, String> {
        let mut created = self.create_profile(new_name)?;
        created.streamer_mode = source_profile.streamer_mode;
        created.disable_autofill_and_passwords = source_profile.disable_autofill_and_passwords;
        created.accept_language = source_profile.accept_language.clone();
        created.timezone_override = source_profile.timezone_override.clone();
        created.proxy_type = source_profile.proxy_type.clone();
        created.proxy_host = source_profile.proxy_host.clone();
        created.proxy_port = source_profile.proxy_port.clone();
        created.proxy_username = source_profile.proxy_username.clone();
        created.proxy_password = source_profile.proxy_password.clone();
        let _ = self.update_profile_settings(&created);
        let src_dir = streamdock_base_dir()
            .join("Profiles")
            .join(&source_profile.profile_path);
        let dst_dir = streamdock_base_dir()
            .join("Profiles")
            .join(&created.profile_path);
        if src_dir.exists() {
            let _ = copy_dir_recursive(&src_dir, &dst_dir);
        }
        Ok(created)
    }

    pub fn delete_profile(&self, profile_id: &str) -> Result<(), String> {
        let conn = self.connect()?;
        let linked = self.linked_app_count(profile_id)?;
        if linked > 0 {
            return Err(format!(
                "Cannot delete profile because it is used by {linked} application(s)."
            ));
        }
        let profile_path: Option<String> = conn
            .query_row(
                "SELECT ProfilePath FROM BrowserProfiles WHERE lower(Id) = lower(?1) AND IsDefault = 0",
                params![profile_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| format!("Lookup profile failed: {e}"))?;

        let Some(path) = profile_path else {
            return Err("Cannot delete the default or missing profile.".to_string());
        };

        conn.execute(
            "DELETE FROM BrowserProfiles WHERE lower(Id) = lower(?1)",
            params![profile_id],
        )
        .map_err(|e| format!("Delete profile failed: {e}"))?;

        let dir = streamdock_base_dir().join("Profiles").join(path);
        if dir.exists() {
            let _ = fs::remove_dir_all(dir);
        }
        Ok(())
    }

    pub fn linked_app_count(&self, profile_id: &str) -> Result<i64, String> {
        let conn = self.connect()?;
        conn.query_row(
            "SELECT COUNT(*) FROM Applications WHERE IsDeleted = 0 AND lower(BrowserProfileId) = lower(?1)",
            params![profile_id],
            |r| r.get(0),
        )
        .map_err(|e| format!("Count linked apps failed: {e}"))
    }

    pub fn get_metadata_cache(&self, app_id: &str) -> Result<Option<MetadataCacheModel>, String> {
        let conn = self.connect()?;
        conn.query_row(
            "SELECT Id, ApplicationId, DiscoveredTitle, DiscoveredDescription,
                    DiscoveredCoverImagePath, DiscoveredIconPath, DiscoveredAccentColorHex,
                    DiscoveryDate, MetadataVersion
             FROM MetadataCache
             WHERE lower(ApplicationId) = lower(?1)",
            params![app_id],
            |r| {
                Ok(MetadataCacheModel {
                    id: r.get(0)?,
                    application_id: r.get(1)?,
                    discovered_title: r.get(2)?,
                    discovered_description: r.get(3)?,
                    discovered_cover_image_path: r.get(4)?,
                    discovered_icon_path: r.get(5)?,
                    discovered_accent_color_hex: r.get(6)?,
                    discovery_date: r.get(7)?,
                    metadata_version: r.get(8)?,
                })
            },
        )
        .optional()
        .map_err(|e| format!("Query metadata cache failed: {e}"))
    }

    pub fn upsert_metadata_cache(&self, cache: &MetadataCacheModel) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO MetadataCache (
                Id, ApplicationId, DiscoveredTitle, DiscoveredDescription,
                DiscoveredCoverImagePath, DiscoveredIconPath, DiscoveredAccentColorHex,
                DiscoveryDate, MetadataVersion
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            ON CONFLICT(ApplicationId) DO UPDATE SET
                DiscoveredTitle = excluded.DiscoveredTitle,
                DiscoveredDescription = excluded.DiscoveredDescription,
                DiscoveredCoverImagePath = excluded.DiscoveredCoverImagePath,
                DiscoveredIconPath = excluded.DiscoveredIconPath,
                DiscoveredAccentColorHex = excluded.DiscoveredAccentColorHex,
                DiscoveryDate = excluded.DiscoveryDate,
                MetadataVersion = excluded.MetadataVersion",
            params![
                cache.id,
                cache.application_id,
                cache.discovered_title,
                cache.discovered_description,
                cache.discovered_cover_image_path,
                cache.discovered_icon_path,
                cache.discovered_accent_color_hex,
                cache.discovery_date,
                cache.metadata_version,
            ],
        )
        .map_err(|e| format!("Upsert metadata cache failed: {e}"))?;
        Ok(())
    }

    pub fn get_settings(&self) -> AppSettings {
        let mut settings = AppSettings::default();
        let Ok(conn) = self.connect() else {
            return settings;
        };
        let Ok(mut stmt) = conn.prepare("SELECT Category, Key, Value FROM Settings") else {
            return settings;
        };
        let Ok(rows) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        }) else {
            return settings;
        };

        for row in rows.flatten() {
            let (cat, key, val) = row;
            match (cat.as_str(), key.as_str()) {
                ("General", "Theme") => settings.theme = val,
                ("Home", "ShowSearchBar") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.show_search_bar = b;
                    }
                }
                ("Home", "ShowRecentlyUsed") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.show_recently_used = b;
                    }
                }
                ("Home", "RecentlyUsedLimit") => {
                    if let Ok(n) = val.parse::<i32>() {
                        if n > 0 {
                            settings.recently_used_limit = n;
                        }
                    }
                }
                ("Home", "ShowPinnedApps") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.show_pinned_apps = b;
                    }
                }
                ("Home", "ShowAppNames") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.show_app_names = b;
                    }
                }
                ("Home", "CardSize") => settings.card_size = val,
                ("Home", "SortMode") => settings.sort_mode = val,
                ("Browser", "DefaultZoomLevel") => {
                    if let Ok(z) = val.parse::<f64>() {
                        if (0.25..=3.0).contains(&z) {
                            settings.default_zoom_level = z;
                        }
                    }
                }
                ("Browser", "SearchEngine") => settings.search_engine = val,
                ("Browser", "HardwareAcceleration") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.hardware_acceleration = b;
                    }
                }
                ("Developer", "EnableDebugLogging") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.enable_debug_logging = b;
                    }
                }
                ("Privacy", "GlobalStreamerMode") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.global_streamer_mode = b;
                    }
                }
                ("Privacy", "ShowObsStreamerToast") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.show_obs_streamer_toast = b;
                    }
                }
                ("Privacy", "MapsLocationMode") => {
                    if !val.is_empty() {
                        settings.maps_location_mode = val;
                    }
                }
                ("Privacy", "MapsCustomCoords") => {
                    settings.maps_custom_coords = val;
                }
                ("Shields", "Enabled") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.shields_enabled = b;
                    }
                }
                ("Shields", "Level") => {
                    if !val.is_empty() {
                        settings.shields_level = val;
                    }
                }
                ("Shields", "CosmeticFiltering") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.shields_cosmetic_filtering = b;
                    }
                }
                ("Shields", "StripTrackingParams") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.shields_strip_tracking_params = b;
                    }
                }
                ("Shields", "BlockAnnoyances") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.shields_block_annoyances = b;
                    }
                }
                ("Shields", "AllowlistedHosts") => {
                    settings.shields_allowlisted_hosts = val;
                }
                ("Shields", "CustomBlockHosts") => {
                    settings.shields_custom_block_hosts = val;
                }
                ("Shields", "AutoUpdateLists") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.shields_auto_update_lists = b;
                    }
                }
                ("Shields", "UpdateIntervalHours") => {
                    if let Ok(h) = val.parse::<i32>() {
                        settings.shields_update_interval_hours = h.clamp(1, 720);
                    }
                }
                ("Updates", "CheckOnStartup") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.updater_check_on_startup = b;
                    }
                }
                ("Updates", "IncludeBeta") => {
                    if let Ok(b) = val.parse::<bool>() {
                        settings.updater_include_beta = b;
                    }
                }
                _ => {}
            }
        }
        settings
    }

    pub fn save_settings(&self, s: &AppSettings) -> Result<(), String> {
        let mut conn = self.connect()?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("Settings tx failed: {e}"))?;
        let pairs: [(&str, &str, String, &str); 27] = [
            ("General", "Theme", s.theme.clone(), "string"),
            ("Home", "ShowSearchBar", s.show_search_bar.to_string(), "bool"),
            ("Home", "ShowRecentlyUsed", s.show_recently_used.to_string(), "bool"),
            ("Home", "RecentlyUsedLimit", s.recently_used_limit.to_string(), "int"),
            ("Home", "ShowPinnedApps", s.show_pinned_apps.to_string(), "bool"),
            ("Home", "ShowAppNames", s.show_app_names.to_string(), "bool"),
            ("Home", "CardSize", s.card_size.clone(), "string"),
            ("Home", "SortMode", s.sort_mode.clone(), "string"),
            ("Browser", "DefaultZoomLevel", s.default_zoom_level.to_string(), "double"),
            ("Browser", "SearchEngine", s.search_engine.clone(), "string"),
            ("Browser", "HardwareAcceleration", s.hardware_acceleration.to_string(), "bool"),
            ("Developer", "EnableDebugLogging", s.enable_debug_logging.to_string(), "bool"),
            ("Privacy", "GlobalStreamerMode", s.global_streamer_mode.to_string(), "bool"),
            ("Privacy", "ShowObsStreamerToast", s.show_obs_streamer_toast.to_string(), "bool"),
            ("Privacy", "MapsLocationMode", s.maps_location_mode.clone(), "string"),
            ("Privacy", "MapsCustomCoords", s.maps_custom_coords.clone(), "string"),
            ("Shields", "Enabled", s.shields_enabled.to_string(), "bool"),
            ("Shields", "Level", s.shields_level.clone(), "string"),
            ("Shields", "CosmeticFiltering", s.shields_cosmetic_filtering.to_string(), "bool"),
            ("Shields", "StripTrackingParams", s.shields_strip_tracking_params.to_string(), "bool"),
            ("Shields", "BlockAnnoyances", s.shields_block_annoyances.to_string(), "bool"),
            ("Shields", "AllowlistedHosts", s.shields_allowlisted_hosts.clone(), "string"),
            ("Shields", "CustomBlockHosts", s.shields_custom_block_hosts.clone(), "string"),
            ("Shields", "AutoUpdateLists", s.shields_auto_update_lists.to_string(), "bool"),
            ("Shields", "UpdateIntervalHours", s.shields_update_interval_hours.to_string(), "int"),
            ("Updates", "CheckOnStartup", s.updater_check_on_startup.to_string(), "bool"),
            ("Updates", "IncludeBeta", s.updater_include_beta.to_string(), "bool"),
        ];

        for (cat, key, val, vtype) in pairs {
            tx.execute(
                "INSERT INTO Settings (Id, Category, Key, Value, ValueType, Description)
                 VALUES (?1, ?2, ?3, ?4, ?5, '')
                 ON CONFLICT(Category, Key) DO UPDATE SET Value = excluded.Value",
                params![Uuid::new_v4().to_string(), cat, key, val, vtype],
            )
            .map_err(|e| format!("Save setting {key} failed: {e}"))?;
        }
        tx.commit().map_err(|e| format!("Settings commit failed: {e}"))?;
        Ok(())
    }

    pub fn reset_home_layout(&self) -> Result<(), String> {
        let mut apps = self.get_all_apps()?;
        apps.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
        let mut conn = self.connect()?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("Reset layout tx failed: {e}"))?;
        for (i, app) in apps.iter().enumerate() {
            tx.execute(
                "UPDATE Applications SET FolderId = NULL, OrderIndex = ?2 WHERE lower(Id) = lower(?1)",
                params![app.id, i as i32],
            )
            .map_err(|e| format!("Reset order failed: {e}"))?;
        }
        tx.execute("DELETE FROM Folders", [])
            .map_err(|e| format!("Clear folders failed: {e}"))?;
        tx.commit().map_err(|e| format!("Commit failed: {e}"))?;
        Ok(())
    }

    pub fn update_app_orders(&self, ordered_ids: &[String]) -> Result<(), String> {
        let mut conn = self.connect()?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("Reorder tx failed: {e}"))?;
        for (i, id) in ordered_ids.iter().enumerate() {
            tx.execute(
                "UPDATE Applications SET OrderIndex = ?2, SortOrder = ?2 WHERE lower(Id) = lower(?1)",
                params![id, i as i32],
            )
            .map_err(|e| format!("Update app order failed: {e}"))?;
        }
        tx.commit().map_err(|e| format!("Commit failed: {e}"))?;
        Ok(())
    }

    pub fn vacuum_and_cleanup_db(&self) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute_batch(
            "DELETE FROM MetadataCache WHERE ApplicationId IN (SELECT Id FROM Applications WHERE IsDeleted = 1);
             VACUUM;",
        )
        .map_err(|e| format!("DB vacuum failed: {e}"))?;
        Ok(())
    }

    pub fn get_all_filter_lists(&self) -> Result<Vec<FilterListModel>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT Id, Name, Url, IsEnabled, IsBuiltin, RuleCount, LastUpdated, LastError
                 FROM FilterLists
                 ORDER BY IsBuiltin DESC, Name ASC",
            )
            .map_err(|e| format!("Prepare filter lists failed: {e}"))?;
        let rows = stmt
            .query_map([], |r| {
                let en: i32 = r.get(3)?;
                let bi: i32 = r.get(4)?;
                let rc: i64 = r.get(5)?;
                Ok(FilterListModel {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    url: r.get(2)?,
                    is_enabled: en != 0,
                    is_builtin: bi != 0,
                    rule_count: rc.max(0) as usize,
                    last_updated: r.get(6)?,
                    last_error: r.get(7)?,
                })
            })
            .map_err(|e| format!("Query filter lists failed: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("FilterList row error: {e}"))?);
        }
        Ok(out)
    }

    pub fn add_custom_filter_list(&self, name: &str, url: &str) -> Result<FilterListModel, String> {
        let id = format!("custom-{}", Uuid::new_v4());
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO FilterLists (Id, Name, Url, IsEnabled, IsBuiltin, RuleCount, LastUpdated, LastError)
             VALUES (?1, ?2, ?3, 1, 0, 0, NULL, '')",
            params![id, name.trim(), url.trim()],
        )
        .map_err(|e| format!("Failed to add filter list: {e}"))?;
        Ok(FilterListModel {
            id,
            name: name.trim().to_string(),
            url: url.trim().to_string(),
            is_enabled: true,
            is_builtin: false,
            rule_count: 0,
            last_updated: None,
            last_error: String::new(),
        })
    }

    pub fn set_filter_list_enabled(&self, id: &str, enabled: bool) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "UPDATE FilterLists SET IsEnabled = ?2 WHERE Id = ?1",
            params![id, i32::from(enabled)],
        )
        .map_err(|e| format!("Toggle filter list failed: {e}"))?;
        Ok(())
    }

    pub fn update_filter_list_sync_status(
        &self,
        id: &str,
        rule_count: usize,
        last_updated: Option<&str>,
        last_error: &str,
    ) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "UPDATE FilterLists
             SET RuleCount = ?2,
                 LastUpdated = COALESCE(?3, LastUpdated),
                 LastError = ?4
             WHERE Id = ?1",
            params![id, rule_count as i64, last_updated, last_error],
        )
        .map_err(|e| format!("Update filter list status failed: {e}"))?;
        Ok(())
    }

    pub fn delete_filter_list(&self, id: &str) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "DELETE FROM FilterLists WHERE Id = ?1 AND IsBuiltin = 0",
            params![id],
        )
        .map_err(|e| format!("Delete filter list failed: {e}"))?;
        Ok(())
    }

    pub fn get_all_extensions(&self) -> Result<Vec<BrowserExtensionModel>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT Id, Name, Version, Description, FolderPath, IsEnabled, CreatedDate, RuntimeId, IsPinned
                 FROM BrowserExtensions
                 ORDER BY IsPinned DESC, Name ASC",
            )
            .map_err(|e| format!("Prepare extensions failed: {e}"))?;
        let rows = stmt
            .query_map([], |r| {
                let enabled: i32 = r.get(5)?;
                let pinned: i32 = r.get(8)?;
                Ok(BrowserExtensionModel {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    version: r.get(2)?,
                    description: r.get(3)?,
                    folder_path: r.get(4)?,
                    is_enabled: enabled != 0,
                    created_date: r.get(6)?,
                    runtime_id: r.get(7)?,
                    is_pinned: pinned != 0,
                })
            })
            .map_err(|e| format!("Query extensions failed: {e}"))?;

        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("Extension row error: {e}"))?);
        }
        Ok(out)
    }

    pub fn add_extension(&self, ext: &BrowserExtensionModel) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO BrowserExtensions (Id, Name, Version, Description, FolderPath, IsEnabled, CreatedDate, RuntimeId, IsPinned)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                ext.id,
                ext.name,
                ext.version,
                ext.description,
                ext.folder_path,
                ext.is_enabled as i32,
                ext.created_date,
                ext.runtime_id,
                ext.is_pinned as i32,
            ],
        )
        .map_err(|e| format!("Insert extension failed: {e}"))?;
        Ok(())
    }

    pub fn toggle_extension_pin(&self, id: &str, pinned: bool) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "UPDATE BrowserExtensions SET IsPinned = ?2 WHERE lower(Id) = lower(?1)",
            params![id, pinned as i32],
        )
        .map_err(|e| format!("Toggle extension pin failed: {e}"))?;
        Ok(())
    }

    pub fn update_extension_runtime_id(
        &self,
        id: &str,
        runtime_id: &str,
    ) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "UPDATE BrowserExtensions SET RuntimeId = ?2 WHERE lower(Id) = lower(?1)",
            params![id, runtime_id],
        )
        .map_err(|e| format!("Update extension runtime id failed: {e}"))?;
        Ok(())
    }

    pub fn toggle_extension(&self, id: &str, enabled: bool) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "UPDATE BrowserExtensions SET IsEnabled = ?2 WHERE lower(Id) = lower(?1)",
            params![id, enabled as i32],
        )
        .map_err(|e| format!("Toggle extension failed: {e}"))?;
        Ok(())
    }

    pub fn delete_extension(&self, id: &str) -> Result<Option<String>, String> {
        let conn = self.connect()?;
        let folder: Option<String> = conn
            .query_row(
                "SELECT FolderPath FROM BrowserExtensions WHERE lower(Id) = lower(?1)",
                params![id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| format!("Lookup extension failed: {e}"))?;
        conn.execute(
            "DELETE FROM BrowserExtensions WHERE lower(Id) = lower(?1)",
            params![id],
        )
        .map_err(|e| format!("Delete extension failed: {e}"))?;
        Ok(folder)
    }

    pub fn get_all_bookmarks(&self) -> Result<Vec<BookmarkModel>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT Id, Title, Url, FolderName, AppId, CreatedDate
                 FROM Bookmarks
                 ORDER BY FolderName ASC, CreatedDate DESC, Title ASC",
            )
            .map_err(|e| format!("Query bookmarks prepare failed: {e}"))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(BookmarkModel {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    url: r.get(2)?,
                    folder_name: r.get(3)?,
                    app_id: r.get(4)?,
                    created_date: r.get(5)?,
                })
            })
            .map_err(|e| format!("Query bookmarks failed: {e}"))?;
        let mut list = Vec::new();
        for row in rows {
            list.push(row.map_err(|e| format!("Bookmark row decode failed: {e}"))?);
        }
        Ok(list)
    }

    pub fn add_bookmark(&self, bm: &BookmarkModel) -> Result<(), String> {
        let folder = if bm.folder_name.trim().is_empty() {
            "General"
        } else {
            bm.folder_name.trim()
        };
        let conn = self.connect()?;
        let _ = conn.execute(
            "INSERT OR IGNORE INTO BookmarkFolders (Name) VALUES (?1)",
            params![folder],
        );
        conn.execute(
            "DELETE FROM Bookmarks WHERE lower(rtrim(Url, '/')) = lower(rtrim(?1, '/'))",
            params![bm.url],
        )
        .map_err(|e| format!("Deduplicate bookmark failed: {e}"))?;
        conn.execute(
            "INSERT INTO Bookmarks (Id, Title, Url, FolderName, AppId, CreatedDate)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![bm.id, bm.title, bm.url, folder, bm.app_id, bm.created_date],
        )
        .map_err(|e| format!("Insert bookmark failed: {e}"))?;
        Ok(())
    }

    pub fn update_bookmark(&self, id: &str, title: &str, folder_name: &str) -> Result<(), String> {
        let folder = if folder_name.trim().is_empty() {
            "General"
        } else {
            folder_name.trim()
        };
        let conn = self.connect()?;
        let _ = conn.execute(
            "INSERT OR IGNORE INTO BookmarkFolders (Name) VALUES (?1)",
            params![folder],
        );
        conn.execute(
            "UPDATE Bookmarks SET Title = ?2, FolderName = ?3 WHERE lower(Id) = lower(?1)",
            params![id, title.trim(), folder],
        )
        .map_err(|e| format!("Update bookmark failed: {e}"))?;
        Ok(())
    }

    pub fn get_bookmark_folders(&self) -> Result<Vec<String>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT Name FROM BookmarkFolders
                 UNION
                 SELECT DISTINCT FolderName FROM Bookmarks WHERE trim(FolderName) <> ''
                 ORDER BY 1 ASC",
            )
            .map_err(|e| format!("Query bookmark folders failed: {e}"))?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| format!("Read bookmark folders failed: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            if let Ok(name) = row {
                if !name.trim().is_empty() {
                    out.push(name);
                }
            }
        }
        if !out.iter().any(|f| f.eq_ignore_ascii_case("General")) {
            out.insert(0, "General".to_string());
        }
        Ok(out)
    }

    pub fn add_bookmark_folder(&self, name: &str) -> Result<(), String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("Bookmark folder name cannot be empty.".to_string());
        }
        let conn = self.connect()?;
        conn.execute(
            "INSERT OR IGNORE INTO BookmarkFolders (Name) VALUES (?1)",
            params![trimmed],
        )
        .map_err(|e| format!("Add bookmark folder failed: {e}"))?;
        Ok(())
    }

    pub fn delete_bookmark_folder(&self, name: &str) -> Result<(), String> {
        let trimmed = name.trim();
        if trimmed.eq_ignore_ascii_case("General") {
            return Err("The default General folder cannot be deleted.".to_string());
        }
        let conn = self.connect()?;
        conn.execute(
            "UPDATE Bookmarks SET FolderName = 'General' WHERE lower(FolderName) = lower(?1)",
            params![trimmed],
        )
        .map_err(|e| format!("Reassign bookmarks on folder delete failed: {e}"))?;
        conn.execute(
            "DELETE FROM BookmarkFolders WHERE lower(Name) = lower(?1)",
            params![trimmed],
        )
        .map_err(|e| format!("Delete bookmark folder failed: {e}"))?;
        Ok(())
    }

    pub fn delete_bookmark(&self, id: &str) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "DELETE FROM Bookmarks WHERE lower(Id) = lower(?1)",
            params![id],
        )
        .map_err(|e| format!("Delete bookmark failed: {e}"))?;
        Ok(())
    }

    pub fn delete_bookmark_by_url(&self, url: &str) -> Result<bool, String> {
        let conn = self.connect()?;
        let affected = conn
            .execute(
                "DELETE FROM Bookmarks WHERE lower(rtrim(Url, '/')) = lower(rtrim(?1, '/'))",
                params![url],
            )
            .map_err(|e| format!("Delete bookmark by URL failed: {e}"))?;
        Ok(affected > 0)
    }
}

fn map_app_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<AppModel> {
    let is_fav: i32 = r.get(17)?;
    let is_pin: i32 = r.get(18)?;
    let is_del: i32 = r.get(19)?;
    let is_ci: i32 = r.get(20)?;
    let is_cc: i32 = r.get(21)?;
    let is_ca: i32 = r.get(22)?;
    Ok(AppModel {
        id: r.get(0)?,
        display_name: r.get(1)?,
        original_url: r.get(2)?,
        resolved_url: r.get(3)?,
        description: r.get(4)?,
        cover_image_path: r.get(5)?,
        icon_path: r.get(6)?,
        accent_color_hex: r.get(7)?,
        browser_profile_id: r.get(8)?,
        folder_id: r.get(9)?,
        pinned_order_index: r.get(10)?,
        order_index: r.get(11)?,
        sort_order: r.get(12)?,
        created_date: r.get(13)?,
        modified_date: r.get(14)?,
        launch_count: r.get(15)?,
        last_launched: r.get(16)?,
        is_favorite: is_fav != 0,
        is_pinned: is_pin != 0,
        is_deleted: is_del != 0,
        is_custom_icon: is_ci != 0,
        is_custom_cover: is_cc != 0,
        is_custom_accent_color: is_ca != 0,
        last_metadata_refresh: r.get(23)?,
        last_artwork_refresh: r.get(24)?,
    })
}

fn copy_dir_recursive(src: &PathBuf, dst: &PathBuf) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target)?;
        } else {
            let _ = fs::copy(&path, &target);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_app(name: &str, url: &str) -> AppModel {
        let now = Utc::now().to_rfc3339();
        AppModel {
            id: Uuid::new_v4().to_string(),
            display_name: name.to_string(),
            original_url: url.to_string(),
            resolved_url: url.to_string(),
            description: String::new(),
            cover_image_path: String::new(),
            icon_path: String::new(),
            accent_color_hex: String::new(),
            browser_profile_id: None,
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
        }
    }

    #[test]
    fn sqlite_crud_folders_profiles_and_settings_roundtrip() {
        let temp_dir = std::env::temp_dir().join(format!("sd_db_test_{}", Uuid::new_v4()));
        let db_path = temp_dir.join("streamdock.db");
        let db = Database::open_at(db_path).expect("open temp sqlite db");

        let mut default_profile = db.get_or_create_default_profile().expect("default profile");
        assert!(default_profile.is_default);
        assert!(default_profile.streamer_mode);
        assert!(default_profile.disable_autofill_and_passwords);
        assert_eq!(default_profile.accept_language, "en-US");
        assert_eq!(default_profile.proxy_type, "None");

        default_profile.accept_language = "en-GB".to_string();
        default_profile.timezone_override = "UTC".to_string();
        default_profile.proxy_type = "SOCKS5".to_string();
        default_profile.proxy_host = "127.0.0.1".to_string();
        default_profile.proxy_port = "1080".to_string();
        default_profile.proxy_username = "streamuser".to_string();
        db.update_profile_settings(&default_profile).expect("update privacy");
        let reloaded_prof = db
            .get_all_profiles()
            .expect("list profiles")
            .into_iter()
            .find(|p| p.id == default_profile.id)
            .expect("found profile");
        assert_eq!(reloaded_prof.accept_language, "en-GB");
        assert_eq!(reloaded_prof.timezone_override, "UTC");
        assert_eq!(reloaded_prof.proxy_server_arg().as_deref(), Some("socks5://127.0.0.1:1080"));
        assert_eq!(reloaded_prof.proxy_username, "streamuser");

        let folder = db.create_folder("Work").expect("create folder");
        assert_eq!(folder.name, "Work");

        let mut app = sample_app("YouTube", "https://youtube.com");
        app.folder_id = Some(folder.id.clone());
        app.is_pinned = true;
        db.add_app(&app).expect("add app");

        let loaded = db.get_all_apps().expect("list active apps");
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].display_name, "YouTube");
        assert!(loaded[0].is_pinned);
        assert_eq!(loaded[0].folder_id.as_deref(), Some(folder.id.as_str()));

        db.record_launch(&app.id).expect("record launch");
        let reloaded = db.get_app_by_id(&app.id).expect("get app").expect("exists");
        assert_eq!(reloaded.launch_count, 1);

        db.toggle_pin_app(&app.id, false).expect("unpin");
        let unpinned = db.get_app_by_id(&app.id).expect("get app").expect("exists");
        assert!(!unpinned.is_pinned);

        db.update_app_orders(&[app.id.clone()]).expect("update app orders");
        let ordered = db.get_app_by_id(&app.id).expect("get app").expect("exists");
        assert_eq!(ordered.order_index, 0);

        db.soft_delete_app(&app.id).expect("soft delete");
        assert_eq!(db.get_all_apps().expect("active").len(), 0);

        let mut settings = AppSettings::default();
        assert!(settings.global_streamer_mode);
        assert!(settings.show_obs_streamer_toast);
        assert!(settings.hardware_acceleration);
        assert!(settings.shields_auto_update_lists);
        assert_eq!(settings.shields_update_interval_hours, 24);
        assert_eq!(settings.maps_location_mode, "WorldView");
        settings.theme = "Light".to_string();
        settings.search_engine = "DuckDuckGo".to_string();
        settings.hardware_acceleration = false;
        settings.global_streamer_mode = false;
        settings.show_obs_streamer_toast = false;
        settings.shields_auto_update_lists = false;
        settings.shields_update_interval_hours = 72;
        settings.maps_location_mode = "Custom".to_string();
        settings.maps_custom_coords = "40.7128,-74.0060,11".to_string();
        db.save_settings(&settings).expect("save settings");
        let loaded_settings = db.get_settings();
        assert_eq!(loaded_settings.theme, "Light");
        assert_eq!(loaded_settings.search_engine, "DuckDuckGo");
        assert!(!loaded_settings.hardware_acceleration);
        assert!(!loaded_settings.global_streamer_mode);
        assert!(!loaded_settings.show_obs_streamer_toast);
        assert!(!loaded_settings.shields_auto_update_lists);
        assert_eq!(loaded_settings.shields_update_interval_hours, 72);
        assert_eq!(loaded_settings.maps_location_mode, "Custom");
        assert_eq!(loaded_settings.maps_custom_coords, "40.7128,-74.0060,11");

        // Filter lists seeded defaults + custom CRUD
        let builtin_lists = db.get_all_filter_lists().expect("filter lists");
        assert!(builtin_lists.len() >= 5);
        let custom = db
            .add_custom_filter_list("My Custom List", "https://example.com/list.txt")
            .expect("add custom filter");
        db.set_filter_list_enabled(&custom.id, false)
            .expect("toggle filter");
        db.update_filter_list_sync_status(&custom.id, 42, Some("2026-12-26T00:00:00Z"), "")
            .expect("sync status");
        let reloaded_lists = db.get_all_filter_lists().expect("reload filter lists");
        let found = reloaded_lists
            .iter()
            .find(|l| l.id == custom.id)
            .expect("custom filter present");
        assert!(!found.is_enabled);
        assert_eq!(found.rule_count, 42);
        db.delete_filter_list(&custom.id).expect("delete custom filter");

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn sqlite_extensions_crud_roundtrip() {
        let temp_dir = std::env::temp_dir().join(format!("sd_ext_db_{}", Uuid::new_v4()));
        let db = Database::open_at(temp_dir.join("streamdock.db")).expect("open temp db");
        let ext = BrowserExtensionModel {
            id: Uuid::new_v4().to_string(),
            name: "uBlock Test".to_string(),
            version: "1.55.0".to_string(),
            description: "Ad blocker".to_string(),
            folder_path: "ext-1".to_string(),
            is_enabled: true,
            created_date: Utc::now().to_rfc3339(),
            runtime_id: String::new(),
            is_pinned: true,
        };
        db.add_extension(&ext).expect("add extension");
        db.update_extension_runtime_id(&ext.id, "abcdefghijklmnopabcdefghijklmnop")
            .expect("update runtime id");
        db.toggle_extension_pin(&ext.id, false).expect("unpin ext");
        let list = db.get_all_extensions().expect("list extensions");
        assert_eq!(list.len(), 1);
        assert!(list[0].is_enabled);
        assert!(!list[0].is_pinned);
        assert_eq!(list[0].runtime_id, "abcdefghijklmnopabcdefghijklmnop");
        db.toggle_extension(&ext.id, false).expect("disable ext");
        let list2 = db.get_all_extensions().expect("list extensions");
        assert!(!list2[0].is_enabled);
        let removed_folder = db.delete_extension(&ext.id).expect("delete ext");
        assert_eq!(removed_folder.as_deref(), Some("ext-1"));
        assert!(db.get_all_extensions().expect("empty").is_empty());
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn sqlite_bookmarks_crud_roundtrip() {
        let temp_dir = std::env::temp_dir().join(format!("sd_bm_db_{}", Uuid::new_v4()));
        let db = Database::open_at(temp_dir.join("streamdock.db")).expect("open temp db");
        let bm = BookmarkModel {
            id: Uuid::new_v4().to_string(),
            title: "Rust Docs".to_string(),
            url: "https://doc.rust-lang.org/".to_string(),
            folder_name: "Docs".to_string(),
            app_id: None,
            created_date: Utc::now().to_rfc3339(),
        };
        db.add_bookmark(&bm).expect("add bookmark");
        let all = db.get_all_bookmarks().expect("list bookmarks");
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].title, "Rust Docs");
        assert_eq!(all[0].folder_name, "Docs");

        let folders = db.get_bookmark_folders().expect("folders");
        assert!(folders.contains(&"General".to_string()));
        assert!(folders.contains(&"Docs".to_string()));

        db.update_bookmark(&bm.id, "Rust Book", "Reference")
            .expect("update bookmark folder");
        let after_update = db.get_all_bookmarks().expect("list");
        assert_eq!(after_update[0].title, "Rust Book");
        assert_eq!(after_update[0].folder_name, "Reference");

        db.delete_bookmark_folder("Reference")
            .expect("delete folder reassigns to General");
        let reassigned = db.get_all_bookmarks().expect("list");
        assert_eq!(reassigned[0].folder_name, "General");

        let removed = db
            .delete_bookmark_by_url("https://doc.rust-lang.org")
            .expect("delete by url");
        assert!(removed);
        assert!(db.get_all_bookmarks().expect("empty").is_empty());
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
