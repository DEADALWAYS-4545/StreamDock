using System;
using System.ComponentModel;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Navigation;
using Microsoft.Extensions.DependencyInjection;
using StreamDock.ViewModels;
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

        private void ViewModel_PropertyChanged(object? sender, PropertyChangedEventArgs e)
        {
            if (e.PropertyName == nameof(ViewModel.IsFullscreen))
            {
                if (App.MainWindow != null)
                {
                    if (ViewModel.IsFullscreen)
                        App.MainWindow.AppWindow.SetPresenter(Microsoft.UI.Windowing.AppWindowPresenterKind.FullScreen);
                    else
                        App.MainWindow.AppWindow.SetPresenter(Microsoft.UI.Windowing.AppWindowPresenterKind.Default);
                }
            }
            else if (e.PropertyName == nameof(ViewModel.CurrentPermissionRequest))
            {
                if (ViewModel.CurrentPermissionRequest != null)
                {
                    PermissionFlyout.ShowAt(SecurityButton);
                }
                else
                {
                    PermissionFlyout.Hide();
                }
            }
        }

        protected override async void OnNavigatedTo(NavigationEventArgs e)
        {
            base.OnNavigatedTo(e);
            ViewModel.PropertyChanged -= ViewModel_PropertyChanged;
            ViewModel.PropertyChanged += ViewModel_PropertyChanged;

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

        protected override void OnNavigatedFrom(NavigationEventArgs e)
        {
            base.OnNavigatedFrom(e);
            ViewModel.PropertyChanged -= ViewModel_PropertyChanged;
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
            else if (e.Key == Windows.System.VirtualKey.Escape)
            {
                ViewModel.HideAddressBarCommand.Execute(null);
                e.Handled = true;
            }
        }
        
        private void WaffleMenuSearch_KeyUp(object sender, KeyRoutedEventArgs e)
        {
            if (e.Key == Windows.System.VirtualKey.Enter && sender is TextBox textBox)
            {
                ViewModel.AppLauncher.SearchCommand.Execute(null);
                e.Handled = true;
            }
        }
        
        private void AppIcon_Tapped(object sender, TappedRoutedEventArgs e)
        {
            if (sender is FrameworkElement fe && fe.DataContext is StreamDock.Models.AppModel app)
            {
                WaffleFlyout.Hide();
                ViewModel.AppLauncher.LaunchAppCommand.Execute(app);
            }
        }
        
        private void FocusAddressBar_Invoked(KeyboardAccelerator sender, KeyboardAcceleratorInvokedEventArgs args)
        {
            ViewModel.IsAddressBarVisible = true;
            AddressTextBox.Focus(FocusState.Programmatic);
            args.Handled = true;
        }

        private void OpenWaffle_Invoked(KeyboardAccelerator sender, KeyboardAcceleratorInvokedEventArgs args)
        {
            WaffleFlyout.ShowAt(WaffleButton);
            WaffleMenuSearch.Focus(FocusState.Programmatic);
            args.Handled = true;
        }

        private void ToggleFullscreen_Invoked(KeyboardAccelerator sender, KeyboardAcceleratorInvokedEventArgs args)
        {
            ViewModel.ToggleFullscreenCommand.Execute(null);
            args.Handled = true;
        }

        private void Reload_Invoked(KeyboardAccelerator sender, KeyboardAcceleratorInvokedEventArgs args)
        {
            ViewModel.ReloadCommand.Execute(null);
            args.Handled = true;
        }
    }
}
