using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.EntityFrameworkCore;
using StreamDock.Data;
using StreamDock.Models;
using StreamDock.Repositories;

namespace StreamDock.Services
{
    public class SettingsService : ISettingsService
    {
        private readonly ISettingRepository _settingRepository;
        private readonly IAppRepository _appRepository;
        private readonly IMetadataCacheRepository _metadataCacheRepository;
        private readonly IDbContextFactory<AppDbContext> _contextFactory;
        
        private readonly string _baseDirectory;
        private readonly string _databaseDirectory;
        private readonly string _cacheDirectory;
        private readonly string _profilesDirectory;
        private readonly string _logsFile;

        public SettingsService(
            ISettingRepository settingRepository, 
            IAppRepository appRepository,
            IMetadataCacheRepository metadataCacheRepository,
            IDbContextFactory<AppDbContext> contextFactory)
        {
            _settingRepository = settingRepository;
            _appRepository = appRepository;
            _metadataCacheRepository = metadataCacheRepository;
            _contextFactory = contextFactory;

            _baseDirectory = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "StreamDock");
            _databaseDirectory = Path.Combine(_baseDirectory, "Database");
            _cacheDirectory = Path.Combine(_baseDirectory, "Cache");
            _profilesDirectory = Path.Combine(_baseDirectory, "Profiles");
            _logsFile = Path.Combine(_baseDirectory, "debug.log");
        }

        public async Task<AppSettingsModel> GetSettingsAsync(CancellationToken cancellationToken = default)
        {
            var settings = new AppSettingsModel();
            
            var allSettings = await _settingRepository.GetByCategoryAsync("General", cancellationToken);
            var browserSettings = await _settingRepository.GetByCategoryAsync("Browser", cancellationToken);
            var devSettings = await _settingRepository.GetByCategoryAsync("Developer", cancellationToken);

            var themeSetting = allSettings.FirstOrDefault(s => s.Key == "Theme");
            if (themeSetting != null) settings.Theme = themeSetting.Value;

            var startupSetting = allSettings.FirstOrDefault(s => s.Key == "LaunchOnStartup");
            if (startupSetting != null && bool.TryParse(startupSetting.Value, out bool launch)) settings.LaunchOnStartup = launch;

            var zoomSetting = browserSettings.FirstOrDefault(s => s.Key == "DefaultZoomLevel");
            if (zoomSetting != null && double.TryParse(zoomSetting.Value, out double zoom)) settings.DefaultZoomLevel = zoom;

            var logSetting = devSettings.FirstOrDefault(s => s.Key == "EnableDebugLogging");
            if (logSetting != null && bool.TryParse(logSetting.Value, out bool log)) settings.EnableDebugLogging = log;

            return settings;
        }

        public async Task SaveSettingsAsync(AppSettingsModel settings, CancellationToken cancellationToken = default)
        {
            await SaveSettingAsync("General", "Theme", settings.Theme, "string", cancellationToken);
            await SaveSettingAsync("General", "LaunchOnStartup", settings.LaunchOnStartup.ToString(), "bool", cancellationToken);
            await SaveSettingAsync("Browser", "DefaultZoomLevel", settings.DefaultZoomLevel.ToString(), "double", cancellationToken);
            await SaveSettingAsync("Developer", "EnableDebugLogging", settings.EnableDebugLogging.ToString(), "bool", cancellationToken);
        }

        private async Task SaveSettingAsync(string category, string key, string value, string type, CancellationToken cancellationToken)
        {
            var setting = await _settingRepository.GetByKeyAsync(category, key, cancellationToken);
            if (setting == null)
            {
                setting = new SettingModel
                {
                    Id = Guid.NewGuid(),
                    Category = category,
                    Key = key,
                    Value = value,
                    ValueType = type
                };
            }
            else
            {
                setting.Value = value;
            }
            await _settingRepository.AddOrUpdateAsync(setting, cancellationToken);
        }

        public long GetDatabaseSize() => GetDirectorySize(_databaseDirectory);
        public long GetImageCacheSize() => GetDirectorySize(_cacheDirectory);
        
        public long GetMetadataCacheSize()
        {
            // For now, metadata size is just the SQLite rows, so we can consider it negligible on disk outside of the DB size itself.
            // But if we want to measure it, we could return 0 or do a custom query. We'll return 0 to keep it simple, as the DB size covers it.
            return 0;
        }

