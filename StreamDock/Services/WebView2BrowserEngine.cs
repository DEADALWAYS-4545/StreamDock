using System;
using System.Diagnostics;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.UI.Xaml.Controls;
using Microsoft.Web.WebView2.Core;
using StreamDock.Models;

namespace StreamDock.Services
{
    public class WebView2BrowserEngine : IBrowserEngine
    {
        private readonly IBrowserEnvironmentManager _environmentManager;
        private WebView2? _webView;
        private Windows.Foundation.TypedEventHandler<WebView2, CoreWebView2InitializedEventArgs>? _initializedHandler;
        private Windows.Foundation.TypedEventHandler<WebView2, Microsoft.Web.WebView2.Core.CoreWebView2ProcessFailedEventArgs>? _processFailedHandler;

        public event EventHandler<string>? SourceChanged;
        public event EventHandler<string>? DocumentTitleChanged;
        public event EventHandler<(bool CanGoBack, bool CanGoForward)>? HistoryChanged;
        public event EventHandler<string>? NavigationStarting;
        public event EventHandler<BrowserErrorState?>? NavigationCompleted;
        public event EventHandler<BrowserPermissionRequestedEventArgs>? PermissionRequested;
        public event EventHandler<double>? ZoomFactorChanged;

        private double _zoomFactor = 1.0;
        public double ZoomFactor
        {
            get => _zoomFactor;
            set
            {
                _zoomFactor = value;
                if (_webView?.CoreWebView2 != null)
                {
                    // Fallback to JS since WinUI 3 WebView2 doesn't expose ZoomFactor natively in this SDK version
                    _ = _webView.CoreWebView2.ExecuteScriptAsync($"document.body.style.zoom = '{_zoomFactor}';");
                    ZoomFactorChanged?.Invoke(this, _zoomFactor);
                }
            }
        }

        public WebView2BrowserEngine(IBrowserEnvironmentManager environmentManager)
        {
            _environmentManager = environmentManager;
        }

        public async Task InitializeAsync(WebView2 webView, string profilePath, CancellationToken cancellationToken = default)
        {
            _webView = webView;

            try
            {
                var env = await _environmentManager.GetOrCreateEnvironmentAsync(profilePath, cancellationToken);
                cancellationToken.ThrowIfCancellationRequested();

                _initializedHandler = (s, e) => StreamDock.Diagnostics.Logger.Log($"[WebView2BrowserEngine] CoreWebView2Initialized: {(e.Exception?.Message ?? "Success")}");
                _processFailedHandler = (s, e) => StreamDock.Diagnostics.Logger.Log($"[WebView2BrowserEngine] WebView2.CoreProcessFailed: ProcessFailedKind={e.ProcessFailedKind}, Reason={e.Reason}");

                _webView.CoreWebView2Initialized += _initializedHandler;
                _webView.CoreProcessFailed += _processFailedHandler;

                await _webView.EnsureCoreWebView2Async(env);

                _webView.CoreWebView2.ProcessFailed += (s, e) => StreamDock.Diagnostics.Logger.Log($"[WebView2BrowserEngine] CoreWebView2.ProcessFailed: ProcessFailedKind={e.ProcessFailedKind}, Reason={e.Reason}");
                _webView.CoreWebView2.NavigationStarting += CoreWebView2_NavigationStarting;
                _webView.CoreWebView2.SourceChanged += CoreWebView2_SourceChanged;
                _webView.CoreWebView2.DocumentTitleChanged += CoreWebView2_DocumentTitleChanged;
                _webView.CoreWebView2.HistoryChanged += CoreWebView2_HistoryChanged;
                _webView.CoreWebView2.NavigationCompleted += CoreWebView2_NavigationCompleted;
                _webView.CoreWebView2.PermissionRequested += CoreWebView2_PermissionRequested;
                
                // WebView2 ZoomFactor is a property on WebView2 directly, so we can hook the control's property changed if needed.
                // However, the easiest way to observe it in WinUI is using RegisterPropertyChangedCallback on WebView2.ZoomFactorProperty
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"[WebView2BrowserEngine] Error initializing WebView2 environment: {ex}");
                NavigationCompleted?.Invoke(this, BrowserErrorState.Unknown);
                throw;
            }
        }

