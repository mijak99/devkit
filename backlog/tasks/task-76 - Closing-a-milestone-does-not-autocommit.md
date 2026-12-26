---
id: TASK-76
title: Web milestone and settings writes are not committed when auto_commit is true
status: In Progress
assignee: []
created_date: '2026-12-11T17:59:00Z'
updated_date: '2026-12-26T18:13:00Z'
labels:
  - fix
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ticket and plan writes are committed by the engine when the system's auto_commit is true (ADR 0023, WEB-018), but the web's other writes call Workspace::write_all directly and never commit: New milestone and Close in Planning (devkit-web config.rs milestone_action) and the Settings saves (save_config: backlog config, milestones, devkit.toml). Route them through the same commit path in devkit-core so every write commits alike.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Adding or closing a milestone from Planning commits exactly the files it wrote when auto_commit is true, and commits nothing when it is false
- [ ] #2 Every Settings save commits the same way
- [ ] #3 The commit is made in devkit-core on the path ticket and plan writes use (ADR 0023), honours bypass_git_hooks, and its message names the change
- [ ] #4 A spec requirement covers it (WEB-018 or a new one) and a test names it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
