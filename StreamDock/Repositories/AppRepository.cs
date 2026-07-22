using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.EntityFrameworkCore;
using StreamDock.Data;
using StreamDock.Models;

namespace StreamDock.Repositories
{
    public class AppRepository : IAppRepository
    {
        private readonly IDbContextFactory<AppDbContext> _contextFactory;
        private readonly IDbContextAccessor _accessor;

        public AppRepository(IDbContextFactory<AppDbContext> contextFactory, IDbContextAccessor accessor)
        {
            _contextFactory = contextFactory;
            _accessor = accessor;
        }

        private async Task<DbContextWrapper> CreateContextAsync(CancellationToken ct = default)
        {
            if (_accessor.AmbientContext != null)
                return new DbContextWrapper(_accessor.AmbientContext, false);
            return new DbContextWrapper(await _contextFactory.CreateDbContextAsync(ct), true);
        }

        private IQueryable<AppModel> GetQueryable(DbContextWrapper wrapper)
        {
            return wrapper.IsAmbient ? wrapper.Context.Applications : wrapper.Context.Applications.AsNoTracking();
        }

        public async Task<AppModel?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            return await GetQueryable(wrapper)
                .FirstOrDefaultAsync(a => a.Id == id, cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> GetAllAsync(bool includeDeleted = false, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            return await GetQueryable(wrapper)
                .Where(a => includeDeleted || !a.IsDeleted)
                .OrderBy(a => a.OrderIndex)
                .ThenBy(a => a.Id)
                .ToListAsync(cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> GetPagedAsync(int skip, int take, bool includeDeleted = false, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            return await GetQueryable(wrapper)
                .Where(a => includeDeleted || !a.IsDeleted)
                .OrderBy(a => a.OrderIndex)
                .ThenBy(a => a.Id)
                .Skip(skip)
                .Take(take)
                .ToListAsync(cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> GetPinnedAppsAsync(CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            return await GetQueryable(wrapper)
                .Where(a => !a.IsDeleted && a.PinnedOrderIndex != null)
                .OrderBy(a => a.PinnedOrderIndex)
                .ThenBy(a => a.Id)
                .ToListAsync(cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> GetAppsInFolderAsync(Guid folderId, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            return await GetQueryable(wrapper)
                .Where(a => !a.IsDeleted && a.FolderId == folderId)
                .OrderBy(a => a.OrderIndex)
                .ThenBy(a => a.Id)
                .ToListAsync(cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> GetRootAppsAsync(CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            return await GetQueryable(wrapper)
                .Where(a => !a.IsDeleted && a.FolderId == null)
                .OrderBy(a => a.OrderIndex)
                .ThenBy(a => a.Id)
                .ToListAsync(cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> GetRecentlyUsedAppsAsync(int count, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            return await GetQueryable(wrapper)
                .Where(a => !a.IsDeleted && a.LastLaunched != null)
                .OrderByDescending(a => a.LastLaunched)
                .ThenBy(a => a.Id)
                .Take(count)
                .ToListAsync(cancellationToken);
        }

        public async Task<AppModel?> GetByIdWithBrowserProfileAsync(Guid id, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            return await GetQueryable(wrapper)
                .Include(a => a.BrowserProfile)
                .FirstOrDefaultAsync(a => a.Id == id, cancellationToken);
        }

        public async Task AddAsync(AppModel app, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            await wrapper.Context.Applications.AddAsync(app, cancellationToken);
            if (wrapper.Context.Database.CurrentTransaction == null) await wrapper.Context.SaveChangesAsync(cancellationToken);
        }

        public async Task UpdateAsync(AppModel app, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            wrapper.Context.Applications.Update(app);
            if (wrapper.Context.Database.CurrentTransaction == null) await wrapper.Context.SaveChangesAsync(cancellationToken);
        }

        /// <summary>
        /// Updates the order indices for a specific subset of applications in bulk.
        /// This is used heavily for drag-and-drop reordering without requiring full entity updates.
        /// </summary>
        public async Task UpdateOrderAsync(IReadOnlyDictionary<Guid, int> orderUpdates, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            var appIds = orderUpdates.Keys.ToList();
            var apps = await wrapper.Context.Applications
                .Where(a => appIds.Contains(a.Id))
                .ToListAsync(cancellationToken);

            foreach (var app in apps)
            {
                if (orderUpdates.TryGetValue(app.Id, out int newOrderIndex))
                {
                    app.OrderIndex = newOrderIndex;
                }
            }

            if (wrapper.Context.Database.CurrentTransaction == null) await wrapper.Context.SaveChangesAsync(cancellationToken);
        }

        /// <summary>
        /// Updates the pinned order indices for applications in bulk.
        /// </summary>
        public async Task UpdatePinnedOrderAsync(IReadOnlyDictionary<Guid, int?> pinnedOrderUpdates, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            var appIds = pinnedOrderUpdates.Keys.ToList();
            var apps = await wrapper.Context.Applications
                .Where(a => appIds.Contains(a.Id))
                .ToListAsync(cancellationToken);

            foreach (var app in apps)
            {
                if (pinnedOrderUpdates.TryGetValue(app.Id, out int? newPinnedOrderIndex))
                {
                    app.PinnedOrderIndex = newPinnedOrderIndex;
                }
            }

            if (wrapper.Context.Database.CurrentTransaction == null) await wrapper.Context.SaveChangesAsync(cancellationToken);
        }

        public async Task SoftDeleteAsync(Guid id, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            var app = await wrapper.Context.Applications.FirstOrDefaultAsync(a => a.Id == id, cancellationToken);
            if (app != null)
            {
                app.IsDeleted = true;
                wrapper.Context.Applications.Update(app);
                if (wrapper.Context.Database.CurrentTransaction == null) await wrapper.Context.SaveChangesAsync(cancellationToken);
            }
        }

        public async Task HardDeleteAsync(Guid id, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            var app = await wrapper.Context.Applications.FirstOrDefaultAsync(a => a.Id == id, cancellationToken);
            if (app != null)
            {
                wrapper.Context.Applications.Remove(app);
                if (wrapper.Context.Database.CurrentTransaction == null) await wrapper.Context.SaveChangesAsync(cancellationToken);
            }
        }
    }
}
