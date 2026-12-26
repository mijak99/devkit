---
id: TASK-110
title: 'TUI: check findings, matrix and renumber'
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T21:17:00Z'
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
- [x] #1 A view lists the findings of check and opens the item of a finding
- [x] #2 The matrix between two item kinds can be shown
- [x] #3 An item can be renumbered, and references left unchanged are listed
- [x] #4 The files get the same content as the same operation in the other UIs, and are committed as auto_commit directs
- [x] #5 The spec is updated and a test names the requirement
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 cargo test passes
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spec required, and a UX design. Needs the core operation from the renumber commit ticket. Ambiguity high, impact low, easy to reverse, UI impact new.

UX design drafted in docs/design/repository-check-ux.md, not committed. Waiting for the user's approval before the spec and the build (flow-deliver Gate B).

Implemented in e21045b. Built after docs/design/repository-check-ux.md, which the user approved. Commits aee4299 and e21045b. The independent review of aee4299 found four blockers (an open ticket that comes to share its ID was edited in the wrong file, the new ID and line numbers were cut off on narrow screens, the matrix cursor jumped) and five should-fix; all fixed, with tests. The re-review found nothing left in these fixes. Not tried by hand in a real terminal.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
View 4 of the terminal UI lists the check findings and the matrix, opens the item behind a row, and renumbers an item after showing what will change (TUI-017). The web names the file of an item that shares its ID in search results and releases too.
<!-- SECTION:FINAL_SUMMARY:END -->
