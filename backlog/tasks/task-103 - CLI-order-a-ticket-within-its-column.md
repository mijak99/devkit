---
id: TASK-103
title: 'CLI: order a ticket within its column'
status: In Progress
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T18:30:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The web and terminal boards can reorder a column; the CLI cannot (ADR 0033).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A task command places a ticket before or after another ticket in the same column
- [ ] #2 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [ ] #3 The spec is updated and a test names the requirement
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
Spec required. Ambiguity low, impact low, easy to reverse, UI impact new (flags).

Spec: CLI-014. The command is task move, not a flag on task edit, because an order is relative to another ticket and an edit is not.
<!-- SECTION:NOTES:END -->
