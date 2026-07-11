using System;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.EntityFrameworkCore;
using StreamDock.Data;
using StreamDock.Models;

namespace StreamDock.Repositories
{
    public class MetadataCacheRepository : IMetadataCacheRepository
    {
        private readonly IDbContextFactory<AppDbContext> _contextFactory;

        public MetadataCacheRepository(IDbContextFactory<AppDbContext> contextFactory)
        {
            _contextFactory = contextFactory;
        }

        public async Task<MetadataCacheModel?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.MetadataCache
                .FirstOrDefaultAsync(m => m.Id == id, cancellationToken);
        }

        public async Task<MetadataCacheModel?> GetByAppIdAsync(Guid appId, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.MetadataCache
                .FirstOrDefaultAsync(m => m.ApplicationId == appId, cancellationToken);
        }

        public async Task AddOrUpdateAsync(MetadataCacheModel cache, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            var exists = await context.MetadataCache.AnyAsync(m => m.Id == cache.Id, cancellationToken);
            if (exists)
            {
                context.MetadataCache.Update(cache);
            }
            else
            {
                await context.MetadataCache.AddAsync(cache, cancellationToken);
            }
            await context.SaveChangesAsync(cancellationToken);
        }

        public async Task DeleteAsync(Guid id, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            var cache = await context.MetadataCache.FirstOrDefaultAsync(m => m.Id == id, cancellationToken);
            if (cache != null)
            {
                context.MetadataCache.Remove(cache);
                await context.SaveChangesAsync(cancellationToken);
            }
        }
    }
}
