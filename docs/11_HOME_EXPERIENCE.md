# StreamDock: Home Experience Specification

This document is the definitive implementation specification for the StreamDock Home Experience. It defines the structural layout, interaction behaviors, persistence rules, and architectural guidelines necessary to build the application's central hub.

## 1. Vision
**Purpose of the Home page:**
The Home page serves as the ultimate command center for StreamDock users. It is the first screen seen upon launch and the primary interface for managing and launching web applications.

**Core philosophy:**
Zero friction. Navigating to and launching an application should require the minimum possible physical and cognitive effort. The interface must blend visually into the native Windows 11 desktop environment, feeling like an inherent part of the operating system rather than a standard web page or list of links.

**User goals:**
- Launch frequently used apps instantly without thinking.
- Find any installed application within milliseconds.
- Organize a chaotic library of web apps into a clean, predictable layout.
- Enjoy a visually premium interface that highlights application artwork.

**Design principles:**
- **Predictability:** Apps must stay exactly where the user places them.
- **Beauty in Order:** Visual consistency, polished typography, and deliberate spacing are mandatory.
- **Progressive Disclosure:** The interface should appear simple by default but reveal powerful organization and keyboard tools to power users.

## 2. Home Layout
**Overall structure:**
The Home view is a single, scrollable page hosted within the main application window.

**Section order (Top to Bottom):**
1. Home Toolbar & Search Bar (sticky at the top)
2. Recently Used (horizontal carousel)
3. Pinned Apps (grid block)
4. My Apps (primary grid block)

**Responsive layout:**
The grid dynamically recalculates column counts based on the `ActualWidth` of the window. As the window expands, more columns appear to fill the space. 

**Spacing & Margins:**
- Page Margins: 24px on the left, right, and bottom. 32px at the top.
- Grid Gap (Spacing): 16px horizontal and vertical between app cards.
- Section Spacing: 32px vertical margin between major sections.

**Grid behavior:**
App cards wrap to the next line automatically. The grid is left-aligned to maintain a predictable reading order (LTR).

**Maximum widths:**
To prevent ultra-wide monitors from stretching the interface uncomfortably, the main content area has a `MaxWidth` of 1600px, centering itself in the window if the window exceeds this width.

**Scrolling behavior:**
The entire page scrolls vertically as a single unit. The Toolbar remains sticky at the top with a subtle backdrop blur (Acrylic/Mica).

**Section visibility rules:**
- Recently Used is hidden if disabled in Settings or if 0 recent apps exist.
- Pinned Apps is hidden if no apps are pinned or if disabled.
- My Apps is always visible unless a Search is active.

## 3. Search
**Purpose:**
Rapidly locate and launch any installed application without manual visual scanning.

**Placement:**
Centered at the top of the Home layout, remaining sticky during scroll.

**Instant search:**
Filtering must happen in real-time as the user types, with zero perceived latency.

**Search ranking:**
Results are strictly ranked in the following priority order:
1. **Exact Name:** Perfect match with the Application Name.
2. **Starts With:** Application Name begins with the query.
3. **Contains:** Application Name contains the query.
4. **URL:** The underlying Application URL contains the query.
5. **Description:** The metadata description contains the query.

**Supported fields:**
The search algorithm filters against Application Name, URL, and Description.

**Search shortcuts:**
Pressing `Ctrl+F` immediately focuses the search bar and selects existing text. Pressing `Escape` clears the search and unfocuses.

**Search & Folder Interaction:**
If a Folder popup is currently open and the user initiates a search (via `Ctrl+F` or clicking the Search Bar), the Folder popup is immediately dismissed, and the view transitions directly to global search results.

**Empty state (Not Searching):**
The search bar displays a placeholder: "Search apps or type URL... (Ctrl+F)".

**No results state:**
Replaced by a centered message: "No apps found matching '{SearchQuery}'", accompanied by a prominent button: "Add a new app with this URL".

**Performance expectations:**
Search latency must remain under 50ms for libraries up to 1000 items, relying entirely on in-memory `ObservableCollection` filtering.

**Future AI search:**
Future implementations will support semantic searching via local vector embeddings.

