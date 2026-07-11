using System;
using System.Threading;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using StreamDock.Models;
using StreamDock.Services;

namespace StreamDock.ViewModels
{
    public partial class AddAppViewModel : ObservableObject
    {
        private readonly IAppCreationService _appCreationService;
        private readonly IWebMetadataDiscoveryService _metadataDiscoveryService;
        private readonly Microsoft.UI.Dispatching.DispatcherQueue _dispatcherQueue;

        private CancellationTokenSource? _discoveryCts;

        [ObservableProperty]
        private string _websiteUrl = string.Empty;

        [ObservableProperty]
        private string _displayName = string.Empty;

        [ObservableProperty]
        private string _description = string.Empty;

        [ObservableProperty]
        private string _discoveredIconUrl = string.Empty;

        [ObservableProperty]
        private string _discoveredCoverImageUrl = string.Empty;

        [ObservableProperty]
        private string _accentColorHex = string.Empty;

        [ObservableProperty]
        private string _errorMessage = string.Empty;

        [ObservableProperty]
        private string _progressStageText = string.Empty;

        [ObservableProperty]
        private bool _isLoading;

        [ObservableProperty]
        private bool _isDiscoveryCompleted;

        public event Action? RequestClose;

        public AddAppViewModel(
            IAppCreationService appCreationService,
            IWebMetadataDiscoveryService metadataDiscoveryService)
        {
            _appCreationService = appCreationService;
            _metadataDiscoveryService = metadataDiscoveryService;
            _dispatcherQueue = Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread();
        }

        partial void OnWebsiteUrlChanged(string value)
        {
            // Reset discovery states
            IsDiscoveryCompleted = false;
            ErrorMessage = string.Empty;
            ProgressStageText = string.Empty;
            DisplayName = string.Empty;
            Description = string.Empty;
            DiscoveredIconUrl = string.Empty;
            DiscoveredCoverImageUrl = string.Empty;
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
            catch (TaskCanceledException)
            {
                // Task was canceled due to input change
            }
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
                    // Marshal progress updates onto the UI thread safely
                    _dispatcherQueue.TryEnqueue(() => UpdateProgressStageText(stage));
                }, token);

                if (!token.IsCancellationRequested)
                {
                    _dispatcherQueue.TryEnqueue(() =>
                    {
                        DisplayName = metadata.Title;
                        Description = metadata.Description;
                        DiscoveredIconUrl = metadata.IconUrl;
                        DiscoveredCoverImageUrl = metadata.CoverImageUrl;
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

        [RelayCommand]
        public async Task AddAppAsync()
        {
            try 
            {
                ErrorMessage = string.Empty;

                if (string.IsNullOrWhiteSpace(WebsiteUrl))
                {
                    ErrorMessage = "URL cannot be empty.";
                    return;
                }

                IsLoading = true;
                ProgressStageText = "Saving application...";
                try
                {
                    // Create application using custom values edited in UI (or resolved values)
                    await _appCreationService.CreateApplicationAsync(
                        WebsiteUrl,
                        DisplayName,
                        Description,
                        DiscoveredIconUrl,
                        DiscoveredCoverImageUrl,
                        AccentColorHex,
                        CancellationToken.None); // Don't cancel saving halfway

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
            catch (Exception fatal) 
            {
                throw;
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
