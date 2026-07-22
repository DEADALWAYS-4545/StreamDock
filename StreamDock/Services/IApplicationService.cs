using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;

namespace StreamDock.Services
{
    public interface IApplicationService
    {
        Task<IReadOnlyList<AppModel>> GetPinnedAppsAsync(CancellationToken cancellationToken = default);
        Task<IReadOnlyList<AppModel>> GetRecentlyUsedAppsAsync(int count, CancellationToken cancellationToken = default);
        Task<IReadOnlyList<AppModel>> GetRootAppsAsync(CancellationToken cancellationToken = default);
        Task<IReadOnlyList<AppModel>> GetAppsInFolderAsync(Guid folderId, CancellationToken cancellationToken = default);
        Task<IReadOnlyList<AppModel>> SearchAppsAsync(string query, CancellationToken cancellationToken = default);
        
        Task DeleteApplicationAsync(Guid appId, CancellationToken cancellationToken = default);
        Task UpdateApplicationAsync(AppModel app, CancellationToken cancellationToken = default);
        Task LaunchApplicationAsync(Guid appId, CancellationToken cancellationToken = default);
        Task PinApplicationAsync(Guid appId, CancellationToken cancellationToken = default);
        Task UnpinApplicationAsync(Guid appId, CancellationToken cancellationToken = default);
    }
}
