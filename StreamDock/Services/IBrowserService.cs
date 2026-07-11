using System;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.UI.Xaml.Controls;
using StreamDock.Models;
using StreamDock.ViewModels;

namespace StreamDock.Services
{
    public interface IBrowserService
    {
        /// <summary>
        /// Initializes the isolated WebView2 core engine bound to the provided visual control.
        /// Note: Passing the WebView2 control is necessary because it is a native WinUI UI rendering control
        /// that manages native window handles (HWND) on the main thread, and the CoreWebView2Environment
        /// must be bound to this visual element for rendering.
        /// </summary>
        /// <param name="webView">The physical WinUI 3 XAML WebView2 control.</param>
        /// <param name="app">The shortcut application context.</param>
        /// <param name="viewModel">The active BrowserViewModel to receive states.</param>
        /// <param name="cancellationToken">Cancellation token.</param>
        Task InitializeAsync(WebView2 webView, AppModel app, BrowserViewModel viewModel, CancellationToken cancellationToken = default);

        /// <summary>
        /// Navigates the current browser view to the target URL.
        /// </summary>
        void Navigate(string url);

        /// <summary>
        /// Navigates backward in the current browser instance's history.
        /// </summary>
        void GoBack();

        /// <summary>
        /// Navigates forward in the current browser instance's history.
        /// </summary>
        void GoForward();

        /// <summary>
        /// Reloads the current webpage.
        /// </summary>
        void Reload();

        /// <summary>
        /// Aborts active network loading requests.
        /// </summary>
        void Stop();

        /// <summary>
        /// Zooms in on the current webpage.
        /// </summary>
        void ZoomIn();

        /// <summary>
        /// Zooms out on the current webpage.
        /// </summary>
        void ZoomOut();

        /// <summary>
        /// Resets the zoom level to default.
        /// </summary>
        void ResetZoom();

        /// <summary>
        /// Unhooks events and releases WebView2 references to prevent memory leaks.
        /// </summary>
        void Cleanup();
    }
}
