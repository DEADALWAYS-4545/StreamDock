using System;
using System.Threading;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Microsoft.UI.Xaml.Controls;
using StreamDock.Models;
using StreamDock.Repositories;
using StreamDock.Services;

namespace StreamDock.ViewModels
{
    public partial class BrowserViewModel : ObservableObject
    {
        private readonly IBrowserService _browserService;
        private readonly IAppRepository _appRepository;
        private readonly INavigationService _navigationService;

        [ObservableProperty]
        private AppModel? _app;

        [ObservableProperty]
        private string _currentUrl = string.Empty;

        [ObservableProperty]
        private string _pageTitle = "Loading...";

        [ObservableProperty]
        private string _errorMessage = string.Empty;

        [ObservableProperty]
        private bool _isLoading;

        [ObservableProperty]
        private bool _canGoBack;

        [ObservableProperty]
        private bool _canGoForward;

        [ObservableProperty]
        private bool _isAddressBarVisible;

        public BrowserViewModel(
            IBrowserService browserService,
            IAppRepository appRepository,
            INavigationService navigationService)
        {
            _browserService = browserService;
            _appRepository = appRepository;
            _navigationService = navigationService;
        }

        public async Task InitializeAsync(WebView2 webView, Guid appId, CancellationToken cancellationToken = default)
        {
            IsLoading = true;
            ErrorMessage = string.Empty;

            try
            {
                var loadedApp = await _appRepository.GetByIdWithBrowserProfileAsync(appId, cancellationToken);
                if (loadedApp == null)
                {
                    ErrorMessage = "Application details could not be found.";
                    IsLoading = false;
                    return;
                }

                App = loadedApp;
                CurrentUrl = loadedApp.ResolvedUrl;
                PageTitle = loadedApp.DisplayName;

                await _browserService.InitializeAsync(webView, loadedApp, this, cancellationToken);
            }
            catch (Exception ex)
            {
                ErrorMessage = $"Failed to load application: {ex.Message}";
                IsLoading = false;
            }
        }

        [RelayCommand]
        public void GoBack()
        {
            _browserService.GoBack();
        }

        [RelayCommand]
        public void GoForward()
        {
            _browserService.GoForward();
        }

        [RelayCommand]
        public void Reload()
        {
            _browserService.Reload();
        }

        [RelayCommand]
        public void NavigateToUrl()
        {
            _browserService.Navigate(CurrentUrl);
        }

        [RelayCommand]
        public void Exit()
        {
            Cleanup();
            _navigationService.GoBack();
        }

        [RelayCommand]
        public void ToggleAddressBar()
        {
            IsAddressBarVisible = !IsAddressBarVisible;
        }

        [RelayCommand]
        public void HideAddressBar()
        {
            IsAddressBarVisible = false;
        }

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
        public void CopyPageTitle()
        {
            if (!string.IsNullOrEmpty(PageTitle))
            {
                var dataPackage = new Windows.ApplicationModel.DataTransfer.DataPackage();
                dataPackage.SetText(PageTitle);
                Windows.ApplicationModel.DataTransfer.Clipboard.SetContent(dataPackage);
            }
        }

        [RelayCommand]
        public void ZoomIn()
        {
            _browserService.ZoomIn();
        }

        [RelayCommand]
        public void ZoomOut()
        {
            _browserService.ZoomOut();
        }

        [RelayCommand]
        public void ResetZoom()
        {
            _browserService.ResetZoom();
        }

        [RelayCommand]
        public void ShowAppInformation()
        {
            // Placeholder for future implementation
        }

        public void Cleanup()
        {
            _browserService.Cleanup();
        }
    }
}
