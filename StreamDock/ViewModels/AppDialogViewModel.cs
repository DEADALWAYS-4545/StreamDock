using System;
using System.Threading;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using StreamDock.Models;
using StreamDock.Services;
using Microsoft.Extensions.DependencyInjection;

namespace StreamDock.ViewModels
{
    public partial class AppDialogViewModel : ObservableObject
    {
        private readonly IAppCreationService _appCreationService;
        private readonly IApplicationService _applicationService;
        private readonly IWebMetadataDiscoveryService _metadataDiscoveryService;
        private readonly IBrowserProfileService _browserProfileService;
        private readonly Microsoft.UI.Dispatching.DispatcherQueue _dispatcherQueue;

        private CancellationTokenSource? _discoveryCts;
        private AppModel? _originalApp;

        public System.Collections.ObjectModel.ObservableCollection<BrowserProfileModel> Profiles { get; } = new();

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(CanSave))]
        private BrowserProfileModel? _selectedProfile;

        [ObservableProperty]
        private bool _isEditMode;

        [ObservableProperty]
        private string _title = "Add Application";

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(CanSave))]
        private string _websiteUrl = string.Empty;

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(CanSave))]
        private string _displayName = string.Empty;

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(CanSave))]
        private string _description = string.Empty;

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(CanSave))]
        private string _iconUrl = string.Empty;

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(CanSave))]
        private string _coverImageUrl = string.Empty;

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(CanSave))]
        private string _accentColorHex = string.Empty;

        [ObservableProperty]
        private string _errorMessage = string.Empty;

        [ObservableProperty]
        private string _progressStageText = string.Empty;

        [ObservableProperty]
        private bool _isLoading;

        [ObservableProperty]
        private bool _isDiscoveryCompleted;

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(CanSave))]
        private bool _hasChanges;

        public bool CanSave => (!IsEditMode || HasChanges) && Validate(out _);

        public event Action? RequestClose;

        public AppDialogViewModel(
            IAppCreationService appCreationService,
            IApplicationService applicationService,
            IWebMetadataDiscoveryService metadataDiscoveryService,
            IBrowserProfileService browserProfileService)
        {
            _appCreationService = appCreationService;
            _applicationService = applicationService;
            _metadataDiscoveryService = metadataDiscoveryService;
            _browserProfileService = browserProfileService;
            _dispatcherQueue = Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread();
        }

        public async Task LoadProfilesAsync()
        {
            var profiles = await _browserProfileService.GetAllProfilesAsync();
            Profiles.Clear();
            foreach (var profile in profiles)
            {
                Profiles.Add(profile);
            }
            
            if (IsEditMode && _originalApp != null && _originalApp.BrowserProfileId.HasValue)
            {
                SelectedProfile = Profiles.FirstOrDefault(p => p.Id == _originalApp.BrowserProfileId.Value);
            }
            else if (SelectedProfile == null)
            {
                SelectedProfile = Profiles.FirstOrDefault(p => p.IsDefault) ?? Profiles.FirstOrDefault();
            }
        }

        public void InitializeForEdit(AppModel app)
        {
            IsEditMode = true;
            Title = "Edit Application";
            _originalApp = app;

            WebsiteUrl = app.OriginalUrl;
            DisplayName = app.DisplayName;
            Description = app.Description;
            IconUrl = app.IconPath;
            CoverImageUrl = app.CoverImagePath;
            AccentColorHex = app.AccentColorHex;
            
            HasChanges = false;
            IsDiscoveryCompleted = true; // Skip discovery UI
        }

        public void InitializeForAdd()
        {
            IsEditMode = false;
            Title = "Add Application";
            _originalApp = null;
            WebsiteUrl = string.Empty;
            HasChanges = false;
        }

        partial void OnWebsiteUrlChanged(string value)
        {
            CheckChanges();

            if (IsEditMode)
            {
                return;
            }

            // Reset discovery states in Add mode
            IsDiscoveryCompleted = false;
            ErrorMessage = string.Empty;
            ProgressStageText = string.Empty;
            DisplayName = string.Empty;
            Description = string.Empty;
            IconUrl = string.Empty;
            CoverImageUrl = string.Empty;
            AccentColorHex = string.Empty;

            _discoveryCts?.Cancel();
            _discoveryCts = new CancellationTokenSource();
            var token = _discoveryCts.Token;

            if (string.IsNullOrWhiteSpace(value))
            {
                IsLoading = false;
                return;
            }

            TriggerDebouncedDiscovery(value, token);
        }

        partial void OnDisplayNameChanged(string value) => CheckChanges();
        partial void OnDescriptionChanged(string value) => CheckChanges();
        partial void OnIconUrlChanged(string value) => CheckChanges();
        partial void OnCoverImageUrlChanged(string value) => CheckChanges();
        partial void OnAccentColorHexChanged(string value) => CheckChanges();

        private void CheckChanges()
        {
            if (!IsEditMode || _originalApp == null) return;
            
            HasChanges = WebsiteUrl != _originalApp.OriginalUrl ||
                         DisplayName != _originalApp.DisplayName ||
                         Description != _originalApp.Description ||
                         IconUrl != _originalApp.IconPath ||
                         CoverImageUrl != _originalApp.CoverImagePath ||
                         AccentColorHex != _originalApp.AccentColorHex;
        }

        private async void TriggerDebouncedDiscovery(string url, CancellationToken token)
        {
            try
            {
                IsLoading = true;
                ProgressStageText = "Waiting to type...";
                
                await Task.Delay(800, token); // Debounce delay
                
                if (!token.IsCancellationRequested)
                {
                    await StartDiscoveryAsync(url, token);
                }
            }
            catch (TaskCanceledException) { }
            finally
            {
                if (token == _discoveryCts?.Token && !token.IsCancellationRequested)
                {
                    _dispatcherQueue.TryEnqueue(() => IsLoading = false);
                }
            }
        }

        private async Task StartDiscoveryAsync(string url, CancellationToken token)
        {
            try
            {
                ErrorMessage = string.Empty;
                var metadata = await _metadataDiscoveryService.DiscoverAsync(url, stage =>
                {
                    _dispatcherQueue.TryEnqueue(() => UpdateProgressStageText(stage));
                }, token);

                if (!token.IsCancellationRequested)
                {
                    _dispatcherQueue.TryEnqueue(() =>
                    {
                        DisplayName = metadata.Title;
                        Description = metadata.Description;
                        IconUrl = metadata.IconUrl;
                        CoverImageUrl = metadata.CoverImageUrl;
                        AccentColorHex = metadata.AccentColorHex;
                        IsDiscoveryCompleted = true;
                        ProgressStageText = "Discovery completed.";
                    });
                }
            }
            catch (ArgumentException ex)
            {
                _dispatcherQueue.TryEnqueue(() =>
                {
                    ErrorMessage = ex.Message;
                    ProgressStageText = "Discovery failed.";
                });
            }
            catch (Exception ex)
            {
                _dispatcherQueue.TryEnqueue(() =>
                {
                    ErrorMessage = $"Failed to parse website metadata: {ex.Message}";
                    ProgressStageText = "Discovery failed.";
                });
            }
        }

        private void UpdateProgressStageText(DiscoveryStage stage)
        {
            ProgressStageText = stage switch
            {
                DiscoveryStage.NormalizingUrl => "Normalizing URL...",
                DiscoveryStage.Connecting => "Connecting to website...",
                DiscoveryStage.DownloadingHtml => "Downloading page content...",
                DiscoveryStage.ParsingMetadata => "Parsing metadata tags...",
                DiscoveryStage.ExtractingGraphics => "Discovering site branding and graphics...",
                DiscoveryStage.Completed => "Discovery completed.",
                DiscoveryStage.Failed => "Discovery failed.",
                _ => string.Empty
            };
        }

        private bool Validate(out string error)
        {
            error = string.Empty;

            if (string.IsNullOrWhiteSpace(WebsiteUrl))
            {
                error = "URL cannot be empty.";
                return false;
            }

            if (!Uri.TryCreate(WebsiteUrl, UriKind.Absolute, out _))
            {
                error = "URL must be a valid absolute URI (e.g., https://example.com).";
                return false;
            }

            if (string.IsNullOrWhiteSpace(DisplayName))
            {
                error = "Name cannot be empty.";
                return false;
            }

            if (DisplayName.Length > StreamDock.Models.ValidationConstants.MaxApplicationNameLength)
            {
                error = $"Name cannot exceed {StreamDock.Models.ValidationConstants.MaxApplicationNameLength} characters.";
                return false;
            }

            if (Description?.Length > StreamDock.Models.ValidationConstants.MaxApplicationDescriptionLength)
            {
                error = $"Description cannot exceed {StreamDock.Models.ValidationConstants.MaxApplicationDescriptionLength} characters.";
                return false;
            }

            return true;
        }

        [RelayCommand]
        public async Task ManageProfilesAsync()
        {
            var dialogVm = App.Host.Services.GetRequiredService<BrowserProfileDialogViewModel>();
            var dialog = new StreamDock.Dialogs.BrowserProfileDialog(dialogVm);
            
            // For WinUI 3, we must set the XamlRoot of the dialog to match the app window.
            if (App.MainWindow?.Content != null)
            {
                dialog.XamlRoot = App.MainWindow.Content.XamlRoot;
            }
            
            await dialogVm.InitializeAsync();
            await dialog.ShowAsync();
            
            // Reload profiles in case they changed
            await LoadProfilesAsync();
        }

        [RelayCommand]
        public async Task SaveAppAsync()
        {
            if (!Validate(out string error))
            {
                ErrorMessage = error;
                return;
            }

            ErrorMessage = string.Empty;

            IsLoading = true;
            ProgressStageText = "Saving application...";
            try
            {
                if (IsEditMode && _originalApp != null)
                {
                    var updatedApp = new AppModel
                    {
                        Id = _originalApp.Id,
                        OriginalUrl = WebsiteUrl,
                        ResolvedUrl = _originalApp.ResolvedUrl,
                        DisplayName = DisplayName,
                        Description = Description,
                        IconPath = IconUrl,
                        CoverImagePath = CoverImageUrl,
                        AccentColorHex = AccentColorHex,
                        BrowserProfileId = SelectedProfile?.Id,
                        FolderId = _originalApp.FolderId,
                        OrderIndex = _originalApp.OrderIndex,
                        PinnedOrderIndex = _originalApp.PinnedOrderIndex,
                        SortOrder = _originalApp.SortOrder,
                        CreatedDate = _originalApp.CreatedDate,
                        ModifiedDate = _originalApp.ModifiedDate,
                        LaunchCount = _originalApp.LaunchCount,
                        LastLaunched = _originalApp.LastLaunched,
                        IsFavorite = _originalApp.IsFavorite,
                        IsPinned = _originalApp.IsPinned,
                        IsDeleted = _originalApp.IsDeleted,
                        IsCustomIcon = _originalApp.IsCustomIcon,
                        IsCustomCover = _originalApp.IsCustomCover,
                        IsCustomAccentColor = _originalApp.IsCustomAccentColor,
                        LastMetadataRefresh = _originalApp.LastMetadataRefresh,
                        LastArtworkRefresh = _originalApp.LastArtworkRefresh
                    };

                    await _applicationService.UpdateApplicationAsync(updatedApp, CancellationToken.None);
                }
                else
                {
                    await _appCreationService.CreateApplicationAsync(
                        WebsiteUrl,
                        DisplayName,
                        Description,
                        IconUrl,
                        CoverImageUrl,
                        AccentColorHex,
                        CancellationToken.None);
                }

                _dispatcherQueue.TryEnqueue(() => { RequestClose?.Invoke(); });
            }
            catch (Exception ex)
            {
                _dispatcherQueue.TryEnqueue(() =>
                {
                    ErrorMessage = $"Failed to save application: {ex.Message}";
                });
            }
            finally
            {
                _dispatcherQueue.TryEnqueue(() => { IsLoading = false; });
            }
        }

        [RelayCommand]
        public void Cancel()
        {
            _discoveryCts?.Cancel();
            RequestClose?.Invoke();
        }
    }
}
