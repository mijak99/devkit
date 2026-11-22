---
id: TASK-59
title: 'TUI freezes on large repos: change check walks the repo on the key thread'
status: In Progress
assignee: []
created_date: '2026-11-22T19:35:00Z'
updated_date: '2026-11-22T19:35:00Z'
labels:
  - perf
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The terminal board compares the change stamp every 300 ms on the thread that handles keys. A tests pattern with ** lists every folder below its base, node_modules included, so on a large repository the cursor lags. Prune the walk, remember it in the TUI as the web server does, and run the check on its own thread.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A ** tests pattern does not descend into .git, .devkit, node_modules or target
- [ ] #2 The terminal board repeats the walk behind a tests pattern at most every 3 s
- [ ] #3 Key presses do not wait for the change check; changes still show within about a second
- [ ] #4 Spec, design and a new ADR describe the end state and are covered by tests
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
