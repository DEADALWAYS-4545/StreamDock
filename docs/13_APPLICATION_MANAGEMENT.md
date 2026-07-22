# StreamDock: Application Management Specification

This document defines the complete lifecycle of a StreamDock application, encompassing creation, metadata discovery, editing, organization, export/import, and deletion.

## 1. Vision
**Purpose:**
Application Management dictates how web applications are ingested, categorized, and maintained within StreamDock. It provides a robust, fail-safe mechanism for turning arbitrary URLs into rich, desktop-class entities.

**Design Philosophy:**
The creation process must feel magical but completely transparent. The system should accurately extract a brand's identity automatically, while granting power users full control to override names, icons, covers, and accents.

---

## 2. Application Creation Flow
**Entry Point:**
Triggered via the "+ Add App" button in the Home Experience or via the `Ctrl+N` keyboard shortcut.

**Interaction Flow (Add App Dialog):**
1. The user opens the Add App Dialog.
2. The user pastes a URL into the primary text input.
3. A debounce timer (800ms) pauses to wait for the user to finish typing.
4. StreamDock automatically initiates background metadata discovery.
5. The UI displays the discovered Name, Description, Icon, Cover Image, and Accent Color.
6. The user can optionally override any of these fields.
7. The user clicks "Save" to instantiate the application.

### Visual Reference: Add App Dialog
- **Purpose:** Provide a seamless, form-based UI for creating an app.
- **What StreamDock Should Adopt:** A clean WinUI `ContentDialog` or flyout. Live-updating previews of the App Card as metadata streams in.
- **What StreamDock Should Avoid:** Forcing the user to manually click a "Search/Fetch" button.
- **Implementation Notes:** Utilize `AddAppViewModel.cs` debouncing to prevent network spam.

---

## 3. Metadata Discovery Behavior
**Discovery Engine:**
The `WebMetadataDiscoveryService` performs a headless HTTP GET request to resolve redirects and download the target HTML. 

**Extraction Priority:**
The parser extracts tags using the following strict priority list:
1. **Title:** Open Graph (`og:title`) -> Twitter -> HTML `<title>` -> Hostname fallback.
2. **Description:** Open Graph (`og:description`) -> Twitter -> HTML `<meta name="description">` -> Empty.
3. **Cover Image:** Open Graph (`og:image`) -> Twitter Image -> Empty.
4. **Icon:** `<link rel="apple-touch-icon">` -> `rel="icon"` -> `rel="shortcut icon"` -> `favicon.ico` fallback.
5. **Accent Color:** `<meta name="theme-color">`.

**Persistence:**
The exact discovered values are permanently saved to a `MetadataCacheModel` alongside the `AppModel`. This ensures that even if the user heavily edits the app, StreamDock remembers the original fetched branding.

---

## 4. Editing Applications
**Entry Point:**
Right-clicking an App Card in the Home Experience and selecting "Edit App".

**Rename Behavior:**
Renaming an application simply updates `AppModel.DisplayName`. This is instantly reflected across the Home Experience and Browser Workspace title bars.

**URL Changes:**
Users can edit the `OriginalUrl`. 
*Decision:* Changing the URL does **not** trigger a destructive reset of the `BrowserProfile`. It simply changes where the app navigates upon launch. This allows users to fix broken URLs without losing their logged-in sessions.

**Refresh Metadata:**
Inside the Edit dialog, a "Refresh Metadata" button manually re-triggers the `WebMetadataDiscoveryService` for the current URL, overwriting the `MetadataCacheModel` and prompting the user to adopt the newly found assets.

### Visual Reference: Edit App Dialog
- **Purpose:** Allow users to tweak an existing app.
- **What StreamDock Should Adopt:** A tabbed or scrolling dialog identical to the Add App dialog, but populated with existing data.
- **What StreamDock Should Avoid:** Destructive actions disguised as simple edits.
- **Implementation Notes:** Bind directly to a cloned `AppModel` to allow canceling without corrupting the main `ObservableCollection`.

---

## 5. Custom Artwork & Accent Colors
**Custom Icon and Cover Artwork:**
Users can click on the Icon or Cover Image in the Edit Dialog to upload local image files (PNG, JPG, WebP). These are cached via `ImageCacheService`.

**Reset to Discovered Metadata:**
Because the original fetch is stored in `MetadataCacheModel`, the UI provides a "Reset to Default" button next to every edited field (Name, Icon, Cover, Accent). Clicking this instantly restores the asset from the cache.

**Accent Color Behavior:**
The accent color influences the App Card hover states and the Browser Workspace loading bar. Users can override it using a standard WinUI Color Picker.

