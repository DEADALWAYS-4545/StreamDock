# Browser Profiles

## Overview

Browser Profiles in StreamDock allow users to isolate browsing sessions, manage cookies, and store profile data independently. Profiles can be shared across multiple applications.

## Architecture

- **Database**: The `BrowserProfileModel` is a 1-to-many relationship where one profile can be assigned to multiple applications.
- **Service Layer**: `IBrowserProfileService` manages the lifecycle of profiles, including creation, duplication, renaming, and deletion. Deleting a profile is blocked if it is in use or is the default profile.
- **File System**: Each profile stores its data in `%LocalAppData%\StreamDock\Profiles\{ProfilePath}`. Duplicating a profile duplicates the file system contents.

## Dialog Integration

The AppDialog allows assigning an existing Browser Profile to an application or opening the "Manage Browser Profiles" dialog.

## Future Extensibility

This structure acts as the foundation for future browser features including:
- Extensions
- Cookies
- Downloads
- Permissions
- Certificates
- Session Restore
- Tab Management
- Shared Profiles
