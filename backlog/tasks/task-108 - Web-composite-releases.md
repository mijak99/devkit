---
id: TASK-108
title: 'Web: composite releases'
status: To Do
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T18:13:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Composite releases can be made only from the CLI (ADR 0033, REL-006).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Releases page shows and makes composite releases
- [ ] #2 The result is the same as the CLI command's, including its compatibility checks
- [ ] #3 The spec is updated and a test names the requirement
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
Spec required. Ambiguity low, impact low, a pushed tag is hard to reverse, UI impact adjust.
<!-- SECTION:NOTES:END -->
