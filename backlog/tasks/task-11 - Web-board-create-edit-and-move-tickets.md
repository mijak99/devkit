---
id: TASK-11
title: 'Web board: create, edit and move tickets'
status: To Do
assignee: []
created_date: '2026-11-12 15:40'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-3
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit serve with the HTTP API over core, file watching, and the board: columns per status, drag to change status and order, create and edit forms. Needs docs/design/web-ux.md before building (flow Gate B).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 serve starts the UI from the binary alone (WEB-001)
- [ ] #2 Dragging between columns changes status; within a column changes order (WEB-002)
- [ ] #3 Every CLI-editable field is editable in the UI (WEB-003)
- [ ] #4 Golden test: a web edit and the equivalent CLI edit produce identical files (WEB-004)
- [ ] #5 An external edit appears in the open board; saving a stale item is refused with the current version shown (WEB-005)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: WEB-001..005
Risk: ambiguity low, impact low, reversibility easy, UI new
<!-- SECTION:NOTES:END -->
