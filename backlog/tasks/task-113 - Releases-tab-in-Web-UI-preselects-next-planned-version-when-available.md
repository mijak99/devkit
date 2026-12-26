---
id: TASK-113
title: Releases tab in Web UI preselects next planned version when available
status: Review
assignee: []
created_date: '2026-12-26T18:10:00Z'
updated_date: '2026-12-26T20:16:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
today, Releases tab always starts with Version "unreleased" preselected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When there is a planned version underway, the version field holds the next planned release as default
- [x] #2 When no releases are planned, the version is Unreleased
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 cargo test passes
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented in c7fd676. Independent review: one blocker (the page did not follow the system filter) and should-fix findings, all fixed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Releases opens the planned release with the lowest version, or Unreleased when none is planned (WEB-012).
<!-- SECTION:FINAL_SUMMARY:END -->
