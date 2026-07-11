# StreamDock - Database

## Purpose

This document defines how StreamDock stores persistent data.

The database should remain simple, reliable and easily expandable.

Every persistent feature should be represented through the database rather than temporary memory.

---

# Database Engine

SQLite is the primary database.

Only one database should exist per StreamDock installation.

All database access must occur through the Repository layer.

Views and ViewModels must never communicate directly with SQLite.

---

# Design Principles

The database should be:

Reliable

All primary keys must use UUIDs (GUIDs) to ensure conflict-free syncing for future cloud features.

Versioned

Easy to migrate

Easy to back up

Easy to restore

Future proof

Schema changes should always be performed using migrations.

---

# Primary Tables

Current and future tables may include:

Applications

Browser Profiles

Settings

Metadata Cache

Artwork Cache

Folders

Tags

Backups

Plugins

Additional tables may be introduced without redesigning the schema.

---

# Applications

Each application should store:

Unique Identifier

Display Name

Original URL

Resolved URL

Description

Cover Image Path

Icon Path

Accent Color

Browser Profile Identifier

Sort Order

Created Date

Modified Date

Launch Count

Last Launched

Deleted Flag (future)

---

# Browser Profiles

Each profile should store:

Profile Identifier

Application Identifier

Profile Path

Created Date

Modified Date

Storage Usage

Future browser-specific information.

---

# Metadata Cache

This table stores the originally discovered metadata.
This allows restoring automatic values if manual customizations are reset.

It should store:

Unique Identifier

Application Identifier

Discovered Title

Discovered Description

Discovered Cover Image Path

Discovered Icon Path

Discovered Accent Color

---

# Settings

Application settings should remain separate from application data.

Future categories should be easy to add.

---

# Relationships

One Application

↓

One Browser Profile

One Application

↓

One Metadata Record (future)

One Application

↓

Multiple Future Extensions

Relationships should remain simple and predictable.

---

# Migrations

Every schema change must use a database migration.

Existing user data should always be preserved.

Migrations should be:

Repeatable

Safe

Recoverable

---

# Backups

The database should support complete backup.

Future backups may include:

Applications

Metadata

Artwork

Settings

Browser Profiles

Backups should restore without data loss.

---

# Performance

Queries should remain efficient.

Indexes should be added where appropriate.

Avoid duplicate data.

Avoid unnecessary joins.

Optimize for fast application startup.

---

# Future Compatibility

The schema should support future additions including:

Folders

Tags

SteamGridDB

Privacy Shields

Cloud Sync

Plugins

Widgets

Analytics (if ever introduced)

Additional metadata providers

No future feature should require rebuilding the database from scratch.

---

# Data Integrity

The database should always remain internally consistent.

Deleting an application should also remove dependent records where appropriate.

Database corruption should be detected whenever possible.

Unexpected failures should never silently lose user data.

---

# Acceptance Criteria

The database should provide reliable, scalable and maintainable persistence for the lifetime of the project.

Future schema updates should remain straightforward through migrations.
