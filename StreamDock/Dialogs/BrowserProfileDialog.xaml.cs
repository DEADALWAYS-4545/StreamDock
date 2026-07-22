using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using StreamDock.ViewModels;

namespace StreamDock.Dialogs
{
    public sealed partial class BrowserProfileDialog : ContentDialog
    {
        public BrowserProfileDialogViewModel ViewModel { get; }

        public BrowserProfileDialog(BrowserProfileDialogViewModel viewModel)
        {
            this.InitializeComponent();
            ViewModel = viewModel;
        }

        private Visibility GetVisibility(bool isVisible) => isVisible ? Visibility.Visible : Visibility.Collapsed;
    }
}
