using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;
using StreamDock.Repositories;

namespace StreamDock.Services
{
    public class FolderManagementService : IFolderManagementService
    {
        private readonly IFolderRepository _folderRepository;
        private readonly IAppRepository _appRepository;
        private readonly ITransactionService _transactionService;

        public FolderManagementService(IFolderRepository folderRepository, IAppRepository appRepository, ITransactionService transactionService)
        {
            _folderRepository = folderRepository;
            _appRepository = appRepository;
            _transactionService = transactionService;
        }

        public async Task<FolderModel> CreateFolderAsync(string name, CancellationToken cancellationToken = default)
        {
            if (string.IsNullOrWhiteSpace(name))
                throw new ArgumentException("Folder name cannot be empty.", nameof(name));

            var existingFolders = await _folderRepository.GetAllAsync(cancellationToken);
            if (existingFolders.Any(f => f.Name.Equals(name.Trim(), StringComparison.OrdinalIgnoreCase)))
            {
                throw new InvalidOperationException($"A folder with the name '{name}' already exists.");
            }

            int nextOrderIndex = existingFolders.Count > 0 ? existingFolders.Max(f => f.OrderIndex) + 1 : 0;

            var folder = new FolderModel
            {
                Id = Guid.NewGuid(),
                Name = name.Trim(),
                OrderIndex = nextOrderIndex,
                CreatedDate = DateTime.UtcNow,
                ModifiedDate = DateTime.UtcNow
            };

            await _folderRepository.AddAsync(folder, cancellationToken);
            return folder;
        }

        public async Task RenameFolderAsync(Guid folderId, string newName, CancellationToken cancellationToken = default)
        {
            if (string.IsNullOrWhiteSpace(newName))
                throw new ArgumentException("Folder name cannot be empty.", nameof(newName));

            var folder = await _folderRepository.GetByIdAsync(folderId, cancellationToken);
            if (folder == null)
            {
                throw new KeyNotFoundException($"Folder with ID '{folderId}' not found.");
            }

            if (folder.Name.Equals(newName.Trim(), StringComparison.OrdinalIgnoreCase))
            {
                return; // Unchanged
            }

            var existingFolders = await _folderRepository.GetAllAsync(cancellationToken);
            if (existingFolders.Any(f => f.Id != folderId && f.Name.Equals(newName.Trim(), StringComparison.OrdinalIgnoreCase)))
            {
                throw new InvalidOperationException($"A folder with the name '{newName}' already exists.");
            }

            folder.Name = newName.Trim();
            folder.ModifiedDate = DateTime.UtcNow;

            await _folderRepository.UpdateAsync(folder, cancellationToken);
        }

        public async Task<IReadOnlyList<FolderModel>> GetFoldersAsync(CancellationToken cancellationToken = default)
        {
            return await _folderRepository.GetFoldersWithAppsAsync(cancellationToken);
        }

        public async Task<FolderModel?> GetFolderAsync(Guid folderId, CancellationToken cancellationToken = default)
        {
            return await _folderRepository.GetByIdAsync(folderId, cancellationToken);
        }

        public async Task DeleteFolderAsync(Guid folderId, CancellationToken cancellationToken = default)
        {
            await _transactionService.ExecuteInTransactionAsync(async () =>
            {
                var folder = await _folderRepository.GetByIdAsync(folderId, cancellationToken);
                if (folder == null)
                    throw new KeyNotFoundException($"Folder with ID '{folderId}' not found.");

                // Business Rule: Explicitly reorder apps moving to root
                var appsInFolder = await _appRepository.GetAppsInFolderAsync(folderId, cancellationToken);
                if (appsInFolder.Any())
                {
                    var rootApps = await _appRepository.GetRootAppsAsync(cancellationToken);
                    int nextRootIndex = rootApps.Count > 0 ? rootApps.Max(a => a.OrderIndex) + 1 : 0;

                    var orderUpdates = new Dictionary<Guid, int>();
                    foreach (var app in appsInFolder)
                    {
                        orderUpdates[app.Id] = nextRootIndex++;
                    }
                    
                    await _appRepository.UpdateOrderAsync(orderUpdates, cancellationToken);
                }

                await _folderRepository.DeleteAsync(folderId, cancellationToken);
            }, cancellationToken);
        }

        public async Task MoveAppToFolderAsync(Guid appId, Guid folderId, int? newOrderIndex = null, CancellationToken cancellationToken = default)
        {
            await InternalMoveAppAsync(appId, folderId, newOrderIndex, cancellationToken);
        }

        public async Task RemoveAppFromFolderAsync(Guid appId, int? newRootOrderIndex = null, CancellationToken cancellationToken = default)
        {
            await InternalMoveAppAsync(appId, null, newRootOrderIndex, cancellationToken);
        }

