---
id: TASK-109
title: 'Web: check findings, matrix and renumber'
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T21:43:00Z'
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
- [x] #1 A page lists the findings of check, each linking to its item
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

Implemented in 6aac47e. The user approved docs/design/repository-check-ux.md before the build. Independent review: one blocker (only findings about duplicate IDs linked to the right one of two items) and four should-fix, all fixed. The browser test covers findings, matrix and renumbering.

The browser test is unreliable on this machine: after a82aede it still failed in 3 of 6 runs, at different timing-dependent checks. The version before this ticket (3e9b57a) also fails intermittently, 4 of 14 runs, at "an item can be removed". The cause is not found.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A Check page in the web UI lists what check finds and shows the matrix, and a ticket, requirement or ADR can be renumbered from its page or finding after a dialog says what changes (WEB-021, WEB-022).
<!-- SECTION:FINAL_SUMMARY:END -->
