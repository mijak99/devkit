---
id: TASK-20
title: 'Board: drop position indicator across columns'
status: To Do
assignee: []
created_date: '2026-11-13T07:29:00Z'
updated_date: '2026-12-27T09:37:00Z'
labels:
  - feat
dependencies:
  - TASK-19
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While dragging a card over a column, show where it will land (a line between cards). Dropping it there sets status and an ordinal at that position, so a card can be placed exactly when moving between columns. Dropping without a position chosen keeps the status-only move.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Hovering a dragged card over a column shows the drop position
- [ ] #2 Dropping at a shown position sets status and the ordinal for that position, writing only what the placement needs
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo clippy -- -D warnings passes
- [ ] #2 cargo fmt --check passes
- [ ] #3 devkit check passes
- [ ] #4 tests selected by flow-deliver pass
<!-- DOD:END -->
