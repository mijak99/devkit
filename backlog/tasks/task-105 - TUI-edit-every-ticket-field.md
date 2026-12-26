---
id: TASK-105
title: 'TUI: edit every ticket field'
status: In Progress
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T18:21:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The terminal board edits title, status, priority, labels, assignees, milestone and description. Add the fields the CLI and web edit (ADR 0033). Ticking checklist items is TASK-77.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Dependencies and planned release can be edited
- [ ] #2 Plan, notes and final summary can be edited in the editor, as the description is
- [ ] #3 Acceptance criteria can be added and removed
- [ ] #4 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [ ] #5 The spec is updated and a test names the requirement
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

Spec: TUI-005 and TUI-004 extended. Keys: b blocked by, R release, P N S plan, notes and summary, + and - acceptance criteria. relations::blockers moved from the web crate to core so both UIs read blockers alike.
<!-- SECTION:NOTES:END -->
