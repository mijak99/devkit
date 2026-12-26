---
id: TASK-106
title: 'TUI: planning view for milestones and planned releases'
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T20:24:00Z'
labels:
  - feat
dependencies:
  - TASK-76
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The web's Planning page has no counterpart in the terminal board (ADR 0033).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A view shows tickets by milestone or planned release and moves them between these
- [x] #2 Milestones can be created, closed and promoted to a planned release
- [x] #3 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [x] #4 The spec is updated and a test names the requirement
- [x] #5 Planned releases can be created
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 cargo test passes
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spec required, and a UX design. Build after TASK-76. Ambiguity high, impact low, easy to reverse, UI impact new.

UX design drafted in docs/design/tui-views-ux.md, not committed. Waiting for the user's approval before the spec and the build (flow-deliver Gate B).

Editing a plan (goal, version, notes) is on the release page, so it moved to TASK-107.

Implemented in b32e885. Independent review: two blockers (a milestone title changed on disk could be overwritten; editing a plan was not covered, moved to TASK-107) and four should-fix, all fixed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
View 2 of the terminal UI shows tickets by milestone or planned release, moves them, and creates, renames, closes and promotes milestones and plans releases (TUI-015).
<!-- SECTION:FINAL_SUMMARY:END -->
