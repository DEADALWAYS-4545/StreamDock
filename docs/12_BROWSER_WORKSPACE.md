# StreamDock: Browser Workspace Specification

This document is the definitive implementation specification for the StreamDock Browser Workspace—the environment where users interact with web applications after launching them from the Home Experience.

## 1. Vision
**Purpose:**
The Browser Workspace is the execution environment for web applications. It wraps standard web content in a native, desktop-class container, stripping away traditional web browser clutter (tabs, persistent bookmarks, bloated menus).

**Design philosophy:**
Content is king. The workspace must feel like a dedicated native application window, not a browser tab. Intrusions from the shell (toolbars, popups) should be minimal, transient, and tightly integrated with the Windows 11 Fluent Design system.

**Relationship with Home Experience:**
The Home Experience is the launcher; the Browser Workspace is the runtime. Navigating between the two should feel instantaneous, like minimizing or maximizing a native app.

## 2. Workspace Layout
**Overall layout:**
A strict two-row grid layout:
1. **Top Row:** A compact, unified navigation Toolbar.
2. **Bottom Row:** The primary `WebView2` content area spanning the remaining window space.

**Fullscreen Behavior:**
Pressing `F11` enters Fullscreen Mode. The top Toolbar is completely hidden, and the `WebView2` control expands to fill the entire screen, acting identically to a native fullscreen application. Pressing `F11` or `Esc` exits fullscreen.

**Future Side Panels:**
The architecture must support future vertical side panels (e.g., for extensions or unified chat) docked to the right edge, resizing the primary `WebView2` dynamically.

**Responsive behavior:**
As the window resizes, the Toolbar relies on a right-aligned overflow "More" menu to gracefully hide actions that no longer fit.

### Visual Reference: Workspace Layout
- **Purpose:** Define the macro structure of the running application.
- **What StreamDock Should Adopt:** A clean, edge-to-edge layout with a thin, unobtrusive top toolbar.
- **What StreamDock Should Avoid:** Thick window chrome, persistent sidebars (unless explicitly toggled), or any layout that detracts from the web app's native UI.
- **Implementation Notes:** Ensure `WebView2` is deeply integrated into the visual tree without rendering artifacts during window resize.

### Visual Reference: Fullscreen
- **Purpose:** Provide an immersive, distraction-free environment for video and gaming.
- **What StreamDock Should Adopt:** Complete hiding of all StreamDock chrome.
- **What StreamDock Should Avoid:** Leaving a 1px border or displaying floating toolbars.
- **Implementation Notes:** Toggle `AppWindow.SetPresenter(AppWindowPresenterKind.FullScreen)` and collapse the top row of the grid.

## 3. Browser Toolbar
**Elements (Left to Right):**
1. **Home / Exit:** Returns the user to the Home Experience.
2. **App Launcher (Waffle):** Quick access to pinned apps without returning to Home.
3. **Navigation:** Back, Forward, Reload.
4. **App Title:** Centered, displaying the `AppModel.DisplayName`.
5. **Address Bar (Toggleable):** Hidden by default. Replaces the App Title when activated.
6. **Actions:** Zoom Controls, Security Indicator (Lock).
7. **More Menu (Browser Menu):** Ellipsis button.

**More Menu (Browser Menu) Specification:**
The More menu contains secondary actions and reserved future slots. The exact ordering and separators:
- Zoom In / Zoom Out / Reset Zoom (Inline row)
- `--- Separator ---`
- Copy URL
- Find in Page (`Ctrl+F`)
- Open in Default Browser
- `--- Separator ---`
- Extensions (Future)
- Downloads
- Browser Settings
- Developer
- About Browser

**Overflow behavior:**
If window width drops below 600px, Navigation buttons shrink to icons only, and Zoom controls move inside the More Menu.

