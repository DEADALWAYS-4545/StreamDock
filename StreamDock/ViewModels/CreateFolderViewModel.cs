using System;
using System.Threading;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using StreamDock.Services;

namespace StreamDock.ViewModels
{
    public partial class CreateFolderViewModel : ObservableObject
    {
        private readonly IFolderManagementService _folderManagementService;
        private readonly Microsoft.UI.Dispatching.DispatcherQueue _dispatcherQueue;

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(CanCreate))]
        private string _folderName = string.Empty;

        [ObservableProperty]
        private string _errorMessage = string.Empty;

        [ObservableProperty]
        private bool _isLoading;

        public bool CanCreate => !string.IsNullOrWhiteSpace(FolderName) && FolderName.Length <= StreamDock.Models.ValidationConstants.MaxFolderNameLength;

        public event Action? RequestClose;
        public event Action? FolderCreated;

        public CreateFolderViewModel(IFolderManagementService folderManagementService)
        {
            _folderManagementService = folderManagementService;
            _dispatcherQueue = Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread();
        }

        partial void OnFolderNameChanged(string value)
        {
            ErrorMessage = string.Empty;
        }

        [RelayCommand]
        public async Task CreateFolderAsync()
        {
            if (!CanCreate) return;

            ErrorMessage = string.Empty;
            IsLoading = true;

            try
            {
                await _folderManagementService.CreateFolderAsync(FolderName.Trim(), CancellationToken.None);

                _dispatcherQueue.TryEnqueue(() => 
                {
                    FolderCreated?.Invoke();
                    RequestClose?.Invoke();
                });
            }
            catch (Exception ex)
            {
                _dispatcherQueue.TryEnqueue(() => 
                {
                    ErrorMessage = $"Failed to create folder: {ex.Message}";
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
}
