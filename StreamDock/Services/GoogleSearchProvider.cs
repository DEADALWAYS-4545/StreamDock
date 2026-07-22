using System;
using System.Text.RegularExpressions;
using System.Web;

namespace StreamDock.Services
{
    public class GoogleSearchProvider : ISearchProviderService
    {
        public string GetSearchUrl(string query)
        {
            return $"https://www.google.com/search?q={HttpUtility.UrlEncode(query)}";
        }

        public bool IsSearchQuery(string input)
        {
            if (string.IsNullOrWhiteSpace(input)) return false;
            
            input = input.Trim();

            // If it has spaces (and isn't just leading/trailing), it's likely a search query
            if (input.Contains(' ')) return true;

            // If it doesn't have a dot, it's likely a search query (e.g. "pizza" vs "pizza.com")
            if (!input.Contains('.')) return true;

            // Check if it's a valid URL with scheme
            if (Uri.TryCreate(input, UriKind.Absolute, out var uriResult) &&
                (uriResult.Scheme == Uri.UriSchemeHttp || uriResult.Scheme == Uri.UriSchemeHttps))
            {
                return false;
            }

            // Check if it's a valid URL without scheme by faking the scheme
            if (Uri.TryCreate("https://" + input, UriKind.Absolute, out var fakeUriResult) &&
                fakeUriResult.Host.Contains('.'))
            {
                return false;
            }

            return true;
        }

        public string NormalizeUrl(string input)
        {
            if (string.IsNullOrWhiteSpace(input)) return string.Empty;

            var targetUrl = input.Trim();
            if (!targetUrl.StartsWith("http://", StringComparison.OrdinalIgnoreCase) && 
                !targetUrl.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
            {
                targetUrl = "https://" + targetUrl;
            }
            return targetUrl;
        }
    }
}
