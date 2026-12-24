---
id: TASK-88
title: Remove the ADR list from architecture.md
status: In Progress
assignee: []
created_date: '2026-12-24T20:49:00Z'
updated_date: '2026-12-24T21:00:00Z'
labels:
  - docs
dependencies:
  - TASK-86
  - TASK-87
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Decisions list in docs/design/architecture.md repeats docs/adr by hand and has drifted (0018-0020 and 0024-0027 were missing). Remove it; design documents link an ADR where it explains something. Record the deviation from flow's convention as an ADR.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 architecture.md has no ADR list
- [ ] #2 Every ADR in force is linked from the design document it explains
- [ ] #3 An ADR records the deviation from flow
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
Triage: docs, no spec. Risk: ambiguity low, impact radius low, reversibility easy, UI impact none. The user approved dropping the list and recording it as an ADR.
<!-- SECTION:NOTES:END -->
