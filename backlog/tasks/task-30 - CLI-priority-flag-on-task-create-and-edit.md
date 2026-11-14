---
id: TASK-30
title: 'CLI: priority flag on task create and edit'
status: To Do
assignee: []
created_date: '2026-11-14T19:48:00Z'
updated_date: '2026-11-14T19:48:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
task create and task edit have no priority flag, so a ticket's priority can only be set by editing the file. Backlog.md has --priority (high, medium, low). Add it to both commands, then make the priority a field in the web ticket reader (docs/design/web-workspace-ux.md shows it read-only for this reason). The web edit must write the same file content as the CLI (WEB-004).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 task create and task edit take --priority high|medium|low, writing the same file content as Backlog.md's flag
- [ ] #2 An unknown priority is an error and nothing is written; an empty value clears it
- [ ] #3 The web ticket reader edits priority and saves it through the same code
- [ ] #4 The CLI spec and design, web-workspace-ux.md and the golden-data tests are updated
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