---

## 6. Browser Profile Management
**Profile Generation:**
When an app is created, `AppCreationService` generates a unique `Guid` for the `BrowserProfile.ProfilePath`. 

**Profile Lifecycle:**
The User Data Folder (UDF) is strictly tied to this Guid. It is completely isolated from all other apps. Wiping the app data (from the Browser Workspace More Menu) clears the contents of this folder but keeps the Guid intact.

---

## 7. Application Operations
**Duplicate Application:**
Right-click -> "Duplicate".
Creates a new `AppModel` with the exact same visual metadata and URL, but generates a **brand new**, empty `BrowserProfile`. 
*Use Case:* Allowing a user to have "Twitter (Work)" and "Twitter (Personal)" running side-by-side with separate accounts.

**Delete Application:**
Right-click -> "Delete".
Displays a severe confirmation dialog. Deletion cascades through the database:
1. Deletes `AppModel`.
2. Deletes `MetadataCacheModel`.
3. Deletes cached image files on disk.
4. Deletes the physical UDF (User Data Folder) on disk, destroying all cookies and sessions permanently.

**Export/Import a Single Application:**
- **Export:** Right-click -> "Export App". Packages the `AppModel`, `MetadataCacheModel`, and local image files into a compressed `.streamdockapp` file.
- **Import:** Double-clicking a `.streamdockapp` file or using the Import menu extracts the assets, creates a new `AppModel` (with a newly generated `BrowserProfile`), and saves it to the database. *Cookies and sessions are never exported.*

**Pin/Unpin Behavior:**
Right-click -> "Pin to Top Apps". Toggles the boolean state. Pinned apps appear in the Application Launcher (Browser Workspace) and the top grid of the Home Experience.

**Folder Assignment:**
Right-click -> "Move to Folder". A flyout allows the user to select an existing folder or create a new one. (Refer to `11_HOME_EXPERIENCE.md` for Folder display behavior).

---

## 8. Context Menu Behavior
**Home Experience Context Menu for Apps:**
- Open
- Open in New Window
- `---`
- Edit App
- Refresh Metadata
- `---`
- Pin / Unpin
- Move to Folder >
- Duplicate
- `---`
- Export App
- Delete

### Visual Reference: App Context Menu
- **Purpose:** Quick access to lifecycle operations.
- **What StreamDock Should Adopt:** Standard WinUI `MenuFlyout` with icons for each action.
- **What StreamDock Should Avoid:** Hiding basic operations behind complex settings screens.
- **Implementation Notes:** Ensure "Delete" uses a red destructive icon.

---

## 9. Validation Rules & Error Handling
**Validation:**
- `OriginalUrl` must resolve to a valid Absolute HTTP/HTTPS URI.
- `DisplayName` cannot be empty. If left empty, it falls back to the hostname.
- Uploaded custom images must be under 5MB.

**Error Handling:**
If `WebMetadataDiscoveryService` fails (e.g., DNS error, timeout), the UI catches the exception, displays an inline error message ("Failed to connect to website. You can manually enter details below."), and falls back to generating a basic App Card using the hostname and an empty icon.

---

## 10. Loading States
**Discovery Stages:**
The `AddAppViewModel` reports exact string states to the UI during creation:
1. "Normalizing URL..."
2. "Connecting to website..."
3. "Downloading page content..."
4. "Parsing metadata tags..."
5. "Discovering site branding and graphics..."

This granular feedback prevents the user from thinking the app is frozen during slow DNS lookups.

---

## 11. Accessibility
- All text boxes in the Add/Edit dialogs support standard Tab indexing.
- Screen readers read the current `ProgressStageText` dynamically using `AutomationProperties.LiveSetting`.
- Upload Image buttons have explicit `aria-label` properties since they are highly visual controls.

---

## 12. Future Bulk Actions
The architecture must eventually support multi-select (Ctrl+Click) in the Home Experience to allow:
- Bulk Delete
- Bulk Move to Folder
- Bulk Export

---

## 13. Implementation Phases
**Phase 1: Creation & Discovery (Current State)**
- Finalize `WebMetadataDiscoveryService` tag parsing and error fallback.
- Polish `AddAppDialog` UI and debouncing.

**Phase 2: Editing & Resetting**
- Build `EditAppDialog.xaml`.
- Implement `MetadataCacheModel` restoration logic (Reset to Default buttons).

**Phase 3: Lifecycle Operations**
- Implement Duplicate and Delete logic, ensuring UDFs and cached images are safely wiped from the disk.

**Phase 4: Portability**
- Implement `.streamdockapp` Export/Import serialization.
