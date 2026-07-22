# StreamDock - Application Management

## Purpose

This document defines how applications are created, managed, customized, backed up and maintained throughout their lifecycle.

Application management should require as little manual effort as possible while still giving users full control.

---

# Application Lifecycle

Every application follows this lifecycle:

Create

↓

Metadata Discovery

↓

Customization

↓

Daily Use

↓

Maintenance

↓

Reset or Delete

Every stage should be reliable and reversible whenever possible.

---

# Creating Applications

Applications are created using only a website URL.

The system resolves and stores both the original URL entered by the user and the final resolved URL after any redirects.

The system automatically discovers:

Website Title

Description

Application Icon

Cover Image

Accent Color

The user reviews the preview before saving.

Everything required for offline usage should be downloaded before the application is created.

---

# Metadata Discovery

Metadata discovery operates asynchronously when adding new shortcuts. It retrieves and normalizes web resources based on the following pipeline:

- **Trigger Behavior (Debounce):** The UI debounces typing inputs with an **800ms** delay before starting HTTP requests to prevent unnecessary network overhead.
- **Redirects & Timeouts:** Connects via `IHttpClientFactory` configured to auto-redirect. A strict **10-second** timeout limit prevents blocking threads.
- **Priority Resolution:** Metadata properties resolve using a strict precedence:
  1. User custom override (provided in UI preview fields)
  2. Open Graph title/description (`og:title`, `og:description`)
  3. Twitter title/description (`twitter:title`, `twitter:description`)
  4. Open Graph site name (`og:site_name`)
  5. HTML element title (`<title>`) / description (`<meta name="description">`)
  6. Hostname fallback (e.g. `github.com`)
- **Offline & Fallback Safety:** Network socket issues, DNS lookups, or SSL errors trigger a fallback immediately to hostname defaults and standard icon paths (e.g., base URL `/favicon.ico`). The user is never blocked from saving the app.
- **Cancellation:** Supports standard `CancellationToken` streams, canceling outstanding HTTP tasks if the input changes or the dialog is aborted.

---

# Local Cache

All discovered assets are downloaded and cached locally to support complete offline capability.

- **Storage Location:** Saves files under `%LOCALAPPDATA%/StreamDock/Cache/Icons/` and `Covers/`.
- **Database Mapping:** Stores relative paths (e.g., `Cache/Icons/<hash>.png`) rather than absolute paths in the SQLite database to remain platform-agnostic and support dynamic resolution at runtime.
- **URL Hashing & Asset Reuse:** Saves images named by the SHA256 hash of their remote URLs. If the same favicon or artwork is shared across multiple applications, it is downloaded only once and reused.
- **Runtime Resolution:** The repository or ViewModels resolve absolute paths on demand via `IImageCacheService.GetAbsoluteCachePath(relativePath)` to show images inside `AppCard` controls.

Applications should never depend on remote artwork after creation.

---

# Editing Applications

Users may edit:

Display Name

Website URL

Description

Cover Image

Application Icon

Accent Color

Browser Profile

Manual edits always take priority over automatically discovered values.

---

# Refresh Metadata

Refresh Metadata should:

Download the latest website information.

Update metadata where appropriate.

Respect user-customized fields whenever possible.

The user should be informed before replacing customized content.

---

# Reset Metadata

Reset Metadata restores automatically discovered values from the Metadata Cache.

Manual customizations are removed.

Browser data remains unchanged.

---

# Refresh Artwork

Refresh Artwork downloads the newest available artwork.

If new artwork cannot be found:

Existing artwork should remain.

Never replace artwork with blank images.

---

# Browser Data Management

Users should be able to:

Clear Browser Data

Reset Browser Profile

These operations affect only browser data.

Metadata and artwork remain unchanged.

---

# Backup

Future versions should support:

Application Backup

Browser Profile Backup

Metadata Backup

Artwork Backup

Settings Backup

Backups should support complete restoration.

---

# Restore

Restore should recreate:

Applications

Metadata

Artwork

Browser Profiles

Settings

Users should understand exactly what will be restored before beginning.

---

# Import

Future versions should allow importing application collections.

Imported applications should immediately behave like locally created applications.

---

# Export

Users should be able to export selected applications or entire libraries.

Exports should include metadata, artwork and settings where possible.

---

# Duplicate Application

Duplicating an application creates:

A new application entry.

A new browser profile.

Copied metadata.

Copied artwork.

Browser sessions should never be shared.

---

# Delete Application

Deleting an application permanently removes:

Application Database Entry

Browser Profile (including all isolated data defined in 05B_BROWSER.md)

Cached Artwork

Generated Artwork

Temporary Files

Deletion requires confirmation.

---

# Maintenance

Application maintenance should remain simple.

Users should always understand:

What will change.

What will remain.

Whether the action can be reversed.

---

# Future Compatibility

The application management system should support future additions including:

Cloud Sync

SteamGridDB Artwork

AI Artwork

Bulk Editing

Application Templates

Plugin Integration

Privacy Shields

Custom Metadata Providers

These additions should integrate without requiring major redesign.

---

# Acceptance Criteria

Managing applications should feel effortless.

Users should rarely need to manually fix metadata.

Every management operation should be predictable, safe and reversible whenever possible.
