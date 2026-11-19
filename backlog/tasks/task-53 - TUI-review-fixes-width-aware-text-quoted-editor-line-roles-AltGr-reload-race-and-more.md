---
id: TASK-53
title: 'TUI review fixes: width-aware text, quoted editor, line roles, AltGr, reload race and more'
status: In Progress
assignee: []
created_date: '2026-11-19T20:20:00Z'
updated_date: '2026-11-19T20:20:00Z'
labels:
  - fix
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Findings of the review of the terminal UI commits and of shortcut comments across the repository: three ponytail comments in new TUI code, AltGr keys dropped in prompts, a reload race, status and filter lists, indentation, error codes of the web move route, the editor temp file, plus the unexplained clippy allow, the fence-blind section() and a settings comment.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No shortcut comment remains in the TUI: text is cut, padded and wrapped by display width, the editor value is parsed with quotes, and ticket-view lines carry a role instead of being sniffed
- [ ] #2 Typing characters that arrive with Ctrl+Alt (AltGr) works in prompts
- [ ] #3 A change between opening the workspace and taking the change stamp cannot be missed
- [ ] #4 The status list offers configured statuses only, the filter lists offer every value of the system, and wrapped lines keep their indentation
- [ ] #5 A move within an unlisted-status column reorders it, and the web move route keeps 400 for refusals and 500 for failures
- [ ] #6 The editor temp file has an unpredictable name and a failed run shows where it is
- [ ] #7 section() in search ignores headings inside code fences, the index walk has no unexplained clippy allow, and the settings comment states its constraint
- [ ] #8 Gaps in the tests, design docs, ADR and requirements named by the review are closed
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
