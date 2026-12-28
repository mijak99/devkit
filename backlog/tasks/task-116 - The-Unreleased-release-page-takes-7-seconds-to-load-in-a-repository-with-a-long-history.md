---
id: TASK-116
title: The Unreleased release page takes 7 seconds to load in a repository with a long history
status: In Progress
assignee: []
created_date: '2026-12-28T11:16:00Z'
updated_date: '2026-12-28T11:16:00Z'
labels:
  - perf
milestone: m-1
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Finding which requirements the commits changed (Workspace::changed_documents) runs git twice for every spec file of every commit. In go2town (1650 commits, no tags) GET /api/release/go2town/- takes about 7 s, and the page of a planned release works it out twice. The history behind item pages, trace and the graph uses the same code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Unreleased page and a planned release page each load in under two seconds in go2town
- [ ] #2 Release notes and the relations from history are the same as before (REL-003, GIT-005)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 tests selected by flow-deliver pass
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
