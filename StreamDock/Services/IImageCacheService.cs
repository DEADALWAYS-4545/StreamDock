using System.Threading;
using System.Threading.Tasks;

namespace StreamDock.Services
{
    public interface IImageCacheService
    {
        /// <summary>
        /// Downloads an image from a remote URL, hashes the URL to check if the file was already downloaded,
        /// caches it in the specified local subfolder, and returns the relative path.
        /// </summary>
        /// <param name="imageUrl">The remote image URL.</param>
        /// <param name="subfolder">The target cache subfolder (e.g., "Icons" or "Covers").</param>
        /// <param name="cancellationToken">Cancellation token.</param>
        /// <returns>The relative cache path (e.g., "Cache/Icons/abc123xyz.png"), or null if download fails.</returns>
        Task<string?> CacheRemoteImageAsync(string imageUrl, string subfolder, CancellationToken cancellationToken = default);

        /// <summary>
        /// Converts a stored relative cache path to its absolute physical directory path on disk.
        /// </summary>
        /// <param name="relativePath">The relative path retrieved from the database.</param>
        string GetAbsoluteCachePath(string relativePath);
    }
}
