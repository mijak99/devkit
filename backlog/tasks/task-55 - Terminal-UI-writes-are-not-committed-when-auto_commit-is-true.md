---
id: TASK-55
title: Terminal UI writes are not committed when auto_commit is true
status: In Progress
assignee: []
created_date: '2026-11-19T20:39:00Z'
updated_date: '2026-11-19T20:39:00Z'
labels:
  - fix
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Moves, field edits, new tickets and description edits made in `devkit tui` write the files but never commit them, although the system's backlog/config.yml sets auto_commit: true, which the CLI honours (CLI-010). The commit helper lives in devkit-cli; move it into core so the terminal board commits the same way. The web board also does not commit; that is not changed here.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With auto_commit: true, a move, field edit, new ticket or description edit in the terminal board is committed, only the files it wrote, as chore(backlog): update|create <ID> with a Task trailer
- [ ] #2 bypass_git_hooks is honoured, and a refused commit leaves the files written and shows a warning
- [ ] #3 The CLI uses the same core function and its behaviour is unchanged
- [ ] #4 TUI-010 and the design docs describe it and a test names TUI-010
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
