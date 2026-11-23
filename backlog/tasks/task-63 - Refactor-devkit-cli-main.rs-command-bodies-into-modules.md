---
id: TASK-63
title: 'Refactor devkit-cli main.rs: command bodies into modules'
status: In Progress
assignee: []
created_date: '2026-11-23T15:22:00Z'
updated_date: '2026-11-23T15:32:00Z'
labels:
  - refactor
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit-cli/src/main.rs is 1038 lines with ~48 items: clap argument structs, main, a 43-branch run dispatch and many command bodies. Move command groups into modules beside agents, graph, release and search, leaving main.rs with the CLI definition and dispatch.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 main.rs is under 400 lines
- [ ] #2 Each command group lives in its own module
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