### Visual Reference: Browser Toolbar
- **Purpose:** Define the primary interaction surface.
- **What StreamDock Should Adopt:** Glassmorphic background (Mica), native Fluent icons, centered title.
- **What StreamDock Should Avoid:** Persistent address bars and extension icon clutter.
- **Implementation Notes:** The current `BrowserPage.xaml` partially implements this but needs the App Launcher (Waffle), More Menu refinement, and responsive overflow.

### Visual Reference: Browser Menu
- **Purpose:** House secondary actions and future extensibility without cluttering the main toolbar.
- **What StreamDock Should Adopt:** Standard WinUI `MenuFlyout` with grouped separators.
- **What StreamDock Should Avoid:** Uncategorized scrolling lists.
- **Implementation Notes:** Use `MenuFlyoutSeparator` logically.

## 4. Address Bar
**Behavior:**
By default, the address bar is hidden to maintain a native app feel. Users can toggle it via a Toolbar button or `Ctrl+L`.

**Focus & Selection:**
Opening the address bar instantly focuses it and selects all existing text, allowing immediate typing to replace the URL.

**Keyboard Shortcuts:**
- `Enter`: Navigate.
- `Escape`: Cancel and hide the address bar, restoring the App Title.
- `Ctrl+C` / `Ctrl+V`: Standard clipboard support.

**Search vs URL Behavior:**
If the text entered contains spaces or does not resemble a valid URL (no TLD like `.com`, no `http://`), the string is treated as a search query. It will be routed to the user's default search engine (e.g., Google) defined in StreamDock Settings: `https://www.google.com/search?q={query}`.

### Visual Reference: Address Bar
- **Purpose:** Allow manual URL entry and visibility of the current routing state.
- **What StreamDock Should Adopt:** A clean, rounded text box that overlays or replaces the center title.
- **What StreamDock Should Avoid:** Showing full tracking parameters or complex query strings by default.
- **Implementation Notes:** Ensure the `UrlInput_KeyDown` event intercepts `Enter` gracefully and performs regex checks for Search vs URL logic.

## 5. Application Switching
**Decision:** Single Window Model by Default.

**Behavior:**
When App A (e.g., Twitch) is running, and the user opens the App Launcher and clicks App B (e.g., Gmail):
- App A is closed. Its `WebView2` instance is explicitly destroyed to free memory.
- App B is initialized in the same window, utilizing App B's unique `BrowserProfile`.
- *Reasoning:* StreamDock is designed to keep the desktop uncluttered. Treating the main window like a mobile device screen ensures predictable memory usage (keeping total app footprint under 500MB). 

**State Handling During Switching:**
- **Unsaved Forms:** WebView2's `beforeunload` event is intercepted. If a page blocks navigation (e.g., "You have unsaved changes"), StreamDock will present a native WinUI dialog asking the user to confirm the switch or cancel.
- **File Uploads:** Active uploads are cancelled when the profile is torn down.
- **Media Playback:** Audio/Video playing in App A is immediately stopped as the `WebView2` environment is destroyed.
- **Scroll Restoration & History:** Navigation history and scroll position for App A are discarded. When returning to App A later, it starts fresh at its `ResolvedUrl`. However, session cookies and local storage persist.

### Visual Reference: Application Switching
- **Purpose:** Define the visual transition between two distinct apps.
- **What StreamDock Should Adopt:** A fast crossfade or instant snap between the old app tearing down and the new app's skeleton loading state.
- **What StreamDock Should Avoid:** Leaving the old app's content visible while the new app's profile initializes.
- **Implementation Notes:** `BrowserViewModel` must guarantee the old `CoreWebView2Environment` is safely disposed before initializing the new one to prevent profile locks.

## 6. Application Launcher
**Definition:**
An in-browser dropdown menu triggered by the Waffle icon in the Toolbar or `Ctrl+K`.

**Content:**
The layout perfectly mirrors the finalized Home Experience behavior. It includes:
- Search Bar (at the top)
- Top Apps
- Recently Used Apps
- Future compatibility for Folders

The layout is fluid and dynamic, avoiding fixed grid assumptions like "3x3", gracefully wrapping icons based on the available space.