## 4. Recently Used
**Purpose:**
Provide instantaneous access to applications the user interacted with most recently.

**Maximum number shown:**
Capped at a user-defined limit (default 5).

**How it is calculated:**
Sorted strictly descending by the `LastLaunchedAt` timestamp.

**Update rules (What counts as a launch):**
An app is considered "launched" the moment the UI successfully triggers the navigation command to the browser shell. The `LastLaunchedAt` timestamp is instantly updated in the database. When navigating back to Home, the recently launched app moves to position 1. Duplicate entries are prevented.

**Pinned Apps in Recently Used:**
Pinned applications *do* appear in the Recently Used carousel when launched. This ensures the carousel remains a mathematically true chronological history of the user's activity, regardless of organization.

**Persistence:**
Stored in SQLite as `LastLaunchedAt (DateTime?)`.

**Settings:**
Users can configure the maximum number shown (3, 5, or 10) or disable the section entirely.

**Visibility rules:**
Hidden if the setting is disabled or if no apps have been launched.

## 5. Pinned Apps
**Purpose:**
Allow users to stick critical apps to the top of their dashboard permanently.

**Pin:**
Right-click an app -> "Pin to Top".

**Unpin:**
Right-click a pinned app -> "Unpin from Top".

**Ordering:**
Manually rearranged via drag-and-drop.

**Maximum count:**
No strict system limit, though UI guidelines suggest keeping this under 12.

**Sorting:**
Dictated by a custom `PinnedOrderIndex`.

**Persistence:**
Stored in SQLite via `IsPinned (Boolean)` and `PinnedOrderIndex (Integer)`.

## 6. My Apps
**Grid layout:**
A wrapping grid (`ItemsRepeater` combined with a `WrapLayout`) holding all non-pinned, non-deleted applications and folders.

**Card behavior:**
Static display elements prioritizing Cover Art or Icon.

**Card sizing:**
Fixed size (Standard: 160px width x 120px height) to maintain grid uniformity. Long names must truncate.

**Sorting:**
Follows the global Sorting rules defined in Section 21.

**Filtering:**
This section is replaced by search results when the Search box is active.

**Responsive behavior:**
Grid handles resizing by adding/removing columns, not by stretching cards.

## 7. Top Apps Launcher
**Purpose:**
An omnipresent quick-launch menu (similar to Google Waffle menu) accessible while inside an active web app window.

**When it appears:**
Triggered via a dedicated button in the global title bar or global keyboard shortcut. Drops down as a lightweight `Flyout`.

**Maximum applications:**
Displays a strict 3x3 or 4x4 grid (9 or 16 apps).

**Ranking logic:**
Populated by Pinned Apps. Remaining slots are backfilled by Most Frequently Used apps (via `LaunchCount`).

**Interaction:**
Clicking launches the app and dismisses the flyout.

**Future expansion:**
Hosting active Widgets (e.g., media player).

**Relationship with Search:**
Purely visual muscle-memory launch pad; does not support search.

## 8. Folder System
**Creating folders:**
Drag one app card directly onto another app card and hold for 500ms, or right-click an app -> "Move to New Folder...".

**Opening:**
Clicking a folder tile displays a large, centered `Popup` or `ContentDialog` overlaying Home with a heavy Acrylic blur.

**Closing:**
Clicking outside the folder popup, or pressing `Escape`.

**Renaming:**
Clicking the large, editable TextBlock at the top of the popup allows inline renaming.

**Deleting:**
Right-click -> "Delete Folder". Prompts: "Keep contents or Delete contents?".
- **Keep Contents:** The folder record is deleted. Contained `AppModel` records have their `FolderId` set to null. They are returned to the main grid and appended to the end of the current `OrderIndex` to avoid disrupting existing layouts. Their pinned status (if any) remains intact.
- **Delete Contents:** Both the folder and all contained applications are soft-deleted from the database.

**Drag & Drop Folder Interaction:**
- **Hover Delay:** Dragging an app over a folder tile and hovering for exactly 500ms automatically opens the folder popup, allowing the item to be dropped explicitly inside.
- **Visual Feedback:** Dragging over a folder highlights the folder tile with a strong accent-colored border before it springs open.
- **Drop Behavior:** Releasing the app card on a closed folder tile moves the app into that folder immediately.
- **Cancellation:** Dropping the item outside any valid drop target cancels the operation and snaps the item back to its origin.

