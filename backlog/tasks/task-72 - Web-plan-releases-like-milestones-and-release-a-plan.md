---
id: TASK-72
title: 'Web: plan releases like milestones, and release a plan'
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
Web side of planned releases (ADR 0026, proposed), same behaviour as the CLI. Planning switches between milestone columns and release columns: one column per planned release plus No release, drag a ticket to set its release, progress per release. The Releases page lists Planned releases, Unreleased (what the commits say) and past releases; a planned release's page shows ready, not finished and not planned tickets, edits the draft notes and the version, and releases the plan (the create form from TASK-68 becomes Release this plan; creating without a plan stays possible). New release creates a plan. Slipped tickets can be moved to another planned release from Planning.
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
Changed with ADR 0026 approval: there are no slipped tickets; releasing clears release on planned tickets that are not done. Drop the 'move slipped tickets' part.

Done: web planning by release (columns, progress, drop sets release only, hidden made releases, unknown values), New release, planned releases in the Releases page, the plan page (Plan / Review / Release this plan, drafts survive refreshes and are dropped on navigation, rename navigates), API POST /api/plans, PUT /api/plans/<s>/<v>, GET planning by=release and release planned, change stamp watches backlog/releases.
Checked in headless Chrome on a scratch repo: promote, by-release columns, plan page, release with edited notes and cleared tickets.
Review: three blockers fixed (POST on an existing plan overwrote it and PUT created one; planning could paint milestone columns as release columns during a switch; ADR wording, see ADR 0027), plus typed 409 mapping, plans error shown, promote reads plans once, description via Body, tests and docs. The fixes were not re-reviewed.
Left: Promote to release form loses its text on a file-change refresh; the Release button uses the saved version, not an unsaved version field; no browser test for the JS beyond string checks.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Planning can group by planned release (drag tickets into releases, see progress, New release), the Releases page lists planned releases and each has a page to edit its goal, notes and version, review it against the commits and release it, and the page refreshes when plan files change. Verified by tests and in headless Chrome. Committed with TASK-73 as the commit after 9c62de1.
<!-- SECTION:FINAL_SUMMARY:END -->
