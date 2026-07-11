namespace StreamDock.Services
{
    public enum DiscoveryStage
    {
        None,
        NormalizingUrl,
        Connecting,
        DownloadingHtml,
        ParsingMetadata,
        ExtractingGraphics,
        Completed,
        Failed
    }
}
