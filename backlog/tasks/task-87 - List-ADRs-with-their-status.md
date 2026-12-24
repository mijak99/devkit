---
id: TASK-87
title: List ADRs with their status
status: Done
assignee: []
created_date: '2026-12-24T20:49:00Z'
updated_date: '2026-12-24T21:34:00Z'
labels:
  - feat
dependencies: []
release: 0.2.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
There is no way to list the ADRs: search needs a word and shows no status. `devkit adr list` prints number, title and status, so no list has to be kept in a document.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 adr list prints every ADR of the systems in scope in number order with its title and status
- [x] #2 adr list --json follows docs/schema/v1.json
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

Status is read from the ADR files when listing. Independent review: no blockers; its should-fix findings (listing across systems untested, duplicated status reading, docs of the JSON envelope) are fixed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit adr list prints number, title and status of the ADRs in scope, and --json follows docs/schema/v1.json (kind adr-list). CLI-012 is new. It shows that ADRs 0023 and 0027 are still Proposed though in effect.
<!-- SECTION:FINAL_SUMMARY:END -->
