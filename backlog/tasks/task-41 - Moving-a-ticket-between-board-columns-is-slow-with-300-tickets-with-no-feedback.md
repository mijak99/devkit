---
id: TASK-41
title: Moving a ticket between board columns is slow with 300+ tickets
status: Done
assignee: []
created_date: '2026-11-15T18:23:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - perf
milestone: m-1
dependencies: []
release: 0.1.1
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
- [x] #1 Baseline recorded in the ticket's notes before any change: timings for a move (POST, the following board load, and total time to repaint) on a 300+ ticket repo, with the dominant cost named
- [x] #2 After the change the same measurement is repeated and recorded; a move repaints in well under a second on the author's machine, and the budget is set from the baseline and written in the ticket
- [x] #3 A test or benchmark with 300+ generated tickets guards the move path against regressing
- [x] #4 The dominant cost found in the baseline is removed or cut to the budget by a change to the server (not only the UI), and the notes say what was changed and what the before and after numbers are
- [x] #5 A move does work proportional to the tickets it touches, not to every file in the repository, or the notes explain why that cannot be done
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

Measurements (release build, Windows, 400 generated tickets, headless Chrome calling the board's move() and waiting for the repaint; medians of 8 moves per run, old and new binaries run interleaved):

Baseline, before the change:
- Plain fixture (400 tickets, default tests folder): server work per request is small. open() = 3-5 ms (listing ~1 ms, SQLite cache ~2 ms, assemble ~0.3 ms); POST move ~8 ms, board ~8-10 ms. move() in the browser 37-65 ms, repaint 3-4 ms. The ticket count alone is NOT the cause.
- Same tickets plus a 15,400-file source tree and tests = ["**/*.test.ts"]: open() = 90-98 ms, of which the listing (the `**` walk in workspace::glob) is ~95%. Curl: POST move 90-220 ms, board 100-300 ms. Browser move() median 273, 480, 489, 611 ms over four runs.
- A browser move makes 5 requests: POST, board, then the change watcher sees the stamp change and fetches board and facets, plus the poll itself. Each open() and each stamp() (every ~400 ms, idle too) pays the walk, so one move paid it 4-6 times and the idle board kept a core busy.

After (commit dd32a09): serve remembers each walk for 3 s (workspace::remember_walks, set in devkit_web::bind); files are still stat'ed on every read.
- Big-tree fixture: browser move() median 53, 52, 89, 108 ms (was 273-611 in the interleaved runs). Curl POST ~16 ms, board ~33 ms (was 90-220 and 100-300).
- Plain fixture: no change beyond noise (new 47-78 ms, old 37-64 ms; the order swap flipped the result).

Budget (AC 2): on a 400-ticket repository a move plus the board reload takes under 150 ms in the browser on the author's machine whatever the size of the source tree. The automated bound is 1 s, set generously so a loaded CI machine does not fail it; it catches a read of every file or a walk per request, not a 2x slowdown.

AC 5: after the change nothing proportional to the repository's size is left on the move path except one stat per source file and one read of the SQLite cache, about 3-5 ms at 400 tickets; the board response is O(tickets) by nature. The existing ignored 5,000-ticket timing test (cargo test --release -p devkit-cli -- --ignored) covers growth in tickets. A new test file now appears up to 3 s late in a running board; ticket changes still show at once.

Not found: in the first runs I saw sporadic stalls (a move 250-700 ms, the board after it up to 870 ms) on the plain fixture. Server handlers never exceeded ~25 ms in the instrumented runs and 300 pure reads plus 80 moves by curl showed no stall, so it was not reproduced and is not explained (likely the machine, e.g. virus scanning or disk flush after a fresh build). If it persists on the author's project, measure there.

Still open, outside this ticket: the browser still makes 4-5 requests per move (the move response could carry the changed card and the watcher could skip its own change) - that is TASK-42's side of the UI. The reporter's project was not available; if its devkit.toml has no `**` pattern the walk is not its cause.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A board move was slow because `devkit serve` re-walked the whole source tree behind each `**` tests pattern (node_modules included) on every request and every 300 ms change poll. The cost grows with the repository, not with the ticket count: 400 plain tickets move in ~10 ms on the server, but a 15,400-file tree made a browser move take 270-610 ms. Serve now remembers each walk for 3 s (workspace::remember_walks), cutting that to 50-110 ms; a ticket change shows at once and only a new test file may appear up to 3 s late. Tests: walks.rs (the remembered walk expires) and web.rs (400 tickets, 300 test files, move plus board under 1 s). No spec or ADR changed; docs/design/web.md describes the walk. Not reproduced: the sporadic 250-700 ms stalls seen early on; not verified: the reporter's own project.
<!-- SECTION:FINAL_SUMMARY:END -->