        private async Task InternalMoveAppAsync(Guid appId, Guid? targetFolderId, int? newOrderIndex, CancellationToken cancellationToken)
        {
            await _transactionService.ExecuteInTransactionAsync(async () =>
            {
                if (newOrderIndex.HasValue && newOrderIndex.Value < 0)
                    throw new ArgumentOutOfRangeException(nameof(newOrderIndex), "Order index cannot be negative.");

                if (targetFolderId.HasValue)
                {
                    var folder = await _folderRepository.GetByIdAsync(targetFolderId.Value, cancellationToken);
                    if (folder == null)
                        throw new KeyNotFoundException($"Folder with ID '{targetFolderId}' not found.");
                }

                var app = await _appRepository.GetByIdAsync(appId, cancellationToken);
                if (app == null)
                    throw new KeyNotFoundException($"Application with ID '{appId}' not found.");

                Guid? sourceFolderId = app.FolderId;
                bool isChangingContainers = sourceFolderId != targetFolderId;

                app.FolderId = targetFolderId;
                app.ModifiedDate = DateTime.UtcNow;

                // Load destination apps
                var destApps = targetFolderId.HasValue 
                    ? (await _appRepository.GetAppsInFolderAsync(targetFolderId.Value, cancellationToken)).ToList()
                    : (await _appRepository.GetRootAppsAsync(cancellationToken)).ToList();

                // Remove the app from destination list if it's already there (intra-container move)
                destApps.RemoveAll(a => a.Id == appId);

                // Insert into the new position
                int targetIndex = newOrderIndex ?? destApps.Count;
                if (targetIndex > destApps.Count) targetIndex = destApps.Count; // Clamp to end
                destApps.Insert(targetIndex, app);

                var orderUpdates = new Dictionary<Guid, int>();

                // Compact destination apps
                for (int i = 0; i < destApps.Count; i++)
                {
                    if (destApps[i].Id == appId)
                    {
                        app.OrderIndex = i; // Assign directly to the app being modified
                    }
                    else if (destApps[i].OrderIndex != i)
                    {
                        orderUpdates[destApps[i].Id] = i;
                    }
                }

                // If container changed, we must also compact the source container to remove the gap
                if (isChangingContainers)
                {
                    var sourceApps = sourceFolderId.HasValue 
                        ? (await _appRepository.GetAppsInFolderAsync(sourceFolderId.Value, cancellationToken)).ToList()
                        : (await _appRepository.GetRootAppsAsync(cancellationToken)).ToList();
                    
                    sourceApps.RemoveAll(a => a.Id == appId);

                    for (int i = 0; i < sourceApps.Count; i++)
                    {
                        if (sourceApps[i].OrderIndex != i)
                        {
                            orderUpdates[sourceApps[i].Id] = i;
                        }
                    }
                }

                if (orderUpdates.Any())
                {
                    await _appRepository.UpdateOrderAsync(orderUpdates, cancellationToken);
                }

                await _appRepository.UpdateAsync(app, cancellationToken);
            }, cancellationToken);
        }

        public async Task ReorderFoldersAsync(IReadOnlyList<Guid> folderIds, CancellationToken cancellationToken = default)
        {
            if (folderIds == null || folderIds.Count == 0) return;

            var existingFolders = await _folderRepository.GetAllAsync(cancellationToken);
            var existingFolderIds = new HashSet<Guid>(existingFolders.Select(f => f.Id));

            foreach (var id in folderIds)
            {
                if (!existingFolderIds.Contains(id))
                    throw new KeyNotFoundException($"Folder with ID '{id}' does not exist.");
            }

            var orderUpdates = new Dictionary<Guid, int>();
            for (int i = 0; i < folderIds.Count; i++)
            {
                orderUpdates[folderIds[i]] = i;
            }

            await _folderRepository.UpdateOrderAsync(orderUpdates, cancellationToken);
        }

        public async Task ReorderAppsInFolderAsync(Guid folderId, IReadOnlyList<Guid> appIds, CancellationToken cancellationToken = default)
        {
            if (appIds == null || appIds.Count == 0) return;

            var folder = await _folderRepository.GetByIdAsync(folderId, cancellationToken);
            if (folder == null)
                throw new KeyNotFoundException($"Folder with ID '{folderId}' not found.");

            var appsInFolder = await _appRepository.GetAppsInFolderAsync(folderId, cancellationToken);
            var existingAppIds = new HashSet<Guid>(appsInFolder.Select(a => a.Id));

            foreach (var id in appIds)
            {
                if (!existingAppIds.Contains(id))
                    throw new InvalidOperationException($"Application '{id}' does not belong to folder '{folderId}'.");
            }

            var orderUpdates = new Dictionary<Guid, int>();
            for (int i = 0; i < appIds.Count; i++)
            {
                orderUpdates[appIds[i]] = i;
            }

            await _appRepository.UpdateOrderAsync(orderUpdates, cancellationToken);
        }
    }
}