**Interaction:**
Typing in the search bar instantly filters the results. Clicking an app initiates the Application Switching flow (Section 5). Clicking outside the flyout or pressing `Esc` dismisses it immediately.

### Visual Reference: Application Launcher
- **Purpose:** Rapid context switching without returning to the Home page.
- **What StreamDock Should Adopt:** A sleek, blurred Acrylic flyout overlaying the top-left of the web content.
- **What StreamDock Should Avoid:** A full-screen overlay that disrupts the user's spatial awareness, or hardcoded row/column counts.
- **Implementation Notes:** Reuses the exact same `ObservableCollection` filtering logic and `ItemsRepeater` flow layout built for the Home Experience.

## 7. Browser Profiles & Settings Integration
**Profile Isolation:**
Strict 1:1 isolation. Every `AppModel` has a dedicated `BrowserProfileModel`. The `ProfilePath` defines a unique User Data Folder (UDF) on disk.

**Persistence & Cookies:**
Cookies, LocalStorage, IndexedDB, and active login sessions are fully sandboxed and persist between application restarts. Cache size is managed by Chromium automatically.

**Settings Integration:**
Browser settings (such as clearing app data, default search engines, and permission overrides) are managed exclusively through the unified StreamDock Settings Page. The Browser Workspace itself avoids duplicating settings UI, deferring to the global Settings architecture.

### Visual Reference: Browser Profiles
- **Purpose:** Define how profile isolation is communicated (or hidden).
- **What StreamDock Should Adopt:** Invisible isolation. The user should never know profiles exist, only that their logins magically work and stay separated.
- **What StreamDock Should Avoid:** Complex profile selection screens like traditional browsers.
- **Implementation Notes:** Settings modifications (like wiping a UDF) should be executed from the Settings Service, not the Browser ViewModel.

## 8. Navigation & External Protocols
**Internal Links:**
Standard left-clicks navigate within the current `WebView2`.

**External Links:**
Links explicitly marked `target="_blank"` or links attempting to open a popup window will be intercepted.
- If the domain matches the current app's domain, it opens in the same `WebView2`.
- If the domain is external (e.g., clicking a Twitter link inside Gmail), StreamDock launches the user's default OS browser (Edge/Chrome).

**Modifier Clicks (Middle Click / Ctrl+Click / Shift+Click):**
Since StreamDock enforces a single-window workspace without tabs, modifier clicks indicate the user wants to open the link outside the current view. Middle Click, `Ctrl+Click`, and `Shift+Click` will all be intercepted and routed to open the link securely in the user's default OS browser (Edge/Chrome). 

**External Protocol Handling:**
Custom URI schemes like `mailto:`, `zoommtg:`, `spotify:`, or `ms-settings:` are automatically intercepted and passed to the Windows OS to launch the default native application.

### Visual Reference: Navigation Rules
- **Purpose:** Handle edge cases for popups and external routing.
- **What StreamDock Should Adopt:** Silent interception of `NewWindowRequested` events.
- **What StreamDock Should Avoid:** Spawning unmanaged, chromeless WebView2 popups that the user cannot navigate or close easily.
- **Implementation Notes:** Hook into `CoreWebView2.NewWindowRequested` for both web domains and URI schemes. Inspect `e.IsUserInitiated` and Modifier flags.

## 9. Permissions, Media, and Clipboard
**Media Autoplay:**
Autoplay for audio and video is allowed by default for all StreamDock apps, as these are treated as installed desktop apps (e.g., Spotify, YouTube).

**Clipboard Behavior:**
Standard web clipboard access (`navigator.clipboard`) respects Chromium defaults, which typically allow seamless read/write on user interaction. Future Browser Settings will dictate if this can be overridden on a per-profile basis.

**Hardware Permissions (Camera, Mic, Location, Notifications):**
When a web app requests Camera, Microphone, Location, or Notifications, the `WebView2.PermissionRequested` event is intercepted. StreamDock suppresses the default Chromium prompt and displays a native WinUI `Flyout` anchored to the Security Indicator (Lock icon) in the Toolbar.

