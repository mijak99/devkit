---
id: TASK-50
title: Terminal UI for viewing, editing and moving tickets on the board
status: Done
assignee: []
created_date: '2026-11-19T19:02:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A terminal board (like Backlog.md's `backlog board`) started with `devkit tui`: columns per status, a ticket detail view, editing, and moving tickets between and within columns. It reads and writes through devkit-core, so it produces the same bytes as the CLI and the web board (ADR 0016, 0017). Board order and move logic currently live in devkit-web (`order`, `move_ticket`); they move into core so both UIs share them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 devkit tui shows one column per configured status with its tickets in board order, in a terminal
- [x] #2 A ticket can be opened to read its description, acceptance criteria and notes
- [x] #3 A ticket can be moved to another column and reordered within a column, writing the same bytes as the web board and task edit
- [x] #4 A ticket's title, status, priority, labels, assignees and milestone can be edited, and its body in $EDITOR
- [x] #5 A new ticket can be created from the board
- [x] #6 Changes made on disk while the TUI runs appear without restarting it, and a stale write is refused, not overwritten
- [x] #7 A spec requirement, UX design and ADR describe it, and tests name the requirement IDs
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
1. Move board order + column move/reorder from devkit-web into devkit-core (tickets::order, tickets::move_ticket); web calls it, its tests stay green.
2. New crate devkit-tui (ratatui + crossterm): pure model/update functions tested without a terminal, thin render + event loop.
3. `devkit tui` subcommand in devkit-cli.
4. Spec TUI-nnn, docs/design/tui-ux.md, ADR for the TUI stack.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Delivered in 79c286f. Core: tickets::order, tickets::move_ticket(ws, sys, item, status, after, before) and Workspace::change_stamp moved out of devkit-web; the web move route and change poll call them, web tests unchanged and green. New crate devkit-tui (ratatui 0.30 over its crossterm backend): app.rs model with keys and writes, view.rs drawing, lib.rs terminal loop and editor launch. `devkit tui` in devkit-cli. Spec TUI-001..007, docs/design/tui.md and tui-ux.md, ADR 0021 (Accepted). Decisions during build: moves read files as they are on disk (as the web board), so a move lands on top of an external edit; field edits and description edits are written against the file as it was when the prompt or editor opened, so a changed file is refused (TUI-007); labels use `#` because `l` moves right; the search line sits on the last screen line so the board stays visible; the TUI writes files and does not auto-commit, like the web board (CLI-010 stays CLI-only). Verification: cargo fmt --check, clippy -D warnings, cargo test --all pass; devkit check 0 errors (the existing SYS-003 warning). 20 tests in crates/devkit-tui/tests/tui.rs drive App with scripted keys on temporary repos and draw into ratatui's TestBackend; crates/devkit-cli/tests/cli.rs adds TUI-001 (no terminal: exit 1, stderr, nothing drawn) and TUI-003 (a move writes the same bytes as `task edit -s`). Not covered: the real terminal loop (ratatui::init/restore, key polling, redraw) and the editor process launch in lib.rs were not run in a real terminal, only built; finish_edit, which does the writing after the editor, is tested directly. Description is the only section edited in the editor; acceptance-criteria toggling, archive and a list view are not offered.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`devkit tui` opens a terminal board: a column per status in board order, a scrollable ticket view, search words and label/assignee/milestone/priority filters that narrow the board as you type, field edits by prompt or list, the description in $VISUAL/$EDITOR, new tickets in the selected column, and moves between and within columns (H/L, K/J). It writes through core, so a move writes the same bytes as `task edit -s` and the web board, and edits made elsewhere appear within about a second while stale field or description writes are refused. Board order, the move logic and the change stamp now live in core and the web server calls them. Not covered: it has not been run in a real terminal (only the model and drawing are tested, through scripted keys and a test backend), and the editor launch is untested end to end.
<!-- SECTION:FINAL_SUMMARY:END -->
