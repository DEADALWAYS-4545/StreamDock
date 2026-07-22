namespace StreamDock.Services
{
    public interface ISearchProviderService
    {
        string GetSearchUrl(string query);
        bool IsSearchQuery(string input);
        string NormalizeUrl(string input);
    }
}
