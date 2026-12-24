---
id: TASK-53
title: 'TUI review fixes: width-aware text, quoted editor, line roles, AltGr, reload race and more'
status: Done
assignee: []
created_date: '2026-11-19T20:20:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - fix
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Findings of the review of the terminal UI commits and of shortcut comments across the repository: three ponytail comments in new TUI code, AltGr keys dropped in prompts, a reload race, status and filter lists, indentation, error codes of the web move route, the editor temp file, plus the unexplained clippy allow, the fence-blind section() and a settings comment.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No shortcut comment remains in the TUI: text is cut, padded and wrapped by display width, the editor value is parsed with quotes, and ticket-view lines carry a role instead of being sniffed
- [x] #2 Typing characters that arrive with Ctrl+Alt (AltGr) works in prompts
- [x] #3 A change between opening the workspace and taking the change stamp cannot be missed
- [x] #4 The status list offers configured statuses only, the filter lists offer every value of the system, and wrapped lines keep their indentation
- [x] #5 A move within an unlisted-status column reorders it, and the web move route keeps 400 for refusals and 500 for failures
- [x] #6 The editor temp file has an unpredictable name and a failed run shows where it is
- [x] #7 section() in search ignores headings inside code fences, the index walk has no unexplained clippy allow, and the settings comment states its constraint
- [x] #8 Gaps in the tests, design docs, ADR and requirements named by the review are closed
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
One pass over the review's list: text.rs width helpers, roles in ticket_lines, App::open taking the stamp first, choice and filter fixes, MoveError in core, tempfile for the editor, search/index/settings fixes, tests and docs; ADR 0022 for the shared graph model.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Delivered in 19833af from the independent review. Shortcut comments: the three ponytail comments in the TUI are gone because the designs behind them changed (text.rs measures, cuts, pads, tails and wraps in terminal cells with unicode-width, already in the tree through ratatui; split_command reads quotes and takes an existing file whole; ticket_lines returns (text, Role) so view.rs styles by role, not by sniffing). Pre-existing: search section() now skips headings inside code fences (unit test), the index walk is a Walk struct with no clippy allow, the settings comment states its constraint. Fixes: AltGr (Ctrl+Alt) characters reach prompts; App::open and reload take the change stamp before reading files; status list is configured statuses only; filter values come from every active ticket of the system; wrap keeps indentation (and no longer emits an empty line after an over-wide glyph); blockers use ws.links; move_ticket returns MoveError (Refused 400, Failed 500) and lets a ticket be reordered in an unlisted-status column; editor file from tempfile with an unguessable name, kept with its path shown when the editor fails or the write is refused; empty-choice underflow guarded; change_stamp doc comment back on stamp; star::LIMIT private; stale TUI-001..007 doc comments. Docs: TUI-002 (display width, too-small), TUI-003 (unlisted reorder), TUI-004, TUI-005 (AltGr, editor command, kept file), TUI-007 (change while opening), WEB-002; tui.md, tui-ux.md (neutral example IDs), architecture diagram, ADR 0022 for the shared graph model. Tests added: text widths and wrap, split_command, color_enabled, AltGr, status list, filter values, indentation, blockers/people/sections, no heading sniffing, unlisted reorder, message and checked-item and progress colours, done box, ticket-view edits, core MoveError. Lesson recorded: an over-broad slice in my own test edit deleted part of tests/tui.rs; I restored it from the full text held in the session and re-ran everything. Not done, with reasons: the stamp-before-open race has no test (it needs a write between two calls inside open); the panic-restore guard and the real editor launch need a terminal; TUI-001's working-directory choice is made by the CLI's shared scope logic, not by the TUI; run() still re-opens the workspace the CLI already holds, because the stamp must precede the read; App::tick's bool is only read by tests. The per-keystroke cost of search is TASK-54.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The review's findings are fixed and committed. The three shortcut comments in the terminal UI are gone because the designs behind them changed: text is measured in terminal cells, the editor command is parsed with quotes, and ticket-view lines carry a style role instead of being sniffed from their text. The pre-existing ones are fixed too (code-fence-aware section(), the index walk without a clippy allow, a settings comment that states its constraint). Also fixed: AltGr characters in prompts, a lost-update race on reload, the status and filter lists, lost indentation, web move error codes, and the editor temp file. Docs, ADR 0022 and tests cover the gaps the review named. Not covered: the stamp race, the panic-restore guard and the real editor launch are untested; search's per-keystroke cost is TASK-54.
<!-- SECTION:FINAL_SUMMARY:END -->
