using System;

namespace StreamDock.Services
{
    public interface IDispatcherService
    {
        void Enqueue(Action action);
    }
}
