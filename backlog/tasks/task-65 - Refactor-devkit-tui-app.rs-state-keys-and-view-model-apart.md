---
id: TASK-65
title: 'Refactor devkit-tui app.rs: state, keys and view-model apart'
status: In Progress
assignee: []
created_date: '2026-11-23T15:22:00Z'
updated_date: '2026-11-23T15:38:00Z'
labels:
  - refactor
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit-tui/src/app.rs is 1107 lines holding state, key handling (board_key, complexity 29), rebuild and view-model code. Split into modules for state, key handling per mode, and rebuild/view-model.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 app.rs is under 500 lines
- [ ] #2 Key handling lives in its own module(s)
- [ ] #3 No behaviour change: cargo fmt, clippy -D warnings and cargo test --all pass unchanged
- [ ] #4 No existing test is edited to fit the move (imports excepted)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
