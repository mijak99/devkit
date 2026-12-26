---
id: TASK-100
title: Record that every operation is in core and offered by every UI
status: In Progress
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T17:58:00Z'
labels:
  - docs
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Write ADR 0033, superseding ADR 0017, and link it from the design docs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 ADR 0033 states the rule and its exceptions
- [ ] #2 Design docs link ADR 0033 instead of ADR 0017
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
No spec. Ambiguity low, impact low, easy to reverse, UI impact none.
<!-- SECTION:NOTES:END -->
