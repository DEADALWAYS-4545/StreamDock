# StreamDock - Architecture

## Purpose

This document defines the overall architecture of StreamDock.

It explains how the application is organized, how systems communicate, and the architectural principles that must be followed throughout the lifetime of the project.

This document focuses on structure, not implementation.

---

# Primary Goals

The architecture must be:

• Modular

• Maintainable

• Scalable

• Easy to understand

• Easy to extend

• Testable

Every feature should integrate into the existing architecture instead of replacing it.

---

# Design Principles

The project follows the MVVM (Model-View-ViewModel) pattern.

Business logic must remain outside Views.

Views display information.

ViewModels coordinate UI behavior.

Services perform application logic.

Models represent data.

Repositories handle persistence.

Each layer should have a single responsibility.

---

# Application Layers

Presentation Layer

Contains:

Views

Controls

Styles

Resources

Animations

No business logic belongs here.

---

ViewModel Layer

Contains:

ViewModels

Commands

Observable Properties

UI State

This layer communicates with Services.

It should never communicate directly with the database.

---

Service Layer

Contains all application logic.

Examples:

Navigation

Metadata Discovery

Image Cache

Browser Profiles

Settings

Import / Export

Backup

Restore

Dialog Management

Services should communicate through interfaces whenever possible.

---

Repository Layer

Responsible for:

SQLite

Data persistence

Queries

Updates

Deletes

Repositories should not contain UI logic.

---

Model Layer

Contains application data models.

Examples:

Application

BrowserProfile

Metadata

Settings

Database entities

Models should not contain UI logic.

---

# Dependency Injection

All major services should be registered using Dependency Injection.

Avoid creating services manually.

Prefer constructor injection.

Singletons should only be used where appropriate.

---

# Browser Architecture

The browser is implemented using a decoupled MVVM architecture wrapping the WinUI 3 `WebView2` control.

- **BrowserService (`IBrowserService`)**: Responsible for managing the `WebView2` lifecycle (`EnsureCoreWebView2Async`), handling isolated browser profiles using custom user data folders, capturing navigation events, handling process failures, and executing zoom/navigation commands.
- **BrowserViewModel**: Coordinates the browser UI state (address bar visibility, current URL, page title, loading state, back/forward commands) and relays actions down to the `BrowserService`.
- **WebView2 Lifecycle**: `WebView2` controls require initialization (`EnsureCoreWebView2Async`) before navigation. The service listens for process failures and cleans up references gracefully to prevent memory leaks.
- **Profile Isolation**: Each application launch resolves a unique `userDataFolder` tied to the AppModel's `ProfileId`. This strictly isolates cookies, local storage, and history between applications.

---

# Metadata Architecture

Metadata discovery must remain independent from the UI.
- The UI controls (`AddAppDialog`) bind to properties on `AddAppViewModel`.
- `AddAppViewModel` debounces input and invokes the transient `IWebMetadataDiscoveryService`.
- When the user adds the shortcut, the ViewModel calls the orchestrator `IAppCreationService`, which calls the `IImageCacheService` to handle asset caching, sets relative paths on the DB model, and saves database entries via repositories.

---

# Image Cache

Artwork and icons are cached locally under AppData cache directories.
- **Relative Path Persistence:** SQLite databases store relative paths (`Cache/Icons/<hash>.png`) to keep the DB platform-independent.
- **URL-Hash Naming:** Files are named using the SHA256 hash of their remote URLs, allowing identical graphics to be shared and reused across multiple shortcuts.
- **Path Resolution:** The calling ViewModels (`HomeViewModel`) resolve these relative paths to physical absolute paths at runtime using the constructor-injected `IImageCacheService` and set they on the model's non-persisted fields. This avoids Service Locator anti-patterns in UI control codebehinds.

The cache should be replaceable without changing the UI.

---

# Database

SQLite is the single source of persistent application data.

Database access must occur through repositories.

No ViewModel should directly communicate with SQLite.

---

# Logging System

StreamDock uses a custom, permanent file-based logging system intended for production diagnostics.

- **Storage Location**: Logs are written to `%LOCALAPPDATA%\StreamDock\debug.log`.
- **Details Logged**: Timestamps, Thread IDs, Component Names, and messages.
- **Coverage**: Startup, Database initializations, UI Exceptions (`UnhandledException`), Task Exceptions, Navigation, App Creation, Metadata Discovery, and Browser process failures.
- **Resilience**: The logger flushes to disk immediately (`File.AppendAllText`) to ensure crash diagnostics survive hard process terminations.

---

# Internal Navigation Flow

The UI uses a single-window Frame architecture managed by `INavigationService`.

- **HomePage**: Displays application cards. Clicking a card raises an `OpenRequested` event.
- **NavigationService**: The HomeViewModel or UI event triggers `Navigate(typeof(BrowserPage), appId)`.
- **BrowserPage**: Reads the parameter `appId`, resolves the `AppModel` and `BrowserProfileModel` via DI, and passes them to the `BrowserViewModel`. The `BrowserViewModel` initiates the `WebView2` initialization via `BrowserService`.

---

# Future Compatibility

The architecture must support future systems without major redesign.

Examples include:

Privacy Shields

Folders

Bookmarks

Tags

Themes

SteamGridDB

OBS Integration

Discord Rich Presence

Cloud Sync

Plugins

AI Artwork

Command Palette

Widget System

Future systems should integrate as additional modules rather than requiring changes to existing architecture.

*(Note: For the architectural blueprint covering the UI/UX expansion of the Home screen, including folders, drag-and-drop state sync, and fast search, see [11_HOME_EXPERIENCE.md](11_HOME_EXPERIENCE.md))*

---

# Communication Rules

Views communicate with ViewModels.

ViewModels communicate with Services.

Services communicate with Repositories.

Repositories communicate with SQLite.

Communication should always move downward through the architecture.

Avoid circular dependencies.

---

# Error Handling

Errors should be handled by the appropriate layer.

UI should display user-friendly messages.

Services should log meaningful information.

Repositories should return predictable failures.

Unexpected exceptions should never crash the application.

---

# Performance

Use asynchronous operations wherever possible.

Avoid blocking the UI thread.

Support cancellation tokens for long-running operations.

Lazy-load expensive resources.

Cache reusable data.

Optimize for responsiveness before optimization for raw speed.

---

# Architecture Stability

This document should change very rarely.

New features should fit into the existing architecture whenever possible.

Major architectural changes require explicit approval before implementation.
