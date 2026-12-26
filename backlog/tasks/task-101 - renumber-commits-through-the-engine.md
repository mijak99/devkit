---
id: TASK-101
title: renumber commits through the engine
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T18:14:00Z'
labels:
  - fix
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
renumber calls Workspace::write_all from the CLI and never commits, although auto_commit is on. Move the write into a devkit-core operation on the shared commit path (ADR 0033). TASK-76 does the same for milestone and settings writes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 renumber commits exactly the files it wrote when auto_commit is true, and nothing when it is false
- [x] #2 The write and commit are one devkit-core operation that any UI can call
- [x] #3 The spec is updated and a test names the requirement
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
Spec needed: no requirement says renumber commits. Ambiguity low, impact low, easy to reverse, UI impact none.

Spec: IDS-005. Implemented in a2b66da. Independent review (wide): one blocker, an unqualified Task: trailer when files of several systems change, which the commit-msg hook refuses. Fixed and tested.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
renumber commits exactly the files it wrote when auto_commit is on, through renumber::apply in devkit-core. The files are committed whole, so uncommitted edits already in a file it rewrites go into the same commit. Follow-up candidate: renumbering an ADR or requirement makes a commit without a Task: trailer, which check --since reports (CHECK-008).
<!-- SECTION:FINAL_SUMMARY:END -->
