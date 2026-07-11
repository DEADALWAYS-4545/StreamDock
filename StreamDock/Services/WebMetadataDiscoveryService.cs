using System;
using System.IO;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using System.Diagnostics;
using HtmlAgilityPack;
using StreamDock.Models;

namespace StreamDock.Services
{
    public class WebMetadataDiscoveryService : IWebMetadataDiscoveryService
    {
        private const int HttpClientTimeoutSeconds = 10;
        private readonly IHttpClientFactory _httpClientFactory;

        public WebMetadataDiscoveryService(IHttpClientFactory httpClientFactory)
        {
            _httpClientFactory = httpClientFactory;
        }

        public async Task<DiscoveredMetadataModel> DiscoverAsync(string rawUrl, Action<DiscoveryStage>? progressCallback = null, CancellationToken cancellationToken = default)
        {
            progressCallback?.Invoke(DiscoveryStage.NormalizingUrl);
            
            if (string.IsNullOrWhiteSpace(rawUrl))
            {
                throw new ArgumentException("URL cannot be empty.");
            }

            var normalizedUrl = rawUrl.Trim();
            if (!normalizedUrl.StartsWith("http://", StringComparison.OrdinalIgnoreCase) && 
                !normalizedUrl.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
            {
                normalizedUrl = "https://" + normalizedUrl;
            }

            if (!Uri.TryCreate(normalizedUrl, UriKind.Absolute, out var baseUri) || 
                (baseUri.Scheme != Uri.UriSchemeHttp && baseUri.Scheme != Uri.UriSchemeHttps))
            {
                throw new ArgumentException("Please enter a valid HTTP or HTTPS URL.");
            }

            var model = new DiscoveredMetadataModel
            {
                DiscoveredUrl = normalizedUrl,
                Title = baseUri.Host, // Default fallback title
                Description = $"Saved application from {baseUri.Host}."
            };

            progressCallback?.Invoke(DiscoveryStage.Connecting);

            var client = _httpClientFactory.CreateClient("WebDiscovery");
            client.Timeout = TimeSpan.FromSeconds(HttpClientTimeoutSeconds);

            HttpResponseMessage? response = null;
            string htmlContent = string.Empty;
            string resolvedUrl = normalizedUrl;

            try
            {
                // Send GET request. This automatically resolves redirects and checks connectivity.
                response = await client.GetAsync(normalizedUrl, HttpCompletionOption.ResponseHeadersRead, cancellationToken);
                
                if (response.RequestMessage?.RequestUri != null)
                {
                    resolvedUrl = response.RequestMessage.RequestUri.ToString();
                    baseUri = response.RequestMessage.RequestUri;
                    model.DiscoveredUrl = resolvedUrl;
                }

                progressCallback?.Invoke(DiscoveryStage.DownloadingHtml);
                
                // Read content as string
                htmlContent = await response.Content.ReadAsStringAsync(cancellationToken);
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"[WebMetadataDiscoveryService] Network error during HTML fetch: {ex}");
                progressCallback?.Invoke(DiscoveryStage.Failed);
                return GetFallbackMetadata(baseUri);
            }

            progressCallback?.Invoke(DiscoveryStage.ParsingMetadata);

            try
            {
                var doc = new HtmlDocument();
                doc.LoadHtml(htmlContent);

                // 1. Extract Title
                model.Title = GetTitle(doc, baseUri);

                // 2. Extract Description
                model.Description = GetDescription(doc);

                // 3. Extract Theme Color
                model.AccentColorHex = GetThemeColor(doc);

                progressCallback?.Invoke(DiscoveryStage.ExtractingGraphics);

                // 4. Extract Favicon Icon
                model.IconUrl = GetIconUrl(doc, baseUri);

                // 5. Extract Cover Hero Image
                model.CoverImageUrl = GetCoverImageUrl(doc, baseUri);

                progressCallback?.Invoke(DiscoveryStage.Completed);
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"[WebMetadataDiscoveryService] DOM Parsing exception: {ex}");
                progressCallback?.Invoke(DiscoveryStage.Failed);
            }

            return model;
        }

        private DiscoveredMetadataModel GetFallbackMetadata(Uri uri)
        {
            return new DiscoveredMetadataModel
            {
                DiscoveredUrl = uri.ToString(),
                Title = uri.Host,
                Description = $"Application saved for {uri.Host}.",
                IconUrl = $"{uri.GetLeftPart(UriPartial.Authority)}/favicon.ico",
                CoverImageUrl = string.Empty,
                AccentColorHex = string.Empty
            };
        }

