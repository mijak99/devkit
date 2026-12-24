---
id: TASK-87
title: List ADRs with their status
status: In Progress
assignee: []
created_date: '2026-12-24T20:49:00Z'
updated_date: '2026-12-24T21:00:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
There is no way to list the ADRs: search needs a word and shows no status. `devkit adr list` prints number, title and status, so no list has to be kept in a document.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 adr list prints every ADR of the systems in scope in number order with its title and status
- [ ] #2 adr list --json follows docs/schema/v1.json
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
Triage: feat. Spec required: new CLI requirement. Risk: ambiguity low, impact radius low, reversibility easy, UI impact none.
<!-- SECTION:NOTES:END -->
