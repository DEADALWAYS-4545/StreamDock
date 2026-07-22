using System;

namespace StreamDock.Models
{
    public class BrowserProfileModel
    {
        public Guid Id { get; set; }
        public string Name { get; set; } = string.Empty;
        
        public ICollection<AppModel> Applications { get; set; } = new List<AppModel>();
        
        public string ProfilePath { get; set; } = string.Empty;
        public DateTime CreatedDate { get; set; }
        public DateTime ModifiedDate { get; set; }
        public long StorageUsage { get; set; }
        
        public bool IsDefault { get; set; }
        public DateTime? LastUsed { get; set; }
    }
}
