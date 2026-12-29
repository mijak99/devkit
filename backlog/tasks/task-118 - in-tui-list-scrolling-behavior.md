---
id: TASK-118
title: in tui, list scrolling behavior
status: In Progress
assignee: []
created_date: '2026-12-29T18:55:00Z'
updated_date: '2026-12-29T18:58:00Z'
labels:
  - fix
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
currenly, when on the last item in a list (on the board) that overflows the column, the column scrolls when pressing UP. 
Expected behaviour is to move the selection one step up, and only scroll upwards when UP is pressed and the selection is at the top of screen. 
So, scrolling should only happens when trying to traverse list beyond the visible (up and down both)
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 tests selected by flow-deliver pass
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
