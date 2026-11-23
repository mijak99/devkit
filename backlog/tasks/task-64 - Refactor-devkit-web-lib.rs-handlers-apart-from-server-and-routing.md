---
id: TASK-64
title: 'Refactor devkit-web lib.rs: handlers apart from server and routing'
status: In Progress
assignee: []
created_date: '2026-11-23T15:22:00Z'
updated_date: '2026-11-23T15:35:00Z'
labels:
  - refactor
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit-web/src/lib.rs is 1019 lines: HTTP server, route, URL decoding, JSON builders (board, planning, card) and save_config together. Split into server/routing, request helpers and handlers modules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 lib.rs is under 400 lines
- [ ] #2 Handlers, request helpers and routing are separate modules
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