**Removing apps:**
Drag an app outside the popup boundary and drop it onto the blurred main grid.

**Maximum recommended apps:**
Folders dynamically scale but are recommended to hold a maximum of 16 apps (4x4) to remain visually digestible without scrolling.

**Folder search behavior:**
Folders themselves do not appear in Search results. However, apps *inside* folders appear in flat global search results as if they were un-foldered.

**Folder sorting:**
Folders obey their own internal `OrderIndex`. If the global sort is set to Alphabetical, contents within the folder are also sorted alphabetically.

**Folder icon rules:**
The folder tile on the Home page displays a 2x2 miniature grid showing the icons of the first 4 apps contained within it. These 4 apps are selected strictly based on the internal `OrderIndex` of the folder (the top 4 sorted items).

**Folder color customization (future):**
Users can assign a background hex tint to the folder tile for visual categorization.

**Folder limits:**
Strictly 1-level deep. No nested folders.

**Folder persistence:**
Requires a `FolderModel` table. Apps track their parent via a `FolderId` foreign key.

## 9. Rearrange Mode
**Entering rearrange mode:**
Triggered by dragging any app card.

**Exiting:**
Releasing the dragged item drops it into place.

**Drag and drop:**
Smooth drag mechanics utilizing WinUI's native `CanDragItems` properties.

**Drop indicators:**
A visual gap opens between surrounding cards to indicate the exact drop location.

**Auto scrolling:**
Dragging near the top/bottom edge of the window forces the ScrollViewer to scroll.

**Saving layout:**
Dropping fires a background batch update to the SQLite database, overwriting `OrderIndex` values.

**Reset layout:**
Settings button: "Reset Home Layout" purges all `OrderIndex` values and restores default sort.

**Undo (future):**
Toast notification with an "Undo" button to revert the last database transaction.

## 10. Context Menus
**Application context menu:**
- Open (Default/Bold)
- Open in New Window
- `MenuFlyoutSeparator`
- Copy URL
- Refresh Metadata (Fetches latest title, description, and icons from the web)
- `MenuFlyoutSeparator`
- Pin to Top / Unpin from Top
- Move to Folder... (Expands a submenu listing existing folders + "New Folder")
- Edit Application
- `MenuFlyoutSeparator`
- Open Data Folder (Visible only if Developer Mode is enabled in Settings)
- Delete Application (Red text, Trash Icon)

*(Note: "Reload Icon" is intentionally excluded as it is conceptually redundant with "Refresh Metadata", keeping the menu clean.)*

**Folder context menu:**
- Open (Default/Bold)
- Rename Folder
- Change Color (Future)
- `MenuFlyoutSeparator`
- Delete Folder (Red text, Trash Icon)

**Background context menu:**
- Add New Application
- `MenuFlyoutSeparator`
- Reset Layout
- Compact Mode (Toggle Checkbox)
- Home Settings

**Required actions:**
All commands must bind to `IAsyncRelayCommand` implementations. Destructive actions must be at the bottom, separated by a line.

**Icons:**
Standard Windows Segoe Fluent Icons accompany every menu item.

**Keyboard shortcuts:**
Menus display shortcuts right-aligned.

## 11. Keyboard Navigation
**Tab order:**
1. Search Bar
2. Recently Used
3. Pinned Apps
4. My Apps

**Arrow keys:**
Moves spatial focus between cards identically to Windows Explorer desktop icons.

**Keyboard Behavior During Search:**
When the Search Bar has focus and results are visible:
- **Enter:** Instantly launches the very first application in the search results grid.
- **Arrow Keys:** Pressing `Down` moves focus out of the search bar and onto the first search result card. Subsequent arrow keys navigate the grid spatially.
- **Escape:** Clears the search text. If the text is already empty, it removes focus from the search bar.
- **Tab:** Moves focus to the next interactive UI element in the Toolbar (e.g., Add Application button), bypassing the search results grid.

