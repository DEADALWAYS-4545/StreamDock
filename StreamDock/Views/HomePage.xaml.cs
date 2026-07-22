using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.Extensions.DependencyInjection;
using StreamDock.ViewModels;
using StreamDock.Models;
using System;
using StreamDock.Dialogs;
using StreamDock.Services;
using Windows.ApplicationModel.DataTransfer;
using System.Linq;

namespace StreamDock.Views
{
    public partial class HomePage : Page
    {
        public HomeViewModel ViewModel { get; }
        private readonly INavigationService _navigationService;

        public HomePage()
        {
            this.InitializeComponent();
            
            ViewModel = App.Host.Services.GetRequiredService<HomeViewModel>();
            _navigationService = App.Host.Services.GetRequiredService<INavigationService>();
            
            this.Loaded += HomePage_Loaded;
        }

        private async void HomePage_Loaded(object sender, RoutedEventArgs e)
        {
            await ViewModel.LoadApplicationsAsync();
        }

        private Visibility GetVisibility(bool condition) => condition ? Visibility.Visible : Visibility.Collapsed;
        private Visibility GetVisibility(int count) => count > 0 ? Visibility.Visible : Visibility.Collapsed;
        private Visibility GetInverseVisibility(bool condition) => condition ? Visibility.Collapsed : Visibility.Visible;

        private async void AddApp_Click(object sender, RoutedEventArgs e)
        {
            var appDialogViewModel = App.Host.Services.GetRequiredService<AppDialogViewModel>();
            appDialogViewModel.InitializeForAdd();
            var dialog = new AppDialog(appDialogViewModel) { XamlRoot = this.XamlRoot };
            appDialogViewModel.RequestClose += () => dialog.Hide();
            if (await dialog.ShowAsync() == ContentDialogResult.Primary)
            {
                await ViewModel.RefreshAsync();
            }
        }

        private async void AddFolder_Click(object sender, RoutedEventArgs e)
        {
            var createFolderViewModel = App.Host.Services.GetRequiredService<CreateFolderViewModel>();
            var dialog = new CreateFolderDialog(createFolderViewModel) { XamlRoot = this.XamlRoot };
            createFolderViewModel.RequestClose += () => dialog.Hide();
            if (await dialog.ShowAsync() == ContentDialogResult.Primary)
            {
                await ViewModel.RefreshAsync();
            }
        }

        private void Settings_Click(object sender, RoutedEventArgs e)
        {
            _navigationService.Navigate(typeof(SettingsPage));
        }

        private void BackFromFolder_Click(object sender, RoutedEventArgs e)
        {
            ViewModel.CloseFolderCommand.Execute(null);
        }

        // App Card Events
        private void AppCard_OpenRequested(object sender, AppModel app)
        {
            if (app != null) ViewModel.LaunchAppCommand.Execute(app);
        }

        private void AppCard_OpenInBrowserRequested(object sender, AppModel app)
        {
            if (app != null) ViewModel.OpenAppInBrowserCommand.Execute(app);
        }

        private async void AppCard_DeleteRequested(object sender, AppModel app)
        {
            var dialog = new ContentDialog
            {
                Title = "Delete Application",
                Content = $"Are you sure you want to permanently delete '{app.DisplayName}'?",
                PrimaryButtonText = "Delete",
                CloseButtonText = "Cancel",
                DefaultButton = ContentDialogButton.Close,
                XamlRoot = this.XamlRoot
            };
            if (await dialog.ShowAsync() == ContentDialogResult.Primary)
                ViewModel.DeleteApplicationCommand.Execute(app.Id);
        }

        private void AppCard_PinRequested(object sender, AppModel app) => ViewModel.PinAppCommand.Execute(app.Id);
        private void AppCard_UnpinRequested(object sender, AppModel app) => ViewModel.UnpinAppCommand.Execute(app.Id);
        
