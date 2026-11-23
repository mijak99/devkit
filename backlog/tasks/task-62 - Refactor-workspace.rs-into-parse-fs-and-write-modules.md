---
id: TASK-62
title: Refactor workspace.rs into parse, sources, history and write modules
status: In Progress
assignee: []
created_date: '2026-11-23T15:22:00Z'
updated_date: '2026-11-23T15:31:00Z'
labels:
  - refactor
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit-core/src/workspace.rs was 1272 lines mixing the Workspace model, per-kind parsing (spec, adr, design, test, backlog), source listing and globbing, git history and transactional writes. Split into workspace/{parse,sources,history,write}.rs, keeping the public API unchanged; route directory listing through one helper.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 workspace.rs and each new module are under 600 lines
- [ ] #2 The public API of devkit-core::workspace is unchanged
- [ ] #3 No behaviour change: cargo fmt, clippy -D warnings and cargo test --all pass unchanged
- [ ] #4 No existing test is edited to fit the move (imports excepted)
- [ ] #5 Directory listing goes through one helper; the three walkers that differ in filter and recursion stay separate
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
