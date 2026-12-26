---
id: TASK-102
title: 'CLI: create, list and close milestones'
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T18:28:00Z'
labels:
  - feat
dependencies:
  - TASK-76
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Milestones can be created and closed only in the web. Agents only have the CLI (ADR 0033).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Commands list, create and close milestones through the core operations the web uses
- [x] #2 Closing a milestone with unfinished tickets is refused with the web's reason (WEB-009)
- [x] #3 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [x] #4 The spec is updated and a test names the requirement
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
Spec required. Build after TASK-76. Ambiguity low, impact low, easy to reverse, UI impact new (commands).

Spec: CLI-013. active_milestones moved from the web crate to core settings.

Implemented in fd85916. Independent review: one blocker (close refused system:ID) and two should-fix, fixed. The web's planning view keeps its own progress count, because it also counts release, unknown and no-milestone columns; the core count follows the same rule (a ticket counts for the first milestone it names).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit milestone list, create and close work on the same core operations as the web, with the same refusals and commits, and list has --json (kind milestone-list in docs/schema/v1.json). The devkit skill names the commands; run devkit skills install after upgrading.
<!-- SECTION:FINAL_SUMMARY:END -->
