---
id: TASK-56
title: Ticket writes are committed by the engine, so every UI commits the same
status: Done
assignee: []
created_date: '2026-11-19T20:48:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - fix
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
auto_commit is a setting of the engine, but each UI had to call the commit helper itself: the CLI did, the terminal board did after a fix, the web board does not. Add one core operation that writes a ticket change and commits it per the settings (tickets::save) and make the CLI, the terminal board and the web server use it, so no UI can differ. UI-specific settings (default_port, auto_open_browser) stay with the web UI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tickets::save writes changes as one operation and commits them when auto_commit is on; the CLI, the terminal board and the web server write tickets only through it
- [x] #2 The web board commits creates, edits, moves and archives, honours bypass_git_hooks, and reports a refused commit to the page
- [x] #3 CLI and terminal board behaviour is unchanged
- [x] #4 An ADR records that behaviour belongs to the engine and settings configure the engine, with the UI-specific settings named; WEB-018 and the design docs describe the web behaviour and a test names WEB-018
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
Delivered in the engine-commit commit. Core: tickets::save(ws, sys, changes, what, id) -> Result<Saved> writes with write_all (same Changed/Exists errors as write) and commits exactly the written paths per auto_commit/bypass_git_hooks; Saved { committed, warning } where warning is already worded 'written but not committed: ...'. tickets::auto_commit is gone as a public function, so a UI cannot commit by itself. CLI: create, edit, archive and unarchive call save and print Committed:/warning from Saved, output unchanged. TUI: do_move, edit_field, create and finish_edit call save; App::saved shows (committed) or the warning as an error. Web: create, update (stale-file 409 handling kept), move, archive and unarchive call save; their JSON gains committed and warning, and app.js api() shows data.warning as a message. Tests: core save.rs (commits only the written files, off writes only, stale file refused with no commit, a refused commit is a warning), web WEB-018 over HTTP for move, edit, create, archive and unarchive plus off and refused, and the existing CLI-010 and TUI-010 tests unchanged. Docs: WEB-018, ADR 0023 (Proposed: Gate B, needs your acceptance), design web, cli, tui, architecture. Checks: fmt, clippy -D warnings, cargo test --all (25 suites), devkit check 0 errors. Audit of other differences between the UIs: settings read by the engine (statuses, default_status, labels, definition_of_done, task_prefix, auto_commit, bypass_git_hooks) apply to every UI; default_port and auto_open_browser are web-only by nature. Not changed: renumber (CLI only) does not commit and the web settings editor does not commit config changes, because neither is a ticket change and each exists in one UI; the terminal board has no archive and the web board folds Done and has show-completed, which are presentation or feature gaps, not engine behaviour. Not covered: the web page's warning message was checked by test only as present in app.js, not driven in a browser.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Ticket changes are now written and committed by one core operation, tickets::save, which the CLI, the terminal board and the web server all call, so auto_commit and bypass_git_hooks behave identically everywhere and no UI can skip them. The web board now commits its creates, edits, moves, archives and unarchives, reports a refused commit to the page, and the web JSON carries committed or warning. CLI and terminal behaviour are unchanged. ADR 0023 records that behaviour belongs to the engine and settings configure the engine; it is Proposed and needs your acceptance. Not covered: the page's warning message was not driven in a browser.
<!-- SECTION:FINAL_SUMMARY:END -->
