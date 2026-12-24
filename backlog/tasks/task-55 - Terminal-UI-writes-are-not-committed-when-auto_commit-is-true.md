---
id: TASK-55
title: Terminal UI writes are not committed when auto_commit is true
status: Done
assignee: []
created_date: '2026-11-19T20:39:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - fix
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Moves, field edits, new tickets and description edits made in `devkit tui` write the files but never commit them, although the system's backlog/config.yml sets auto_commit: true, which the CLI honours (CLI-010). The commit helper lives in devkit-cli; move it into core so the terminal board commits the same way. The web board also does not commit; that is not changed here.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With auto_commit: true, a move, field edit, new ticket or description edit in the terminal board is committed, only the files it wrote, as chore(backlog): update|create <ID> with a Task trailer
- [x] #2 bypass_git_hooks is honoured, and a refused commit leaves the files written and shows a warning
- [x] #3 The CLI uses the same core function and its behaviour is unchanged
- [x] #4 TUI-010 and the design docs describe it and a test names TUI-010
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
Delivered in the auto-commit commit. tickets::auto_commit(ws, sys, paths, what, id) in core holds CLI-010's logic (auto_commit and bypass_git_hooks from backlog/config.yml, commit_paths with only the named files, subject chore(backlog): <what>, Task trailer); the CLI's helper now only prints what it returns, so its behaviour and tests are unchanged. The TUI calls it through App::saved after a move, field edit, create and description edit, then reloads and shows (committed) or a red 'written but not committed: <git's reason>'. A reorder that respaces ordinals commits every file it wrote under the moved ticket's ID. Tests (TUI-010) use real git repositories: a move, title edit, create and description edit each produce a commit and leave an unrelated staged file staged; auto_commit off makes no commit; a failing pre-commit hook leaves the file written with the warning; bypass_git_hooks commits past it. fmt, clippy -D warnings, cargo test --all and devkit check pass. Not changed: the web board still does not commit (WEB-004 covers file content, not commits); the earlier decision to leave the TUI uncommitted copied that and was wrong for the TUI. Not covered: the real terminal.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit tui now commits its writes when the system's backlog/config.yml sets auto_commit: true, the same way the CLI does: only the files written, chore(backlog): update|create <ID>, a Task trailer, hooks skipped with bypass_git_hooks, and a warning (files left written) when git refuses. The commit logic moved from the CLI into core (tickets::auto_commit) and both call it; CLI behaviour is unchanged. TUI-010 and the design docs describe it and four git-backed tests cover it. The web board still does not commit. Not covered: a real terminal.
<!-- SECTION:FINAL_SUMMARY:END -->
