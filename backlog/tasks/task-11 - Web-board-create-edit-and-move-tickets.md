---
id: TASK-11
title: 'Web board: create, edit and move tickets'
status: In Progress
assignee: []
created_date: '2026-11-12 15:40'
updated_date: '2026-11-12T22:51:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-3
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit serve with the HTTP API over core, file watching, and the board: columns per status, drag to change status and order, create and edit forms. Needs docs/design/web-ux.md before building (flow Gate B).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 serve starts the UI from the binary alone (WEB-001)
- [ ] #2 Dragging between columns changes status; within a column changes order (WEB-002)
- [ ] #3 Every CLI-editable field is editable in the UI (WEB-003)
- [ ] #4 Golden test: a web edit and the equivalent CLI edit produce identical files (WEB-004)
- [ ] #5 An external edit appears in the open board; saving a stale item is refused with the current version shown (WEB-005)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core: move ticket create/edit out of the CLI into core::tickets (fields as the CLI flags); CLI calls it unchanged (CLI tests guard). Add move: status + ordinal between neighbours, respacing the column through write_all when needed.
2. devkit-web: tiny_http on 127.0.0.1, routes per docs/design/web.md, Host/Origin/JSON checks, versions as content hashes, long-poll /api/changes over the source stamp.
3. UI: embedded HTML/CSS/JS board per docs/design/web-ux.md: columns, cards, drag and drop, edit panel, conflict view, live refresh.
4. devkit serve [--port] [--no-open], port and auto-open from config.yml.
5. Tests: API tests over a real server on a free port; golden test web edit == CLI edit (WEB-004); stale save refused with current version (WEB-005); move ordinals.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: WEB-001..005
Risk: ambiguity low, impact low, reversibility easy, UI new

Built: core::tickets (create/edit shared by CLI and web, place for ordinals), devkit-web (tiny_http on 127.0.0.1, Host/JSON/Origin checks, board/ticket/create/edit/move/changes API), embedded UI, devkit serve (always prints the URL; busy port moves to the next free one). Gate B: user approved with changes (print URL always, never halt on a busy port, show completed/archived via toggles). Tests: API over a real server, WEB-004 golden web == CLI files. Browser check pending: user tests the UI by hand.
<!-- SECTION:NOTES:END -->
