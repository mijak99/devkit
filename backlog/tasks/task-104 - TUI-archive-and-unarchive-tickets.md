---
id: TASK-104
title: 'TUI: archive and unarchive tickets'
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T18:18:00Z'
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
- [x] #1 A key archives the selected ticket
- [x] #2 Archived tickets can be shown, and unarchived from there
- [x] #3 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [x] #4 The spec is updated and a test names the requirement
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

Implemented in a3d151e. Independent review (narrow): no blockers; five should-fix on spec and doc wording and key hints, all fixed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
On the terminal board, A archives a ticket or brings an archived one back, with the files and commits of task archive. v shows completed and archived tickets in their columns, marked; reordering stays among tickets of the same kind. A completed ticket that is archived and brought back becomes active, as in the CLI.
<!-- SECTION:FINAL_SUMMARY:END -->
