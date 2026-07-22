using System;
using System.Collections.Concurrent;
using StreamDock.Models;

namespace StreamDock.Services
{
    public class BrowserStateService : IBrowserStateService
    {
        private readonly ConcurrentDictionary<Guid, BrowserSession> _sessions = new();

        public BrowserSession CreateSession(Guid openedFromAppId)
        {
            var session = new BrowserSession
            {
                SessionId = Guid.NewGuid(),
                OpenedFromAppId = openedFromAppId,
                State = new BrowserState()
            };
            
            _sessions[session.SessionId] = session;
            return session;
        }

        public BrowserSession? GetSession(Guid sessionId)
        {
            _sessions.TryGetValue(sessionId, out var session);
            return session;
        }

        public BrowserSession? TryGetSessionForApp(Guid appId)
        {
            foreach (var session in _sessions.Values)
            {
                if (session.OpenedFromAppId == appId)
                    return session;
            }
            return null;
        }

        public void UpdateState(Guid sessionId, BrowserState state)
        {
            if (_sessions.TryGetValue(sessionId, out var session))
            {
                session.State = state;
            }
        }

        public void RemoveSession(Guid sessionId)
        {
            _sessions.TryRemove(sessionId, out _);
        }
    }
}
