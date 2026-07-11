using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;

namespace StreamDock.Services
{
    public interface IAppCreationService
    {
        /// <summary>
        /// Orchestrates the validation, remote asset caching, browser profile creation,
        /// metadata caching, and database persistence operations for a new application.
        /// </summary>
        Task<AppModel> CreateApplicationAsync(
            string originalUrl,
            string displayName,
            string description,
            string iconUrl,
            string coverImageUrl,
            string accentColorHex,
            CancellationToken cancellationToken = default);
    }
}
