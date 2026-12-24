---
id: TASK-38
title: init should add .devkit/ to an existing .gitignore
status: Done
assignee: []
created_date: '2026-11-14T22:59:00Z'
updated_date: '2026-11-16T08:00:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit keeps its index cache in .devkit/, which should not be committed. When init runs in a folder that has a .gitignore, it should add .devkit/ to it unless an entry already covers it. Without a .gitignore, init does not create one. Running init again changes nothing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 init appends .devkit/ to an existing .gitignore
- [x] #2 An existing entry for .devkit (with or without a trailing slash) is not duplicated
- [x] #3 init does not create a .gitignore
- [x] #4 Other lines in .gitignore are left unchanged
- [x] #5 Running init twice changes nothing the second time
- [x] #6 docs/specs/agents.md and docs/design/cli.md describe the behaviour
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
init appends .devkit/ to an existing .gitignore after the devkit.toml step and reports '.gitignore: updated|unchanged'; with no .gitignore it prints nothing and creates nothing. An entry counts as covering the folder when a trimmed line is .devkit or .devkit/, with or without a leading slash; wildcard patterns that happen to match are not detected, so a duplicate line is possible then. Spec AGENT-006 added; design cli.md updated.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit init adds .devkit/ to an existing .gitignore, never duplicates it and never creates the file. Covered by AGENT-006, a unit test of the line logic and a CLI test; fmt, clippy, tests and devkit check pass (one earlier SYS-003 warning).
<!-- SECTION:FINAL_SUMMARY:END -->
