using System;

namespace StreamDock.Models
{
    public class BrowserProfileModel
    {
        public Guid Id { get; set; }
        
        public Guid ApplicationId { get; set; }
        public AppModel Application { get; set; } = null!;
        
        public string ProfilePath { get; set; } = string.Empty;
        public DateTime CreatedDate { get; set; }
        public DateTime ModifiedDate { get; set; }
        public long StorageUsage { get; set; }
        
        public bool IsDefault { get; set; }
        public DateTime? LastUsed { get; set; }
    }
}
