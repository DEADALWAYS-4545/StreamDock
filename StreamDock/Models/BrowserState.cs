using System;

namespace StreamDock.Models
{
    public class BrowserState
    {
        public string CurrentUrl { get; set; } = string.Empty;
        public string PageTitle { get; set; } = string.Empty;
        public bool CanGoBack { get; set; }
        public bool CanGoForward { get; set; }
        public bool IsLoading { get; set; }
        public DateTime LastVisited { get; set; } = DateTime.UtcNow;
        public double ScrollPosition { get; set; }
        public double ZoomFactor { get; set; } = 1.0;
    }
}
