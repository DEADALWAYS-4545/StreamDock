using System;
using System.Threading;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using StreamDock.Models;
using StreamDock.Services;
using Microsoft.UI.Xaml.Controls;

namespace StreamDock.ViewModels
{
    public partial class BrowserTabViewModel : ObservableObject
    {
        private readonly IBrowserEngine _browserEngine;
        private readonly ISearchProviderService _searchProvider;

        [ObservableProperty]
        private string _currentUrl = string.Empty;

        [ObservableProperty]
        private string _pageTitle = "New Tab";

        [ObservableProperty]
        private bool _isLoading;

        [ObservableProperty]
        private bool _canGoBack;

        [ObservableProperty]
        private bool _canGoForward;

        [ObservableProperty]
        private BrowserErrorState _errorState = BrowserErrorState.None;

        public BrowserTabViewModel(IBrowserEngine browserEngine, ISearchProviderService searchProvider)
        {
            _browserEngine = browserEngine;
            _searchProvider = searchProvider;

            _browserEngine.SourceChanged += OnEngineSourceChanged;
            _browserEngine.DocumentTitleChanged += OnEngineDocumentTitleChanged;
            _browserEngine.HistoryChanged += OnEngineHistoryChanged;
            _browserEngine.NavigationStarting += OnEngineNavigationStarting;
            _browserEngine.NavigationCompleted += OnEngineNavigationCompleted;
        }

        public async Task InitializeAsync(WebView2 webView, string profilePath, string initialUrl, CancellationToken cancellationToken = default)
        {
            IsLoading = true;
            await _browserEngine.InitializeAsync(webView, profilePath, cancellationToken);
            Navigate(initialUrl);
        }

        [RelayCommand]
        public void Navigate(string url)
        {
            if (string.IsNullOrWhiteSpace(url)) return;
            
            string target = url;
            if (_searchProvider.IsSearchQuery(target))
            {
                target = _searchProvider.GetSearchUrl(target);
            }
            else
            {
                target = _searchProvider.NormalizeUrl(target);
            }

            _browserEngine.Navigate(target);
        }

        [RelayCommand]
        public void GoBack() => _browserEngine.GoBack();

        [RelayCommand]
        public void GoForward() => _browserEngine.GoForward();

        [RelayCommand]
        public void Reload() => _browserEngine.Reload();

        [RelayCommand]
        public void Stop() => _browserEngine.Stop();

        public void Cleanup()
        {
            _browserEngine.SourceChanged -= OnEngineSourceChanged;
            _browserEngine.DocumentTitleChanged -= OnEngineDocumentTitleChanged;
            _browserEngine.HistoryChanged -= OnEngineHistoryChanged;
            _browserEngine.NavigationStarting -= OnEngineNavigationStarting;
            _browserEngine.NavigationCompleted -= OnEngineNavigationCompleted;
            _browserEngine.Cleanup();
        }

        private void OnEngineSourceChanged(object? sender, string url)
        {
            CurrentUrl = url;
        }

        private void OnEngineDocumentTitleChanged(object? sender, string title)
        {
            PageTitle = title;
        }

        private void OnEngineHistoryChanged(object? sender, (bool CanGoBack, bool CanGoForward) state)
        {
            CanGoBack = state.CanGoBack;
            CanGoForward = state.CanGoForward;
        }

        private void OnEngineNavigationStarting(object? sender, string url)
        {
            IsLoading = true;
            ErrorState = BrowserErrorState.None;
        }

        private void OnEngineNavigationCompleted(object? sender, BrowserErrorState? errorState)
        {
            IsLoading = false;
            if (errorState.HasValue)
            {
                ErrorState = errorState.Value;
            }
        }
    }
}
