using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;

namespace StreamDock.Repositories
{
    public interface IBrowserProfileRepository
    {
        Task<BrowserProfileModel?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default);
        Task<BrowserProfileModel?> GetByNameAsync(string name, CancellationToken cancellationToken = default);
        Task<BrowserProfileModel?> GetDefaultProfileAsync(CancellationToken cancellationToken = default);
        Task<IReadOnlyList<BrowserProfileModel>> GetAllAsync(CancellationToken cancellationToken = default);
        Task<IReadOnlyList<BrowserProfileModel>> GetPagedAsync(int skip, int take, CancellationToken cancellationToken = default);
        Task<int> GetLinkedAppCountAsync(Guid profileId, CancellationToken cancellationToken = default);
        Task AddAsync(BrowserProfileModel profile, CancellationToken cancellationToken = default);
        Task UpdateAsync(BrowserProfileModel profile, CancellationToken cancellationToken = default);
        Task DeleteAsync(Guid id, CancellationToken cancellationToken = default);
    }
}
