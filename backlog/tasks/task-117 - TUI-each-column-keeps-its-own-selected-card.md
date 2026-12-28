---
id: TASK-117
title: 'TUI: each column keeps its own selected card'
status: In Progress
assignee: []
created_date: '2026-12-28T13:03:00Z'
updated_date: '2026-12-28T13:03:00Z'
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
- [ ] #1 Going back to a column selects the card that was selected there, or the one that took its place
- [ ] #2 A column visited for the first time starts at its first card
- [ ] #3 A column that is not selected stays scrolled as it was left
- [ ] #4 The same holds in Planning, by milestone and by release
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 tests selected by flow-deliver pass
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: fix. TUI-002 did not say what a column selects when it is entered, so the behaviour is written there. Ambiguity low, impact radius low, reversibility easy, UI impact adjust.
<!-- SECTION:NOTES:END -->
