---
id: TASK-41
title: Moving a ticket between board columns is slow with 300+ tickets, with no feedback
status: To Do
assignee: []
created_date: '2026-11-15T18:23:00Z'
updated_date: '2026-11-15T18:23:00Z'
labels:
  - perf
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dragging a card to another column in `devkit serve` takes a long time in a project with 300+ tickets, and the board shows nothing while it waits. Slow board moves were the main reason for leaving Backlog.md, so this is a core requirement, not polish.

Where the time may go (unmeasured; the first job is to find out):

- `move_ticket` in crates/devkit-web/src/lib.rs calls `open(ctx)`, which runs `devkit_index::open`: re-list every source file, stat each one, query the SQLite cache, then `Workspace::assemble` (relation indexing over all items) - on every request.
- The UI's `move()` in crates/devkit-web/src/ui/app.js awaits the POST and then `refresh()`, which reloads the board (another full `open`) before anything changes on screen. The card only moves after both round trips.
- The `/api/changes` long poll runs `stamp()` every 300 ms (stat of every source file), which may compete with the request, and a changed stamp may trigger yet another refresh.
- Writing one ticket may touch the cache or invalidate it, so the next `open` re-reads more than it should.

Scope: find the cause with measurements on a repo of 300+ tickets (generate a fixture if needed), then fix it. The fix covers both the server time and the missing feedback.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Timings for a move (POST, the following board load, and total time to repaint) are measured on a 300+ ticket repo and recorded in the ticket's notes, with the dominant cost named
- [ ] #2 A move in a 300+ ticket repo repaints in well under a second on the author's machine; the budget is set from the measurements and written in the ticket
- [ ] #3 The card moves on screen at drop time, before the server replies, and returns to its column with the error shown if the move fails
- [ ] #4 A busy indicator shows while any board request is in flight that takes noticeable time
- [ ] #5 A test or benchmark with 300+ generated tickets guards the move path against regressing
- [ ] #6 Spec (WEB-002) states the responsiveness requirement; `devkit check` passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
