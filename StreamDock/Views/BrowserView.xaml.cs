using System;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using StreamDock.ViewModels;

namespace StreamDock.Views
{
    public sealed partial class BrowserView : UserControl
    {
        public static readonly DependencyProperty ViewModelProperty =
            DependencyProperty.Register(nameof(ViewModel), typeof(BrowserTabViewModel), typeof(BrowserView), new PropertyMetadata(null));

        public BrowserTabViewModel? ViewModel
        {
            get => (BrowserTabViewModel?)GetValue(ViewModelProperty);
            set => SetValue(ViewModelProperty, value);
        }

        public BrowserView()
        {
            this.InitializeComponent();
        }

        public async Task InitializeTabAsync(string profilePath, string initialUrl, CancellationToken cancellationToken = default)
        {
            if (ViewModel != null)
            {
                ViewModel.IsLoading = true;
                await ViewModel.Engine.InitializeAsync(BrowserWebView, profilePath, cancellationToken);
                ViewModel.Navigate(initialUrl);
            }
        }

        public void Cleanup()
        {
            BrowserWebView?.Close();
        }
    }
}