### Visual Reference: Permission Prompts
- **Purpose:** Securely grant access to hardware.
- **What StreamDock Should Adopt:** Native Windows 11 styling for permission dialogs.
- **What StreamDock Should Avoid:** The standard, rectangular Chromium permission popups which break the native illusion.
- **Implementation Notes:** Set `e.State = CoreWebView2PermissionState.Allow` or `Deny` based on the user's choice in the custom XAML dialog.

## 10. Downloads
**Behavior:**
Downloads are saved automatically to the standard Windows `Downloads` folder to prevent friction. Duplicate files are automatically renamed (e.g., `file (1).pdf`). Active downloads continue in the background entirely uninterrupted, even when the Downloads flyout is closed.

**UI & Notifications:**
A Downloads icon appears in the Toolbar. Clicking it reveals a WinUI Flyout showing active file progress, completion status, and a "Show in Folder" button. Once a download completes, a brief Windows OS Toast Notification is fired to alert the user.

### Visual Reference: Downloads UI
- **Purpose:** Manage file acquisition gracefully.
- **What StreamDock Should Adopt:** A transient flyout menu that doesn't consume permanent screen space, paired with native OS Toast Notifications.
- **What StreamDock Should Avoid:** A persistent bottom bar that forces the user to manually click 'X' to close it.
- **Implementation Notes:** Hook into `CoreWebView2.DownloadStarting` and `CoreWebView2DownloadOperation.BytesReceivedChanged`.

## 11. Find in Page & Zoom
**Find in Page:**
Pressing `Ctrl+F` triggers the native Chromium search overlay. While WinUI overlays are preferred elsewhere, recreating full HTML DOM search logic in XAML is inefficient. The built-in WebView2 search UI will be utilized but styled (if possible) to match the dark/light theme.

**Zoom:**
Users can zoom via the More Menu or `Ctrl++` / `Ctrl+-`. `Ctrl+0` resets to 100%. Zoom levels are persisted per-profile.

### Visual Reference: Find in Page
- **Purpose:** Locate text within the DOM efficiently.
- **What StreamDock Should Adopt:** The native WebView2 Find bar, ensuring it sits cleanly below the StreamDock toolbar.
- **What StreamDock Should Avoid:** Writing custom DOM-injection scripts to highlight text.
- **Implementation Notes:** Trigger `CoreWebView2.ShowPrintUI` or search equivalents if exposed, otherwise simulate `Ctrl+F` keystrokes.

## 12. Context Menus
**Browser Page Right-Click:**
StreamDock will retain the default Chromium context menu but will use WebView2 APIs to strip out irrelevant browser commands (e.g., "Cast...", "Print...", "Create QR Code", "Save Page As"). Only essential app-focused commands remain (Copy, Paste, Back, Forward, Inspect Element).

**Toolbar Right-Click:**
Right-clicking empty toolbar space offers "Customize Toolbar" and "Settings".

### Visual Reference: Context Menus
- **Purpose:** Provide contextual actions.
- **What StreamDock Should Adopt:** A streamlined, app-focused context menu.
- **What StreamDock Should Avoid:** The bloated 20-item list found in modern Edge/Chrome.
- **Implementation Notes:** Use `CoreWebView2.ContextMenuRequested` to remove unwanted `ContextMenuItem` objects before display.

## 13. Keyboard Shortcuts
**Strictly Enforced Shortcuts:**
- `Alt + Left`: Go Back
- `Alt + Right`: Go Forward
- `F5` / `Ctrl + R`: Reload
- `F11`: Toggle Fullscreen
- `F12`: Open Developer Tools
- `Ctrl + F`: Find in Page
- `Ctrl + L`: Focus Address Bar
- `Ctrl + K`: Open Application Launcher (Waffle)
- `Ctrl + + / - / 0`: Zoom In / Out / Reset
- `Esc`: Close Address Bar / Launcher / Exit Fullscreen

