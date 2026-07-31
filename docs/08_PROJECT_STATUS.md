# StreamDock - Project Status

## Purpose

This document tracks the current development status of StreamDock.

It should always reflect the latest state of the project.

This document is updated throughout development.

---

# Current Version

v0.8.0

---

# Current Phase

Development

---

# Overall Progress

Architecture: ✅ Complete

Documentation: ✅ Complete

Implementation: 🟡 In Progress

Testing: ⬜ Not Started

Public Release: ⬜ Not Started

---

# Feature Status

## Completed
 
✅ Database & Models (Database foundation with EF Core and SQLite)
✅ Repository Layer & Dependency Injection (Data access interfaces and concrete classes)
✅ Main Window, Home Page, MVVM, and Application Service Layer (WinUI 3 application infrastructure, Empty State, Add App validation dialog, AppCard custom control)
✅ Metadata Discovery (Automatic title, description, icon, cover, accent color extraction)
✅ Image Cache (Asynchronous webpage metadata extraction, debounced typing events, offline fallbacks)
✅ Application Creation (App creation pipeline and database storage)
✅ Browser Shell (BrowserPage, BrowserViewModel, BrowserService)
✅ WebView2 Integration (Lifecycle management and error handling)
✅ Browser Profiles (Isolated user data folders)
✅ Internal Navigation (NavigationService and Frame management)
✅ Logging System (Permanent file-based debug.log)
✅ Settings System (Theme, Default Zoom, Clear Cache, Developer tools, About page)
✅ Browser Workspace UI (Responsive toolbar, Application Launcher, Address Bar, Overlays)

---

## In Testing

None

---

## In Progress

None

---

## Planned

Import / Export

Backup / Restore

---

## Future Features

Privacy Shields

Folders (See [11_HOME_EXPERIENCE.md](11_HOME_EXPERIENCE.md))

SteamGridDB

AI Artwork

Cloud Sync

OBS Integration

Discord Rich Presence

Plugin System

Widgets

Command Palette

Multiple Windows

---

# Current Focus
 
Phase 8 Browser Workspace UI is complete. Transitioning to Phase 9 Browser Tabbing.
 
---
 
# Known Issues
 
1. Occasionally WebView2 displays a `ConnectionAborted` page on first navigation (roughly 1 in 6 launches). Needs investigation.
2. Application cards still need visual polish. Future improvements: spacing, typography, hover animations, layout refinement.
3. Browser polish planned. Future features: keyboard shortcuts, smoother loading animations, extensions, developer tools, additional browser options.
 
---
 
# Technical Debt
 
None
 
Technical debt should only be added when a conscious compromise has been made.
 
---
 
# Current Repository
 
Branch:
 
main
 
Latest Version:
 
v0.8.0
 
Latest Commit:
 
Pushed to origin (main)
 
---
 
# Next Milestone
 
Phase 9: Browser Tabbing.

---

# Update Rules

Update this document whenever:

A feature begins.

A feature enters testing.

A feature is completed.

A version changes.

A milestone is reached.

Known issues are discovered.

Technical debt is introduced.

Never mark a feature as Completed until the user explicitly confirms:

"This feature works."
