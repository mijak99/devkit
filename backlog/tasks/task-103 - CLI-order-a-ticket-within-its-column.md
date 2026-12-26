---
id: TASK-103
title: 'CLI: order a ticket within its column'
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T18:33:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The web and terminal boards can reorder a column; the CLI cannot (ADR 0033).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A task command places a ticket before or after another ticket in the same column
- [x] #2 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [x] #3 The spec is updated and a test names the requirement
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
Spec required. Ambiguity low, impact low, easy to reverse, UI impact new (flags).

Spec: CLI-014. The command is task move, not a flag on task edit, because an order is relative to another ticket and an edit is not.

Implemented in 7ed3144. Independent review: one narrow blocker (statuses differing only in the case of a non-ASCII letter) and a missing cross-system test, both fixed. Core still puts a ticket last when the named neighbour is not in the column, because the web board sends completed cards it shows as neighbours; the CLI refuses instead.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit task move <id> --before <id> or --after <id> orders a ticket within its board column, writing and committing as the boards do. Follow-up candidates: task list sorts by ID, so the board order is not visible from the CLI; on the web, dropping a card above a completed card puts it last.
<!-- SECTION:FINAL_SUMMARY:END -->
