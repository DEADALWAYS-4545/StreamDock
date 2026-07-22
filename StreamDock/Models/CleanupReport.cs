using System;

namespace StreamDock.Models
{
    public class CleanupReport
    {
        public int FilesRemoved { get; set; }
        public long BytesFreed { get; set; }
        public bool DatabaseOptimized { get; set; }
        public long StorageBefore { get; set; }
        public long StorageAfter { get; set; }
        public string GrowthReason { get; set; } = string.Empty;
    }
}
