using System;
using System.Collections.ObjectModel;
using System.Threading;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using StreamDock.Models;
using StreamDock.Services;

namespace StreamDock.ViewModels
{
    public partial class MoveToFolderViewModel : ObservableObject
    {
        private readonly IFolderManagementService _folderManagementService;
        private readonly Microsoft.UI.Dispatching.DispatcherQueue _dispatcherQueue;

        private Guid _appId;

        public ObservableCollection<FolderViewModelItem> AvailableFolders { get; } = new();

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(CanMove))]
        private FolderViewModelItem? _selectedFolder;

        [ObservableProperty]
        private bool _isLoading;

        [ObservableProperty]
        private string _errorMessage = string.Empty;

        public bool CanMove => SelectedFolder != null && !IsLoading;

        public event Action? RequestClose;
        public event Action? MoveCompleted;

        public MoveToFolderViewModel(IFolderManagementService folderManagementService)
        {
            _folderManagementService = folderManagementService;
            _dispatcherQueue = Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread();
        }

        public async Task InitializeAsync(Guid appId)
        {
            _appId = appId;
            IsLoading = true;
            ErrorMessage = string.Empty;
            AvailableFolders.Clear();

            try
            {
                // Always add Root Workspace as an option
                AvailableFolders.Add(new FolderViewModelItem { Id = Guid.Empty, Name = "Root Workspace" });

                var folders = await _folderManagementService.GetFoldersAsync(CancellationToken.None);
                foreach (var folder in folders)
                {
                    AvailableFolders.Add(new FolderViewModelItem { Id = folder.Id, Name = folder.Name });
                }
            }
            catch (Exception ex)
            {
                ErrorMessage = $"Failed to load folders: {ex.Message}";
            }
            finally
            {
                IsLoading = false;
            }
        }

        [RelayCommand]
        public async Task MoveAppAsync()
        {
            if (SelectedFolder == null) return;

            IsLoading = true;
            ErrorMessage = string.Empty;

            try
            {
                await _folderManagementService.MoveAppToFolderAsync(_appId, SelectedFolder.Id, null, CancellationToken.None);
                
                _dispatcherQueue.TryEnqueue(() => 
                {
                    MoveCompleted?.Invoke();
                    RequestClose?.Invoke();
                });
            }
            catch (Exception ex)
            {
                _dispatcherQueue.TryEnqueue(() => 
                {
                    ErrorMessage = $"Failed to move application: {ex.Message}";
                    IsLoading = false;
                });
            }
        }

        [RelayCommand]
        public void Cancel()
        {
            RequestClose?.Invoke();
        }
    }

    public class FolderViewModelItem
    {
        public Guid Id { get; set; }
        public string Name { get; set; } = string.Empty;

        public Microsoft.UI.Xaml.Visibility RootIconVisibility => Id == Guid.Empty ? Microsoft.UI.Xaml.Visibility.Visible : Microsoft.UI.Xaml.Visibility.Collapsed;
        public Microsoft.UI.Xaml.Visibility FolderIconVisibility => Id != Guid.Empty ? Microsoft.UI.Xaml.Visibility.Visible : Microsoft.UI.Xaml.Visibility.Collapsed;
    }
}
