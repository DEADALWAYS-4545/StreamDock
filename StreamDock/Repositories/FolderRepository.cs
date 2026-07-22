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
    public class FolderRepository : IFolderRepository
    {
        private readonly IDbContextFactory<AppDbContext> _contextFactory;
        private readonly IDbContextAccessor _accessor;

        public FolderRepository(IDbContextFactory<AppDbContext> contextFactory, IDbContextAccessor accessor)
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

        private IQueryable<FolderModel> GetQueryable(DbContextWrapper wrapper)
        {
            return wrapper.IsAmbient ? wrapper.Context.Folders : wrapper.Context.Folders.AsNoTracking();
        }

        public async Task<FolderModel?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            return await GetQueryable(wrapper)
                .FirstOrDefaultAsync(f => f.Id == id, cancellationToken);
        }

        public async Task<IReadOnlyList<FolderModel>> GetAllAsync(CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            return await GetQueryable(wrapper)
                .OrderBy(f => f.OrderIndex)
                .ThenBy(f => f.Id)
                .ToListAsync(cancellationToken);
        }

        /// <summary>
        /// Retrieves all folders eagerly loading their undeleted applications, 
        /// fully ordered by index. Fully supported by EF Core 5.0+ Filtered Includes.
        /// </summary>
        public async Task<IReadOnlyList<FolderModel>> GetFoldersWithAppsAsync(CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            return await GetQueryable(wrapper)
                .Include(f => f.Apps.Where(a => !a.IsDeleted).OrderBy(a => a.OrderIndex).ThenBy(a => a.Id))
                .OrderBy(f => f.OrderIndex)
                .ThenBy(f => f.Id)
                .ToListAsync(cancellationToken);
        }

        public async Task AddAsync(FolderModel folder, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            await wrapper.Context.Folders.AddAsync(folder, cancellationToken);
            if (wrapper.Context.Database.CurrentTransaction == null) await wrapper.Context.SaveChangesAsync(cancellationToken);
        }

        public async Task UpdateAsync(FolderModel folder, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            wrapper.Context.Folders.Update(folder);
            if (wrapper.Context.Database.CurrentTransaction == null) await wrapper.Context.SaveChangesAsync(cancellationToken);
        }

        /// <summary>
        /// Updates the order indices for a specific subset of folders in bulk.
        /// </summary>
        public async Task UpdateOrderAsync(IReadOnlyDictionary<Guid, int> orderUpdates, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            var folderIds = orderUpdates.Keys.ToList();
            var folders = await wrapper.Context.Folders
                .Where(f => folderIds.Contains(f.Id))
                .ToListAsync(cancellationToken);

            foreach (var folder in folders)
            {
                if (orderUpdates.TryGetValue(folder.Id, out int newOrderIndex))
                {
                    folder.OrderIndex = newOrderIndex;
                }
            }

            if (wrapper.Context.Database.CurrentTransaction == null) await wrapper.Context.SaveChangesAsync(cancellationToken);
        }

        public async Task DeleteAsync(Guid id, CancellationToken cancellationToken = default)
        {
            await using var wrapper = await CreateContextAsync(cancellationToken);
            var folder = await wrapper.Context.Folders.FirstOrDefaultAsync(f => f.Id == id, cancellationToken);
            if (folder != null)
            {
                wrapper.Context.Folders.Remove(folder);
                if (wrapper.Context.Database.CurrentTransaction == null) await wrapper.Context.SaveChangesAsync(cancellationToken);
            }
        }
    }
}
