---
id: TASK-61
title: Refactor renumber::plan into smaller functions
status: In Progress
assignee: []
created_date: '2026-11-23T15:22:00Z'
updated_date: '2026-11-23T15:22:00Z'
labels:
  - refactor
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
renumber::plan is 180 lines, nesting depth 6 and complexity ~48 (static-metrics review). It validates, collects references, special-cases ADR "Superseded by" lines and builds per-file changes in one body; replace_ref takes 7 parameters. Split it into named steps and bundle the shared arguments.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 plan is split so no resulting function exceeds 60 lines or nesting depth 4
- [ ] #2 replace_ref takes at most 4 parameters (a small context struct carries the rest)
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
