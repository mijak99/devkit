---
id: TASK-86
title: Trace design documents from the ADRs they link to
status: In Progress
assignee: []
created_date: '2026-12-24T20:49:00Z'
updated_date: '2026-12-24T20:55:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit trace on an ADR does not show the design documents that rest on it: links to ADRs in a design document are not read, and an `ADR:` header line names no relation type and is skipped. Read the links, so no list has to be kept by hand.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 trace of an ADR lists each design document that links to it, once, and trace of the document lists the ADR
- [ ] #2 A link to an ADR number that does not exist is a check error naming file and line
- [ ] #3 matrix adr design lists as gaps the ADRs that reach no design document, by a link or through another item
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
Triage: feat (no spec promises it). Spec required: LINK-002 and a new LINK requirement. Risk: ambiguity low, impact radius low (one more default relation type), reversibility easy, UI impact none (relations are listed generically).
<!-- SECTION:NOTES:END -->
