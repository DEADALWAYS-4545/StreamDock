# StreamDock - Roadmap

## Purpose

This document defines the planned development roadmap for StreamDock.
The roadmap provides direction for future development and tracks implementation milestones.

---

> [!NOTE]
> **Out-of-Order Execution**: Phases 6 (Browser Profiles) and 7 (Browser Foundation) were completed ahead of schedule (before Phases 1-5). This decision was made to establish a robust, profile-isolated browser architecture early, ensuring that upcoming UI and database work (Phases 1-5) can safely integrate with a stable browser foundation without incurring architectural debt.

---

# Phase 0: Foundation Cleanup (Completed)
**Goals:**
- Archive obsolete design documentation.
- Sync documentation to point to frozen implementation contracts (`11`, `12`, `13`).
- Create master Documentation Index.
- Produce Database and Architecture implementation plans.

**Status:** ✅ Completed

---

# Phase 1: Database & Persistence
**Goals:**
- **Entity Framework Core Migration:** Add `FolderModel`.
- Update `AppModel` with `FolderId` and `PinnedOrderIndex`.
- Update `BrowserProfileModel` and `MetadataCacheModel` as per `13_APPLICATION_MANAGEMENT.md`.
- Expand Repositories (`AppRepository`, `FolderRepository`).

**Dependencies:** None. Must be completed before any UI logic.
**Status:** 🟡 Up Next

---

# Phase 2: Application Management (Core Service)
**Goals:**
- Update `AppCreationService` and `WebMetadataDiscoveryService`.
- Implement Edit, Delete, Duplicate logic ensuring User Data Folders (UDF) are properly created and destroyed.
- Implement Folder assignment logic in services.

**Dependencies:** Phase 1
**Status:** ⬜ Not Started

---

# Phase 3: Home Experience UI
**Goals:**
- Redesign `HomePage.xaml` to a Sidebar + Main Content layout.
- Implement Search, Top Apps (Waffle Launcher), and Recently Used rows.
- Implement Folder UI.
- Implement Keyboard navigation.
- Implement App Context Menus.

**Dependencies:** Phase 1, Phase 2
**Status:** ⬜ Not Started

---

# Phase 4: Browser Workspace UI
**Goals:**
- Implement Single-Window UI swap on launch.
- Redesign Toolbar (Left/Center/Right alignment, responsive collapse).
- Implement Address Bar and Settings Menus.
- Implement XAML overlays for Crash Recovery and Hardware Permissions (removing HTML injections).

**Dependencies:** Phase 3
**Status:** ⬜ Not Started

---

# Phase 5: Browser Capabilities & Portability
**Goals:**
- Implement Downloads management.
- Implement `streamdockapp` Export / Import functionality (excluding cookies).
- Settings UI adjustments.

**Dependencies:** Phase 4
**Status:** ⬜ Not Started

---

# Long-Term Vision
After Phase 5, development will shift towards Version 0.2 and beyond:
- Cloud Sync
- SteamGridDB / AI Artwork integration
- Privacy Shields & Ad Blocking
- Plugin System

---

# Phase 6: Browser Profiles
**Goals:**
- Implement 1:N Application-to-Profile linking.
- Refactor EF Core mappings and run successful SQLite migration.
- Safely extract Browser Profile creation to `IBrowserProfileService`.

**Dependencies:** Phase 5
**Status:** ✅ Completed

---

# Phase 7: Browser Foundation
**Goals:**
- Decouple Browser UI (WebView2) from state orchestration.
- Implement Engine Abstractions (`IBrowserEngine`).
- Enable multiple independent tab contexts `BrowserTabViewModel`.
- Pool isolated `CoreWebView2Environment` objects based on Active Profile.

**Dependencies:** Phase 6
**Status:** ✅ Completed
