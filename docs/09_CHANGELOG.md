# StreamDock - Changelog

## Purpose

This document records completed work throughout the lifetime of the project.

Only completed, verified work should be recorded here.

Do not add planned or partially implemented features.

---

# Version 0.1.0

Status

In Development

---

## Added

Database Foundation & EF Core Infrastructure

- Implemented database models (AppModel, BrowserProfileModel, MetadataCacheModel, SettingModel) with SQLite persistence.
- Verified successful compilation and generated initial EF Core migration (`InitialCreate`).

Commit: N/A (Git not available in environment)

Date: 2026-07-08

---

Repository Layer & Dependency Injection Infrastructure

- Implemented repository interfaces (`IAppRepository`, `IBrowserProfileRepository`, `IMetadataCacheRepository`, `ISettingRepository`) returning `IReadOnlyList<T>` for collection returns and supporting `CancellationToken` params.
- Completed repository implementations utilizing thread-safe `IDbContextFactory<AppDbContext>` scopes.
- Configured hosting and DI container using `Microsoft.Extensions.Hosting`.
- Separated infrastructure verification checks into `DebugInfrastructureVerification.cs` run strictly under `DEBUG` mode.
- Verified project builds cleanly and all dependencies resolve successfully.

Commit: N/A (Git not available in environment)

Date: 2026-07-08

---

Main Window, Home Page, MVVM, and Application Service Layer

- Completed WinUI 3 application infrastructure and extended the layout into a custom title bar.
- Integrated the standard .NET generic Host and Dependency Injection with WinUI 3 lifecycle.
- Adopted `CommunityToolkit.Mvvm` for clean Observable properties and RelayCommand bindings.
- Implemented `MainWindow` and `HomePage` page-switching Frame content hosts.
- Designed and verified a professional Empty State UI displaying when no apps are configured.
- Implemented a functional Add Application `ContentDialog` supporting HTTP/HTTPS validations.
- Implemented a simplified `AppCard` custom UserControl with right-click delete context actions.
- Introduced `IAppCreationService` and `AppCreationService` layers to isolate URL validations, parsing, mapping, and database access logic.
- Moved home screen actions and CRUD logic out of XAML code-behinds into `HomeViewModel` commands.
- Configured user-initiated card deletion to perform a **Soft Delete** (`SoftDeleteAsync`) instead of purging raw data.
- Refactored `AppCard` to bind directly to `AppModel` properties using standard declarative XAML bindings.
- Verified the application builds successfully, launches, and runs SQLite database initializations cleanly.

Commit: N/A (Git not available in environment)

Date: 2026-07-08
 
---

Smart Website Discovery System & Image Cache

- Implemented `IWebMetadataDiscoveryService` and `WebMetadataDiscoveryService` to normalize URLs, resolve redirects via `IHttpClientFactory`, download HTML, and extract webpage title, description, and accent colors.
- Implemented prioritised parsing checks: User override -> Open Graph title -> Twitter title -> Open Graph site name -> HTML title -> Hostname fallback.
- Implemented `DiscoveryStage` strongly typed enum to report parsing updates (Normalizing URL, Connecting, downloading page, etc.) and safely marshalled progress callbacks onto the UI thread via `DispatcherQueue`.
- Implemented `IImageCacheService` and `ImageCacheService` to download remote assets asynchronously and cache them under `%LOCALAPPDATA%/StreamDock/Cache/Icons/` and `Covers/`.
- Configured local caching to write **relative paths** to SQLite and name image files using the SHA256 hash of their remote URLs to enable asset reuse across shortcuts.
- Removed Service Locator dependencies (`App.Host.Services`) inside view controls by dynamically resolving absolute paths inside `HomeViewModel` on load and assigning them to `[NotMapped]` model fields.
- Implemented UI previews inside `AddAppDialog` allowing users to view extracted graphics, edit descriptions, change names, and customize hex colors.
- Added an **800ms debounce** inside `AddAppViewModel` to delay metadata fetching as users input URLs and configured cancellation tokens to abort outstanding HTTP requests instantly.
- Handled offline lookups gracefully by catching connection/DNS exceptions, logging details via `Debug.WriteLine`, and returning default hostname fallbacks to ensure save workflows are never blocked.
- Suppressed WinUI AOT compatibility warnings (`MVVMTK0045`) inside the project's MSBuild parameters.

Commit: N/A (Git not available in environment)

Date: 2026-07-09

---

Browser Shell, Stability, and Logging Improvements

- Implemented `BrowserPage`, `BrowserViewModel`, and `BrowserService` for isolated WebView2 profiles.
- Fixed WinUI Windows App Runtime and unpackaged Side-by-Side manifest startup issues.
- Fixed `AddAppDialog` construction crash, `x:Bind` initialization, and ImageSource conversion issues.
- Fixed WinUI threading issues and COMExceptions using `DispatcherQueue` marshaling.
- Implemented a permanent file-based logging system (`debug.log`) capturing Startup, Browser, Navigation, Database, Metadata, App Creation, and global exceptions.
- Redesigned Browser Toolbar with a compact layout, hiding the address bar by default behind a search toggle.
- Expanded Browser Menu with Open in Default Browser, Copy URL/Title, Zoom controls (In/Out/Reset via JS injection), and App Info.
- Fixed application card creation, left-click navigation, and save workflows.
- Improved application stability across Discovery, dialogs, image bindings, XAML parsing, and navigation.

Commit: N/A (Local commit pending)

Date: 2026-07-10

---

Settings System and UI Polish

- Implemented comprehensive Settings feature (SettingsPage, SettingsViewModel, ISettingsService).
- Integrated SQLite persistence for settings via `ISettingRepository` with 500ms debouncing.
- Implemented immediate application-wide Theme switching (System, Light, Dark).
- Configured dynamic calculation of Storage Sizes (Database, Image Cache, Browser Profiles).
- Simplified Storage settings UI by combining image cache, metadata cache, and orphaned file cleanup into a single generalized "Clean Up Storage" operation.
- Included comprehensive confirmation dialogs preventing accidental destructive actions.
- Added Developer quick-actions for opening folders and exporting logs.
- Added Settings UI cards matching modern Fluent Design principles.

Commit: N/A (Local commit pending)

Date: 2026-07-11

---

## Changed

None

---

## Fixed

None

---

## Removed

None

---

## Documentation

- Initial project documentation created.
- Created exhaustive [11_HOME_EXPERIENCE.md](11_HOME_EXPERIENCE.md) covering vision, architecture, and behavior for the future dashboard overhaul.

---

# Changelog Rules

Only update this document after a feature has been:

Implemented

Built Successfully

Tested

Confirmed by the user

The user confirmation must explicitly indicate the feature works.

Example:

"This feature works."

Only then should the completed work be added here.

---

# Entry Format

Each completed feature should follow this format.

## Version

### Added

Feature Name

Short Description

Commit

Date

---

### Changed

Description

Commit

Date

---

### Fixed

Description

Commit

Date

---

### Removed

Description

Commit

Date

---

# Versioning

The project follows Semantic Versioning.

Major.Minor.Patch

Example:

v0.1.0

v0.2.0

v1.0.0

Patch releases should only contain fixes and small improvements.

Minor releases add features.

Major releases represent significant milestones.

---

# Purpose

The changelog should provide a clear historical record of how StreamDock evolved.

It should remain concise, accurate and easy to read.
