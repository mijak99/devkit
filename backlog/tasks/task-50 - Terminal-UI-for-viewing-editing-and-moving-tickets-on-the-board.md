---
id: TASK-50
title: Terminal UI for viewing, editing and moving tickets on the board
status: In Progress
assignee: []
created_date: '2026-11-19T19:02:00Z'
updated_date: '2026-11-19T19:02:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A terminal board (like Backlog.md's `backlog board`) started with `devkit tui`: columns per status, a ticket detail view, editing, and moving tickets between and within columns. It reads and writes through devkit-core, so it produces the same bytes as the CLI and the web board (ADR 0016, 0017). Board order and move logic currently live in devkit-web (`order`, `move_ticket`); they move into core so both UIs share them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 devkit tui shows one column per configured status with its tickets in board order, in a terminal
- [ ] #2 A ticket can be opened to read its description, acceptance criteria and notes
- [ ] #3 A ticket can be moved to another column and reordered within a column, writing the same bytes as the web board and task edit
- [ ] #4 A ticket's title, status, priority, labels, assignees and milestone can be edited, and its body in $EDITOR
- [ ] #5 A new ticket can be created from the board
- [ ] #6 Changes made on disk while the TUI runs appear without restarting it, and a stale write is refused, not overwritten
- [ ] #7 A spec requirement, UX design and ADR describe it, and tests name the requirement IDs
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
