---
id: TASK-62
title: Refactor workspace.rs into parse, fs and write modules
status: In Progress
assignee: []
created_date: '2026-11-23T15:22:00Z'
updated_date: '2026-11-23T15:27:00Z'
labels:
  - refactor
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit-core/src/workspace.rs is 1272 lines mixing the Workspace model, per-kind parsing (spec, adr, design, test, backlog), directory walking and globbing, and transactional writes. Split into workspace/{parse,fs,write}.rs, keeping the public API unchanged, and merge the overlapping directory walkers (md_files::walk, walk, dirs_below/files_below) where they do the same job.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 workspace.rs and each new module are under 600 lines
- [ ] #2 The public API of devkit-core::workspace is unchanged
- [ ] #3 No two functions in workspace walk directories the same way
- [ ] #4 No behaviour change: cargo fmt, clippy -D warnings and cargo test --all pass unchanged
- [ ] #5 No existing test is edited to fit the move (imports excepted)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
