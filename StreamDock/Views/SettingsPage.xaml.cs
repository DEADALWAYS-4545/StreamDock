using System;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.Extensions.DependencyInjection;
using StreamDock.ViewModels;

namespace StreamDock.Views
{
    public sealed partial class SettingsPage : Page
    {
        public SettingsViewModel ViewModel { get; }

        public SettingsPage()
        {
            this.InitializeComponent();
            ViewModel = App.Host.Services.GetRequiredService<SettingsViewModel>();
            ViewModel.FolderError += ViewModel_FolderError;
            this.Loaded += SettingsPage_Loaded;
        }

        private async void ViewModel_FolderError(object? sender, string message)
        {
            var dialog = new ContentDialog
            {
                Title = "Folder Not Found",
                Content = message,
                CloseButtonText = "OK",
                XamlRoot = this.XamlRoot
            };
            await dialog.ShowAsync();
        }

        private async void SettingsPage_Loaded(object sender, RoutedEventArgs e)
        {
            await ViewModel.InitializeAsync();
        }

        private async System.Threading.Tasks.Task<bool> ShowConfirmationAsync(string title, string message)
        {
            var dialog = new ContentDialog
            {
                Title = title,
                Content = message,
                PrimaryButtonText = "Yes",
                CloseButtonText = "Cancel",
                DefaultButton = ContentDialogButton.Close,
                XamlRoot = this.XamlRoot
            };
            
            var result = await dialog.ShowAsync();
            return result == ContentDialogResult.Primary;
        }

        private async void ClearBrowserCache_Click(object sender, RoutedEventArgs e)
        {
            if (await ShowConfirmationAsync("Clear Browser Cache", "Are you sure you want to clear the browser cache for all profiles?"))
            {
                ViewModel.ClearBrowserCacheCommand.Execute(null);
            }
        }

        private async void ResetBrowserProfiles_Click(object sender, RoutedEventArgs e)
        {
            if (await ShowConfirmationAsync("Reset Browser Profiles", "This will sign you out of every web application stored inside StreamDock.\n\nApplications, metadata, and settings will remain intact.\n\nAre you sure you want to reset all browser profiles?"))
            {
                ViewModel.ResetBrowserProfilesCommand.Execute(null);
            }
        }

        private async void CleanUpStorage_Click(object sender, RoutedEventArgs e)
        {
            if (await ShowConfirmationAsync("Clean Up Storage", "Are you sure you want to clean up unused cache and orphaned files?"))
            {
                var report = await ViewModel.CleanUpStorageAsync();

                string message = $"Files removed: {report.FilesRemoved}\n" +
                                 $"Bytes freed: {FormatSize(report.BytesFreed)}\n" +
                                 $"Database optimized: {(report.DatabaseOptimized ? "Yes" : "No")}\n\n" +
                                 $"Storage before: {FormatSize(report.StorageBefore)}\n" +
                                 $"Storage after: {FormatSize(report.StorageAfter)}";

                if (!string.IsNullOrEmpty(report.GrowthReason))
                {
                    message += $"\n\nNote: {report.GrowthReason}";
                }

                var dialog = new ContentDialog
                {
                    Title = "Cleanup Complete",
                    Content = message,
                    CloseButtonText = "OK",
                    XamlRoot = this.XamlRoot
                };
                await dialog.ShowAsync();
            }
        }

        private string FormatSize(long bytes)
        {
            string[] sizes = { "B", "KB", "MB", "GB", "TB" };
            double len = bytes;
            int order = 0;
            while (len >= 1024 && order < sizes.Length - 1)
            {
                order++;
                len = len / 1024;
            }
            return $"{len:0.##} {sizes[order]}";
        }
    }
}
