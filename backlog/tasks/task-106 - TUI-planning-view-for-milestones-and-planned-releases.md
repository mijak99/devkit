---
id: TASK-106
title: 'TUI: planning view for milestones and planned releases'
status: In Progress
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T20:22:00Z'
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
- [ ] #1 A view shows tickets by milestone or planned release and moves them between these
- [ ] #2 Milestones can be created, closed and promoted to a planned release
- [ ] #3 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [ ] #4 The spec is updated and a test names the requirement
- [ ] #5 Planned releases can be created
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
Spec required, and a UX design. Build after TASK-76. Ambiguity high, impact low, easy to reverse, UI impact new.

UX design drafted in docs/design/tui-views-ux.md, not committed. Waiting for the user's approval before the spec and the build (flow-deliver Gate B).

Editing a plan (goal, version, notes) is on the release page, so it moved to TASK-107.
<!-- SECTION:NOTES:END -->
