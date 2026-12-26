---
id: TASK-110
title: 'TUI: check findings, matrix and renumber'
status: In Progress
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T20:45:00Z'
labels:
  - feat
dependencies:
  - TASK-101
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
These are only on the CLI, but are part of keeping a repository's contents right (ADR 0033).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A view lists the findings of check and opens the item of a finding
- [ ] #2 The matrix between two item kinds can be shown
- [ ] #3 An item can be renumbered, and references left unchanged are listed
- [ ] #4 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [ ] #5 The spec is updated and a test names the requirement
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
Spec required, and a UX design. Needs the core operation from the renumber commit ticket. Ambiguity high, impact low, easy to reverse, UI impact new.

UX design drafted in docs/design/repository-check-ux.md, not committed. Waiting for the user's approval before the spec and the build (flow-deliver Gate B).
<!-- SECTION:NOTES:END -->
