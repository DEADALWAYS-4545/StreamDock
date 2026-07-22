using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;

namespace StreamDock.Repositories
{
    public interface IAppRepository
    {
        Task<AppModel?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default);
        Task<IReadOnlyList<AppModel>> GetAllAsync(bool includeDeleted = false, CancellationToken cancellationToken = default);
        Task<IReadOnlyList<AppModel>> GetPagedAsync(int skip, int take, bool includeDeleted = false, CancellationToken cancellationToken = default);
        
        Task<IReadOnlyList<AppModel>> GetPinnedAppsAsync(CancellationToken cancellationToken = default);
        Task<IReadOnlyList<AppModel>> GetAppsInFolderAsync(Guid folderId, CancellationToken cancellationToken = default);
        Task<IReadOnlyList<AppModel>> GetRootAppsAsync(CancellationToken cancellationToken = default);
        Task<IReadOnlyList<AppModel>> GetRecentlyUsedAppsAsync(int count, CancellationToken cancellationToken = default);
        
        Task<AppModel?> GetByIdWithBrowserProfileAsync(Guid id, CancellationToken cancellationToken = default);
        Task AddAsync(AppModel app, CancellationToken cancellationToken = default);
        Task UpdateAsync(AppModel app, CancellationToken cancellationToken = default);
        Task UpdateOrderAsync(IReadOnlyDictionary<Guid, int> orderUpdates, CancellationToken cancellationToken = default);
        Task UpdatePinnedOrderAsync(IReadOnlyDictionary<Guid, int?> pinnedOrderUpdates, CancellationToken cancellationToken = default);
        Task SoftDeleteAsync(Guid id, CancellationToken cancellationToken = default);
        Task HardDeleteAsync(Guid id, CancellationToken cancellationToken = default);
    }
}