        public void Navigate(string url)
        {
            if (_webView?.CoreWebView2 == null || string.IsNullOrWhiteSpace(url)) return;
            try
            {
                _webView.CoreWebView2.Navigate(url);
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"[WebView2BrowserEngine] Navigation failed: {ex}");
            }
        }

        public void GoBack()
        {
            if (_webView?.CoreWebView2 != null && _webView.CoreWebView2.CanGoBack)
                _webView.CoreWebView2.GoBack();
        }

        public void GoForward()
        {
            if (_webView?.CoreWebView2 != null && _webView.CoreWebView2.CanGoForward)
                _webView.CoreWebView2.GoForward();
        }

        public void Reload()
        {
            _webView?.CoreWebView2?.Reload();
        }

        public void Stop()
        {
            _webView?.CoreWebView2?.Stop();
        }

        public async Task ExecuteScriptAsync(string script)
        {
            if (_webView?.CoreWebView2 != null)
            {
                try
                {
                    await _webView.CoreWebView2.ExecuteScriptAsync(script);
                }
                catch (Exception ex)
                {
                    Debug.WriteLine($"[WebView2BrowserEngine] ExecuteScriptAsync failed: {ex}");
                }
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
                    _webView.CoreWebView2.PermissionRequested -= CoreWebView2_PermissionRequested;
                    
                    if (_initializedHandler != null)
                        _webView.CoreWebView2Initialized -= _initializedHandler;
                    if (_processFailedHandler != null)
                        _webView.CoreProcessFailed -= _processFailedHandler;
                }
                catch (Exception ex)
                {
                    Debug.WriteLine($"[WebView2BrowserEngine] Error unhooking WebView2 events: {ex}");
                }
            }

            _webView = null;
        }

        private void CoreWebView2_NavigationStarting(object? sender, CoreWebView2NavigationStartingEventArgs e)
        {
            NavigationStarting?.Invoke(this, e.Uri);
        }

        private void CoreWebView2_SourceChanged(object? sender, CoreWebView2SourceChangedEventArgs e)
        {
            SourceChanged?.Invoke(this, _webView?.Source?.ToString() ?? string.Empty);
        }

        private void CoreWebView2_DocumentTitleChanged(object? sender, object e)
        {
            DocumentTitleChanged?.Invoke(this, _webView?.CoreWebView2?.DocumentTitle ?? string.Empty);
        }

        private void CoreWebView2_HistoryChanged(object? sender, object e)
        {
            if (_webView?.CoreWebView2 != null)
            {
                HistoryChanged?.Invoke(this, (_webView.CoreWebView2.CanGoBack, _webView.CoreWebView2.CanGoForward));
            }
        }

        private void CoreWebView2_NavigationCompleted(object? sender, CoreWebView2NavigationCompletedEventArgs e)
        {
            if (!e.IsSuccess && e.WebErrorStatus != CoreWebView2WebErrorStatus.OperationCanceled)
            {
                var state = e.WebErrorStatus switch
                {
                    CoreWebView2WebErrorStatus.Timeout => BrowserErrorState.Timeout,
                    CoreWebView2WebErrorStatus.CannotConnect => BrowserErrorState.Offline,
                    CoreWebView2WebErrorStatus.HostNameNotResolved => BrowserErrorState.Offline,
                    CoreWebView2WebErrorStatus.CertificateCommonNameIsIncorrect => BrowserErrorState.CertificateError,
                    CoreWebView2WebErrorStatus.CertificateExpired => BrowserErrorState.CertificateError,
                    CoreWebView2WebErrorStatus.CertificateIsInvalid => BrowserErrorState.CertificateError,
                    CoreWebView2WebErrorStatus.CertificateRevoked => BrowserErrorState.CertificateError,
                    CoreWebView2WebErrorStatus.Unknown => BrowserErrorState.Unknown,
                    _ => BrowserErrorState.NavigationFailed
                };
                NavigationCompleted?.Invoke(this, state);
            }
            else
            {
                NavigationCompleted?.Invoke(this, null);
            }
        }

        private void CoreWebView2_PermissionRequested(object? sender, CoreWebView2PermissionRequestedEventArgs e)
        {
            // Defer the decision to the UI layer
            var deferral = e.GetDeferral();
            
            PermissionRequested?.Invoke(this, new BrowserPermissionRequestedEventArgs(e.Uri, e.PermissionKind.ToString(), allow => 
            {
                e.State = allow ? CoreWebView2PermissionState.Allow : CoreWebView2PermissionState.Deny;
                deferral.Complete();
            }));
        }
    }
}
