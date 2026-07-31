using System;
using System.Threading;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using StreamDock.Models;
using StreamDock.Services;

namespace StreamDock.ViewModels
{
    public partial class BrowserTabViewModel : ObservableObject
    {
        public IBrowserEngine Engine { get; }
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

        public double ZoomFactor
        {
            get => Engine.ZoomFactor;
            set
            {
                Engine.ZoomFactor = value;
                OnPropertyChanged();
            }
        }

        public event EventHandler<BrowserPermissionRequestedEventArgs>? PermissionRequested;

        public BrowserTabViewModel(IBrowserEngine browserEngine, ISearchProviderService searchProvider)
        {
            Engine = browserEngine;
            _searchProvider = searchProvider;

            Engine.SourceChanged += OnEngineSourceChanged;
            Engine.DocumentTitleChanged += OnEngineDocumentTitleChanged;
            Engine.HistoryChanged += OnEngineHistoryChanged;
            Engine.NavigationStarting += OnEngineNavigationStarting;
            Engine.NavigationCompleted += OnEngineNavigationCompleted;
            Engine.PermissionRequested += OnEnginePermissionRequested;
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

            Engine.Navigate(target);
        }

        [RelayCommand]
        public void GoBack() => Engine.GoBack();

        [RelayCommand]
        public void GoForward() => Engine.GoForward();

        [RelayCommand]
        public void Reload() => Engine.Reload();

        [RelayCommand]
        public void Stop() => Engine.Stop();

        [RelayCommand]
        public void ZoomIn() => ZoomFactor = Math.Min(ZoomFactor + 0.1, 5.0);

        [RelayCommand]
        public void ZoomOut() => ZoomFactor = Math.Max(ZoomFactor - 0.1, 0.2);

        [RelayCommand]
        public void ResetZoom() => ZoomFactor = 1.0;

        public void Cleanup()
        {
            Engine.SourceChanged -= OnEngineSourceChanged;
            Engine.DocumentTitleChanged -= OnEngineDocumentTitleChanged;
            Engine.HistoryChanged -= OnEngineHistoryChanged;
            Engine.NavigationStarting -= OnEngineNavigationStarting;
            Engine.NavigationCompleted -= OnEngineNavigationCompleted;
            Engine.PermissionRequested -= OnEnginePermissionRequested;
            Engine.Cleanup();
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

        private void OnEnginePermissionRequested(object? sender, BrowserPermissionRequestedEventArgs e)
        {
            PermissionRequested?.Invoke(this, e);
        }
    }
}
