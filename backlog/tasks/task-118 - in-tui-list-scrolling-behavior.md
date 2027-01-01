---
id: TASK-118
title: in tui, list scrolling behavior
status: Done
assignee: []
created_date: '2026-12-29T18:55:00Z'
updated_date: '2027-01-01T14:50:00Z'
labels:
  - fix
dependencies: []
release: 0.4.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
currenly, when on the last item in a list (on the board) that overflows the column, the column scrolls when pressing UP. 
Expected behaviour is to move the selection one step up, and only scroll upwards when UP is pressed and the selection is at the top of screen. 
So, scrolling should only happens when trying to traverse list beyond the visible (up and down both)
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 tests selected by flow-deliver pass
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: fix. The intended scrolling was never written down, so TUI-002 and TUI-019 get it. Ambiguity low, impact radius low (devkit-tui only), reversibility easy, UI impact adjust. The same cause (the first visible row is derived from the selection on each draw) affects every list of the terminal UI, so all are fixed together.

Spec: TUI-020 (added; the triage note's TUI-002 and TUI-019 are unchanged). Every list of the terminal UI goes through one function, not only the board: planning, releases, findings, matrix, settings, search results and option dialogs.
Tests run: cargo test -p devkit-tui (narrow change), clippy --all-targets, fmt --check, devkit check. One TUI-019 assertion changed: after PgUp the options now start at the chosen one instead of ending at it.
Review: no blockers. Fixed: test for a list that fills a taller screen, wording on headings. Left: no test that ticking a file in the renumber dialog keeps its scroll position; a heading that does not fit together with its long entry can still scroll by a line (rare, cosmetic).

Scope extended by the user in review: sideways scrolling of the board follows the same rule.

Sideways scrolling done for the board and planning. Tests run: cargo test -p devkit-tui, clippy --all-targets, fmt --check, devkit check. Second review: no blockers or should-fix. Left: planning by release has no sideways test of its own.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Lists, columns and the board itself in the terminal UI stand still while the selection moves within what is shown, and scroll only when it goes past an edge: up, down and sideways (TUI-020).
Follow-up candidates, not changed: a finding taller than the screen shows only its end; the design docs' Specs lines leave out TUI-019.
<!-- SECTION:FINAL_SUMMARY:END -->
