namespace StreamDock.Models
{
    public class AppSettingsModel
    {
        // General
        public string Theme { get; set; } = "System"; // "System", "Light", "Dark"
        public bool LaunchOnStartup { get; set; } = false;

        // Browser
        public double DefaultZoomLevel { get; set; } = 1.0;

        // Developer
        public bool EnableDebugLogging { get; set; } = true;
    }
}
