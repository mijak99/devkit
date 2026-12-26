---
id: TASK-99
title: Allocate ticket and ADR IDs above those on other branches
status: Review
assignee: []
created_date: '2026-12-26T17:42:00Z'
updated_date: '2026-12-26T18:13:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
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
- [x] #1 task create, next task and next adr return a number above the highest in the working tree, local branches and remote-tracking branches, completed and archived tickets included
- [x] #2 Allocation never uses the network, and works from the files alone outside a Git repository
- [x] #3 renumber uses the same allocation: on a branch whose ticket or ADR number is also taken on main, it gives a number free on both and rewrites every reference without --rewrite
- [x] #4 An ADR supersedes ADR 0012, and IDS-001 and docs/design/ids.md describe the new allocation
- [x] #5 The docs tell teams to renumber on the branch before merging and to run devkit check in CI on the merge result with branches up to date
- [x] #6 The added time of task create is measured on a repository with many branches and recorded in the ticket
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
1. git.rs: added_files(dir, folders): one git log --branches --remotes --no-renames --diff-filter=A --name-only -z, literal pathspecs, GIT_NO_LAZY_FETCH=1; empty outside a repository.
2. next_ticket_id and next_id (ADR) take the highest of the items and those file names; next_ticket_id returns a Result. Callers: tickets::create, renumber::plan, devkit next.
3. Tests (IDS-001, IDS-003): number on another local branch, on a remote-tracking branch, archived there, deleted; no repository; repository without commits; renumber on a branch with main ahead.
4. README: section for teams (renumber on the branch before merging, check in CI on the merge result, branches up to date).
5. On approval: ADR 0032 Accepted, ADR 0012 Superseded by 0032. TASK-35's decision on check_active_branches stands.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat, spec required (change IDS-001; IDS-003 uses the same allocation). Needs an ADR superseding 0012.
Risk: ambiguity low, impact radius high (every ticket and ADR creation), reversibility easy, UI impact none.
Open for design: TASK-35 decided that check_active_branches, active_branch_days and remote_operations are unsupported. Decide whether check_active_branches switches this on or off, after checking its semantics in Backlog.md, and update TASK-35 if so.

Spec: IDS-001. Design: git log instead of the git ls-tree in the description. Measured on Windows, 500 branches, 20,500 commits, 1,000 tickets: git log 0.3 s, cat-file --batch 1.7 s, ls-tree per branch 1.3 s for 50 branches. devkit next task before the change: 0.04 s (warm).

Implemented in c077e67: git::added_files (one git log over the item folders), used by Workspace::next_ticket_id and renumber::next_id.

Added time of task create, Windows, release build, 500 branches, 20,500 commits, 1,000 tickets: about 0.04 s from the files alone, about 0.28 s with the branches. next task: 0.04 s before, 0.29 s after.

Review (independent, wide): two blockers fixed. Any file under the ADR folder could set the next number; the fix for that ignored branches when an item folder is the devkit root. The four should-fix findings are fixed: refused repositories and missing git are errors, log.showRoot, fetching with older Git, this measurement. The last fix (item folder at the root) has a test but was not reviewed again.

Not changed: a stray or invalid .git in a parent folder stops allocation with Git's message. Submodule and folder-case limits are in ADR 0032.

Verified in a clean clone holding only this change, as the working tree also held unrelated changes: fmt, clippy, full test suite, devkit check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
task create, next and renumber give ticket and ADR numbers above every number committed on a local or remote-tracking branch, deleted ones included. A collision can therefore be repaired with renumber on the branch before merging, with every reference rewritten. Nothing is fetched, and without a repository the files alone decide. ADR 0032 supersedes ADR 0012; the README has a section for teams.

Follow-up candidate: requirement IDs are still allocated from the working tree only.
<!-- SECTION:FINAL_SUMMARY:END -->
