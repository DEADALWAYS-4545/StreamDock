using System;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Threading;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Microsoft.Extensions.DependencyInjection;
using StreamDock.Models;
using StreamDock.Repositories;
using StreamDock.Services;

namespace StreamDock.ViewModels
{
    public partial class BrowserExperienceViewModel : ObservableObject
    {
        private readonly IAppRepository _appRepository;
        private readonly INavigationService _navigationService;
        private readonly IBrowserStateService _browserStateService;
        private readonly IBrowserTabFactory _tabFactory;

        public AppLauncherViewModel AppLauncher { get; }

        [ObservableProperty]
        private AppModel? _app;

        [ObservableProperty]
        private Guid _sessionId;

        public ObservableCollection<BrowserTabViewModel> Tabs { get; } = new();

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(CurrentUrl))]
        [NotifyPropertyChangedFor(nameof(PageTitle))]
        [NotifyPropertyChangedFor(nameof(CanGoBack))]
        [NotifyPropertyChangedFor(nameof(CanGoForward))]
        [NotifyPropertyChangedFor(nameof(IsLoading))]
        [NotifyPropertyChangedFor(nameof(ErrorVisibility))]
        [NotifyPropertyChangedFor(nameof(RefreshVisibility))]
        [NotifyPropertyChangedFor(nameof(StopVisibility))]
        [NotifyPropertyChangedFor(nameof(ErrorTitle))]
        [NotifyPropertyChangedFor(nameof(ErrorDescription))]
        private BrowserTabViewModel? _activeTab;

        [ObservableProperty]
        [NotifyPropertyChangedFor(nameof(IsTitleVisible))]
        private bool _isAddressBarVisible;

        public bool IsTitleVisible => !IsAddressBarVisible;

        private bool _isFullscreen;
        public bool IsFullscreen
        {
            get => _isFullscreen;
            set
            {
                if (SetProperty(ref _isFullscreen, value))
                {
                    OnPropertyChanged(nameof(IsToolbarVisible));
                }
            }
        }

        private BrowserPermissionRequestedEventArgs? _currentPermissionRequest;
        public BrowserPermissionRequestedEventArgs? CurrentPermissionRequest
        {
            get => _currentPermissionRequest;
            set => SetProperty(ref _currentPermissionRequest, value);
        }

        public string CurrentUrl => ActiveTab?.CurrentUrl ?? string.Empty;
        public string PageTitle => ActiveTab?.PageTitle ?? string.Empty;
        public bool CanGoBack => ActiveTab?.CanGoBack ?? false;
        public bool CanGoForward => ActiveTab?.CanGoForward ?? false;
        public bool IsLoading => ActiveTab?.IsLoading ?? false;
        public double ZoomFactor => ActiveTab?.ZoomFactor ?? 1.0;
        
        public bool IsToolbarVisible => !IsFullscreen;
        
        public Microsoft.UI.Xaml.Visibility ErrorVisibility => (ActiveTab?.ErrorState ?? BrowserErrorState.None) != BrowserErrorState.None ? Microsoft.UI.Xaml.Visibility.Visible : Microsoft.UI.Xaml.Visibility.Collapsed;
        public Microsoft.UI.Xaml.Visibility RefreshVisibility => !IsLoading ? Microsoft.UI.Xaml.Visibility.Visible : Microsoft.UI.Xaml.Visibility.Collapsed;
        public Microsoft.UI.Xaml.Visibility StopVisibility => IsLoading ? Microsoft.UI.Xaml.Visibility.Visible : Microsoft.UI.Xaml.Visibility.Collapsed;

        public string ErrorTitle => (ActiveTab?.ErrorState ?? BrowserErrorState.None) switch
        {
            BrowserErrorState.NavigationFailed => "Navigation Failed",
            BrowserErrorState.Timeout => "Connection Timed Out",
            BrowserErrorState.Offline => "You are Offline",
            BrowserErrorState.CertificateError => "Security Error",
            BrowserErrorState.None => string.Empty,
            _ => "Unknown Error"
        };

        public string ErrorDescription => (ActiveTab?.ErrorState ?? BrowserErrorState.None) switch
        {
            BrowserErrorState.NavigationFailed => "We couldn't connect to the requested website. It might be temporarily down or moved.",
            BrowserErrorState.Timeout => "The server took too long to respond. Please check your connection and try again.",
            BrowserErrorState.Offline => "It looks like you're not connected to the internet.",
            BrowserErrorState.CertificateError => "This website's security certificate is invalid. It might not be safe to proceed.",
            BrowserErrorState.None => string.Empty,
            _ => "An unexpected error occurred while loading this page."
        };

        private CancellationTokenSource? _syncCts;

        public BrowserExperienceViewModel(
            IAppRepository appRepository,
            INavigationService navigationService,
            IBrowserStateService browserStateService,
            IBrowserTabFactory tabFactory,
            AppLauncherViewModel appLauncher)
        {
            _appRepository = appRepository;
            _navigationService = navigationService;
            _browserStateService = browserStateService;
            _tabFactory = tabFactory;
            AppLauncher = appLauncher;
        }

        public async Task InitializeAsync(Guid appId, CancellationToken cancellationToken = default)
        {
            try
            {
                var loadedApp = await _appRepository.GetByIdWithBrowserProfileAsync(appId, cancellationToken);
                if (loadedApp == null)
                    return;

                App = loadedApp;

                // Session Logic (legacy Phase 5 adaptation for now)
                var session = _browserStateService.TryGetSessionForApp(appId);
                if (session == null)
                {
                    session = _browserStateService.CreateSession(appId);
                }
                SessionId = session.SessionId;

                // Create a single tab for Phase 7
                var tab = _tabFactory.CreateTab();
                tab.PropertyChanged += ActiveTab_PropertyChanged;
                Tabs.Add(tab);
                ActiveTab = tab;

                // Preload waffle menu data
                _ = AppLauncher.LoadDataAsync(cancellationToken);

                // Wait for the View to attach a WebView2 control via a method call (e.g. InitializeTabAsync on view)
            }
            catch (Exception ex)
            {
                StreamDock.Diagnostics.Logger.LogException("[BrowserExperienceViewModel] InitializeAsync failed", ex);
            }
        }

        partial void OnActiveTabChanged(BrowserTabViewModel? oldValue, BrowserTabViewModel? newValue)
        {
            if (oldValue != null)
            {
                oldValue.PropertyChanged -= ActiveTab_PropertyChanged;
                oldValue.PermissionRequested -= ActiveTab_PermissionRequested;
            }
            
            if (newValue != null)
            {
                newValue.PropertyChanged += ActiveTab_PropertyChanged;
                newValue.PermissionRequested += ActiveTab_PermissionRequested;
            }
        }

        private void ActiveTab_PermissionRequested(object? sender, BrowserPermissionRequestedEventArgs e)
        {
            // Bubble to UI thread if necessary, assuming already on UI thread
            CurrentPermissionRequest = e;
        }

        private void ActiveTab_PropertyChanged(object? sender, PropertyChangedEventArgs e)
        {
            // Bubble up properties
            if (e.PropertyName == nameof(BrowserTabViewModel.CurrentUrl))
            {
                OnPropertyChanged(nameof(CurrentUrl));
                SyncStateToService();
            }
            else if (e.PropertyName == nameof(BrowserTabViewModel.PageTitle))
            {
                OnPropertyChanged(nameof(PageTitle));
                SyncStateToService();
            }
            else if (e.PropertyName == nameof(BrowserTabViewModel.CanGoBack))
            {
                OnPropertyChanged(nameof(CanGoBack));
                SyncStateToService();
            }
            else if (e.PropertyName == nameof(BrowserTabViewModel.CanGoForward))
            {
                OnPropertyChanged(nameof(CanGoForward));
                SyncStateToService();
            }
            else if (e.PropertyName == nameof(BrowserTabViewModel.IsLoading))
            {
                OnPropertyChanged(nameof(IsLoading));
                OnPropertyChanged(nameof(RefreshVisibility));
                OnPropertyChanged(nameof(StopVisibility));
                SyncStateToService();
            }
            else if (e.PropertyName == nameof(BrowserTabViewModel.ErrorState))
            {
                OnPropertyChanged(nameof(ErrorVisibility));
                OnPropertyChanged(nameof(ErrorTitle));
                OnPropertyChanged(nameof(ErrorDescription));
            }
            else if (e.PropertyName == nameof(BrowserTabViewModel.ZoomFactor))
            {
                OnPropertyChanged(nameof(ZoomFactor));
            }
        }

        public void FlushSyncState()
        {
            _syncCts?.Cancel();
            _syncCts = null;

            if (SessionId != Guid.Empty && ActiveTab != null)
            {
                _browserStateService.UpdateState(SessionId, new BrowserState
                {
                    CurrentUrl = ActiveTab.CurrentUrl,
                    PageTitle = ActiveTab.PageTitle,
                    CanGoBack = ActiveTab.CanGoBack,
                    CanGoForward = ActiveTab.CanGoForward,
                    IsLoading = ActiveTab.IsLoading,
                    LastVisited = DateTime.UtcNow
                });
            }
        }

        public void SyncStateToService()
        {
            _syncCts?.Cancel();
            _syncCts = new CancellationTokenSource();

            Task.Delay(300, _syncCts.Token).ContinueWith(_ =>
            {
                if (_syncCts != null && !_syncCts.Token.IsCancellationRequested)
                {
                    FlushSyncState();
                }
            }, TaskScheduler.Default);
        }

        [RelayCommand]
        public void GoBack() => ActiveTab?.GoBack();

        [RelayCommand]
        public void GoForward() => ActiveTab?.GoForward();

        [RelayCommand]
        public void Reload() => ActiveTab?.Reload();

        [RelayCommand]
        public void Stop() => ActiveTab?.Stop();

        [RelayCommand]
        public void ZoomIn() => ActiveTab?.ZoomIn();

        [RelayCommand]
        public void ZoomOut() => ActiveTab?.ZoomOut();

        [RelayCommand]
        public void ResetZoom() => ActiveTab?.ResetZoom();

        [RelayCommand]
        public void ToggleFullscreen() => IsFullscreen = !IsFullscreen;

        [RelayCommand]
        public void NavigateToUrl(string? optionalUrl = null)
        {
            var target = optionalUrl ?? CurrentUrl;
            ActiveTab?.Navigate(target);
        }

        [RelayCommand]
        public void GoHome()
        {
            FlushSyncState();
            _navigationService.Navigate(typeof(Views.HomePage));
        }

        [RelayCommand]
        public void Exit()
        {
            FlushSyncState();
            Cleanup();
            _navigationService.GoBack();
        }

        [RelayCommand]
        public void ToggleAddressBar() => IsAddressBarVisible = !IsAddressBarVisible;

        [RelayCommand]
        public void HideAddressBar() => IsAddressBarVisible = false;

        [RelayCommand]
        public async Task OpenInDefaultBrowserAsync()
        {
            if (!string.IsNullOrEmpty(CurrentUrl))
            {
                await Windows.System.Launcher.LaunchUriAsync(new Uri(CurrentUrl));
            }
        }

        [RelayCommand]
        public void CopyPageUrl()
        {
            if (!string.IsNullOrEmpty(CurrentUrl))
            {
                var dataPackage = new Windows.ApplicationModel.DataTransfer.DataPackage();
                dataPackage.SetText(CurrentUrl);
                Windows.ApplicationModel.DataTransfer.Clipboard.SetContent(dataPackage);
            }
        }

        [RelayCommand]
        public void ResolvePermission(bool allow)
        {
            if (CurrentPermissionRequest != null)
            {
                CurrentPermissionRequest.Resolve(allow);
                CurrentPermissionRequest = null;
            }
        }

        public void Cleanup()
        {
            if (ActiveTab != null)
            {
                ActiveTab.PropertyChanged -= ActiveTab_PropertyChanged;
                ActiveTab.PermissionRequested -= ActiveTab_PermissionRequested;
            }

            foreach (var tab in Tabs)
            {
                tab.Cleanup();
            }
            Tabs.Clear();
            ActiveTab = null;
        }
    }
}
