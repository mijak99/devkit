---
id: TASK-85
title: Making a release sets release on the unplanned tickets it ships
status: In Progress
assignee: []
created_date: '2026-12-24T20:06:00Z'
updated_date: '2026-12-24T20:13:00Z'
labels:
  - feat
dependencies:
  - TASK-75
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a release is made, the tickets listed as "Not planned" that ship in it get its version as their release, as part of making the release. They then leave the planning view like the planned ones do.

Today release create only clears release from planned tickets that are not done (REL-019); a done ticket nobody planned keeps no release and stays under "No release".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After release create, each done ticket without a release that the release's commits name has release set to its version
- [ ] #2 Tickets that are not done, or that name another release, are not given the version
- [ ] #3 It works for a release with and without a plan, and the output names the updated tickets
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
Triage: feat. Spec required: REL-019, and REL-011, which says a release without a plan writes no ticket. Needs an ADR amending 0026.
Proposed scope: done tickets of the system that the unreleased commits name and that have no release. Unfinished ones are not shipping and stay without one. Same for a release made without a plan. Written after the tag, in the same commit as the clearing. The commits are already read when a release is made, so this adds no history walk.
Risk: ambiguity low, impact radius low, reversibility easy, UI impact adjust (the notice after releasing names the updated tickets).
<!-- SECTION:NOTES:END -->