        public long GetBrowserProfilesSize() => GetDirectorySize(_profilesDirectory);
        
        public long GetTotalStorageSize()
        {
            return GetDatabaseSize() + GetImageCacheSize() + GetBrowserProfilesSize() + GetFileSize(_logsFile);
        }

        public async Task<CleanupReport> CleanUpStorageAsync(CancellationToken cancellationToken = default)
        {
            var report = new CleanupReport();
            
            long dbBefore = GetDatabaseSize();
            long cacheBefore = GetImageCacheSize();
            long profilesBefore = GetBrowserProfilesSize();
            long logsBefore = GetFileSize(_logsFile);
            report.StorageBefore = dbBefore + cacheBefore + profilesBefore + logsBefore;

            // 1 & 2: Remove unused/orphaned image cache files
            var activeApps = await _appRepository.GetAllAsync(false, cancellationToken);
            var validPaths = activeApps.Select(a => a.IconPath)
                .Concat(activeApps.Select(a => a.CoverImagePath))
                .Where(p => !string.IsNullOrEmpty(p))
                .Select(p => Path.GetFullPath(Path.Combine(_baseDirectory, p.Replace('/', Path.DirectorySeparatorChar))))
                .ToHashSet(StringComparer.OrdinalIgnoreCase);

            if (Directory.Exists(_cacheDirectory))
            {
                var allFiles = Directory.GetFiles(_cacheDirectory, "*.*", SearchOption.AllDirectories);
                foreach (var file in allFiles)
                {
                    if (!validPaths.Contains(Path.GetFullPath(file)))
                    {
                        try 
                        { 
                            long length = new FileInfo(file).Length;
                            File.Delete(file); 
                            report.FilesRemoved++;
                            report.BytesFreed += length;
                            Debug.WriteLine($"[Cleanup] Deleted orphaned file: {file} ({length} bytes)");
                        } 
                        catch { }
                    }
                }

                // 5: Remove WebView Code Cache, GPUCache, Temp cache, Service Worker Cache
                if (Directory.Exists(_profilesDirectory))
                {
                    var profiles = Directory.GetDirectories(_profilesDirectory);
                    foreach (var profile in profiles)
                    {
                        string[] dirsToClear = {
                            Path.Combine(profile, "EBWebView", "Default", "Code Cache"),
                            Path.Combine(profile, "EBWebView", "Default", "GPUCache"),
                            Path.Combine(profile, "EBWebView", "Default", "Cache", "Cache_Data"),
                            Path.Combine(profile, "EBWebView", "Default", "Service Worker", "CacheStorage"),
                            Path.Combine(profile, "EBWebView", "Default", "Service Worker", "ScriptCache")
                        };
                        
                        foreach (var dir in dirsToClear)
                        {
                            if (Directory.Exists(dir))
                            {
                                var files = Directory.GetFiles(dir, "*.*", SearchOption.AllDirectories);
                                foreach(var file in files)
                                {
                                    try 
                                    { 
                                        long length = new FileInfo(file).Length;
                                        File.Delete(file); 
                                        report.FilesRemoved++;
                                        report.BytesFreed += length;
                                    } 
                                    catch { }
                                }
                            }
                        }
                    }
                }

                // 4: Remove any empty cache directories
                var allDirs = Directory.GetDirectories(_cacheDirectory, "*", SearchOption.AllDirectories)
                                       .OrderByDescending(d => d.Length); // deepest first
                foreach(var dir in allDirs)
                {
                    try
                    {
                        if (!Directory.EnumerateFileSystemEntries(dir).Any())
                        {
                            Directory.Delete(dir);
                            Debug.WriteLine($"[Cleanup] Deleted empty directory: {dir}");
                        }
                    } catch { }
                }
            }

            // 3: Remove unused metadata cache (for soft-deleted apps)
            var allApps = await _appRepository.GetAllAsync(true, cancellationToken);
            foreach (var app in allApps)
            {
                if (app.IsDeleted)
                {
                    var cache = await _metadataCacheRepository.GetByAppIdAsync(app.Id, cancellationToken);
                    if (cache != null)
                    {
                        await _metadataCacheRepository.DeleteAsync(cache.Id, cancellationToken);
                        Debug.WriteLine($"[Cleanup] Deleted metadata cache for deleted app: {app.Id}");
                    }
                }
            }

            // Vacuum Database
            using (var context = await _contextFactory.CreateDbContextAsync(cancellationToken))
            {
                await context.Database.ExecuteSqlRawAsync("VACUUM;", cancellationToken);
                report.DatabaseOptimized = true;
            }

            long dbAfter = GetDatabaseSize();
            long cacheAfter = GetImageCacheSize();
            long profilesAfter = GetBrowserProfilesSize();
            long logsAfter = GetFileSize(_logsFile);
            report.StorageAfter = dbAfter + cacheAfter + profilesAfter + logsAfter;

            if (report.StorageAfter > report.StorageBefore)
            {
                report.GrowthReason = "Storage increased due to: ";
                if (dbAfter > dbBefore) report.GrowthReason += $"Database ({dbAfter - dbBefore} bytes) [Likely SQLite .db-wal/.db-shm files created during read/write]. ";
                if (logsAfter > logsBefore) report.GrowthReason += $"Logs ({logsAfter - logsBefore} bytes) [Likely EF Core query logging]. ";
                if (cacheAfter > cacheBefore) report.GrowthReason += $"Cache ({cacheAfter - cacheBefore} bytes). ";
                if (profilesAfter > profilesBefore) report.GrowthReason += $"Profiles ({profilesAfter - profilesBefore} bytes). ";
                Debug.WriteLine($"[Cleanup] {report.GrowthReason}");
            }

            return report;
        }

