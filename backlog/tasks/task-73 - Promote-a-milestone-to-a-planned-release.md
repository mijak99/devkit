---
id: TASK-73
title: Promote a milestone to a planned release
status: Review
assignee: []
created_date: '2026-12-09T19:36:00Z'
updated_date: '2026-12-11T17:47:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-71
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A milestone can become a planned release (ADR 0026, proposed): Promote to release on a milestone in Planning, and release plan <system> <version> --from-milestone <id>. It asks for the version (the milestone's title is not used as one), creates the plan with the milestone's description as its goal, and gives release: <version> to the milestone's active and completed tickets that have no release yet; it refuses, naming them, when a ticket is already planned in a release that is not tagged yet. It is a one-time copy with no lasting link: the milestone stays (closing it is its own action, TASK-69), the tickets keep their milestone, and nothing correlates the two afterwards. The plan page flags planned done tickets with no commits since the last tag, which catches work that shipped earlier.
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
Done: plans::promote and release plan --from-milestone (core, CLI), POST /api/milestones/<s>/<id>/promote and Promote to release on a milestone column. Deviation from ADR 0026's wording recorded as ADR 0027 (Proposed): the milestone's title is the goal and its description the draft notes, because the description is usually only 'Milestone: <title>'. Rejecting ADR 0027 means changing plans::promote and REL-020 only.
A ticket naming a made release or a release without a plan is skipped; a ticket planned in an unmade release refuses the whole promotion naming the tickets.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A milestone can be promoted to a planned release from the CLI (release plan --from-milestone) and from Planning; the milestone stays and its tickets keep their milestone. ADR 0027 (proposed) records the goal/notes choice for you to accept or reject.
<!-- SECTION:FINAL_SUMMARY:END -->
