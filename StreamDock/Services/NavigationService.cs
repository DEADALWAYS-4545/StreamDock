using Microsoft.UI.Xaml.Controls;
using System;

namespace StreamDock.Services
{
    public class NavigationService : INavigationService
    {
        private Frame? _frame;

        public void Initialize(Frame frame)
        {
            _frame = frame;
        }

        public void Navigate(Type pageType, object? parameter = null)
        {
            if (_frame == null)
            {
                throw new InvalidOperationException("NavigationService has not been initialized with a Frame.");
            }
            _frame.Navigate(pageType, parameter);
        }

        public void GoBack()
        {
            if (_frame != null && _frame.CanGoBack)
            {
                _frame.GoBack();
            }
        }

        public bool CanGoBack => _frame?.CanGoBack ?? false;
    }
}
