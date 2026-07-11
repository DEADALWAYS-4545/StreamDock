using Microsoft.UI.Xaml.Controls;
using System;

namespace StreamDock.Services
{
    public interface INavigationService
    {
        /// <summary>
        /// Registers the root Frame that navigation will modify.
        /// </summary>
        void Initialize(Frame frame);

        /// <summary>
        /// Navigates to a page by its Type, passing optional arguments.
        /// </summary>
        void Navigate(Type pageType, object? parameter = null);

        /// <summary>
        /// Navigates backward in the navigation stack.
        /// </summary>
        void GoBack();

        /// <summary>
        /// Gets whether the frame navigation stack can go backward.
        /// </summary>
        bool CanGoBack { get; }
    }
}
