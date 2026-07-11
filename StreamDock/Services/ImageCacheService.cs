using System;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Security.Cryptography;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Diagnostics;

namespace StreamDock.Services
{
    public class ImageCacheService : IImageCacheService
    {
        private const int ImageDownloadTimeoutSeconds = 15;
        private readonly IHttpClientFactory _httpClientFactory;
        private readonly string _baseCacheDirectory;

        public ImageCacheService(IHttpClientFactory httpClientFactory)
        {
            _httpClientFactory = httpClientFactory;
            
            // Build base directory under LocalApplicationData/StreamDock
            _baseCacheDirectory = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "StreamDock");
        }

        public async Task<string?> CacheRemoteImageAsync(string imageUrl, string subfolder, CancellationToken cancellationToken = default)
        {
            if (string.IsNullOrWhiteSpace(imageUrl))
            {
                return null;
            }

            try
            {
                if (!Uri.TryCreate(imageUrl, UriKind.Absolute, out var uri))
                {
                    return null;
                }

                // 1. Calculate Hash of the URL
                string urlHash;
                using (var sha256 = SHA256.Create())
                {
                    var bytes = Encoding.UTF8.GetBytes(imageUrl);
                    var hashBytes = sha256.ComputeHash(bytes);
                    urlHash = string.Concat(hashBytes.Select(b => b.ToString("x2")));
                }

                // 2. Determine File Extension
                var extension = Path.GetExtension(uri.AbsolutePath);
                if (string.IsNullOrWhiteSpace(extension) || extension.Length > 5)
                {
                    extension = ".png"; // Default fallback
                }

                // 3. Build relative and absolute paths
                var relativePath = Path.Combine("Cache", subfolder, $"{urlHash}{extension}");
                var absolutePath = Path.Combine(_baseCacheDirectory, relativePath);

                // 4. Check if already cached (implement asset reuse)
                if (File.Exists(absolutePath))
                {
                    // Return normalized relative path with forward slashes for database consistency
                    return relativePath.Replace('\\', '/');
                }

                // 5. Download remote image
                var client = _httpClientFactory.CreateClient("ImageDownloader");
                client.Timeout = TimeSpan.FromSeconds(ImageDownloadTimeoutSeconds);

                using (var response = await client.GetAsync(imageUrl, HttpCompletionOption.ResponseHeadersRead, cancellationToken))
                {
                    if (!response.IsSuccessStatusCode)
                    {
                        return null;
                    }

                    // Ensure target folder exists
                    var parentFolder = Path.GetDirectoryName(absolutePath);
                    if (parentFolder != null && !Directory.Exists(parentFolder))
                    {
                        Directory.CreateDirectory(parentFolder);
                    }

                    // Save stream to disk
                    using (var fs = new FileStream(absolutePath, FileMode.Create, FileAccess.Write, FileShare.None))
                    {
                        await response.Content.CopyToAsync(fs, cancellationToken);
                    }
                }

                return relativePath.Replace('\\', '/');
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"[ImageCacheService] Exception caching image from {imageUrl}: {ex}");
                return null;
            }
        }

        public string GetAbsoluteCachePath(string relativePath)
        {
            if (string.IsNullOrWhiteSpace(relativePath))
            {
                return string.Empty;
            }

            // Clean up any path manipulation attempts and make it absolute
            var normalizedRelative = relativePath.Replace('/', Path.DirectorySeparatorChar).Replace('\\', Path.DirectorySeparatorChar);
            
            // Remove leading separator if present to prevent Path.Combine breaking root
            if (normalizedRelative.StartsWith(Path.DirectorySeparatorChar.ToString()))
            {
                normalizedRelative = normalizedRelative.Substring(1);
            }

            return Path.Combine(_baseCacheDirectory, normalizedRelative);
        }
    }
}
