---
id: TASK-74
title: New tickets default to first state
status: In Progress
assignee: []
created_date: '2026-12-09T20:09:00Z'
updated_date: '2026-12-10T07:29:00Z'
labels:
  - fix
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
currently a new ticket gets the state of the selected TUI column. A new ticket should always end up in the first column.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
