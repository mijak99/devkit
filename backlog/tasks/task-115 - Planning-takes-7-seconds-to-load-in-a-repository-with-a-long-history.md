---
id: TASK-115
title: Planning takes 7 seconds to load in a repository with a long history
status: In Progress
assignee: []
created_date: '2026-12-28T08:47:00Z'
updated_date: '2026-12-28T08:47:00Z'
labels:
  - perf
milestone: m-1
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Moving a ticket from "No release" to a release in the web UI took 10-15 s in go2town (1650 commits, no tags). Each load of the planning view works out the tickets and requirements of every unreleased commit, with git calls per commit, only to offer the next version.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The planning view loads in under a second in go2town
- [ ] #2 The version offered is the same as before (REL-013, REL-021)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 tests selected by flow-deliver pass
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
