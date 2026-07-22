# StreamDock - Future Features

## Purpose

This document defines features planned for future versions of StreamDock.

These features are **not** part of the initial release.

They are documented so the application's architecture remains compatible with future expansion.

Implementation should only begin when explicitly approved.

---

# Philosophy

Future ideas should influence architectural decisions without increasing the complexity of the current implementation.

The application should always be designed so these features can be added later without requiring major rewrites.

---

# Privacy Shields

## Status

NOT STARTED

## Priority

High (Future Release)

### Purpose

Provide advanced privacy protection for every application.

The goal is to offer privacy controls similar to modern privacy-focused browsers while remaining a native Windows application.

### Long-Term Goal

Integrate a modular content-blocking engine.

A Rust-based engine such as Brave's open-source **adblock-rust** project is a preferred candidate, but the architecture should remain flexible enough to support other compatible engines in the future.

### Planned Features

Support:

- Ad Blocking
- Tracker Blocking
- Third-Party Cookie Blocking
- HTTPS Upgrade
- Popup Blocking
- Annoyance Filtering
- Regional Filter Lists
- Custom Filter Lists
- Per-Application Shield Settings

Future additions may include:

- Fingerprinting Protection
- Crypto Miner Blocking
- Script Blocking
- DNS-based Blocking
- User-defined Rules

### User Interface

Every application should have its own Shields configuration.

Example:

🛡️ Shields

✓ Block Ads

✓ Block Trackers

✓ Block Third-Party Cookies

✓ Upgrade HTTPS

✓ Block Annoyances

✓ Custom Filter Lists

Each application should maintain independent privacy settings.

### Architecture Requirements

The browser architecture must remain modular.

Network interception, request filtering and privacy settings should remain independent from the UI.

The blocking engine should be replaceable without redesigning the browser.

---

# Folder Support

Status

NOT STARTED

Allow users to organize applications into folders.

Folders should support drag-and-drop and nested organization in future versions.

*See [11_HOME_EXPERIENCE.md](11_HOME_EXPERIENCE.md) for detailed UX, architecture, and interaction specifications for the future Folder System.*

---

# Command Palette

Status

NOT STARTED

Provide a keyboard-first interface for launching applications and performing common actions.

---

# SteamGridDB Integration

Status

NOT STARTED

Allow users to replace artwork using SteamGridDB.

Support automatic downloads and manual selection.

---

# AI Artwork

Status

NOT STARTED

Allow AI-generated covers and icons when no suitable artwork exists.

Users should always be able to override generated artwork.

---

# Cloud Sync

Status

NOT STARTED

Synchronize applications, settings and artwork across multiple devices.

Browser profiles should remain optional.

---

# OBS Integration

Status

NOT STARTED

Allow interaction with OBS Studio.

Possible future features include scene switching and browser source integration.

---

# Discord Rich Presence

Status

NOT STARTED

Display the currently active application through Discord Rich Presence.

Users should be able to disable this feature.

---

# Plugin System

Status

NOT STARTED

Support third-party extensions without modifying the core application.

Plugins should run through a stable API.

---

# Widgets

Status

NOT STARTED

Provide desktop widgets for launching favorite applications and displaying useful information.

---

# Multiple Windows

Status

NOT STARTED

Allow multiple independent StreamDock windows.

Each window should maintain its own navigation state.

---

# Future Principles

Future features should:

Improve usability.

Remain optional.

Integrate naturally.

Avoid unnecessary complexity.

Preserve the clean and premium experience of StreamDock.

Major future features should be documented here before implementation begins.
