using Microsoft.UI.Xaml;
using Microsoft.Extensions.Hosting;
using Microsoft.Extensions.DependencyInjection;
using StreamDock.Data;
using StreamDock.ViewModels;
using StreamDock.Services;
using System;
using Microsoft.EntityFrameworkCore;

#if DEBUG
using StreamDock.Diagnostics;
#endif

namespace StreamDock
{
    public partial class App : Application
    {
        public static IHost Host { get; private set; } = null!;
        public static Window? MainWindow { get; private set; }

        public App()
        {
            AppDomain.CurrentDomain.UnhandledException += (s, e) =>
            {
                if (e.ExceptionObject is Exception ex)
                    Logger.LogException("AppDomain.UnhandledException", ex);
            };

            System.Threading.Tasks.TaskScheduler.UnobservedTaskException += (s, e) =>
            {
                Logger.LogException("TaskScheduler.UnobservedTaskException", e.Exception);
            };

            this.UnhandledException += (s, e) =>
            {
                Logger.LogException("Application.UnhandledException", e.Exception);
            };

            this.InitializeComponent();

            Host = Microsoft.Extensions.Hosting.Host.CreateDefaultBuilder()
                .ConfigureServices((context, services) =>
                {
                    // Register data layer
                    services.AddStreamDockDataLayer();

                    // Register ViewModels
                    services.AddTransient<HomeViewModel>();
                    services.AddTransient<AppDialogViewModel>();
                    services.AddTransient<MoveToFolderViewModel>();
                    services.AddTransient<AppLauncherViewModel>();
                    services.AddTransient<CreateFolderViewModel>();
                    services.AddTransient<BrowserExperienceViewModel>();
                    services.AddTransient<BrowserTabViewModel>();
                    services.AddTransient<BrowserProfileDialogViewModel>();

                    // Register Services
                    services.AddSingleton<IBrowserStateService, BrowserStateService>();
                    services.AddSingleton<ISearchProviderService, GoogleSearchProvider>();

                    // Register main window
                    services.AddSingleton<MainWindow>();
                })
                .Build();
        }

        protected override async void OnLaunched(LaunchActivatedEventArgs args)
        {
            // Initialize database
            try
            {
                var factory = Host.Services.GetRequiredService<IDbContextFactory<AppDbContext>>();
                using var db = await factory.CreateDbContextAsync();
                await db.Database.MigrateAsync();
            }
            catch (Exception ex)
            {
                Console.WriteLine($"DB Migration failed on launch: {ex.Message}");
            }

#if DEBUG
            // In DEBUG mode, verify database and DI health on launch
            try
            {
                await DebugInfrastructureVerification.VerifyAsync(Host);
            }
            catch (Exception ex)
            {
                Console.WriteLine($"DI Diagnostic Verification failed: {ex.Message}");
            }
#endif

            // Show main window
            MainWindow = Host.Services.GetRequiredService<MainWindow>();
            MainWindow.Activate();
        }
    }
}
