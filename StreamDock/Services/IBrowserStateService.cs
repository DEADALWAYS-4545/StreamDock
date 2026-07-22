using System;
using StreamDock.Models;

namespace StreamDock.Services
{
    public interface IBrowserStateService
    {
        BrowserSession CreateSession(Guid openedFromAppId);
        BrowserSession? GetSession(Guid sessionId);
        BrowserSession? TryGetSessionForApp(Guid appId);
        void UpdateState(Guid sessionId, BrowserState state);
        void RemoveSession(Guid sessionId);
    }
}
