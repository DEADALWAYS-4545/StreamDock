using System.Collections.Generic;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.EntityFrameworkCore;
using StreamDock.Data;
using StreamDock.Models;

namespace StreamDock.Repositories
{
    public class SettingRepository : ISettingRepository
    {
        private readonly IDbContextFactory<AppDbContext> _contextFactory;

        public SettingRepository(IDbContextFactory<AppDbContext> contextFactory)
        {
            _contextFactory = contextFactory;
        }

        public async Task<SettingModel?> GetByKeyAsync(string category, string key, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.Settings
                .FirstOrDefaultAsync(s => s.Category == category && s.Key == key, cancellationToken);
        }

        public async Task<IReadOnlyList<SettingModel>> GetByCategoryAsync(string category, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.Settings
                .Where(s => s.Category == category)
                .ToListAsync(cancellationToken);
        }

        public async Task<IReadOnlyList<SettingModel>> GetAllAsync(CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.Settings.ToListAsync(cancellationToken);
        }

        public async Task<IReadOnlyList<SettingModel>> GetPagedAsync(int skip, int take, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.Settings
                .OrderBy(s => s.Category).ThenBy(s => s.Key)
                .Skip(skip)
                .Take(take)
                .ToListAsync(cancellationToken);
        }

        public async Task AddOrUpdateAsync(SettingModel setting, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            var existing = await context.Settings
                .FirstOrDefaultAsync(s => s.Category == setting.Category && s.Key == setting.Key, cancellationToken);
            if (existing != null)
            {
                existing.Value = setting.Value;
                existing.ValueType = setting.ValueType;
                existing.Description = setting.Description;
                context.Settings.Update(existing);
            }
            else
            {
                await context.Settings.AddAsync(setting, cancellationToken);
            }
            await context.SaveChangesAsync(cancellationToken);
        }

        public async Task DeleteAsync(string category, string key, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            var setting = await context.Settings
                .FirstOrDefaultAsync(s => s.Category == category && s.Key == key, cancellationToken);
            if (setting != null)
            {
                context.Settings.Remove(setting);
                await context.SaveChangesAsync(cancellationToken);
            }
        }
    }
}
