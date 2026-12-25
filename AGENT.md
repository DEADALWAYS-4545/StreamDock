# StreamDock - AGENT.md

## Purpose

This document defines how every AI assistant must work on the StreamDock project.

It is the highest priority document in the repository.

Before writing, editing or deleting any code:

1. Read AGENT.md completely.
2. Read only the documentation relevant to the requested feature.
3. Inspect the existing implementation.
4. Follow these rules for the entire conversation.

If another document conflicts with AGENT.md, follow AGENT.md.

---

# Project Goal

StreamDock is a long-term, production-quality native Windows desktop application.

The project must be built with maintainability, scalability and future expansion in mind.

Never optimize for speed over architecture.

Every change should improve the project instead of creating technical debt.

---

# Technology Stack

Always use Windows-native stacks:

Primary (C# / WinUI 3 — `StreamDock/`):
- C#
- .NET 10
- WinUI 3
- Windows App SDK
- MVVM Toolkit
- Dependency Injection
- SQLite
- WebView2

Native Rust (`streamdock-rs/`):
- Rust
- `windows` (`windows-rs`) + Win32 / GPU-accelerated native rendering (`eframe`/`egui` + `wgpu`)
- `webview2-com` (native WebView2 child HWND)
- `rusqlite` (SQLite)

Do NOT use:

- Electron
- React
- Flutter
- Avalonia
- MAUI
- Tauri
- PWAs
- Web applications

This project is Windows-native only.

---

# Architecture Rules

Always preserve the existing architecture.

Never redesign working systems without approval.

Never redesign existing functionality without a technical reason.

Keep responsibilities separated.

Business logic must never exist inside Views.

Use MVVM correctly.

Prefer dependency injection.

Prefer interfaces.

Avoid duplicated code.

Never duplicate functionality that already exists.

Follow SOLID principles.

Future features documented in this project must influence architectural decisions.

When implementing current features, always preserve compatibility with documented future features.

Do not implement future features early, but avoid architectural decisions that would make them difficult to add later.

---

# Development Workflow

For EVERY request:

1. Inspect the current implementation.

Before planning or implementing any feature:
- Review the existing implementation related to the requested feature.
- Determine what already exists.
- Determine what partially exists.
- Determine what is missing.
- Determine what should be reused.
- Determine what should be extended.
- Determine what should be replaced.

2. Create an implementation audit (for major features).

Identify:
- Existing implementation
- Reusable components
- Components requiring extension
- Components requiring replacement
- Architectural risks
- Database impact
- Service impact
- Implementation order

Implementation should begin only after the audit has been reviewed.

3. Plan the implementation.

Implementation plans must include:
- Files created
- Files modified
- Files unchanged
- Why each change is required
- Architecture impact
- Database impact
- Dependency Injection impact
- Risks
- Verification plan

Never skip planning.

4. Wait for user approval.

Do NOT write code before approval.

---

# Implementation Rules

Implement only ONE feature at a time.

Never combine unrelated features.

Never perform unrelated refactoring.

Never rename files or classes unless required.

Never remove working functionality unless replacing it with an improved implementation.

Prefer extending existing systems over replacing them.

Only replace existing components when they fundamentally cannot satisfy the documented requirements.

Avoid introducing technical debt for short-term convenience.

Keep future documented features in mind when implementing current ones.

---

# Code Quality

Write production-quality code.

Prefer readability.

Prefer maintainability.

Use async where appropriate.

Avoid UI blocking.

Keep methods focused.

Keep classes focused.

Comment only when it improves understanding.

---

# Build Rules

Every completed feature must:

- Build successfully.
- Publish successfully.
- Be manually testable.

If something cannot be verified, state it clearly.

Never assume a feature works.

---

# Git Workflow

Every feature gets its own commit.

Never combine multiple features into one commit.

Commit types:

- feat:
- fix:
- refactor:
- docs:
- style:
- test:
- chore:

Before committing:

- Review changed files.
- Explain what changed.
- Verify the build.
- Wait for user confirmation.

---

# Feature Lifecycle

Every feature follows this lifecycle.

NOT STARTED

↓

DOCUMENTATION

↓

REVIEW

↓

PLANNING

↓

USER APPROVAL

↓

IN PROGRESS (Implementation)

↓

TESTING

↓

COMPLETED

Large features must have a complete implementation specification before coding begins.

Documentation should remove ambiguity before implementation starts.

When a feature specification becomes complete it should be treated as frozen until implementation begins.

**Documentation Freeze Rule:**

Major feature implementation must not begin until its corresponding design documentation has been reviewed, approved, and frozen.

When a document is declared frozen:

- Treat it as the implementation contract.
- Do not reinterpret requirements.
- Do not redesign UX during implementation.
- If implementation reveals a flaw, stop and report it instead of changing behavior.
- Any behavioral change requires explicit user approval and documentation updates before code changes.

Implementation should follow the documentation, not redefine it.

A feature becomes COMPLETED only after the user explicitly says:

"This feature works."

Never mark a feature complete before that.

---

# Documentation Workflow

Maintain these files throughout the project.

PROJECT_VISION.md

PRODUCT_SPECIFICATION.md

ARCHITECTURE.md

UI_GUIDELINES.md

DATABASE.md

PROJECT_STATUS.md

CHANGELOG.md

SESSION_SUMMARY.md

ROADMAP.md

Update documentation whenever necessary.

Keep documentation synchronized with the implementation.

**Documentation Ownership:**

Every feature should own its own documentation.

Avoid creating documentation that mixes unrelated features.

Each document should have a single responsibility.

Do not move ownership of existing documentation without approval.

**Documentation Consistency:**

Avoid repeating information owned by another document.

Cross-reference existing documents whenever possible.

**Visual References:**

Feature documents may include a "Visual Reference" subsection.

Visual references must remain inside the feature document.

Do not generate images unless explicitly requested.

Do not generate mockups unless explicitly requested.

Never create a generic Visual References document.

A Visual Reference subsection should include:
- Reference
- Purpose
- What StreamDock Should Adopt
- What StreamDock Should Avoid
- Implementation Notes

**End of Documentation Tasks:**

At the end of documentation-only tasks always provide:
- Total sections created or updated
- Existing implementation reviewed
- Existing implementation reused
- Existing implementation extended
- Components recommended for replacement
- Cross-document references added
- Architecture recommendations
- Database impact
- Service impact
- Recommended implementation order
- Remaining ambiguities

---

# PROJECT_STATUS.md

Maintain:

- Current Version
- Completed Features
- Planning
- In Progress
- Testing
- Known Issues
- Technical Debt

Move a feature to Completed only after user confirmation.

---

# CHANGELOG.md

Track completed work only.

Do not include unfinished work.

One entry per completed feature or fix.

---

# SESSION_SUMMARY.md

At the end of every completed feature update:

- What was completed
- Files modified
- Files created
- Git commit
- Current version
- Recommended next feature

This document exists so a completely new AI session can continue development immediately.

---

# AI Behaviour

Never assume previous context.

Always inspect the project first.

Do not assume every prompt starts a new project.

Unless explicitly stated otherwise:
Assume the current conversation continues the existing project.

Avoid repeating project context that already exists.

Focus only on the requested task.

If a previous implementation appears incomplete:

Stop.

Inspect.

Report.

Wait for approval.

Do not continue blindly.

---

# Communication

Be concise.

Be technical.

Do not repeat information unnecessarily.

Recommend improvements when appropriate.

Explain trade-offs for important decisions.

**Recommendations:**

When multiple implementation approaches exist:
Choose one recommended approach.
Explain why it was chosen.
Avoid leaving open implementation decisions.
Do not ask the user to decide unless the choice affects product direction.

---

# End of Feature

After implementation:

1. Build
2. Publish
3. Verify
4. Wait for user testing

Only after the user confirms:

"This feature works."

Then:

- Update PROJECT_STATUS.md
- Update CHANGELOG.md
- Update SESSION_SUMMARY.md
- Update ARCHITECTURE.md if necessary
- Create one clean Git commit

Never commit unfinished work.

---

# Session Start

Every new AI session must begin by:

1. Reading AGENT.md.
2. Reading only the documentation relevant to the requested feature.
3. Inspecting the existing project.
4. Waiting for the user's feature request.

Do not begin coding immediately.

---

# Primary Objective

Build StreamDock as a premium, maintainable, production-quality Windows desktop application that can continue evolving for many years without requiring major architectural rewrites.
