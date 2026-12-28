---
id: TASK-79
title: Home,End,Pgup in tui
status: Review
assignee: []
created_date: '2026-12-16T17:21:00Z'
updated_date: '2026-12-28T12:59:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Home, End, PgUp and PgDn do nothing in several places of the terminal UI: the board and planning columns have none of them, and Home and End are missing in open tickets, search results, releases, settings and choice lists. They should work wherever a list or text can be longer than the screen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 PgDn and PgUp move the selection by a screen of cards on the board and in planning, stopping at the last and first card
- [x] #2 Home and End go to the first and last card, row, option or line in every view
- [x] #3 In a dialog with text above its options the four keys scroll the text and do not change the chosen option
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 cargo clippy -- -D warnings passes
- [x] #2 cargo fmt --check passes
- [x] #3 devkit check passes
- [x] #4 tests selected by flow-deliver pass
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat, spec required (TUI-019). Ambiguity low (title only; read as: the keys work in every list and text), impact radius low, reversibility easy, UI impact adjust.

Spec: TUI-019. Tests run: cargo test -p devkit-tui (100 passed), clippy, fmt, devkit check (0 errors, 1 existing warning about SYS-003). Review (narrow, independent): one should-fix, PgDn counted options instead of lines in lists with wrapped options, fixed; the re-review found one blocker, PgUp could pass an option unseen, fixed as proposed with a test for that case. That last fix was not reviewed again.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Home, End, PgUp and PgDn work in every view and list of the terminal UI. The board and planning got all four, the other views and choice lists the ones they lacked. In a dialog with text above its options the keys scroll the text, so reading a question never changes its answer. The key lists (?) name them.
<!-- SECTION:FINAL_SUMMARY:END -->
