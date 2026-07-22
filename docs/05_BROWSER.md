# StreamDock Browser Experience (Phase 5)

## Overview
StreamDock integrates a native browser experience using Microsoft's Edge `WebView2` control. Phase 5 establishes the production-ready foundation for this experience.

## Architecture

### Browser Lifetime
- `BrowserPage` is configured with `NavigationCacheMode="Required"`.
- When users navigate from the Home screen to an application, the `BrowserPage` is constructed (if not existing) or reused.
- Native `WebView2` DOM state, running javascript, and back/forward stacks are preserved natively by keeping the page in the frame cache.

### Session Management
- `BrowserSession` uniquely identifies a browsing session.
- A session contains a `BrowserState` (Current URL, page title, loading state, etc.).
- Sessions are completely decoupled from `AppModel`. An `AppId` is provided strictly as metadata (`OpenedFromAppId`) so we know which shortcut started the session, but this architecture natively supports multiple tabs/sessions spanning the same application in the future.

### State Persistence (`BrowserStateService`)
- While runtime state is held primarily in the visual `BrowserPage` and its bound `BrowserViewModel`, the `BrowserStateService` acts as a backup persistence layer.
- `BrowserViewModel` routinely syncs its state to `BrowserStateService`.
- If the application crashes or terminates, `BrowserStateService` allows rehydrating a lost session upon reboot.

### Error Handling
Errors from WebView2 (DNS issues, timeouts) are intercepted and translated into a structured `BrowserErrorState` enum. This triggers native WinUI overlays offering "Retry", "Open in Default Browser", or "Home", ensuring the application never crashes from bad network states.

### Search Resolution
Input entered into the Browser Address Bar passes through the `ISearchProviderService`.
- Valid URLs navigate directly.
- Standard domains (e.g., `github.com`) are automatically normalized to `https://github.com`.
- Search queries (e.g., `weather today`) are routed to a configurable backend (`GoogleSearchProvider`).
