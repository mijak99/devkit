---
id: TASK-21
title: serve does not lock the devkit binary
status: To Do
assignee: []
created_date: '2026-11-13T07:36:00Z'
updated_date: '2026-11-13T07:37:00Z'
labels:
  - fix
milestone: m-1
dependencies:
  - TASK-11
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On Windows a running executable cannot be overwritten. While devkit serve runs, the binary it started from cannot be rebuilt (cargo build/run in this repo fails to link) or upgraded (cargo install, a package manager, a release download). Users must be able to keep serve running while agents and scripts use the CLI, including a newer build of it.
Proposed: on Windows, serve copies its executable to a per-run file in the temp directory, runs the server from that copy with the same arguments and console (so Ctrl+C reaches it), waits, removes the copy and exits with its code. The CLI is unaffected. Other platforms replace running binaries already. Settle in an ADR; alternatives are a separate CARGO_TARGET_DIR for agents (fixes this repo only) or a server that outlives its binary some other way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 While serve runs, the binary it was started from can be rebuilt and replaced, and the new CLI runs alongside it
- [ ] #2 Ctrl+C stops serve and the temporary copy is removed; the exit code is the server's
- [ ] #3 A test replaces the binary file while serve runs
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
Dropped: only replacing the binary is blocked, never running the CLI beside serve. In development that is acceptable (build ticket commands into another target directory while serve runs); users stop serve to upgrade.
<!-- SECTION:NOTES:END -->
