using System;
using Microsoft.UI.Dispatching;

namespace StreamDock.Services
{
    public class DispatcherService : IDispatcherService
    {
        private readonly DispatcherQueue? _dispatcherQueue;

        public DispatcherService()
        {
            _dispatcherQueue = App.MainWindow?.DispatcherQueue 
                ?? DispatcherQueue.GetForCurrentThread();
        }

        public void Enqueue(Action action)
        {
            if (_dispatcherQueue != null && _dispatcherQueue.HasThreadAccess)
            {
                action();
            }
            else if (_dispatcherQueue != null)
            {
                _dispatcherQueue.TryEnqueue(() => action());
            }
            else
            {
                action();
            }
        }
    }
}
