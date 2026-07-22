using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;
using StreamDock.Repositories;

namespace StreamDock.Services
{
    public class ApplicationService : IApplicationService
    {
        private readonly IAppRepository _appRepository;
        private readonly INavigationService _navigationService;

        public ApplicationService(IAppRepository appRepository, INavigationService navigationService)
        {
            _appRepository = appRepository;
            _navigationService = navigationService;
        }

        public async Task<IReadOnlyList<AppModel>> GetPinnedAppsAsync(CancellationToken cancellationToken = default)
        {
            return await _appRepository.GetPinnedAppsAsync(cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> GetRecentlyUsedAppsAsync(int count, CancellationToken cancellationToken = default)
        {
            return await _appRepository.GetRecentlyUsedAppsAsync(count, cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> GetRootAppsAsync(CancellationToken cancellationToken = default)
        {
            return await _appRepository.GetRootAppsAsync(cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> GetAppsInFolderAsync(Guid folderId, CancellationToken cancellationToken = default)
        {
            return await _appRepository.GetAppsInFolderAsync(folderId, cancellationToken);
        }

        public async Task<IReadOnlyList<AppModel>> SearchAppsAsync(string query, CancellationToken cancellationToken = default)
        {
            var allApps = await _appRepository.GetAllAsync(false, cancellationToken);
            if (string.IsNullOrWhiteSpace(query)) return allApps;
            
            return allApps
                .Where(a => a.DisplayName.Contains(query, StringComparison.OrdinalIgnoreCase) || 
                            (a.Description != null && a.Description.Contains(query, StringComparison.OrdinalIgnoreCase)))
                .ToList();
        }

        public async Task DeleteApplicationAsync(Guid appId, CancellationToken cancellationToken = default)
        {
            // Business rule: Soft delete
            await _appRepository.SoftDeleteAsync(appId, cancellationToken);
        }

        public async Task UpdateApplicationAsync(AppModel app, CancellationToken cancellationToken = default)
        {
            await _appRepository.UpdateAsync(app, cancellationToken);
        }

        public async Task PinApplicationAsync(Guid appId, CancellationToken cancellationToken = default)
        {
            var app = await _appRepository.GetByIdAsync(appId, cancellationToken);
            if (app == null)
                throw new KeyNotFoundException($"Application with ID '{appId}' not found.");

            if (app.PinnedOrderIndex == null)
            {
                var pinnedApps = await _appRepository.GetPinnedAppsAsync(cancellationToken);
                int nextIndex = pinnedApps.Count > 0 ? pinnedApps.Max(a => a.PinnedOrderIndex ?? 0) + 1 : 0;
                
                app.PinnedOrderIndex = nextIndex;
                await _appRepository.UpdateAsync(app, cancellationToken);
            }
        }

        public async Task LaunchApplicationAsync(Guid appId, CancellationToken cancellationToken = default)
        {
            var app = await _appRepository.GetByIdAsync(appId, cancellationToken);
            if (app == null)
                throw new KeyNotFoundException($"Application with ID '{appId}' not found.");

            app.LastLaunched = DateTime.UtcNow;
            app.LaunchCount++;
            await _appRepository.UpdateAsync(app, cancellationToken);

            var type = Type.GetType("StreamDock.Views.BrowserPage");
            if (type != null)
            {
                _navigationService.Navigate(type, app.Id);
            }
        }

        public async Task UnpinApplicationAsync(Guid appId, CancellationToken cancellationToken = default)
        {
            var app = await _appRepository.GetByIdAsync(appId, cancellationToken);
            if (app == null)
                throw new KeyNotFoundException($"Application with ID '{appId}' not found.");

            if (app.PinnedOrderIndex != null)
            {
                app.PinnedOrderIndex = null;
                await _appRepository.UpdateAsync(app, cancellationToken);
            }
        }
    }
}
