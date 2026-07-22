using System;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;
using StreamDock.Repositories;

namespace StreamDock.Services
{
    public class AppCreationService : IAppCreationService
    {
        private readonly IAppRepository _appRepository;
        private readonly IMetadataCacheRepository _metadataCacheRepository;
        private readonly IImageCacheService _imageCacheService;
        private readonly IBrowserProfileService _browserProfileService;

        public AppCreationService(
            IAppRepository appRepository,
            IMetadataCacheRepository metadataCacheRepository,
            IImageCacheService imageCacheService,
            IBrowserProfileService browserProfileService)
        {
            _appRepository = appRepository;
            _metadataCacheRepository = metadataCacheRepository;
            _imageCacheService = imageCacheService;
            _browserProfileService = browserProfileService;
        }

        public async Task<AppModel> CreateApplicationAsync(string targetUrl, string? displayName = null, string? description = null, string? iconImageUrl = null, string? coverImageUrl = null, string? accentColorHex = null, CancellationToken cancellationToken = default)
        {
            // Normalize inputs
            targetUrl = targetUrl.Trim();
            if (!targetUrl.StartsWith("http://", StringComparison.OrdinalIgnoreCase) && 
                !targetUrl.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
            {
                targetUrl = "https://" + targetUrl;
            }

            if (!Uri.TryCreate(targetUrl, UriKind.Absolute, out Uri? uriResult))
            {
                throw new ArgumentException("Invalid URL format.", nameof(targetUrl));
            }

            var appId = Guid.NewGuid();
            var profileId = Guid.NewGuid();

            // 1. Download and Cache Remote Images via ImageCacheService
                // Cache paths stored in database are RELATIVE (e.g. Cache/Icons/<hash>.png)
                string localIconRelativePath = string.Empty;
                if (!string.IsNullOrWhiteSpace(iconImageUrl))
                {
                    var resolvedIcon = await _imageCacheService.CacheRemoteImageAsync(iconImageUrl, "Icons", cancellationToken);
                    if (resolvedIcon != null)
                    {
                        localIconRelativePath = resolvedIcon;
                    }
                }

                string localCoverRelativePath = string.Empty;
                if (!string.IsNullOrWhiteSpace(coverImageUrl))
                {
                    var resolvedCover = await _imageCacheService.CacheRemoteImageAsync(coverImageUrl, "Covers", cancellationToken);
                    if (resolvedCover != null)
                    {
                        localCoverRelativePath = resolvedCover;
                    }
                }

                var defaultProfile = await _browserProfileService.GetOrCreateDefaultProfileAsync(cancellationToken)
                    ?? throw new InvalidOperationException("Failed to resolve a default Browser Profile.");
                
                var app = new AppModel
                {
                    Id = appId,
                    DisplayName = string.IsNullOrWhiteSpace(displayName) ? uriResult.Host : displayName.Trim(),
                    OriginalUrl = targetUrl,
                    ResolvedUrl = targetUrl, // Standard redirect checks already set resolved targets
                    Description = description ?? string.Empty,
                    IconPath = localIconRelativePath,
                    CoverImagePath = localCoverRelativePath,
                    AccentColorHex = accentColorHex ?? string.Empty,
                    CreatedDate = DateTime.UtcNow,
                    ModifiedDate = DateTime.UtcNow,
                    BrowserProfileId = defaultProfile.Id
                };

                // 3. Persist Application
                await _appRepository.AddAsync(app, cancellationToken);

                // 4. Build and Persist original discovered cache record
                var cache = new MetadataCacheModel
                {
                    Id = Guid.NewGuid(),
                    ApplicationId = appId,
                    DiscoveredTitle = app.DisplayName,
                    DiscoveredDescription = app.Description ?? string.Empty,
                    DiscoveredIconPath = localIconRelativePath,
                    DiscoveredCoverImagePath = localCoverRelativePath,
                    DiscoveredAccentColorHex = accentColorHex ?? string.Empty,
                    DiscoveryDate = DateTime.UtcNow,
                    MetadataVersion = 1
                };

                await _metadataCacheRepository.AddOrUpdateAsync(cache, cancellationToken);

                return app;
        }
    }
}
