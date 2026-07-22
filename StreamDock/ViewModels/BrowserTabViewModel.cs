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

        public BrowserTabViewModel(IBrowserEngine browserEngine, ISearchProviderService searchProvider)
        {
            Engine = browserEngine;
            _searchProvider = searchProvider;

            Engine.SourceChanged += OnEngineSourceChanged;
            Engine.DocumentTitleChanged += OnEngineDocumentTitleChanged;
            Engine.HistoryChanged += OnEngineHistoryChanged;
            Engine.NavigationStarting += OnEngineNavigationStarting;
            Engine.NavigationCompleted += OnEngineNavigationCompleted;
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

        public void Cleanup()
        {
            Engine.SourceChanged -= OnEngineSourceChanged;
            Engine.DocumentTitleChanged -= OnEngineDocumentTitleChanged;
            Engine.HistoryChanged -= OnEngineHistoryChanged;
            Engine.NavigationStarting -= OnEngineNavigationStarting;
            Engine.NavigationCompleted -= OnEngineNavigationCompleted;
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
    }
}
