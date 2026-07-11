using System;

namespace StreamDock.Models
{
    public class MetadataCacheModel
    {
        public Guid Id { get; set; }
        
        public Guid ApplicationId { get; set; }
        public AppModel Application { get; set; } = null!;
        
        public string DiscoveredTitle { get; set; } = string.Empty;
        public string DiscoveredDescription { get; set; } = string.Empty;
        public string DiscoveredCoverImagePath { get; set; } = string.Empty;
        public string DiscoveredIconPath { get; set; } = string.Empty;
        public string DiscoveredAccentColorHex { get; set; } = string.Empty;
        
        public DateTime DiscoveryDate { get; set; }
        public int MetadataVersion { get; set; }
    }
}
