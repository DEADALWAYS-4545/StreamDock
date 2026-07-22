using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using StreamDock.Models;
using StreamDock.Services;

namespace StreamDock.ViewModels
{
    public partial class HomeViewModel : ObservableObject
    {
        private readonly IApplicationService _applicationService;
        private readonly IFolderManagementService _folderManagementService;
        private readonly IImageCacheService _imageCacheService;

        public ObservableCollection<AppModel> PinnedApplications { get; } = new();
        public ObservableCollection<AppModel> RecentApplications { get; } = new();
        public ObservableCollection<AppModel> RootApplications { get; } = new();
        public ObservableCollection<FolderModel> Folders { get; } = new();
        public ObservableCollection<AppModel> CurrentFolderApplications { get; } = new();

        // For backwards compatibility with un-migrated HomePage.xaml
        public ObservableCollection<AppModel> Applications => RootApplications;

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(IsFolderView))]
        private FolderModel? _currentFolder;

        public bool IsFolderView => CurrentFolder != null;

        [ObservableProperty]
        private AppModel? _selectedApplication;

        [ObservableProperty]
        private string _searchQuery = string.Empty;

        private CancellationTokenSource? _searchCts;

        partial void OnSearchQueryChanged(string value)
        {
            _searchCts?.Cancel();
            _searchCts = new CancellationTokenSource();
            DebounceSearchAsync(_searchCts.Token);
        }

        private async void DebounceSearchAsync(CancellationToken token)
        {
            try
            {
                await Task.Delay(250, token);
                if (!token.IsCancellationRequested)
                {
                    await SearchAsync();
                }
            }
            catch (TaskCanceledException) { }
        }

        [ObservableProperty]
        private bool _isLoading;

        [ObservableProperty]
        private bool _isEmptyState = true;

        public HomeViewModel(
            IApplicationService applicationService,
            IFolderManagementService folderManagementService,
            IImageCacheService imageCacheService)
        {
            _applicationService = applicationService;
            _folderManagementService = folderManagementService;
            _imageCacheService = imageCacheService;
        }

        [RelayCommand]
        public async Task LoadApplicationsAsync(CancellationToken cancellationToken = default)
        {
            await LoadDataAsync(cancellationToken);
        }

        [RelayCommand]
        public async Task LoadDataAsync(CancellationToken cancellationToken = default)
        {
            IsLoading = true;
            try
            {
                if (IsFolderView && CurrentFolder != null)
                {
                    await LoadFolderViewAsync(CurrentFolder.Id, cancellationToken);
                }
                else
                {
                    await LoadRootExperienceAsync(cancellationToken);
                }
            }
            finally
            {
                IsLoading = false;
            }
        }

        private async Task LoadRootExperienceAsync(CancellationToken cancellationToken)
        {
            var pinnedTask = _applicationService.GetPinnedAppsAsync(cancellationToken);
            var recentTask = _applicationService.GetRecentlyUsedAppsAsync(10, cancellationToken);
            var rootTask = _applicationService.GetRootAppsAsync(cancellationToken);
            var foldersTask = _folderManagementService.GetFoldersAsync(cancellationToken);

            await Task.WhenAll(pinnedTask, recentTask, rootTask, foldersTask);

            UpdateCollection(PinnedApplications, pinnedTask.Result);
            UpdateCollection(RecentApplications, recentTask.Result);
            UpdateCollection(RootApplications, rootTask.Result);
            UpdateCollection(Folders, foldersTask.Result);
            CurrentFolderApplications.Clear();

            IsEmptyState = RootApplications.Count == 0 && Folders.Count == 0 && PinnedApplications.Count == 0 && RecentApplications.Count == 0;
        }

        private async Task LoadFolderViewAsync(Guid folderId, CancellationToken cancellationToken)
        {
            var apps = await _applicationService.GetAppsInFolderAsync(folderId, cancellationToken);
            UpdateCollection(CurrentFolderApplications, apps);
            
            PinnedApplications.Clear();
            RecentApplications.Clear();
            RootApplications.Clear();
            Folders.Clear();
            
            IsEmptyState = CurrentFolderApplications.Count == 0;
        }

        private void UpdateCollection<T>(ObservableCollection<T> collection, IEnumerable<T> items) where T : class
        {
            collection.Clear();
            foreach (var item in items)
            {
                if (item is AppModel app)
                {
                    app.AbsoluteIconPath = _imageCacheService.GetAbsoluteCachePath(app.IconPath);
                    app.AbsoluteCoverPath = _imageCacheService.GetAbsoluteCachePath(app.CoverImagePath);
                }
                collection.Add(item);
            }
        }

        [RelayCommand]
        public async Task LaunchAppAsync(AppModel app)
        {
            if (app == null) return;
            await _applicationService.LaunchApplicationAsync(app.Id);
        }

        [RelayCommand]
        public async Task OpenAppInBrowserAsync(AppModel app)
        {
            if (app == null) return;
            // Stub for future browser implementation
            await Task.CompletedTask;
        }

        [RelayCommand]
        public async Task OpenFolderAsync(FolderModel folder)
        {
            if (folder == null) return;
            CurrentFolder = folder;
            await LoadDataAsync();
        }

        [RelayCommand]
        public async Task CloseFolderAsync()
        {
            CurrentFolder = null;
            await LoadDataAsync();
        }

        [RelayCommand]
        public async Task RenameFolderAsync(RenameFolderArgs args)
        {
            if (args != null && !string.IsNullOrWhiteSpace(args.NewName))
            {
                await _folderManagementService.RenameFolderAsync(args.FolderId, args.NewName);
                await LoadDataAsync();
            }
        }

        [RelayCommand]
        public async Task DeleteFolderAsync(Guid folderId)
        {
            await _folderManagementService.DeleteFolderAsync(folderId);
            if (CurrentFolder?.Id == folderId)
            {
                CurrentFolder = null;
            }
            await LoadDataAsync();
        }

        [RelayCommand]
        public async Task MoveAppAsync(MoveAppArgs args)
        {
            await _folderManagementService.MoveAppToFolderAsync(args.AppId, args.TargetFolderId, args.NewOrderIndex);
            await LoadDataAsync();
        }

        [RelayCommand]
        public async Task PinAppAsync(Guid appId)
        {
            await _applicationService.PinApplicationAsync(appId);
            await LoadDataAsync();
        }

        [RelayCommand]
        public async Task UnpinAppAsync(Guid appId)
        {
            await _applicationService.UnpinApplicationAsync(appId);
            await LoadDataAsync();
        }

        [RelayCommand]
        public async Task DeleteApplicationAsync(Guid appId)
        {
            await _applicationService.DeleteApplicationAsync(appId);
            await LoadDataAsync();
        }

        [RelayCommand]
        public async Task RefreshAsync()
        {
            await LoadDataAsync();
        }

        [RelayCommand]
        public async Task SearchAsync()
        {
            if (string.IsNullOrWhiteSpace(SearchQuery))
            {
                await LoadDataAsync();
                return;
            }

            IsLoading = true;
            try
            {
                var searchResults = await _applicationService.SearchAppsAsync(SearchQuery);
                UpdateCollection(RootApplications, searchResults);
                
                PinnedApplications.Clear();
                RecentApplications.Clear();
                Folders.Clear();
                CurrentFolderApplications.Clear();
                CurrentFolder = null;
                
                IsEmptyState = RootApplications.Count == 0;
            }
            finally
            {
                IsLoading = false;
            }
        }
    }

    public class MoveAppArgs
    {
        public Guid AppId { get; set; }
        public Guid TargetFolderId { get; set; }
        public int? NewOrderIndex { get; set; }
    }

    public class RenameFolderArgs
    {
        public Guid FolderId { get; set; }
        public string NewName { get; set; } = string.Empty;
    }
}