        private string GetTitle(HtmlDocument doc, Uri uri)
        {
            // Priority order:
            // 1. User override (Done outside in VM/creation)
            // 2. Open Graph title
            // 3. Twitter title
            // 4. Open Graph site name
            // 5. HTML title
            // 6. Hostname fallback
            var ogTitle = GetMetaContent(doc, "property", "og:title");
            if (!string.IsNullOrWhiteSpace(ogTitle)) return CleanText(ogTitle);

            var twitterTitle = GetMetaContent(doc, "name", "twitter:title");
            if (!string.IsNullOrWhiteSpace(twitterTitle)) return CleanText(twitterTitle);

            var siteName = GetMetaContent(doc, "property", "og:site_name");
            if (!string.IsNullOrWhiteSpace(siteName)) return CleanText(siteName);

            var standardTitle = doc.DocumentNode.SelectSingleNode("//title")?.InnerText;
            if (!string.IsNullOrWhiteSpace(standardTitle)) return CleanText(standardTitle);

            return uri.Host;
        }

        private string GetDescription(HtmlDocument doc)
        {
            // Priority: Open Graph -> Twitter -> Standard -> Fallback
            var ogDesc = GetMetaContent(doc, "property", "og:description");
            if (!string.IsNullOrWhiteSpace(ogDesc)) return CleanText(ogDesc);

            var twitterDesc = GetMetaContent(doc, "name", "twitter:description");
            if (!string.IsNullOrWhiteSpace(twitterDesc)) return CleanText(twitterDesc);

            var standardDesc = GetMetaContent(doc, "name", "description");
            if (!string.IsNullOrWhiteSpace(standardDesc)) return CleanText(standardDesc);

            return string.Empty;
        }

        private string GetThemeColor(HtmlDocument doc)
        {
            var color = GetMetaContent(doc, "name", "theme-color");
            if (!string.IsNullOrWhiteSpace(color))
            {
                color = color.Trim();
                if (color.StartsWith("#")) return color.ToUpperInvariant();
            }
            return string.Empty;
        }

        private string GetIconUrl(HtmlDocument doc, Uri baseUri)
        {
            // Find Icon Link tags: apple-touch-icon -> icon -> shortcut icon
            var appleIcon = GetLinkHref(doc, "apple-touch-icon");
            if (!string.IsNullOrWhiteSpace(appleIcon)) return ResolveAbsoluteUrl(appleIcon, baseUri);

            var icon = GetLinkHref(doc, "icon");
            if (!string.IsNullOrWhiteSpace(icon)) return ResolveAbsoluteUrl(icon, baseUri);

            var shortcutIcon = GetLinkHref(doc, "shortcut icon");
            if (!string.IsNullOrWhiteSpace(shortcutIcon)) return ResolveAbsoluteUrl(shortcutIcon, baseUri);

            // Default fallback
            return $"{baseUri.GetLeftPart(UriPartial.Authority)}/favicon.ico";
        }

        private string GetCoverImageUrl(HtmlDocument doc, Uri baseUri)
        {
            // Priority: Open Graph Image -> Twitter Image -> Fallback (Empty)
            var ogImage = GetMetaContent(doc, "property", "og:image");
            if (!string.IsNullOrWhiteSpace(ogImage)) return ResolveAbsoluteUrl(ogImage, baseUri);

            var twitterImage = GetMetaContent(doc, "name", "twitter:image");
            if (!string.IsNullOrWhiteSpace(twitterImage)) return ResolveAbsoluteUrl(twitterImage, baseUri);

            return string.Empty;
        }

        private string GetMetaContent(HtmlDocument doc, string attrName, string attrValue)
        {
            var node = doc.DocumentNode.SelectSingleNode($"//meta[@{attrName}='{attrValue}']");
            return node?.GetAttributeValue("content", null) ?? string.Empty;
        }

        private string GetLinkHref(HtmlDocument doc, string relValue)
        {
            // Checks for rel="icon", rel="shortcut icon", case-insensitively
            var node = doc.DocumentNode.SelectSingleNode($"//link[contains(translate(@rel, 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', 'abcdefghijklmnopqrstuvwxyz'), '{relValue.ToLowerInvariant()}')]");
            return node?.GetAttributeValue("href", null) ?? string.Empty;
        }

        private string ResolveAbsoluteUrl(string url, Uri baseUri)
        {
            if (string.IsNullOrWhiteSpace(url)) return string.Empty;
            if (Uri.TryCreate(url, UriKind.Absolute, out _)) return url;
            
            try
            {
                var resolved = new Uri(baseUri, url);
                return resolved.ToString();
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"[WebMetadataDiscoveryService] URI resolve exception: {ex}");
                return string.Empty;
            }
        }

        private string CleanText(string text)
        {
            if (string.IsNullOrWhiteSpace(text)) return string.Empty;
            return WebUtility.HtmlDecode(text).Trim();
        }
    }
}
