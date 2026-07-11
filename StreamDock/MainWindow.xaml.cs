using Microsoft.UI.Xaml;
using Microsoft.Extensions.DependencyInjection;
using StreamDock.Views;
using StreamDock.Services;

namespace StreamDock
{
    public partial class MainWindow : Window
    {
        public MainWindow()
        {
            this.InitializeComponent();

            // Set custom title bar drag region
            ExtendsContentIntoTitleBar = true;
            SetTitleBar(AppTitleBar);

            // Register frame inside NavigationService
            var navigationService = App.Host.Services.GetRequiredService<INavigationService>();
            navigationService.Initialize(ContentFrame);

            // Navigate to HomePage on startup
            navigationService.Navigate(typeof(HomePage));
        }
    }
}
