using System;

namespace StreamDock.Models
{
    public class SettingModel
    {
        public Guid Id { get; set; }
        
        public string Category { get; set; } = string.Empty;
        public string Key { get; set; } = string.Empty;
        public string Value { get; set; } = string.Empty;
        public string ValueType { get; set; } = string.Empty;
        public string Description { get; set; } = string.Empty;
    }
}