## 14. Loading States
**Behavior:**
An indeterminate, accent-colored `ProgressBar` (3px height) sits flush against the bottom edge of the Toolbar. It becomes visible on `NavigationStarting` and collapses on `NavigationCompleted`.

### Visual Reference: Loading States
- **Purpose:** Communicate background network activity.
- **What StreamDock Should Adopt:** A thin, sleek progress line.
- **What StreamDock Should Avoid:** Large central spinning circles blocking content.
- **Implementation Notes:** Ensure `BrowserPage.xaml` progress bar sits perfectly flush with no margins.

## 15. Error Handling & Crash Recovery
**Network Failures:**
If a navigation fails (e.g., offline, connection lost, DNS failure), StreamDock will suppress the default Chromium dinosaur page.

**Crash Recovery UI:**
A native XAML `<Border>` overlay will cover the `WebView2` control. If the render process crashes or network drops, this overlay displays a Fluent-styled error message and three recovery buttons:
1. **Reload:** Attempt to refresh the page/process.
2. **Return Home:** Exit the workspace and go back to the Home Experience.
3. **Copy Diagnostic Information:** Copies the exact `CoreWebView2WebErrorStatus` or Crash Reason to the clipboard for support.

### Visual Reference: Error Pages
- **Purpose:** Handle offline, crashed, or broken states gracefully.
- **What StreamDock Should Adopt:** Native XAML overlays matching the app's dark/light theme with clear recovery paths.
- **What StreamDock Should Avoid:** Injected HTML strings (which the current `BrowserService` uses as a fallback).
- **Implementation Notes:** Remove the `GetErrorHtml` string injection in `BrowserService.cs` and rely entirely on the XAML `ErrorMessage` overlay in the ViewModel. Hook `ProcessFailed`.

## 16. Developer Mode
**Access:**
Developer mode is accessed via `F12`, the More Menu, or "Inspect" in the Context Menu. This opens the standard Edge DevTools in a detached, separate window, ensuring it doesn't break the responsive layout of the StreamDock window.

### Visual Reference: Developer Tools
- **Purpose:** Allow power users to inspect DOM and network requests.
- **What StreamDock Should Adopt:** A cleanly detached window.
- **What StreamDock Should Avoid:** Pinning the tools inside the main StreamDock window, taking up valuable screen real estate.
- **Implementation Notes:** Use `CoreWebView2.OpenDevToolsWindow()`.

## 17. Security
- **Profile Isolation:** Profiles guarantee that a compromised session in one web app cannot access cookies or localStorage of another app.
- **Data Storage:** All UDFs are stored securely in the user's `LocalAppData` directory. Sensitive permissions (Camera, Mic) are explicitly denied by default unless the user grants them via the native Flyout.

## 18. Future Features
- **Picture-in-Picture:** Allow video elements (like YouTube or Twitch) to be popped out into an always-on-top frameless window.
- **Split View:** Running two isolated profiles side-by-side in one window.
- **Multi View:** Tiling 3+ apps for dashboarding.
- **Extensions:** Allowing uBlock Origin or password managers to run globally across all profiles.

## 19. Performance & Accessibility
- **Memory:** Single Window Model ensures total app footprint rarely exceeds 500MB.
- **Accessibility:** `Tab` moves focus sequentially through the Toolbar buttons before diving into the web content. High Contrast themes are respected.

## 20. Implementation Phases
**Phase 1: Toolbar & Navigation Refinement**
- Update `BrowserPage.xaml` for Left/Center/Right layout, Zoom, and Address Bar.
- Standardize Error XAML and remove HTML injection.

**Phase 2: Application Launcher & Switching**
- Build the overlay Flyout (`Ctrl+K`).
- Wire up Single Window Model switching logic to safely tear down and rebuild environments without locking profiles.

**Phase 3: Advanced Interception**
- Implement Context Menu stripping, External Protocol routing, Downloads UI, modifier clicks, and Permission Flyouts via WebView2 APIs.
