---
id: TASK-41
title: Moving a ticket between board columns is slow with 300+ tickets
status: In Progress
assignee: []
created_date: '2026-11-15T18:23:00Z'
updated_date: '2026-11-15T18:49:00Z'
labels:
  - perf
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dragging a card to another column in `devkit serve` takes a long time in a project with 300+ tickets. Slow board moves were the main reason for leaving Backlog.md, so this is a core requirement, not polish. Feedback while waiting is a separate `feat` ticket (TASK-42).

Where the time may go (unmeasured; the first job is to find out):

- `move_ticket` in crates/devkit-web/src/lib.rs calls `open(ctx)`, which runs `devkit_index::open`: re-list every source file, stat each one, query the SQLite cache, then `Workspace::assemble` (relation indexing over all items) - on every request.
- The UI's `move()` in crates/devkit-web/src/ui/app.js awaits the POST and then `refresh()`, which reloads the board (another full `open`).
- The `/api/changes` long poll runs `stamp()` every 300 ms (stat of every source file), which may compete with the request, and a changed stamp may trigger yet another refresh.
- Writing one ticket may touch the cache or invalidate it, so the next `open` re-reads more than it should.

Scope: find the cause with measurements on a repo of 300+ tickets (generate a fixture if needed), then fix it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Baseline recorded in the ticket's notes before any change: timings for a move (POST, the following board load, and total time to repaint) on a 300+ ticket repo, with the dominant cost named
- [ ] #2 After the change the same measurement is repeated and recorded; a move repaints in well under a second on the author's machine, and the budget is set from the baseline and written in the ticket
- [ ] #3 A test or benchmark with 300+ generated tickets guards the move path against regressing
- [ ] #4 The dominant cost found in the baseline is removed or cut to the budget by a change to the server (not only the UI), and the notes say what was changed and what the before and after numbers are
- [ ] #5 A move does work proportional to the tickets it touches, not to every file in the repository, or the notes explain why that cannot be done
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Pick from the measurements; likely candidates, in order of expected payoff:

1. Stop reopening the whole workspace per request. `devkit serve` keeps a long-lived workspace (or a warm index) and refreshes only the files whose stamp changed. Touches crates/devkit-web/src/lib.rs (`open`) and crates/devkit-index/src/cache.rs. If this changes how serve holds state, write an ADR.
2. Make the move response carry the result. `move_ticket` already knows the tickets it wrote; return them (or the changed board cards) so the UI patches its board instead of calling `refresh()`, which reloads the full board (a second `open` plus every ticket's JSON).
3. Make `devkit_index::open` cheaper when nothing changed: one directory listing plus stat per file, no per-file SQLite round trip, and skip `Workspace::assemble` relation indexing for requests that do not read relations.
4. Replace the 300 ms `stamp()` poll (stats every file) with a filesystem watcher, or share one cached stamp between the poll and requests, so polling does not compete with a move.
5. Slim the board payload (only what a card shows; detail on open) if the board load is the dominant cost.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: class perf. No spec needed (feedback behaviour is specced under TASK-42). Risk: ambiguity low, impact radius low, reversibility easy, UI impact none.
<!-- SECTION:NOTES:END -->