**Escape (General):**
Closes folder popups, clears focus.

**Delete:**
Triggers Delete flow for the focused item.

**F2:**
Triggers Edit or inline folder renaming for the focused item.

**Ctrl shortcuts:**
- `Ctrl+F`: Focus Search.
- `Ctrl+N`: Add New Application.

## 12. Mouse Behaviour
**Click:**
Launches an application or opens a folder.

**Double click:**
Ignored to prevent double-launching instances.

**Right click:**
Invokes Context Menu.

**Drag:**
Initiates Drag and Drop mode.

**Hover:**
Slightly elevates the card and intensifies its drop shadow. Displays a native Tooltip if the App Name is truncated.

**Wheel:**
Scrolls the Home page vertically.

**Selection:**
Standard single-item selection.

## 13. Animations
**Animation Reference Table:**
| Animation Name | Trigger | Duration | Easing |
|---|---|---|---|
| Hover Elevate | Mouse enter card | 150ms | Ease-Out |
| Press Depress | Pointer down | 100ms | Linear |
| Selection Focus | Keyboard navigation | 0ms | Instant |
| Folder Open | Click folder | 300ms | Spring / Ease-Out |
| Folder Close | Click outside / Esc | 200ms | Ease-In |
| Drag Elevate | Start drag | 150ms | Ease-Out |
| Drop Snap | Release drag | 200ms | Spring Physics |
| Launcher Drop | Click Launcher icon | 250ms | Ease-Out |
| Search Filter | Typing in Search | 200ms | Fade & Scale down |

Recommended timings must remain under 300ms to preserve the "Zero Friction" philosophy. Fast and subtle is prioritized.

## 14. Persistence
**Everything that should persist:**
The SQLite database must act as the ultimate source of truth.

**Pinned state:**
Persisted immediately to `AppModel.IsPinned`.

**Folder state:**
Folders exist as `FolderModel` records. Relationship persisted on `AppModel.FolderId`.

**Order:**
Mapped to `OrderIndex` on both `AppModel` and `FolderModel`. Dropping an item triggers a batch SQL `UPDATE`.

**Recently used:**
Persisted via `AppModel.LastLaunchedAt`.

**Search history (future):**
Will persist queries to a `SearchHistory` table.

## 15. Settings & Home Customization
**Show/Hide Search:**
Toggle the visibility of the global search bar on the Home screen.

**Show/Hide Recently Used:**
Toggle the entire Recently Used horizontal carousel.

**Show/Hide Pinned Apps:**
Toggle the visibility of the Pinned section.

**Show/Hide App Names:**
Toggle between showing the App Name below the icon, or hiding it entirely for a cleaner, icon-only grid.

**Card Size options:**
Options: "Small", "Medium" (Default), "Large". Adjusts the fixed width/height of the DataTemplate.

**Compact Mode:**
A global toggle that severely reduces `GridGap`, padding, and margins for users who want maximum density.

**Reset Home Layout:**
A destructive action button that purges all `OrderIndex` values and removes apps from folders, returning the Home view to a flat alphabetical state.

## 16. Accessibility
**Keyboard only:**
100% navigable without a mouse.

**Screen readers:**
Cards implement `AutomationProperties.Name` bound to App Name. Folders announce "Folder: {Name}, containing {X} apps".

**Focus indicators:**
Must use OS-defined accent color and maintain a minimum 3:1 contrast ratio.

**High contrast:**
Respects Windows High Contrast themes, replacing shadows with solid borders.

**Scaling:**
Supports Windows Display Scaling up to 300%.

## 17. Performance
**Scalability Expectations:**
- **100 apps:** Instant render. No visible virtualization delay.
- **500 apps:** Requires `ItemsRepeater`. Memory footprint must remain under 150MB via `BitmapImage.DecodePixelWidth` cache optimization.
- **1000 apps:** Search latency must remain under 50ms. Virtualized container is strictly mandatory. Aggressive image unloading for offscreen items.
- **5000 apps:** Requires debounced rendering during scroll. Database indexing on `OrderIndex` and `FolderId` is mandatory to prevent startup bottlenecks. Maximum memory capped entirely by virtualization logic.

