using System;

namespace StreamDock
{
    internal class Program
    {
        [STAThread]
        private static void Main(string[] args)
        {
            // Initialize WinRT COM wrappers
            WinRT.ComWrappersSupport.InitializeComWrappers();

            // Start the WinUI application thread
            Microsoft.UI.Xaml.Application.Start((p) => new App());
        }
    }
}