        public Task ClearBrowserCacheAsync(CancellationToken cancellationToken = default)
        {
            if (Directory.Exists(_profilesDirectory))
            {
                var profiles = Directory.GetDirectories(_profilesDirectory);
                foreach (var profile in profiles)
                {
                    // Target WebView2 Cache Data
                    var cacheDir = Path.Combine(profile, "EBWebView", "Default", "Cache");
                    ClearDirectory(cacheDir);
                    var codeCacheDir = Path.Combine(profile, "EBWebView", "Default", "Code Cache");
                    ClearDirectory(codeCacheDir);
                }
            }
            return Task.CompletedTask;
        }
        
        public Task ResetBrowserProfilesAsync(CancellationToken cancellationToken = default)
        {
            ClearDirectory(_profilesDirectory);
            return Task.CompletedTask;
        }

        public void OpenDatabaseFolder() => OpenFolder(_databaseDirectory);
        public void OpenSettingsFolder() => OpenFolder(_baseDirectory); // Base holds debug.log and other top level configs
        public void OpenLogsFolder() => OpenFolder(_baseDirectory);
        public void OpenCacheFolder() => OpenFolder(_cacheDirectory);
        public void OpenBrowserProfilesFolder() => OpenFolder(_profilesDirectory);

        public async Task ExportLogsAsync(string destinationPath, CancellationToken cancellationToken = default)
        {
            if (File.Exists(_logsFile))
            {
                using var sourceStream = new FileStream(_logsFile, FileMode.Open, FileAccess.Read, FileShare.ReadWrite, 4096, true);
                using var destStream = new FileStream(destinationPath, FileMode.Create, FileAccess.Write, FileShare.None, 4096, true);
                await sourceStream.CopyToAsync(destStream, cancellationToken);
            }
        }

        private long GetDirectorySize(string path)
        {
            if (!Directory.Exists(path)) return 0;
            return new DirectoryInfo(path).EnumerateFiles("*.*", SearchOption.AllDirectories).Sum(fi => fi.Length);
        }

        private long GetFileSize(string path)
        {
            if (!File.Exists(path)) return 0;
            return new FileInfo(path).Length;
        }

        private void ClearDirectory(string path)
        {
            if (!Directory.Exists(path)) return;
            var directory = new DirectoryInfo(path);
            foreach (var file in directory.EnumerateFiles())
            {
                try { file.Delete(); } catch { }
            }
            foreach (var dir in directory.EnumerateDirectories())
            {
                try { dir.Delete(true); } catch { }
            }
        }

        private void OpenFolder(string path)
        {
            if (!Directory.Exists(path))
            {
                throw new DirectoryNotFoundException($"The folder '{path}' does not exist on disk.");
            }
            
            Process.Start(new ProcessStartInfo
            {
                FileName = path,
                UseShellExecute = true,
                Verb = "open"
            });
        }
    }
}