## 18. Edge Cases & Error States
**No apps:**
Displays a beautiful, centered "Empty State" illustration with a prominent "Add Your First App" CTA button.

**One app:**
Grid renders normally, occupying only the top-left slot.

**Hundreds of apps:**
Virtualization ensures smooth scrolling.

**Deleted app:**
The grid animates the closure of the empty gap. The database recalculates `OrderIndex` bounds in the background.

**Folder with one app:**
Rendered identically to a multi-app folder, but the preview tile only shows 1 icon in the top-left quadrant of the 2x2 preview.

**Duplicate names:**
Apps with identical names are allowed. The UI relies on the visual icon or URL Tooltip to differentiate them.

**Database unavailable (Error):**
Critical blocking dialog displaying "Database Initialization Failed" with a "Retry" or "Export Logs" button.

**Metadata unavailable (Error):**
Falls back to using the URL hostname as the default name.

**Missing image (Error):**
If a cached image file is deleted from the OS disk, the card falls back to a dynamically generated colored square bearing the first letter of the App Name.

**Corrupted cache (Error):**
UI continues running; broken images show the fallback square while silently triggering a background cache rebuild.

**Browser profile missing (Error):**
Automatically recreates the user data folder upon launch, entirely invisible to the user.

## 19. Future Expansion
**Smart folders:**
Automatically grouping apps by detecting common tags (e.g., URLs containing "youtube.com" -> "Media" folder).

**Cloud sync:**
Requires conflict resolution logic for `OrderIndex` if the user rearranges apps on two PCs simultaneously.

**Workspaces:**
Allowing separate Home configurations ("Personal" vs. "Work") selectable via a Header dropdown.

**AI recommendations:**
"Recently Used" evolving into an AI "Suggested" row predicting the app needed based on time and history.

**Widgets:**
Inserting live, interactive blocks (calculator, weather) alongside static app cards.

**Plugin integration:**
API allowing third-party developers to inject custom data sources into the Top Apps Launcher or Search.

## 20. Implementation Phases
**Break implementation into logical milestones:**
1. **Foundation:** Implement `FolderModel`, add `FolderId` and `OrderIndex` to `AppModel`. Update SQLite schema.
2. **Core Layout:** Build the `ItemsRepeater` grid, Search bar, and basic data binding in `HomeViewModel`.
3. **Interactions:** Implement in-memory fast Search, Recently Used tracking, and Context Menus.
4. **Folders:** Design the Folder Popup UI, implement nesting logic, and folder previews.
5. **Drag & Drop:** Implement physical rearrangement, WinUI drag events, and batch SQL updates.

**Recommend the safest development order:**
Always begin with Database schema changes and EF Core migrations. UI bindings will fail if the underlying models do not support new properties. Build from the data layer up to the ViewModel, ending with XAML visuals.

**Explain dependencies:**
- Drag-and-drop relies heavily on WinUI's `CanDragItems` implementation.
- Folder state is highly dependent on `IAppRepository` accurately maintaining foreign keys.

**Identify risks:**
- **State Mismatch:** The UI visual order falling out of sync with the database `OrderIndex` during rapid drag-and-drop actions. Strict batch updating is required.
- **Virtualization Bugs:** Implementing Drag & Drop inside a highly virtualized `ItemsRepeater` is complex and requires careful handling of UI-element recycling.

## 21. Sorting Rules & Interactions
**Supported Sort Modes:**
- **Manual (Custom):** The default order driven by the `OrderIndex` field.
- **Alphabetical (A-Z):** Ascending sort on `AppName`.
- **Last Added:** Descending sort on a `CreatedAt` database timestamp.
- **Recently Used:** Descending sort on `LastLaunchedAt`.
- **Most Used:** Descending sort on `LaunchCount`.

**Interactions & Persistence:**
The chosen Sort Mode is persisted in Home Settings. If the user initiates a manual Drag & Drop while in any non-Manual sort mode (e.g. Alphabetical), the application immediately changes the global Sort Mode back to "Manual" and saves the new positional layout to the database.

