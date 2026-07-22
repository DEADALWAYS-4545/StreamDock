using Microsoft.EntityFrameworkCore;
using Microsoft.Extensions.DependencyInjection;
using StreamDock.Repositories;
using StreamDock.Services;

namespace StreamDock.Data
{
    public static class DependencyInjection
    {
        public static IServiceCollection AddStreamDockDataLayer(this IServiceCollection services)
        {
            // Register DbContextFactory. This will use the parameterless constructor of AppDbContext,
            // which falls back to OnConfiguring for the SQLite file path configuration.
            services.AddDbContextFactory<AppDbContext>();

            // Register HttpClientFactory
            services.AddHttpClient();

            // Register Navigation
            services.AddSingleton<INavigationService, NavigationService>();
            services.AddSingleton<IDbContextAccessor, DbContextAccessor>();

            // Register Repositories as Transient as recommended
            services.AddTransient<IAppRepository, AppRepository>();
            services.AddTransient<IBrowserProfileRepository, BrowserProfileRepository>();
            services.AddTransient<IMetadataCacheRepository, MetadataCacheRepository>();
            services.AddTransient<ISettingRepository, SettingRepository>();
            services.AddTransient<IFolderRepository, FolderRepository>();

            // Register Services
            services.AddTransient<ITransactionService, TransactionService>();
            services.AddTransient<IAppCreationService, AppCreationService>();
            services.AddTransient<IApplicationService, ApplicationService>();
            services.AddTransient<IFolderManagementService, FolderManagementService>();
            services.AddTransient<IWebMetadataDiscoveryService, WebMetadataDiscoveryService>();
            services.AddSingleton<IImageCacheService, ImageCacheService>();
            services.AddSingleton<IBrowserEnvironmentManager, BrowserEnvironmentManager>();
            services.AddTransient<IBrowserEngine, WebView2BrowserEngine>();
            services.AddTransient<IBrowserProfileService, BrowserProfileService>();
            services.AddSingleton<IBrowserTabFactory, BrowserTabFactory>();
            services.AddSingleton<ISettingsService, SettingsService>();
            services.AddSingleton<IThemeService, ThemeService>();
            services.AddSingleton<IDispatcherService, DispatcherService>();

            // Register ViewModels
            services.AddTransient<StreamDock.ViewModels.SettingsViewModel>();

            return services;
        }
    }
}
