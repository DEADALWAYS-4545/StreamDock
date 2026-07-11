using System;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;

namespace StreamDock.Repositories
{
    public interface IMetadataCacheRepository
    {
        Task<MetadataCacheModel?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default);
        Task<MetadataCacheModel?> GetByAppIdAsync(Guid appId, CancellationToken cancellationToken = default);
        Task AddOrUpdateAsync(MetadataCacheModel cache, CancellationToken cancellationToken = default);
        Task DeleteAsync(Guid id, CancellationToken cancellationToken = default);
    }
}