## 22. Add Application Entry Points
**Supported ways to add a new application:**
1. **Header "+" Button:** Dedicated icon button in the Home Toolbar.
2. **Background Context Menu:** Right-click empty grid space -> "Add New Application".
3. **Keyboard Shortcut:** Pressing `Ctrl+N` globally on the Home page.
4. **Empty State CTA:** The large primary button shown when 0 apps exist.
5. **Drag URL (Future):** Dragging a URL directly from an external browser window onto the StreamDock grid.

## 23. Loading States
**Initial Loading:**
Upon application startup, the window renders immediately. The grid displays skeleton UI cards (gray rounded rectangles with a shimmering sweep animation) for max 500ms while the database fetch resolves.

**Launch Feedback:**
The exact visual sequence when a user clicks an app to launch it:
1. **Pointer Down:** The app card scales down to 95% (`PointerDownThemeAnimation`).
2. **Pointer Release (Click):** The card scales back up to 100%. A subtle, fast indeterminate progress bar appears at the very bottom edge of the card (or the card pulses once).
3. **Navigation:** Within ~150ms, the `NavigationService` pushes the `BrowserPage` onto the Frame, transitioning the entire window to the active browser view.

**Empty Loading:**
If no data exists, transitions instantly to the Empty State (no spinners).

**Refresh Behavior:**
When the database updates in the background (e.g. metadata finishes downloading), the UI performs a soft refresh, swapping models via INotifyPropertyChanged without a full page reload or blanking the screen.

## 24. Card States Reference
**Visual States for App Cards:**
- **Normal:** Cover Art/Icon visible, text below, standard elevation.
- **Hover:** -4px Y translation, elevated shadow, native Tooltip for truncated text.
- **Focused:** Accent color rectangular border (via Keyboard Tab).
- **Selected:** Slight background tint.
- **Loading:** Shimmering skeleton block instead of Cover Art.
- **Broken Image:** Solid background tint with a large centered initial letter.
- **Folder:** Displays a 2x2 miniature grid of contained app icons.
- **Pinned:** Same visual as Normal, but constrained to the Pinned Layout section.
- **Recently Used:** Smaller form-factor card (Icon only or single-line text) in the top carousel.

## 25. Home Toolbar
**Home Toolbar Layout:**
The Toolbar follows a strict responsive layout divided into three alignment zones:
1. **Left (Context/Launcher):** Contains the Top Apps Launcher (Waffle Icon). Left-aligned.
2. **Center (Search):** Contains the Global Search Box. Centered horizontally. Minimum width: 300px. Maximum width: 600px.
3. **Right (Actions):** Contains Add Application ("+") and Home Settings (Gear). Right-aligned.

**Responsive collapse behavior:**
As the window width shrinks below 800px, the Center Search Box loses its fixed margins and flex-shrinks to fit the available space between the Left and Right zones. If the window shrinks below 500px, the search box converts into a simple "Search Icon" button that expands over the title bar when clicked.

**Reserved spacing:**
A 120px reserved gap exists on the absolute right edge (overlapping the OS window controls: minimize, maximize, close) to ensure drag regions and native window buttons are never obscured. Space is also reserved in the Right zone for future Workspace Dropdown and Profile Switcher elements.

## 26. Data Model Summary
**AppModel Fields related to Home:**
- `Id` (Guid): Primary Key.
- `Url` (String): The target website.
- `Name` (String): Display name.
- `CoverImagePath` / `IconPath` (String): Relative paths to cached artwork.
- `FolderId` (Guid?): Foreign key linking to a parent Folder.
- `OrderIndex` (Int): Drives manual grid sorting.
- `IsPinned` (Bool): Drives presence in the Pinned block.
- `PinnedOrderIndex` (Int): Drives sorting within the Pinned block.
- `LaunchCount` (Int): Drives "Most Used" sorting.
- `LastLaunchedAt` (DateTime?): Drives "Recently Used" carousel.
- `CreatedAt` (DateTime): Timestamp of creation. Drives the "Last Added" sort mode.

**FolderModel Fields:**
- `Id` (Guid): Primary Key.
- `Name` (String): Display name for the folder.
- `OrderIndex` (Int): Drives manual grid sorting among apps.
- `ColorHex` (String?): Future-proofing for custom folder background colors.
