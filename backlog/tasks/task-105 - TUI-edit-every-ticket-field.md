---
id: TASK-105
title: 'TUI: edit every ticket field'
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T18:24:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The terminal board edits title, status, priority, labels, assignees, milestone and description. Add the fields the CLI and web edit (ADR 0033). Ticking checklist items is TASK-77.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Dependencies and planned release can be edited
- [x] #2 Plan, notes and final summary can be edited in the editor, as the description is
- [x] #3 Acceptance criteria can be added and removed
- [x] #4 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [x] #5 The spec is updated and a test names the requirement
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
Spec required. Ambiguity low, impact low, easy to reverse, UI impact adjust.

Spec: TUI-005 and TUI-004 extended. Keys: b blocked by, R release, P N S plan, notes and summary, + and - acceptance criteria. relations::blockers moved from the web crate to core so both UIs read blockers alike.

Implemented in fdc3fbf. Independent review (narrow): no blockers; four should-fix, all fixed (release can be cleared without a tag pattern, UX text, cross-system blocker test, key hint).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The terminal board edits every ticket field the CLI and web do: b blocked by, R planned release, P N S plan, notes and final summary in the editor, + and - to add and remove acceptance criteria. Ticking is TASK-77. Follow-up candidate (pre-existing): when a merge leaves two criteria with the same number, removing or ticking either acts on the first, in every UI.
<!-- SECTION:FINAL_SUMMARY:END -->
