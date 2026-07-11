using System;
using System.IO;
using System.Diagnostics;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.UI.Xaml.Controls;
using Microsoft.Web.WebView2.Core;
using StreamDock.Models;
using StreamDock.ViewModels;

namespace StreamDock.Services
{
    public class BrowserService : IBrowserService
    {
        private WebView2? _webView;
        private BrowserViewModel? _viewModel;
        private AppModel? _app;

        public async Task InitializeAsync(WebView2 webView, AppModel app, BrowserViewModel viewModel, CancellationToken cancellationToken = default)
        {
            _webView = webView;
            _viewModel = viewModel;
            _app = app;

            // Define profile data directory isolated under AppData
            var userDataFolder = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "StreamDock", "Profiles", app.BrowserProfile.ProfilePath);

            try
            {
                if (!Directory.Exists(userDataFolder))
                {
                    Directory.CreateDirectory(userDataFolder);
                }

                // Create isolated WebView2 environment matching this profile path
                StreamDock.Diagnostics.Logger.Log($"[BrowserService] Creating CoreWebView2Environment with userDataFolder: {userDataFolder}");
                var env = await CoreWebView2Environment.CreateWithOptionsAsync(null, userDataFolder, null);
                
                cancellationToken.ThrowIfCancellationRequested();

                _webView.CoreWebView2Initialized += (s, e) => StreamDock.Diagnostics.Logger.Log($"[BrowserService] CoreWebView2Initialized: {(e.Exception?.Message ?? "Success")}");
                _webView.CoreProcessFailed += (s, e) => StreamDock.Diagnostics.Logger.Log($"[BrowserService] WebView2.CoreProcessFailed: ProcessFailedKind={e.ProcessFailedKind}, Reason={e.Reason}");

                // Initialize CoreWebView2
                StreamDock.Diagnostics.Logger.Log("[BrowserService] Calling EnsureCoreWebView2Async");
                await _webView.EnsureCoreWebView2Async(env);
                StreamDock.Diagnostics.Logger.Log("[BrowserService] EnsureCoreWebView2Async completed successfully");

                // Wire up core event hooks
                _webView.CoreWebView2.ProcessFailed += (s, e) => StreamDock.Diagnostics.Logger.Log($"[BrowserService] CoreWebView2.ProcessFailed: ProcessFailedKind={e.ProcessFailedKind}, Reason={e.Reason}");
                _webView.CoreWebView2.NavigationStarting += CoreWebView2_NavigationStarting;
                _webView.CoreWebView2.SourceChanged += CoreWebView2_SourceChanged;
                _webView.CoreWebView2.DocumentTitleChanged += CoreWebView2_DocumentTitleChanged;
                _webView.CoreWebView2.HistoryChanged += CoreWebView2_HistoryChanged;
                _webView.CoreWebView2.NavigationCompleted += CoreWebView2_NavigationCompleted;

                // Load initial application target
                StreamDock.Diagnostics.Logger.Log($"[BrowserService] Calling Navigate for initial target: {app.ResolvedUrl}");
                _webView.CoreWebView2.Navigate(app.ResolvedUrl);
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"[BrowserService] Error initializing WebView2 environment: {ex}");
                _viewModel.ErrorMessage = $"Failed to initialize browser: {ex.Message}";
                _viewModel.IsLoading = false;
            }
        }

        public void Navigate(string url)
        {
            if (_webView?.CoreWebView2 == null) return;
            
            if (string.IsNullOrWhiteSpace(url)) return;

            var targetUrl = url.Trim();
            if (!targetUrl.StartsWith("http://", StringComparison.OrdinalIgnoreCase) && 
                !targetUrl.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
            {
                targetUrl = "https://" + targetUrl;
            }

            try
            {
                StreamDock.Diagnostics.Logger.Log($"[BrowserService] Calling Navigate to targetUrl: {targetUrl}");
                _webView.CoreWebView2.Navigate(targetUrl);
            }
            catch (Exception ex)
            {
                StreamDock.Diagnostics.Logger.LogException("[BrowserService] Navigation failed", ex);
                Debug.WriteLine($"[BrowserService] Navigation failed: {ex}");
            }
        }

        public void GoBack()
        {
            if (_webView?.CoreWebView2 != null && _webView.CoreWebView2.CanGoBack)
            {
                _webView.CoreWebView2.GoBack();
            }
        }

        public void GoForward()
        {
            if (_webView?.CoreWebView2 != null && _webView.CoreWebView2.CanGoForward)
            {
                _webView.CoreWebView2.GoForward();
            }
        }

        public void Reload()
        {
            _webView?.CoreWebView2?.Reload();
        }

        public void Stop()
        {
            _webView?.CoreWebView2?.Stop();
        }

        private double _currentZoom = 1.0;

        public async void ZoomIn()
        {
            if (_webView?.CoreWebView2 != null)
            {
                _currentZoom += 0.25;
                try { await _webView.CoreWebView2.ExecuteScriptAsync($"document.body.style.zoom = '{_currentZoom}';"); } catch { }
            }
        }

        public async void ZoomOut()
        {
            if (_webView?.CoreWebView2 != null)
            {
                if (_currentZoom > 0.25)
                {
                    _currentZoom -= 0.25;
                    try { await _webView.CoreWebView2.ExecuteScriptAsync($"document.body.style.zoom = '{_currentZoom}';"); } catch { }
                }
            }
        }

        public async void ResetZoom()
        {
            if (_webView?.CoreWebView2 != null)
            {
                _currentZoom = 1.0;
                try { await _webView.CoreWebView2.ExecuteScriptAsync($"document.body.style.zoom = '{_currentZoom}';"); } catch { }
            }
        }

        public void Cleanup()
        {
            if (_webView?.CoreWebView2 != null)
            {
                try
                {
                    _webView.CoreWebView2.NavigationStarting -= CoreWebView2_NavigationStarting;
                    _webView.CoreWebView2.SourceChanged -= CoreWebView2_SourceChanged;
                    _webView.CoreWebView2.DocumentTitleChanged -= CoreWebView2_DocumentTitleChanged;
                    _webView.CoreWebView2.HistoryChanged -= CoreWebView2_HistoryChanged;
                    _webView.CoreWebView2.NavigationCompleted -= CoreWebView2_NavigationCompleted;
                }
                catch (Exception ex)
                {
                    Debug.WriteLine($"[BrowserService] Error unhooking WebView2 events: {ex}");
                }
            }

            _webView = null;
            _viewModel = null;
            _app = null;
        }

        private void CoreWebView2_NavigationStarting(object? sender, CoreWebView2NavigationStartingEventArgs e)
        {
            StreamDock.Diagnostics.Logger.Log($"[BrowserService] NavigationStarting: Uri={e.Uri}, IsUserInitiated={e.IsUserInitiated}, IsRedirected={e.IsRedirected}, NavigationId={e.NavigationId}");
            if (_viewModel != null)
            {
                _viewModel.IsLoading = true;
                _viewModel.ErrorMessage = string.Empty;
            }
        }

        private void CoreWebView2_SourceChanged(object? sender, CoreWebView2SourceChangedEventArgs e)
        {
            StreamDock.Diagnostics.Logger.Log($"[BrowserService] SourceChanged: IsNewDocument={e.IsNewDocument}");
            if (_viewModel != null && _webView != null)
            {
                _viewModel.CurrentUrl = _webView.Source?.ToString() ?? string.Empty;
            }
        }

        private void CoreWebView2_DocumentTitleChanged(object? sender, object e)
        {
            if (_viewModel != null && _webView?.CoreWebView2 != null)
            {
                _viewModel.PageTitle = _webView.CoreWebView2.DocumentTitle;
            }
        }

        private void CoreWebView2_HistoryChanged(object? sender, object e)
        {
            if (_viewModel != null && _webView?.CoreWebView2 != null)
            {
                _viewModel.CanGoBack = _webView.CoreWebView2.CanGoBack;
                _viewModel.CanGoForward = _webView.CoreWebView2.CanGoForward;
            }
        }

        private void CoreWebView2_NavigationCompleted(object? sender, CoreWebView2NavigationCompletedEventArgs e)
        {
            StreamDock.Diagnostics.Logger.Log($"[BrowserService] NavigationCompleted: NavigationId={e.NavigationId}, IsSuccess={e.IsSuccess}, WebErrorStatus={e.WebErrorStatus}");
            if (_viewModel == null || _webView?.CoreWebView2 == null) return;

            _viewModel.IsLoading = false;

            if (!e.IsSuccess)
            {
                // Handle navigation error (offline, invalid DNS, socket exceptions)
                // Filter cancellation errors (e.g. user clicked stop or entered a new URL before loading finished)
                if (e.WebErrorStatus != CoreWebView2WebErrorStatus.OperationCanceled)
                {
                    var failedUrl = _webView.Source?.ToString() ?? "Unknown Web Address";
                    var errorHtml = GetErrorHtml(failedUrl, e.WebErrorStatus);
                    _webView.NavigateToString(errorHtml);
                    _viewModel.ErrorMessage = $"Error loading page: {e.WebErrorStatus}";
                }
            }
        }

        private string GetErrorHtml(string errorUrl, CoreWebView2WebErrorStatus status)
        {
            return $@"
<html>
<head>
    <style>
        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif;
            background-color: #1a1a1a;
            color: #f5f5f5;
            text-align: center;
            padding: 50px 20px;
        }}
        h1 {{ font-size: 24px; color: #ff4a4a; }}
        p {{ font-size: 16px; color: #b0b0b0; margin-bottom: 24px; }}
        .btn {{
            display: inline-block;
            background-color: #0078d4;
            color: white;
            padding: 8px 16px;
            text-decoration: none;
            border-radius: 4px;
            font-weight: 600;
        }}
    </style>
</head>
<body>
    <h1>Unable to load page</h1>
    <p>We encountered an error trying to load <b>{System.Net.WebUtility.HtmlEncode(errorUrl)}</b>.<br/>Error Code: {status}</p>
    <a href=""javascript:window.location.reload();"" class=""btn"">Try Again</a>
</body>
</html>";
        }
    }
}
