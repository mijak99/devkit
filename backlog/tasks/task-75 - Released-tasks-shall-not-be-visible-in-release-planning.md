---
id: TASK-75
title: Released tasks shall not be visible in release planning
status: Done
assignee: []
created_date: '2026-12-11T17:57:00Z'
updated_date: '2026-12-24T20:29:00Z'
labels:
  - fix
dependencies: []
release: 0.2.0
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

Decided 2026-12-24 (replaces the class, finding and open question above): release is set when a ticket is planned, not at release time, and the view relies on that field, not on commit history.
Class: fix, violates WEB-011 ("a ticket whose release names a made release gets no column"); no new spec.
Defect: planning() in crates/devkit-web/src/board.rs takes made releases only from plan files that are tagged, so a value naming a tag without a plan (0.1.1 here) would get its own column. Take them from the tags.
Data: 50 done tickets shipped in 0.1.1 before planned releases were in use and have no release, so they show under "No release". Backfill once with release: 0.1.1, after the fix; task edit --release refuses it (no plan), so edit the files directly.
Risk: ambiguity low, impact radius low, reversibility easy, UI impact none.

Implemented: planning() reads made releases from the tags (releases::versions). Test in planned_releases_through_the_api deletes the plan of a tagged release; it failed before the fix. Backfilled release: 0.1.1 on the 50 done tickets. Independent review: no blockers or should-fix findings.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The by-release planning view hides tickets of every made release, also one tagged without a plan (WEB-011). 50 done tickets that shipped in 0.1.1 got release: 0.1.1, so No release now holds only work that has not shipped. No spec or design change was needed. Unplanned tickets shipped by later releases are TASK-85.
<!-- SECTION:FINAL_SUMMARY:END -->
