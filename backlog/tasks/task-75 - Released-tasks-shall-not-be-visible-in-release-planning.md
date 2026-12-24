---
id: TASK-75
title: Released tasks shall not be visible in release planning
status: To Do
assignee: []
created_date: '2026-12-11T17:57:00Z'
updated_date: '2026-12-24T19:59:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Tasks already released in previous versions should not show up in release planning for a later release



Tickets have a Release property to track their planned/released version. 

The planned/released state of the release is inferred from the release state.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat (the view follows WEB-011 as written; the ticket changes that behaviour). Spec required: WEB-011, possibly REL-016.
Finding: tickets whose release names a planned-then-made release already get no column. The gap is tickets that shipped without a release value, which stay under "No release": release notes 0.1.1 name 51 such tickets in this repo.
Open question: hide them by deriving "shipped" from the release's commits, or write release on them (backfill, and at release create)?
Risk: ambiguity high, impact radius low, reversibility easy, UI impact adjust.
<!-- SECTION:NOTES:END -->
