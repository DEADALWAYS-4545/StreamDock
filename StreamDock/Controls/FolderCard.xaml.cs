using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using StreamDock.Models;
using System;
using System.Collections.Generic;
using System.Linq;

namespace StreamDock.Controls
{
    public partial class FolderCard : UserControl
    {
        public static readonly DependencyProperty FolderProperty =
            DependencyProperty.Register(nameof(Folder), typeof(FolderModel), typeof(FolderCard), new PropertyMetadata(null));

        public FolderModel? Folder
        {
            get => (FolderModel?)GetValue(FolderProperty);
            set => SetValue(FolderProperty, value);
        }

        public event EventHandler<FolderModel>? OpenRequested;
        public event EventHandler<FolderModel>? RenameRequested;
        public event EventHandler<FolderModel>? DeleteRequested;
        public event EventHandler<Guid>? AppDropped;

        public FolderCard()
        {
            this.InitializeComponent();
        }

        private IEnumerable<AppModel> GetPreviewApps(ICollection<AppModel> apps)
        {
            if (apps == null) return Enumerable.Empty<AppModel>();
            return apps.Take(4);
        }

        private string GetItemCountText(int count)
        {
            return count == 1 ? "1 app" : $"{count} apps";
        }

        private void Border_Tapped(object sender, Microsoft.UI.Xaml.Input.TappedRoutedEventArgs e)
        {
            if (Folder != null)
            {
                OpenRequested?.Invoke(this, Folder);
            }
        }

        private void Open_Click(object sender, RoutedEventArgs e)
        {
            if (Folder != null)
            {
                OpenRequested?.Invoke(this, Folder);
            }
        }

        private void Rename_Click(object sender, RoutedEventArgs e)
        {
            if (Folder != null) RenameRequested?.Invoke(this, Folder);
        }

        private void Delete_Click(object sender, RoutedEventArgs e)
        {
            if (Folder != null) DeleteRequested?.Invoke(this, Folder);
        }

        private void Border_DragOver(object sender, DragEventArgs e)
        {
            e.AcceptedOperation = Windows.ApplicationModel.DataTransfer.DataPackageOperation.Move;
        }

        private async void Border_Drop(object sender, DragEventArgs e)
        {
            if (Folder == null) return;
            var def = e.GetDeferral();
            try
            {
                if (e.DataView.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.Text))
                {
                    var idText = await e.DataView.GetTextAsync();
                    if (Guid.TryParse(idText, out Guid appId))
                    {
                        AppDropped?.Invoke(this, appId);
                    }
                }
            }
            finally
            {
                def.Complete();
            }
        }
    }
}
