---
id: TASK-113
title: Releases tab in Web UI preselects next planned version when available
status: In Progress
assignee: []
created_date: '2026-12-26T18:10:00Z'
updated_date: '2026-12-26T20:06:00Z'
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
- [ ] #1 When there is a planned version underway, the version field holds the next planned release as default
- [ ] #2 When no releases are planned, the version is Unreleased
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
