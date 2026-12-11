---
id: TASK-43
title: task edit cannot remove an acceptance criterion
status: To Do
assignee: []
created_date: '2026-11-15T18:30:00Z'
updated_date: '2026-12-11T19:46:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
`devkit task edit` can add (`--ac`), check (`--check-ac`) and uncheck (`--uncheck-ac`) acceptance criteria but not remove one. Removing a criterion (for example when a ticket is split) means hand-editing the file and renumbering the rest, which CLAUDE.md asks us to keep to a minimum. Backlog.md has `--remove-ac` for this; devkit should take it too (and the web UI's ticket editor should offer it if it edits criteria).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `devkit task edit <id> --remove-ac <n>` removes criterion n and renumbers the remaining criteria, keeping the file in Backlog.md's format
- [ ] #2 Several numbers can be given, comma-separated or repeated, like `--check-ac`; they refer to the numbering before the edit
- [ ] #3 An unknown number is an error and nothing is written
- [ ] #4 `devkit instructions` and the README list the flag; a spec requirement with scenarios covers it, and a test names it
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
Triage: class feat. Spec required (flow:spec). Risk: ambiguity low, impact radius low, reversibility easy, UI impact none.

Duplicate of TASK-60 (Done), which added --remove-ac. Archived 2026-12-11.
<!-- SECTION:NOTES:END -->
