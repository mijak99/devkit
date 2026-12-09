---
id: TASK-69
title: Close achieved milestones from Planning
status: In Progress
assignee: []
created_date: '2026-11-29T18:35:00Z'
updated_date: '2026-12-09T19:02:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Closing a milestone is its own planning action, unrelated to releases.

Agreed behaviour:
- Planning marks a milestone All done when it has at least one ticket and all its tickets are Done, and offers Close. devkit never closes one by itself.
- Closing moves the milestone file to backlog/archive/milestones; its tickets keep their milestone value.
- To close with unfinished tickets, they are first moved to another milestone or cleared.
- Closed milestones are hidden from Planning by default; misspelled or unknown milestone values still get a column (WEB-011).
- Archiving a milestone is allowed when all tickets naming it are Done (WEB-009 refuses it while completed tickets name it); it stays refused with unfinished ones, and the rename protection stays.
- No CLI command until needed.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
