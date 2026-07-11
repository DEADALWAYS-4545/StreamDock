using System;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Navigation;
using Microsoft.Extensions.DependencyInjection;
using StreamDock.ViewModels;

namespace StreamDock.Views
{
    public partial class BrowserPage : Page
    {
        public BrowserViewModel ViewModel { get; }

        public BrowserPage()
        {
            this.InitializeComponent();

            // Resolve BrowserViewModel from DI container
            ViewModel = App.Host.Services.GetRequiredService<BrowserViewModel>();
        }

        protected override async void OnNavigatedTo(NavigationEventArgs e)
        {
            base.OnNavigatedTo(e);

            if (e.Parameter is Guid appId)
            {
                await ViewModel.InitializeAsync(MyWebView, appId);
            }
            else
            {
                ViewModel.ErrorMessage = "Invalid application navigation context.";
            }
        }

        protected override void OnNavigatingFrom(NavigatingCancelEventArgs e)
        {
            base.OnNavigatingFrom(e);
            
            // Clean up and release WebView2 instances to prevent memory leaks
            ViewModel.Cleanup();
        }

        private void UrlInput_KeyDown(object sender, Microsoft.UI.Xaml.Input.KeyRoutedEventArgs e)
        {
            if (e.Key == Windows.System.VirtualKey.Enter)
            {
                ViewModel.NavigateToUrlCommand.Execute(null);
                e.Handled = true;
            }
        }

        private Visibility GetVisibility(bool value)
        {
            return value ? Visibility.Visible : Visibility.Collapsed;
        }

        private Visibility GetInverseVisibility(bool value)
        {
            return value ? Visibility.Collapsed : Visibility.Visible;
        }

        private Visibility GetVisibility(string text)
        {
            return string.IsNullOrEmpty(text) ? Visibility.Collapsed : Visibility.Visible;
        }
    }
}
