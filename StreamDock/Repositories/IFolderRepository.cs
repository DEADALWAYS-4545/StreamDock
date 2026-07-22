using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;

namespace StreamDock.Repositories
{
    public interface IFolderRepository
    {
        Task<FolderModel?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default);
        Task<IReadOnlyList<FolderModel>> GetAllAsync(CancellationToken cancellationToken = default);
        Task<IReadOnlyList<FolderModel>> GetFoldersWithAppsAsync(CancellationToken cancellationToken = default);
        Task AddAsync(FolderModel folder, CancellationToken cancellationToken = default);
        Task UpdateAsync(FolderModel folder, CancellationToken cancellationToken = default);
        Task UpdateOrderAsync(IReadOnlyDictionary<Guid, int> orderUpdates, CancellationToken cancellationToken = default);
        Task DeleteAsync(Guid id, CancellationToken cancellationToken = default);
    }
}
