---
id: TASK-79
title: Home,End,Pgup in tui
status: In Progress
assignee: []
created_date: '2026-12-16T17:21:00Z'
updated_date: '2026-12-28T12:56:00Z'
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
- [ ] #1 PgDn and PgUp move the selection by a screen of cards on the board and in planning, stopping at the last and first card
- [ ] #2 Home and End go to the first and last card, row, option or line in every view
- [ ] #3 In a dialog with text above its options the four keys scroll the text and do not change the chosen option
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo clippy -- -D warnings passes
- [ ] #2 cargo fmt --check passes
- [ ] #3 devkit check passes
- [ ] #4 tests selected by flow-deliver pass
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat, spec required (TUI-019). Ambiguity low (title only; read as: the keys work in every list and text), impact radius low, reversibility easy, UI impact adjust.
<!-- SECTION:NOTES:END -->
