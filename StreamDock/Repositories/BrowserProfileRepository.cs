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
    public class BrowserProfileRepository : IBrowserProfileRepository
    {
        private readonly IDbContextFactory<AppDbContext> _contextFactory;

        public BrowserProfileRepository(IDbContextFactory<AppDbContext> contextFactory)
        {
            _contextFactory = contextFactory;
        }

        public async Task<BrowserProfileModel?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.BrowserProfiles
                .FirstOrDefaultAsync(p => p.Id == id, cancellationToken);
        }

        public async Task<BrowserProfileModel?> GetByAppIdAsync(Guid appId, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.BrowserProfiles
                .FirstOrDefaultAsync(p => p.ApplicationId == appId, cancellationToken);
        }

        public async Task<IReadOnlyList<BrowserProfileModel>> GetPagedAsync(int skip, int take, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.BrowserProfiles
                .OrderBy(p => p.CreatedDate)
                .Skip(skip)
                .Take(take)
                .ToListAsync(cancellationToken);
        }

        public async Task AddAsync(BrowserProfileModel profile, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            await context.BrowserProfiles.AddAsync(profile, cancellationToken);
            await context.SaveChangesAsync(cancellationToken);
        }

        public async Task UpdateAsync(BrowserProfileModel profile, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            context.BrowserProfiles.Update(profile);
            await context.SaveChangesAsync(cancellationToken);
        }

        public async Task DeleteAsync(Guid id, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            var profile = await context.BrowserProfiles.FirstOrDefaultAsync(p => p.Id == id, cancellationToken);
            if (profile != null)
            {
                context.BrowserProfiles.Remove(profile);
                await context.SaveChangesAsync(cancellationToken);
            }
        }
    }
}
