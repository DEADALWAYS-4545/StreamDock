# StreamDock - Home & Cards

## Purpose

This document defines the Home screen, application cards, card interactions, and application management experience.

The Home screen is the central hub of StreamDock and should remain clean, intuitive and visually appealing regardless of how many applications the user has added.

---

# Home Screen

The Home screen is the first screen users see after launching StreamDock.

Its purpose is to provide quick access to every saved application.

The Home screen should never feel cluttered.

---

# Layout

The layout consists of:

Top Bar

Responsive Card Grid

Nothing else should distract from the applications.

---

# Top Bar

The Top Bar should contain:

Application Logo

Application Name

Add Application Button

Settings Button

Future buttons may be added without redesigning the layout.

---

# Card Grid

Cards should automatically arrange themselves depending on window size.

Cards should animate smoothly while resizing.

Scrolling should remain smooth even with hundreds of applications.

---

# Application Cards

Every application is represented by a single card.

Cards are the primary way users interact with StreamDock.

Every card should immediately communicate what application it represents.

---

# Card Content

Each card displays:

Large Cover Image

Application Icon

Display Name

Accent Color

Optional Status Indicators

Cards should always look complete even when metadata is unavailable.

---

# Placeholder Artwork

If no artwork exists:

Generate a professional placeholder.

Never display broken images.

Never leave blank cards.

---

# Hover Behaviour

Hovering over a card should:

Highlight the card.

Slightly increase elevation.

Display smooth animation.

Never feel distracting.

---

# Selection

Selecting a card should provide immediate visual feedback.

Users should always know which card is active.

---

# Opening Applications

Left Click

Open the application inside StreamDock.

Double Click behaviour should remain configurable for future versions.

---

# Right Click Menu

Each application card should provide:

Open

Open in External Browser

Edit

Refresh Metadata

Refresh Artwork

Change Cover

Change Icon

Change Accent Color

Clear Browser Data

Reset Browser Profile

Reset Application

Duplicate

Delete

Future options should be easy to add.

---

# Add Application

The user should only provide:

Website URL

Everything else should be discovered automatically.

The Add dialog should provide:

Live metadata preview.

Loading indicators.

Error feedback.

Save.

Cancel.

---

# Edit Application

Users should be able to modify:

Display Name

Website URL

Description

Cover Image

Application Icon

Accent Color

Browser Profile

Users should also be able to:

Refresh Metadata

Reset Metadata

---

# Delete Application

Deleting an application removes:

Database entry

Browser Profile

Cached artwork

Cached metadata

Associated browser data

A confirmation dialog must always appear before deletion.

---

# Duplicate Application

Users should be able to duplicate an application.

The duplicate should:

Copy metadata.

Copy artwork.

Create a new browser profile.

Avoid sharing browser sessions.

---

# Sorting

Applications should support future sorting by:

Manual

Alphabetical

Creation Date

Recently Used

Future custom sorting methods.

---

# Drag and Drop

Future versions should support:

Card reordering.

Folder creation.

Moving between folders.

Current architecture should already allow this.

---

# Search

Search is planned for a future release.

The Home screen architecture should not prevent adding search later.

---

# Performance

Large collections should remain responsive.

Cards should lazy-load artwork.

Scrolling should remain smooth.

Metadata loading should never block the UI.

---

# Acceptance Criteria

The Home screen should feel fast, clean and intuitive.

Users should be able to locate, launch and manage applications with minimal effort.

The interface should scale gracefully from a few applications to hundreds without becoming cluttered.
