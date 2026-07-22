using Microsoft.UI.Xaml;
using System;

namespace StreamDock.Services
{
    public class ThemeService : IThemeService
    {
        public void SetTheme(string themeName)
        {
            if (App.MainWindow?.Content is FrameworkElement rootElement)
            {
                if (Enum.TryParse<ElementTheme>(themeName, out var elementTheme))
                {
                    rootElement.RequestedTheme = elementTheme;
                }
            }
        }
    }
}
