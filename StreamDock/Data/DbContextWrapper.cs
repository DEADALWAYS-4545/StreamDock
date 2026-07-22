using System;
using System.Threading.Tasks;

namespace StreamDock.Data
{
    public readonly struct DbContextWrapper : IAsyncDisposable
    {
        public readonly AppDbContext Context;
        private readonly bool _ownsContext;
        
        public bool IsAmbient => !_ownsContext;

        public DbContextWrapper(AppDbContext context, bool ownsContext)
        {
            Context = context;
            _ownsContext = ownsContext;
        }

        public ValueTask DisposeAsync()
        {
            return _ownsContext ? Context.DisposeAsync() : ValueTask.CompletedTask;
        }
    }
}
