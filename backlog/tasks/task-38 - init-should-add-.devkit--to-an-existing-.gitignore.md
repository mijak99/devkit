---
id: TASK-38
title: init should add .devkit/ to an existing .gitignore
status: To Do
assignee: []
created_date: '2026-11-14T22:59:00Z'
updated_date: '2026-11-14T22:59:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
devkit keeps its index cache in .devkit/, which should not be committed. When init runs in a folder that has a .gitignore, it should add .devkit/ to it unless an entry already covers it. Without a .gitignore, init does not create one. Running init again changes nothing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 init appends .devkit/ to an existing .gitignore
- [ ] #2 An existing entry for .devkit (with or without a trailing slash) is not duplicated
- [ ] #3 init does not create a .gitignore
- [ ] #4 Other lines in .gitignore are left unchanged
- [ ] #5 Running init twice changes nothing the second time
- [ ] #6 docs/specs/agents.md and docs/design/cli.md describe the behaviour
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
