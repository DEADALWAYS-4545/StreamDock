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

        public AppRepository(IDbContextFactory<AppDbContext> contextFactory)
        {
            _contextFactory = contextFactory;
        }

        public async Task<AppModel?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.Applications
                .FirstOrDefaultAsync(a => a.Id == id, cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> GetAllAsync(bool includeDeleted = false, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.Applications
                .Where(a => includeDeleted || !a.IsDeleted)
                .OrderBy(a => a.SortOrder)
                .ToListAsync(cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> GetPagedAsync(int skip, int take, bool includeDeleted = false, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.Applications
                .Where(a => includeDeleted || !a.IsDeleted)
                .OrderBy(a => a.SortOrder)
                .Skip(skip)
                .Take(take)
                .ToListAsync(cancellationToken);
        }

        public async Task<AppModel?> GetByIdWithBrowserProfileAsync(Guid id, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            return await context.Applications
                .Include(a => a.BrowserProfile)
                .FirstOrDefaultAsync(a => a.Id == id, cancellationToken);
        }

        public async Task AddAsync(AppModel app, CancellationToken cancellationToken = default)
        {
            try
            {
                using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
                await context.Applications.AddAsync(app, cancellationToken);
                await context.SaveChangesAsync(cancellationToken);
            }
            catch (Exception)
            {
                throw;
            }
        }

        public async Task UpdateAsync(AppModel app, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            context.Applications.Update(app);
            await context.SaveChangesAsync(cancellationToken);
        }

        public async Task SoftDeleteAsync(Guid id, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            var app = await context.Applications.FirstOrDefaultAsync(a => a.Id == id, cancellationToken);
            if (app != null)
            {
                app.IsDeleted = true;
                context.Applications.Update(app);
                await context.SaveChangesAsync(cancellationToken);
            }
        }

        public async Task HardDeleteAsync(Guid id, CancellationToken cancellationToken = default)
        {
            using var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            var app = await context.Applications.FirstOrDefaultAsync(a => a.Id == id, cancellationToken);
            if (app != null)
            {
                context.Applications.Remove(app);
                await context.SaveChangesAsync(cancellationToken);
            }
        }
    }
}
