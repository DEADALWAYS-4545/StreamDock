using System;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using StreamDock.Models;
using StreamDock.Services;
using Windows.ApplicationModel;

namespace StreamDock.ViewModels
{
    public partial class SettingsViewModel : ObservableRecipient
    {
        private readonly ISettingsService _settingsService;
        private readonly INavigationService _navigationService;
        private readonly IThemeService _themeService;
        private readonly IDispatcherService _dispatcherService;
        private AppSettingsModel _settings = new AppSettingsModel();

        [ObservableProperty]
        private string _theme = "System";

        [ObservableProperty]
        private bool _launchOnStartup;

        [ObservableProperty]
        private double _defaultZoomLevel = 1.0;

        [ObservableProperty]
        private bool _enableDebugLogging = true;

        [ObservableProperty]
        private string _databaseSizeText = "Calculating...";

        [ObservableProperty]
        private string _imageCacheSizeText = "Calculating...";

        [ObservableProperty]
        private string _metadataCacheSizeText = "Calculating...";

        [ObservableProperty]
        private string _browserProfilesSizeText = "Calculating...";

        [ObservableProperty]
        private string _totalStorageSizeText = "Calculating...";

        [ObservableProperty]
        private string _selectedZoomLevelText = "100%";

        public string StreamDockVersion => GetAppVersion();
        public string DotNetVersion => RuntimeInformation.FrameworkDescription;
        public string WinAppSdkVersion => "Unavailable";
        public string GitCommit => "Unavailable";
        public string BuildNumber => GetAppVersion();

        private CancellationTokenSource? _saveCts;

        public SettingsViewModel(ISettingsService settingsService, INavigationService navigationService, IThemeService themeService, IDispatcherService dispatcherService)
        {
            _settingsService = settingsService;
            _navigationService = navigationService;
            _themeService = themeService;
            _dispatcherService = dispatcherService;
        }

        public async Task InitializeAsync()
        {
            _settings = await _settingsService.GetSettingsAsync();

            Theme = _settings.Theme;
            LaunchOnStartup = _settings.LaunchOnStartup;
            DefaultZoomLevel = _settings.DefaultZoomLevel;
            EnableDebugLogging = _settings.EnableDebugLogging;

            SelectedZoomLevelText = $"{_settings.DefaultZoomLevel * 100}%";

            UpdateStorageSizes();
        }

        partial void OnThemeChanged(string value)
        {
            _themeService.SetTheme(value);
            SaveSettings();
        }

        partial void OnLaunchOnStartupChanged(bool value) => SaveSettings();

        partial void OnSelectedZoomLevelTextChanged(string value)
        {
            var stringVal = value.Replace("%", "");
            if (double.TryParse(stringVal, out var percent))
            {
                DefaultZoomLevel = percent / 100.0;
                SaveSettings();
            }
        }

        partial void OnEnableDebugLoggingChanged(bool value) => SaveSettings();

        private void SaveSettings()
        {
            _settings.Theme = Theme;
            _settings.LaunchOnStartup = LaunchOnStartup;
            _settings.DefaultZoomLevel = DefaultZoomLevel;
            _settings.EnableDebugLogging = EnableDebugLogging;

            _saveCts?.Cancel();
            _saveCts = new CancellationTokenSource();

            _ = SaveSettingsDebouncedAsync(_saveCts.Token);
        }

        private async Task SaveSettingsDebouncedAsync(System.Threading.CancellationToken token)
        {
            try
            {
                await Task.Delay(500, token);
                await _settingsService.SaveSettingsAsync(_settings);
            }
            catch (TaskCanceledException)
            {
                // Task was canceled, another save was requested or page was closed
            }
        }

