---
id: TASK-42
title: Board shows a moved card and a busy indicator before the server replies
status: In Progress
assignee: []
created_date: '2026-11-15T18:25:00Z'
updated_date: '2026-11-15T19:20:00Z'
labels:
  - feat
dependencies:
  - TASK-41
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dropping a card on another column in `devkit serve` shows nothing until the move and the board reload both finish. `move()` in crates/devkit-web/src/ui/app.js awaits the POST and then `refresh()` before repainting, and no request shows that it is working.

Split from TASK-41 (the speed of the move itself). Even after TASK-41 the UI should respond at drop time and show when it is waiting.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The card appears in the target column and position at drop time, before the server replies
- [ ] #2 If the move fails, the card returns to its original column and position and the error is shown
- [ ] #3 A busy indicator shows while a board request takes noticeable time, and clears when it ends or fails
- [ ] #4 WEB-002 (or a new requirement) states this behaviour with scenarios, and a test names it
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
<!-- SECTION:NOTES:END -->
