---
id: TASK-90
title: Prepare release 0.2.0 and document how to release
status: Review
assignee: []
created_date: '2026-12-24T21:36:00Z'
updated_date: '2026-12-24T21:36:00Z'
labels:
  - docs
dependencies: []
release: 0.2.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Bump the version to 0.2.0, write the release notes in the plan, and describe in the README how a devkit release is made.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The README describes every step of a release, from plan to pushed tag
- [x] #2 The crate and plugin versions are 0.2.0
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
Triage: docs, no spec. Risk: ambiguity low, impact radius low, reversibility easy, UI impact none.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Version 0.2.0 in Cargo.toml, Cargo.lock and the plugin; release notes are in the plan; the README has a Releasing section.
<!-- SECTION:FINAL_SUMMARY:END -->
