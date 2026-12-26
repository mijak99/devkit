---
id: TASK-77
title: 'TUI: tick checklist items on the ticket view'
status: Review
assignee: []
created_date: '2026-12-11T19:46:00Z'
updated_date: '2026-12-26T18:55:00Z'
labels:
  - feat
dependencies:
  - TASK-27
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
UI parity with TASK-27: the terminal board shows Acceptance Criteria and Definition of Done read-only. Let the user tick and untick a box from the ticket view, through the same devkit-core edit as task edit --check-ac/--uncheck-ac and --check-dod/--uncheck-dod.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 From the ticket view a key ticks or unticks the selected Acceptance Criteria or Definition of Done item
- [x] #2 The file gets the same content as the matching task edit flag would write, and the write is committed as other TUI writes are
- [x] #3 A ticket changed on disk since it was shown is refused without writing, and the view reloads
- [x] #4 TUI spec updated and covered by a test
- [x] #5 Definition of Done items can be added and removed, as --dod and --remove-dod do (ADR 0033)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 cargo test passes
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spec: TUI-013. Keys: x opens a list of both checklists that stays open while ticking; D adds a Definition of Done item; - removes an item of either list. This adjusts the existing board design (tui-ux.md), no new UX document.

Implemented in 0dcac0f. Independent review: one blocker (after a tick that took the ticket out of a search, the list reopened on the neighbouring ticket), fixed with a test; re-review had no findings.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In the terminal board x opens the ticket's acceptance criteria and Definition of Done to tick and untick, D adds a Definition of Done item and - removes an item of either list.
<!-- SECTION:FINAL_SUMMARY:END -->
