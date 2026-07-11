using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.Extensions.DependencyInjection;
using StreamDock.ViewModels;
using StreamDock.Models;
using System;
using StreamDock.Dialogs;
using StreamDock.Repositories;
using StreamDock.Services;

namespace StreamDock.Views
{
    public partial class HomePage : Page
    {
        public HomeViewModel ViewModel { get; }
        private readonly INavigationService _navigationService;
 
        public HomePage()
        {
            this.InitializeComponent();
            
            // Resolve services from DI
            ViewModel = App.Host.Services.GetRequiredService<HomeViewModel>();
            _navigationService = App.Host.Services.GetRequiredService<INavigationService>();
            
            this.Loaded += HomePage_Loaded;
        }
 
        private async void HomePage_Loaded(object sender, RoutedEventArgs e)
        {
            await ViewModel.LoadApplicationsAsync();
        }
 
        private Visibility GetVisibility(bool isEmpty) => isEmpty ? Visibility.Visible : Visibility.Collapsed;
        private Visibility GetInverseVisibility(bool isEmpty) => isEmpty ? Visibility.Collapsed : Visibility.Visible;
 
        private async void AddApp_Click(object sender, RoutedEventArgs e)
        {
            var addAppViewModel = App.Host.Services.GetRequiredService<AddAppViewModel>();
            var dialog = new AddAppDialog(addAppViewModel)
            {
                XamlRoot = this.XamlRoot
            };

            addAppViewModel.RequestClose += () => dialog.Hide();

            await dialog.ShowAsync();
            
            // Refresh list
            await ViewModel.LoadApplicationsAsync();
        }
 
        private void Settings_Click(object sender, RoutedEventArgs e)
        {
            // Settings page implementation is postponed.
        }
 
        private void AppCard_OpenRequested(object sender, AppModel app)
        {
            if (app != null)
            {
                _navigationService.Navigate(typeof(BrowserPage), app.Id);
            }
        }

        private async void AppCard_DeleteRequested(object sender, AppModel app)
        {
            var deleteDialog = new ContentDialog
            {
                Title = "Delete Application",
                Content = $"Are you sure you want to permanently delete '{app.DisplayName}'?",
                PrimaryButtonText = "Delete",
                CloseButtonText = "Cancel",
                DefaultButton = ContentDialogButton.Close,
                XamlRoot = this.XamlRoot
            };

            var result = await deleteDialog.ShowAsync();
            if (result == ContentDialogResult.Primary)
            {
                await ViewModel.DeleteApplicationCommand.ExecuteAsync(app.Id);
            }
        }
    }
}
