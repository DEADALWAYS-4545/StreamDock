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

            // Register Repositories as Transient as recommended
            services.AddTransient<IAppRepository, AppRepository>();
            services.AddTransient<IBrowserProfileRepository, BrowserProfileRepository>();
            services.AddTransient<IMetadataCacheRepository, MetadataCacheRepository>();
            services.AddTransient<ISettingRepository, SettingRepository>();

            // Register Services
            services.AddTransient<IAppCreationService, AppCreationService>();
            services.AddTransient<IWebMetadataDiscoveryService, WebMetadataDiscoveryService>();
            services.AddSingleton<IImageCacheService, ImageCacheService>();
            services.AddTransient<IBrowserService, BrowserService>();

            return services;
        }
    }
}
