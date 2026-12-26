---
id: TASK-104
title: 'TUI: archive and unarchive tickets'
status: In Progress
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T18:16:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The CLI and web archive tickets; the terminal board does not (ADR 0033).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A key archives the selected ticket
- [ ] #2 Archived tickets can be shown, and unarchived from there
- [ ] #3 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [ ] #4 The spec is updated and a test names the requirement
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spec required. Ambiguity low, impact low, easy to reverse, UI impact adjust.

Spec: TUI-012. UX: A archives or brings back, v shows completed and archived tickets together (the web has a toggle for each).
<!-- SECTION:NOTES:END -->
