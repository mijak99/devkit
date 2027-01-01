---
id: TASK-54
title: Search reads every ticket file on each query; the terminal board runs it on every keystroke
status: In Progress
assignee: []
created_date: '2026-11-19T20:26:00Z'
updated_date: '2027-01-01T13:26:00Z'
labels:
  - perf
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
search::search reads every searched file per query (ponytail comment in crates/devkit-core/src/search.rs). The terminal board's live search runs it on each keystroke, so a repository with many tickets pays that per key. Keep the text in the index (or cache it per file) so a query does not reopen files. Found in review of the terminal UI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Search results and ordering are unchanged for CLI, web and terminal
- [ ] #2 Within one running process (serve, terminal board), a query does not read files that are unchanged since they were last read
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo clippy -- -D warnings passes
- [ ] #2 cargo fmt --check passes
- [ ] #3 devkit check passes
- [ ] #4 tests selected by flow-deliver pass
<!-- DOD:END -->
