---
id: TASK-89
title: 'CI: update actions/checkout to a Node 24 version'
status: In Progress
assignee: []
created_date: '2026-12-24T21:26:00Z'
updated_date: '2026-12-24T21:26:00Z'
labels:
  - ci
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
GitHub warns that actions/checkout@v4 targets the deprecated Node.js 20 and is forced to run on Node 24. v7 is the current major version and runs on Node 24.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 CI passes on main with no Node.js deprecation warning
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: ci, no spec. Risk: ambiguity low, impact radius low, reversibility easy, UI impact none.
<!-- SECTION:NOTES:END -->