        private void UpdateStorageSizes()
        {
            var dbSize = FormatSize(_settingsService.GetDatabaseSize());
            var imageCacheSize = FormatSize(_settingsService.GetImageCacheSize());
            var profilesSize = FormatSize(_settingsService.GetBrowserProfilesSize());
            var totalSize = FormatSize(_settingsService.GetTotalStorageSize());

            _dispatcherService.Enqueue(() =>
            {
                DatabaseSizeText = dbSize;
                ImageCacheSizeText = imageCacheSize;
                BrowserProfilesSizeText = profilesSize;
                TotalStorageSizeText = totalSize;
            });
        }

        private string FormatSize(long bytes)
        {
            string[] sizes = { "B", "KB", "MB", "GB", "TB" };
            double len = bytes;
            int order = 0;
            while (len >= 1024 && order < sizes.Length - 1)
            {
                order++;
                len = len / 1024;
            }
            return $"{len:0.##} {sizes[order]}";
        }

        private string GetAppVersion()
        {
            try
            {
                var version = Package.Current.Id.Version;
                return $"{version.Major}.{version.Minor}.{version.Build}.{version.Revision}";
            }
            catch
            {
                // Fallback for unpackaged apps
                return Assembly.GetExecutingAssembly().GetName().Version?.ToString() ?? "Unknown";
            }
        }

        [RelayCommand]
        private async Task ClearBrowserCacheAsync()
        {
            await _settingsService.ClearBrowserCacheAsync();
            UpdateStorageSizes();
        }

        [RelayCommand]
        private async Task ClearCookiesAsync()
        {
            // For now, ClearBrowserCacheAsync handles everything in EBWebView/Default/Cache which includes Cookies/Network
            await _settingsService.ClearBrowserCacheAsync();
            UpdateStorageSizes();
        }

        [RelayCommand]
        private async Task ResetBrowserProfilesAsync()
        {
            await _settingsService.ResetBrowserProfilesAsync();
            UpdateStorageSizes();
        }

        public async Task<CleanupReport> CleanUpStorageAsync()
        {
            var report = await _settingsService.CleanUpStorageAsync();
            UpdateStorageSizes();
            return report;
        }

        [RelayCommand]
        private void OpenDatabaseFolder()
        {
            try { _settingsService.OpenDatabaseFolder(); } catch (Exception ex) { OnFolderError(ex.Message); }
        }

        [RelayCommand]
        private void OpenSettingsFolder()
        {
            try { _settingsService.OpenSettingsFolder(); } catch (Exception ex) { OnFolderError(ex.Message); }
        }

        [RelayCommand]
        private void OpenLogsFolder()
        {
            try { _settingsService.OpenLogsFolder(); } catch (Exception ex) { OnFolderError(ex.Message); }
        }

        [RelayCommand]
        private void OpenCacheFolder()
        {
            try { _settingsService.OpenCacheFolder(); } catch (Exception ex) { OnFolderError(ex.Message); }
        }

        [RelayCommand]
        private void OpenBrowserProfilesFolder()
        {
            try { _settingsService.OpenBrowserProfilesFolder(); } catch (Exception ex) { OnFolderError(ex.Message); }
        }

        public event EventHandler<string>? FolderError;

        private void OnFolderError(string message)
        {
            FolderError?.Invoke(this, message);
        }

        [RelayCommand]
        private async Task ExportLogsAsync()
        {
            // In a real app we'd use a FileSavePicker. 
            // For now, we can export to Desktop as a quick placeholder.
            var desktop = Environment.GetFolderPath(Environment.SpecialFolder.Desktop);
            var dest = System.IO.Path.Combine(desktop, $"StreamDock_Logs_{DateTime.Now:yyyyMMdd_HHmmss}.txt");
            await _settingsService.ExportLogsAsync(dest);
        }

        [RelayCommand]
        private void GoBack()
        {
            if (_saveCts != null && !_saveCts.IsCancellationRequested)
            {
                _saveCts.Cancel();
                _ = _settingsService.SaveSettingsAsync(_settings);
            }
            _navigationService.GoBack();
        }
    }
}
