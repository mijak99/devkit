---
id: TASK-64
title: 'Refactor devkit-web lib.rs: handlers apart from server and routing'
status: Done
assignee: []
created_date: '2026-11-23T15:22:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - refactor
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit-web/src/lib.rs is 1019 lines: HTTP server, route, URL decoding, JSON builders (board, planning, card) and save_config together. Split into server/routing, request helpers and handlers modules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 lib.rs is under 400 lines
- [x] #2 Handlers, request helpers and routing are separate modules
- [x] #3 No behaviour change: cargo fmt, clippy -D warnings and cargo test --all pass unchanged
- [x] #4 No existing test is edited to fit the move (imports excepted)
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
lib.rs 1018 -> 218 lines (server, routing, changes). Handlers moved verbatim into request.rs (104: parsing, lookups), board.rs (225: board, planning, release), find.rs (105: search, facets), pages.rs (154: item pages), writes.rs (154: create, update, move, archive) and config.rs (143: settings). The module for ticket writes is `writes` because `tickets` would clash with devkit_core::tickets in lib.rs. Design docs updated. Independent review: no blockers or should-fixes; its import nit applied. TASK-41 text still names lib.rs for move_ticket/open; left for when that ticket is next touched.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The web handlers live in per-area modules with no behaviour change; all checks pass. Follow-up candidate: board::planning is 92 lines.
<!-- SECTION:FINAL_SUMMARY:END -->