        private async void AppCard_MoveToFolderRequested(object sender, AppModel app)
        {
            var moveViewModel = App.Host.Services.GetRequiredService<MoveToFolderViewModel>();
            await moveViewModel.InitializeAsync(app.Id);
            var dialog = new MoveToFolderDialog(moveViewModel) { XamlRoot = this.XamlRoot };
            moveViewModel.RequestClose += () => dialog.Hide();
            if (await dialog.ShowAsync() == ContentDialogResult.Primary)
            {
                await ViewModel.RefreshAsync();
            }
        }

        private async void AppCard_EditRequested(object sender, AppModel app)
        {
            var appDialogViewModel = App.Host.Services.GetRequiredService<AppDialogViewModel>();
            appDialogViewModel.InitializeForEdit(app);
            var dialog = new AppDialog(appDialogViewModel) { XamlRoot = this.XamlRoot };
            appDialogViewModel.RequestClose += () => dialog.Hide();
            if (await dialog.ShowAsync() == ContentDialogResult.Primary)
            {
                await ViewModel.RefreshAsync();
            }
        }

        private void AppCard_CopyUrlRequested(object sender, AppModel app)
        {
            var dp = new DataPackage();
            dp.SetText(app.OriginalUrl);
            Clipboard.SetContent(dp);
        }

        // Folder Card Events
        private void FolderCard_OpenRequested(object sender, FolderModel folder)
        {
            ViewModel.OpenFolderCommand.Execute(folder);
        }

        private void FolderCard_AppDropped(object sender, Guid appId)
        {
            if (sender is StreamDock.Controls.FolderCard card && card.Folder != null)
            {
                ViewModel.MoveAppCommand.Execute(new MoveAppArgs { AppId = appId, TargetFolderId = card.Folder.Id, NewOrderIndex = null });
            }
        }

        private async void FolderCard_RenameRequested(object sender, FolderModel folder)
        {
            var textBox = new TextBox { Text = folder.Name };
            var dialog = new ContentDialog
            {
                Title = "Rename Folder",
                Content = textBox,
                PrimaryButtonText = "Rename",
                CloseButtonText = "Cancel",
                XamlRoot = this.XamlRoot
            };
            if (await dialog.ShowAsync() == ContentDialogResult.Primary)
                ViewModel.RenameFolderCommand.Execute(new RenameFolderArgs { FolderId = folder.Id, NewName = textBox.Text });
        }

        private async void FolderCard_DeleteRequested(object sender, FolderModel folder)
        {
            var dialog = new ContentDialog
            {
                Title = "Delete Folder",
                Content = $"Are you sure you want to delete '{folder.Name}'? The applications inside will be moved to the root workspace.",
                PrimaryButtonText = "Delete",
                CloseButtonText = "Cancel",
                XamlRoot = this.XamlRoot
            };
            if (await dialog.ShowAsync() == ContentDialogResult.Primary)
                ViewModel.DeleteFolderCommand.Execute(folder.Id);
        }

        // Drag and Drop
        private void Grid_DragItemsStarting(object sender, DragItemsStartingEventArgs e)
        {
            if (e.Items.FirstOrDefault() is AppModel app)
            {
                e.Data.SetText(app.Id.ToString());
                e.Data.RequestedOperation = DataPackageOperation.Move;
            }
        }

        private void Grid_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = DataPackageOperation.Move;
        }

        private async void Grid_Drop(object sender, DragEventArgs e)
        {
            var def = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(StandardDataFormats.Text))
                {
                    var idText = await e.DataView.GetTextAsync();
                    if (Guid.TryParse(idText, out Guid appId))
                    {
                        var gridView = sender as GridView;
                        
                        // Calculate insertion index
                        var position = e.GetPosition(gridView);
                        // Simplified: in a real robust implementation, we map position to exact index. 
                        // For Phase 3B UI, if we just drop into the GridView, we append or use a library.
                        // We will just append to root/folder for now, or use the target index.
                        
                        Guid targetFolderId = ViewModel.IsFolderView && ViewModel.CurrentFolder != null 
                            ? ViewModel.CurrentFolder.Id 
                            : Guid.Empty;

                        ViewModel.MoveAppCommand.Execute(new MoveAppArgs { AppId = appId, TargetFolderId = targetFolderId, NewOrderIndex = null });
                    }
                }
            }
            finally
            {
                def.Complete();
            }
        }
    }
}
