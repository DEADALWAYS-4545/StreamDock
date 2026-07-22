using System;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Navigation;
using Microsoft.Extensions.DependencyInjection;
using StreamDock.ViewModels;
using StreamDock.Models;
using System.Threading;

namespace StreamDock.Views
{
    public sealed partial class BrowserPage : Page
    {
        public BrowserExperienceViewModel ViewModel { get; }

        public BrowserPage()
        {
            this.InitializeComponent();
            ViewModel = App.Host.Services.GetRequiredService<BrowserExperienceViewModel>();
            this.NavigationCacheMode = NavigationCacheMode.Required;
        }

        protected override async void OnNavigatedTo(NavigationEventArgs e)
        {
            base.OnNavigatedTo(e);

            if (e.Parameter is Guid appId)
            {
                if (ViewModel.App?.Id != appId)
                {
                    await ViewModel.InitializeAsync(appId, CancellationToken.None);
                    if (ViewModel.App != null && ViewModel.App.BrowserProfile != null)
                    {
                        await TabBrowserView.InitializeTabAsync(ViewModel.App.BrowserProfile.ProfilePath, ViewModel.App.ResolvedUrl, CancellationToken.None);
                    }
                }
            }
        }

        private void AddressTextBox_KeyUp(object sender, KeyRoutedEventArgs e)
        {
            if (e.Key == Windows.System.VirtualKey.Enter)
            {
                if (sender is TextBox textBox)
                {
                    ViewModel.NavigateToUrlCommand.Execute(textBox.Text);
                }
                e.Handled = true;
            }
        }
    }
}
