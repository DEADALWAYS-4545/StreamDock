using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using StreamDock.ViewModels;

namespace StreamDock.Dialogs
{
    public partial class AddAppDialog : ContentDialog
    {
        public AddAppViewModel ViewModel { get; }

        public AddAppDialog(AddAppViewModel viewModel)
        {
            ViewModel = viewModel;
            this.InitializeComponent();
            this.Bindings.Initialize();
        }

        private async void ContentDialog_PrimaryButtonClick(ContentDialog sender, ContentDialogButtonClickEventArgs args)
        {
            // Prevent auto closing so we can perform validation and loading
            args.Cancel = true;

            await ViewModel.AddAppAsync();
        }

        private void ContentDialog_SecondaryButtonClick(ContentDialog sender, ContentDialogButtonClickEventArgs args)
        {
            ViewModel.Cancel();
        }

        private Visibility GetErrorMessageVisibility(string error)
        {
            return string.IsNullOrEmpty(error) ? Visibility.Collapsed : Visibility.Visible;
        }

        private Visibility GetLoadingVisibility(bool isLoading)
        {
            return isLoading ? Visibility.Visible : Visibility.Collapsed;
        }

        private Visibility GetFinishedStageVisibility(bool isLoading, string stage)
        {
            return (!isLoading && !string.IsNullOrEmpty(stage)) ? Visibility.Visible : Visibility.Collapsed;
        }

        private Visibility GetPreviewVisibility(bool isCompleted)
        {
            return isCompleted ? Visibility.Visible : Visibility.Collapsed;
        }

        private Microsoft.UI.Xaml.Media.Imaging.BitmapImage? GetIconImageSource(string url)
        {
            if (string.IsNullOrWhiteSpace(url)) return null;
            if (!Uri.TryCreate(url, UriKind.Absolute, out var uri)) return null;
            return new Microsoft.UI.Xaml.Media.Imaging.BitmapImage(uri);
        }

        private Microsoft.UI.Xaml.Media.Brush GetAccentColorBrush(string hex)
        {
            if (string.IsNullOrWhiteSpace(hex))
            {
                return new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Transparent);
            }
            try
            {
                var cleanHex = hex.Trim().Replace("#", "");
                if (cleanHex.Length == 6)
                {
                    byte r = System.Convert.ToByte(cleanHex.Substring(0, 2), 16);
                    byte g = System.Convert.ToByte(cleanHex.Substring(2, 2), 16);
                    byte b = System.Convert.ToByte(cleanHex.Substring(4, 2), 16);
                    return new Microsoft.UI.Xaml.Media.SolidColorBrush(Windows.UI.Color.FromArgb(255, r, g, b));
                }
            }
            catch { }
            return new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Transparent);
        }
    }
}
