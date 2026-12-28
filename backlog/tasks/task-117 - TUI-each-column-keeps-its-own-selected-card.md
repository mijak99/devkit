---
id: TASK-117
title: 'TUI: each column keeps its own selected card'
status: Review
assignee: []
created_date: '2026-12-28T13:03:00Z'
updated_date: '2026-12-28T13:06:00Z'
labels:
  - fix
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The terminal board has one row index for all columns, so going to another column and back moves the selection: move the top card of Review to a long Done column, press left, and the last card of Review is selected instead of the top one. Columns that are not selected are also drawn from the top, so a long one jumps when it is left. The same holds in Planning.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Going back to a column selects the card that was selected there, or the one that took its place
- [x] #2 A column visited for the first time starts at its first card
- [x] #3 A column that is not selected stays scrolled as it was left
- [x] #4 The same holds in Planning, by milestone and by release
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 tests selected by flow-deliver pass
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: fix. TUI-002 did not say what a column selects when it is entered, so the behaviour is written there. Ambiguity low, impact radius low, reversibility easy, UI impact adjust.

Spec: TUI-002, TUI-015. Tests run: cargo test -p devkit-tui (104 passed), clippy, fmt, devkit check (0 errors, 1 existing warning about SYS-003). Review (narrow, independent): one blocker (a selected ticket without a column in the view opened lent its row to another column) and four should-fixes (places kept when the shown system is gone, stale fallback rows, Planning missing in the spec, a misnamed test), all fixed; re-review without findings.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Each column of the terminal board and of Planning, by milestone and by release, keeps its own selected card and stays scrolled to it. Going back to a column selects that card, or the one that took its place; a column not visited before starts at its first card.
<!-- SECTION:FINAL_SUMMARY:END -->
