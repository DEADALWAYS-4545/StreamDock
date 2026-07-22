using System;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;

namespace StreamDock.Services
{
    public interface IFolderManagementService
    {
        Task<FolderModel> CreateFolderAsync(string name, CancellationToken cancellationToken = default);
        Task RenameFolderAsync(Guid folderId, string newName, CancellationToken cancellationToken = default);
        Task DeleteFolderAsync(Guid folderId, CancellationToken cancellationToken = default);
        Task<IReadOnlyList<FolderModel>> GetFoldersAsync(CancellationToken cancellationToken = default);
        Task<FolderModel?> GetFolderAsync(Guid folderId, CancellationToken cancellationToken = default);

        Task MoveAppToFolderAsync(Guid appId, Guid folderId, int? newOrderIndex = null, CancellationToken cancellationToken = default);
        Task RemoveAppFromFolderAsync(Guid appId, int? newRootOrderIndex = null, CancellationToken cancellationToken = default);
        
        Task ReorderFoldersAsync(IReadOnlyList<Guid> folderIds, CancellationToken cancellationToken = default);
        Task ReorderAppsInFolderAsync(Guid folderId, IReadOnlyList<Guid> appIds, CancellationToken cancellationToken = default);
    }
}
