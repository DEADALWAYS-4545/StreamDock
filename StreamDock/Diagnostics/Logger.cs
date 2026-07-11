using System;
using System.IO;

namespace StreamDock.Diagnostics
{
    public static class Logger
    {
        private static readonly string LogFilePath;
        private static readonly object _lock = new object();

        static Logger()
        {
            var folder = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "StreamDock");
            Directory.CreateDirectory(folder);
            LogFilePath = Path.Combine(folder, "debug.log");
            
            // Optional: Write a separator for new sessions
            lock (_lock)
            {
                File.AppendAllText(LogFilePath, $"{Environment.NewLine}--- NEW SESSION STARTED AT {DateTime.Now} ---{Environment.NewLine}");
            }
        }

        public static void Log(string message)
        {
            var timestamp = DateTime.Now.ToString("HH:mm:ss.fff");
            var threadId = Environment.CurrentManagedThreadId;
            var line = $"[{timestamp}][T{threadId}] {message}{Environment.NewLine}";

            lock (_lock)
            {
                File.AppendAllText(LogFilePath, line);
            }
        }

        public static void LogException(string context, Exception ex)
        {
            Log($"[{context}] EXCEPTION: {ex.GetType().Name} - {ex.Message}{Environment.NewLine}{ex.StackTrace}");
            if (ex.InnerException != null)
            {
                Log($"[{context}] INNER EXCEPTION: {ex.InnerException.GetType().Name} - {ex.InnerException.Message}{Environment.NewLine}{ex.InnerException.StackTrace}");
            }
        }
    }
}
