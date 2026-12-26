---
id: TASK-76
title: Web milestone and settings writes are not committed when auto_commit is true
status: Review
assignee: []
created_date: '2026-12-11T17:59:00Z'
updated_date: '2026-12-26T18:14:00Z'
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
- [x] #1 Adding or closing a milestone from Planning commits exactly the files it wrote when auto_commit is true, and commits nothing when it is false
- [x] #2 Every Settings save commits the same way
- [x] #3 The commit is made in devkit-core on the path ticket and plan writes use (ADR 0023), honours bypass_git_hooks, and its message names the change
- [x] #4 A spec requirement covers it (WEB-018 or a new one) and a test names it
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
Spec: WEB-018 extended. Implemented in 3f24319. Independent review (wide): 1 blocker (in TASK-101), 4 should-fix, all fixed; re-review found one minor race on a deleted file, fixed. Decision: devkit.toml belongs to no system, so the first declared system's auto_commit decides.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Adding or closing a milestone and every settings save are committed as ticket changes are, by save operations in devkit-core that the CLI and terminal board can reuse. The page shows a warning when git refuses. Follow-up candidate: these commits have no Task: trailer, as release plans already do, so check --since reports them (CHECK-008).
<!-- SECTION:FINAL_SUMMARY:END -->
