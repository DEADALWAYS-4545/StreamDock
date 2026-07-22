using System;

namespace StreamDock.Models
{
    public class BrowserSession
    {
        public Guid SessionId { get; set; } = Guid.NewGuid();
        public Guid OpenedFromAppId { get; set; }
        public BrowserState State { get; set; } = new BrowserState();
    }
}
