---
id: TASK-36
title: migrate should not commit unconditionally
status: To Do
assignee: []
created_date: '2026-11-14T22:27:00Z'
updated_date: '2026-12-27T09:37:00Z'
labels:
  - fix
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit migrate always commits what it wrote (devkit-core migrate.rs apply). A migration can go wrong, so committing should be the user's choice. Decision 2026-12-11: the system's auto_commit decides, as for every other write (ADR 0023).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 devkit migrate commits its changes only when auto_commit is true, honouring bypass_git_hooks
- [ ] #2 With auto_commit false it writes the files, commits nothing, and prints the commit message it would have used, Migration: trailer included
- [ ] #3 A dry run (--dry-run) behaves as before
- [ ] #4 Spec, design and devkit instructions describe it, and a test names the requirement
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo clippy -- -D warnings passes
- [ ] #2 cargo fmt --check passes
- [ ] #3 devkit check passes
- [ ] #4 tests selected by flow-deliver pass
<!-- DOD:END -->
