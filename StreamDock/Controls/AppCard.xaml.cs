using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using StreamDock.Models;
using StreamDock.Services;
using System;

namespace StreamDock.Controls
{
    public partial class AppCard : UserControl
    {
        public static readonly DependencyProperty AppProperty =
            DependencyProperty.Register(nameof(App), typeof(AppModel), typeof(AppCard), new PropertyMetadata(null));

        public AppModel? App
        {
            get => (AppModel?)GetValue(AppProperty);
            set => SetValue(AppProperty, value);
        }

        public event EventHandler<AppModel>? OpenRequested;
        public event EventHandler<AppModel>? OpenInBrowserRequested;
        public event EventHandler<AppModel>? PinRequested;
        public event EventHandler<AppModel>? UnpinRequested;
        public event EventHandler<AppModel>? MoveToFolderRequested;
        public event EventHandler<AppModel>? EditRequested;
        public event EventHandler<AppModel>? CopyUrlRequested;
        public event EventHandler<AppModel>? DeleteRequested;

        public AppCard()
        {
            this.InitializeComponent();
        }

        private Visibility GetIconImageVisibility(string absoluteIconPath)
        {
            return string.IsNullOrEmpty(absoluteIconPath) ? Visibility.Collapsed : Visibility.Visible;
        }

        private Visibility GetFallbackIconVisibility(string absoluteIconPath)
        {
            return string.IsNullOrEmpty(absoluteIconPath) ? Visibility.Visible : Visibility.Collapsed;
        }

        private string GetPinText(bool isPinned)
        {
            return isPinned ? "Unpin from Top" : "Pin to Top";
        }

        private void Border_Tapped(object sender, Microsoft.UI.Xaml.Input.TappedRoutedEventArgs e)
        {
            if (App != null)
            {
                OpenRequested?.Invoke(this, App);
            }
        }

        private void Open_Click(object sender, RoutedEventArgs e)
        {
            if (App != null)
            {
                OpenRequested?.Invoke(this, App);
            }
        }

        private void OpenInBrowser_Click(object sender, RoutedEventArgs e)
        {
            if (App != null)
            {
                OpenInBrowserRequested?.Invoke(this, App);
            }
        }

        private void Delete_Click(object sender, RoutedEventArgs e)
        {
            if (App != null) DeleteRequested?.Invoke(this, App);
        }

        private void PinToggle_Click(object sender, RoutedEventArgs e)
        {
            if (App != null)
            {
                if (App.IsPinned)
                    UnpinRequested?.Invoke(this, App);
                else
                    PinRequested?.Invoke(this, App);
            }
        }

        private void MoveToFolder_Click(object sender, RoutedEventArgs e)
        {
            if (App != null) MoveToFolderRequested?.Invoke(this, App);
        }

        private void Edit_Click(object sender, RoutedEventArgs e)
        {
            if (App != null) EditRequested?.Invoke(this, App);
        }

        private void CopyUrl_Click(object sender, RoutedEventArgs e)
        {
            if (App != null) CopyUrlRequested?.Invoke(this, App);
        }
    }
}
