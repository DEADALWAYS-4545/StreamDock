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
        Task<AppModel?> GetByIdWithBrowserProfileAsync(Guid id, CancellationToken cancellationToken = default);
        Task AddAsync(AppModel app, CancellationToken cancellationToken = default);
        Task UpdateAsync(AppModel app, CancellationToken cancellationToken = default);
        Task SoftDeleteAsync(Guid id, CancellationToken cancellationToken = default);
        Task HardDeleteAsync(Guid id, CancellationToken cancellationToken = default);
    }
}
