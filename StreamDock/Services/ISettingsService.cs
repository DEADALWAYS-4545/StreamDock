using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;

namespace StreamDock.Services
{
    public interface ISettingsService
    {
        Task<AppSettingsModel> GetSettingsAsync(CancellationToken cancellationToken = default);
        Task SaveSettingsAsync(AppSettingsModel settings, CancellationToken cancellationToken = default);

        // Storage sizes
        long GetDatabaseSize();
        long GetImageCacheSize();
        long GetMetadataCacheSize();
        long GetBrowserProfilesSize();
        long GetTotalStorageSize();

        // Storage management
        Task ClearBrowserCacheAsync(CancellationToken cancellationToken = default);
        Task ResetBrowserProfilesAsync(CancellationToken cancellationToken = default);
        Task<CleanupReport> CleanUpStorageAsync(CancellationToken cancellationToken = default);

        // Developer Actions
        void OpenDatabaseFolder();
        void OpenSettingsFolder();
        void OpenLogsFolder();
        void OpenCacheFolder();
        void OpenBrowserProfilesFolder();
        Task ExportLogsAsync(string destinationPath, CancellationToken cancellationToken = default);
    }
}
