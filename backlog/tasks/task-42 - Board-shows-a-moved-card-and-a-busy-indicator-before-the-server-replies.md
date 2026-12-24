---
id: TASK-42
title: Board shows a moved card and a busy indicator before the server replies
status: Done
assignee: []
created_date: '2026-11-15T18:25:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-41
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dropping a card on another column in `devkit serve` shows nothing until the move and the board reload both finish. `move()` in crates/devkit-web/src/ui/app.js awaits the POST and then `refresh()` before repainting, and no request shows that it is working.

Split from TASK-41 (the speed of the move itself). Even after TASK-41 the UI should respond at drop time and show when it is waiting.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The card appears in the target column and position at drop time, before the server replies
- [x] #2 If the move fails, the card returns to its original column and position and the error is shown
- [x] #3 A busy indicator shows while a board request takes noticeable time, and clears when it ends or fails
- [x] #4 WEB-002 (or a new requirement) states this behaviour with scenarios, and a test names it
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
Triage: class feat. Spec required (flow:spec). Risk: ambiguity low, impact radius low, reversibility easy, UI impact adjust.

Implementation: app.js api() counts requests in flight and shows #busy (a 3 px bar, hidden by default, reduced-motion safe) after 300 ms; the change watcher passes quiet and is not counted. drop() hands the dragged card to place(), which shows it in the target column at the drop position, updates the column counts (and the folded column's hidden-tickets button) and returns an undo; move() runs the undo and shows the error when the server refuses, then refreshes as before. A cross-column drop is placed where it was dropped and settles into its natural place when the refresh arrives.

Verification: tests/ui/board.mjs drives real headless Chrome through the three WEB-017 scenarios (quick request, slow server, refused move) via the page's own drop(); run by the ignored test the_board_answers_a_drop_at_once (cargo test -p devkit-web -- --ignored, needs Node 22 and Chrome or Edge). Against the previous app.js it fails on the three new behaviours (card in place before the answer, busy bar while slow, refused card shown first); against the new one all 10 checks pass. fmt, clippy, cargo test --all pass; devkit check has 0 errors (one existing SYS-003 warning).

Not covered: the Planning view's drop (milestones) and the reader's Move up/down keep their old behaviour (the busy bar applies to them, the instant placement does not); the busy bar was verified by its hidden state, not by eye; a real drag with the mouse was not exercised, drop() was called with a synthetic event. Spec status for WEB-017 is approved as for the other requirements; say if it should start as draft.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Dropping a card on the board now shows it in its new column at once and puts it back, with the reason shown, if the server refuses; a thin bar along the top shows while any request (other than the change watcher) is outstanding for over 300 ms. WEB-017 and the Moving tickets text in web-ux.md describe it. A Chrome-driven check (ignored by default; Node 22 plus Chrome or Edge) covers the three scenarios and was shown to fail on the old script. Not covered: Planning view drops and Move up/down get the busy bar but not the instant placement; no real mouse drag was tried.
<!-- SECTION:FINAL_SUMMARY:END -->
