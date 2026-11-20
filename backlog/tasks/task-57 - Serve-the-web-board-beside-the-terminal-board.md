---
id: TASK-57
title: Serve the web board beside the terminal board
status: In Progress
assignee: []
created_date: '2026-11-20T07:44:00Z'
updated_date: '2026-11-20T07:44:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit tui --serve [--port N] [--open] serves the web board on 127.0.0.1 while the terminal board runs, and shows the web address in the terminal board's footer. Off by default; the server ends with the board.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 tui --serve serves the web board while the terminal board runs; without it nothing is served
- [ ] #2 The footer shows the address for as long as the board runs
- [ ] #3 Spec, design and tests name the requirement
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
