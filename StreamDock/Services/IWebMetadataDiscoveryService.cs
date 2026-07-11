using System;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;

namespace StreamDock.Services
{
    public interface IWebMetadataDiscoveryService
    {
        /// <summary>
        /// Normalizes the URL, resolves redirects, downloads the webpage HTML, and parses it for Title, Description,
        /// Favicon/Apple icons, OpenGraph images, and theme colors. Exposes progress feedback.
        /// </summary>
        /// <param name="rawUrl">The user input raw URL.</param>
        /// <param name="progressCallback">Optional callback notifying the UI of current progress stages.</param>
        /// <param name="cancellationToken">Token to cancel discovery operations.</param>
        Task<DiscoveredMetadataModel> DiscoverAsync(string rawUrl, Action<DiscoveryStage>? progressCallback = null, CancellationToken cancellationToken = default);
    }
}
