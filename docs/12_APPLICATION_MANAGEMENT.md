# 12_APPLICATION_MANAGEMENT.md

## Overview
Phase 4 focuses on the Application Management experience. This phase introduces workflows and dialogs for creating, editing, and managing applications and folders in the StreamDock workspace, leveraging the frozen MVVM backend architecture.

## Workflows

### 1. Application Dialog (Add/Edit)
- **Trigger**: "Add Application" from toolbar OR "Edit Application" from the AppCard context menu.
- **UI Element**: `AppDialog` (ContentDialog) - Reusable for both creation and editing.
- **Functionality**:
  - Add Mode: Inputs for URL, triggers discovery, populates fields.
  - Edit Mode: Pre-fill existing metadata (URL, Name, Description, Icon, Cover Image).
  - Allow user to modify properties manually with live icon/cover previews.
  - Save button disables if no changes were made (Edit Mode).
  - Trigger `IAppCreationService.CreateApplicationAsync()` or `IApplicationService.UpdateApplicationAsync()`.
- **Validation**: URL must be valid. Name must not be empty. Reasonable length constraints on text fields.

### 2. Move To Folder
- **Trigger**: "Move to Folder..." from the AppCard context menu.
- **UI Element**: `MoveToFolderDialog` (ContentDialog).
- **Functionality**:
  - Show a list of available folders (including "Root Workspace").
  - Encapsulate logic within `MoveToFolderViewModel`.
  - On selection, execute `IFolderManagementService.MoveAppToFolderAsync()`.

### 3. Create Folder
- **Trigger**: "Add Folder" button or from Toolbar.
- **UI Element**: `CreateFolderDialog` (ContentDialog) with a dedicated `CreateFolderViewModel`.
- **Functionality**:
  - Prompt for folder name with proper validation (cannot be empty, reasonable length, duplicate prevention if required by business logic).
  - Execute `IFolderManagementService.CreateFolderAsync()`.

### 4. Delete Confirmation Improvements
- **Functionality**: 
  - Ensure the delete dialog clearly states the consequences.
  - Standardized confirmation prompts for both Application and Folder deletions.

## Architectural Boundaries
- ViewModels (e.g. `AppDialogViewModel`, `CreateFolderViewModel`, `MoveToFolderViewModel`) encapsulate logic and validation specifically for their workflows.
- `HomeViewModel` is NOT expanded with management logic; it merely triggers the workflows and refreshes upon success.
- Views bind strictly to ViewModels.
- Do NOT introduce new services; utilize existing `IApplicationService` and `IFolderManagementService`.
- Do NOT bypass ViewModels to touch Repositories directly.
