---
id: TASK-60
title: 'task edit: remove an acceptance criterion'
status: In Progress
assignee: []
created_date: '2026-11-23T15:16:00Z'
updated_date: '2026-11-23T15:16:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
task edit can add (--ac), check and uncheck acceptance criteria but not delete one; a mistaken or obsolete criterion cannot be removed through the CLI. Add --remove-ac n (comma-separated or repeated) in devkit-core's ticket edit so every UI can use it; remaining criteria are renumbered.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 task edit --remove-ac n deletes criterion n and renumbers the criteria after it
- [ ] #2 Several --remove-ac numbers refer to the numbering before the edit
- [ ] #3 An unknown number is an error and nothing is written
- [ ] #4 Spec CLI-011 and the CLI design describe it, and tests name CLI-011
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
