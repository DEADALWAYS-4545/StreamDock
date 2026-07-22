using System.Threading;

namespace StreamDock.Data
{
    public interface IDbContextAccessor
    {
        AppDbContext? AmbientContext { get; set; }
    }

    public class DbContextAccessor : IDbContextAccessor
    {
        private readonly AsyncLocal<AppDbContext?> _ambientContext = new();
        
        public AppDbContext? AmbientContext
        {
            get => _ambientContext.Value;
            set => _ambientContext.Value = value;
        }
    }
}
