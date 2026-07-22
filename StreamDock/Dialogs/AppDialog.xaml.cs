using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using StreamDock.ViewModels;

namespace StreamDock.Dialogs
{
    public sealed partial class AppDialog : ContentDialog
    {
        public AppDialogViewModel ViewModel { get; }

        public AppDialog(AppDialogViewModel viewModel)
        {
            this.InitializeComponent();
            ViewModel = viewModel;
            this.Loaded += AppDialog_Loaded;
        }

        private async void AppDialog_Loaded(object sender, RoutedEventArgs e)
        {
            await ViewModel.LoadProfilesAsync();
        }

        private Visibility GetVisibility(bool isVisible) => isVisible ? Visibility.Visible : Visibility.Collapsed;
        
        private bool GetErrorVisibility(string errorMessage) => !string.IsNullOrWhiteSpace(errorMessage);

        private async void ContentDialog_PrimaryButtonClick(ContentDialog sender, ContentDialogButtonClickEventArgs args)
        {
            var def = args.GetDeferral();
            await ViewModel.SaveAppAsync();
            if (!string.IsNullOrWhiteSpace(ViewModel.ErrorMessage))
            {
                args.Cancel = true;
            }
            def.Complete();
        }
    }
}
