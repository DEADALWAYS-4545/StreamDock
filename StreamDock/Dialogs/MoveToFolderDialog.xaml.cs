using System;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using StreamDock.ViewModels;

namespace StreamDock.Dialogs
{
    public sealed partial class MoveToFolderDialog : ContentDialog
    {
        public MoveToFolderViewModel ViewModel { get; }

        public MoveToFolderDialog(MoveToFolderViewModel viewModel)
        {
            this.InitializeComponent();
            ViewModel = viewModel;
        }

        private Visibility GetVisibility(bool isVisible) => isVisible ? Visibility.Visible : Visibility.Collapsed;
        
        private bool GetErrorVisibility(string errorMessage) => !string.IsNullOrWhiteSpace(errorMessage);

        private async void ContentDialog_PrimaryButtonClick(ContentDialog sender, ContentDialogButtonClickEventArgs args)
        {
            var def = args.GetDeferral();
            await ViewModel.MoveAppAsync();
            if (!string.IsNullOrWhiteSpace(ViewModel.ErrorMessage))
            {
                args.Cancel = true;
            }
            def.Complete();
        }
    }
}
