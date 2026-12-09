---
id: TASK-72
title: 'Web: plan releases like milestones, and release a plan'
status: In Progress
assignee: []
created_date: '2026-12-09T19:36:00Z'
updated_date: '2026-12-09T20:03:00Z'
labels:
  - feat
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
<!-- SECTION:NOTES:END -->
