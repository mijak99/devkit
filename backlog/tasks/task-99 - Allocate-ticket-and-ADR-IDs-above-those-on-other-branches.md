---
id: TASK-99
title: Allocate ticket and ADR IDs above those on other branches
status: In Progress
assignee: []
created_date: '2026-12-26T17:42:00Z'
updated_date: '2026-12-26T17:45:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two branches can each create a ticket or ADR with the same number, because allocation reads only the working tree (ADR 0012, IDS-001). check finds the duplicate after the merge (CHECK-003), but by then references to the shared ID cannot be told apart and renumber leaves them for the user. This gets common with several contributors.

Allocate above the highest ticket or ADR number in the working tree, local branches and remote-tracking branches. The numbers are in the file names, so git ls-tree is enough. Never fetch. Outside a Git repository, use the files only.

With that, a collision can be repaired on the branch before merging: only one item has the ID there, so every reference is rewritten, and the new number is free on the other branches too.

Not covered: requirement IDs, which need a content search across refs; two people allocating before either has pushed or the other has fetched, which check and renumber still handle.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 task create, next task and next adr return a number above the highest in the working tree, local branches and remote-tracking branches, completed and archived tickets included
- [ ] #2 Allocation never uses the network, and works from the files alone outside a Git repository
- [ ] #3 renumber uses the same allocation: on a branch whose ticket or ADR number is also taken on main, it gives a number free on both and rewrites every reference without --rewrite
- [ ] #4 An ADR supersedes ADR 0012, and IDS-001 and docs/design/ids.md describe the new allocation
- [ ] #5 The docs tell teams to renumber on the branch before merging and to run devkit check in CI on the merge result with branches up to date
- [ ] #6 The added time of task create is measured on a repository with many branches and recorded in the ticket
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
Triage: feat, spec required (change IDS-001; IDS-003 uses the same allocation). Needs an ADR superseding 0012.
Risk: ambiguity low, impact radius high (every ticket and ADR creation), reversibility easy, UI impact none.
Open for design: TASK-35 decided that check_active_branches, active_branch_days and remote_operations are unsupported. Decide whether check_active_branches switches this on or off, after checking its semantics in Backlog.md, and update TASK-35 if so.
<!-- SECTION:NOTES:END -->
