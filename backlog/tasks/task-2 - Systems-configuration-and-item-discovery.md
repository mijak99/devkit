---
id: TASK-2
title: Systems configuration and item discovery
status: Done
assignee: []
created_date: 2026-11-12 15:40
updated_date: '2026-11-13T18:55:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-1
priority: high
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read devkit.toml, resolve systems by path (deepest wins), and discover each system's tickets, specs (requirements by heading), ADRs and design docs. Resolve unqualified and system-qualified references.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A repository with one root system and one with nested worker/ and frontend/ systems both load; each item reports its owning system (SYS-002)
- [x] #2 An undeclared folder with a backlog/ is ignored (SYS-001)
- [x] #3 Unqualified and `system:ID` references resolve as in the SYS-004 scenario
- [x] #4 Backlog.md decisions/ files are not loaded as items (STORE-005)
- [x] #5 Requirement status is parsed as approved or future (STORE-006)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: SYS-001..004, STORE-005..006
Risk: ambiguity low, impact low, reversibility easy, UI none

Approach: devkit.toml parsed with serde/toml (unknown keys rejected), validated as a whole. Discovery reads fixed Backlog.md and docs locations per system and keeps a file only when that system is its deepest owner. Unreadable or malformed files become problems (file, line, message) instead of errors, for check to report.
Decisions: drafts and milestones are their own kinds with their own ID namespaces (DRAFT-n, m-n), as in Backlog.md. Ticket, draft and milestone IDs resolve case-insensitively (Backlog.md does); requirement and ADR IDs exactly. Design documents get a path-based id and are not resolvable as references. Only backlog/ is read, not .backlog/ or a custom backlog_directory.
Verified: cargo fmt --check, clippy -D warnings, cargo test (17 unit, 7 golden, 9 workspace incl. opening this repository with no problems).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Workspace in core: opens a repository from devkit.toml, validates the declared systems, and discovers each system's tickets, drafts, milestones, requirements (with approved/future status), ADRs and design documents from the fixed locations, assigning every file to the deepest declared system. References resolve as ID within the referring system or system:ID across systems, reporting not found, unknown system or ambiguous. Tested on a meshar-shaped repository (root, worker, frontend, an undeclared folder, decisions/) and on this repository itself. Design: docs/design/workspace.md.
<!-- SECTION:FINAL_SUMMARY:END -->
