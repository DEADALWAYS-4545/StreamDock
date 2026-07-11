using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;

namespace StreamDock.Repositories
{
    public interface ISettingRepository
    {
        Task<SettingModel?> GetByKeyAsync(string category, string key, CancellationToken cancellationToken = default);
        Task<IReadOnlyList<SettingModel>> GetByCategoryAsync(string category, CancellationToken cancellationToken = default);
        Task<IReadOnlyList<SettingModel>> GetAllAsync(CancellationToken cancellationToken = default);
        Task<IReadOnlyList<SettingModel>> GetPagedAsync(int skip, int take, CancellationToken cancellationToken = default);
        Task AddOrUpdateAsync(SettingModel setting, CancellationToken cancellationToken = default);
        Task DeleteAsync(string category, string key, CancellationToken cancellationToken = default);
    }
}
