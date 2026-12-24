---
id: TASK-89
title: 'CI: update actions/checkout to a Node 24 version'
status: Done
assignee: []
created_date: '2026-12-24T21:26:00Z'
updated_date: '2026-12-24T21:34:00Z'
labels:
  - ci
dependencies: []
release: 0.2.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
GitHub warns that actions/checkout@v4 targets the deprecated Node.js 20 and is forced to run on Node 24. v7 is the current major version and runs on Node 24.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CI passes on main with no Node.js deprecation warning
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

CI run 51669927846 on main passed without annotations. No separate review was run for this one-line change.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
CI checks out the repository with actions/checkout@v7, which runs on Node 24, so GitHub's Node.js 20 deprecation warning is gone. The other actions needed no change.
<!-- SECTION:FINAL_SUMMARY:END -->
