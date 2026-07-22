# StreamDock - Browser

## Purpose

This document defines the internal browser experience used throughout StreamDock.

The browser should provide the convenience of a modern web browser while remaining focused on launching and managing web applications.

It should never feel like a traditional browser filled with unnecessary controls.

---

# Browser Philosophy

The browser exists to display web applications.

It should remain clean, responsive and distraction free.

Users should feel like they are using a desktop application rather than browsing the web.

---

# Browser Engine

StreamDock uses Microsoft WebView2.

Each application owns its own isolated WebView2 profile.

Browser profiles must never share:

Cookies

Cache

Sessions

Permissions

Local Storage

IndexedDB

Service Workers

Authentication

Every application behaves independently.

---

# Browser Window

The browser should contain:

Navigation Bar

Page Content

Loading Indicator

Optional Status Bar

The content area should always receive the highest priority.

---

# Navigation Controls

The browser should support:

Back

Forward

Refresh

Stop Loading

Home

Open in External Browser

Copy Current URL

Reload

Fullscreen

Zoom In

Zoom Out

Reset Zoom

Future controls should integrate without redesigning the layout.

---

# Address Bar

The address bar should primarily display the current website.

Users may manually enter another URL if allowed by future settings.

The address bar should remain simple and uncluttered.

---

# Loading Experience

Display a loading indicator whenever navigation begins.

Loading indicators should disappear immediately after page completion.

Users should always know when navigation is occurring.

---

# Error Pages

Navigation failures should never crash the application.

Friendly error pages should be displayed for:

Network errors

Server errors

Invalid URLs

SSL failures

Missing pages

Error pages should explain the problem clearly and offer recovery options.

---

# External Links and Pop-ups

Navigation to external domains (`target="_blank"`) or JavaScript pop-ups should open in the user's default external browser.

Recognized OAuth login flows should open in a temporary, centered modal dialog within StreamDock.

The internal browser must never become trapped in a pop-up window or broken login flow.

---

# Browser Profiles

Every application owns its own profile.

Profiles remain completely isolated.

Deleting or resetting one profile must never affect another application.

---

# Browser Data

Each profile stores:

Cookies

Cache

History (future)

Permissions

Downloads (future)

Local Storage

Session Storage

IndexedDB

Service Workers

Authentication State

---

# Clear Browser Data

Users may clear browser data for a single application.

This removes:

Cookies

Cache

Session Storage

Local Storage

IndexedDB

Service Workers

Login Sessions

The application card, metadata and artwork remain unchanged.

---

# Reset Browser Profile

Reset Browser Profile creates a completely fresh browser profile for that application.

Existing browser data is deleted.

The application itself remains.

---

# Downloads

Future versions may support downloads.

Downloads should remain isolated per application.

Architecture should already allow this.

---

# Permissions

Future versions may manage:

Microphone

Camera

Notifications

Clipboard

Location

Permissions should remain configurable per application.

---

# Keyboard Shortcuts

Future browser shortcuts include:

Back

Forward

Refresh

Fullscreen

Zoom

Developer Tools (optional)

Command Palette

Shortcuts should follow Windows conventions whenever possible.

---

# Privacy

Future versions may introduce a Privacy Shields system.

Architecture should allow:

Ad Blocking

Tracker Blocking

Third-Party Cookie Blocking

Custom Filter Lists

Per-Application Privacy Settings

These features are documented separately in Future Features.

---

# Performance

Navigation should remain responsive.

Large websites should not block the UI.

Background operations should remain asynchronous.

Memory usage should remain predictable.

---

# Acceptance Criteria

The browser should provide a fast, reliable and isolated browsing experience.

Users should feel that every website behaves like an independent desktop application while maintaining the convenience of modern web browsing.
