---
id: TASK-56
title: Ticket writes are committed by the engine, so every UI commits the same
status: In Progress
assignee: []
created_date: '2026-11-19T20:48:00Z'
updated_date: '2026-11-19T20:48:00Z'
labels:
  - fix
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
auto_commit is a setting of the engine, but each UI had to call the commit helper itself: the CLI did, the terminal board did after a fix, the web board does not. Add one core operation that writes a ticket change and commits it per the settings (tickets::save) and make the CLI, the terminal board and the web server use it, so no UI can differ. UI-specific settings (default_port, auto_open_browser) stay with the web UI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 tickets::save writes changes as one operation and commits them when auto_commit is on; the CLI, the terminal board and the web server write tickets only through it
- [ ] #2 The web board commits creates, edits, moves and archives, honours bypass_git_hooks, and reports a refused commit to the page
- [ ] #3 CLI and terminal board behaviour is unchanged
- [ ] #4 An ADR records that behaviour belongs to the engine and settings configure the engine, with the UI-specific settings named; WEB-018 and the design docs describe the web behaviour and a test names WEB-018
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
