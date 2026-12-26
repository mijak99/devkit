---
id: TASK-107
title: 'TUI: releases view, and make a release'
status: Review
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T20:32:00Z'
labels:
  - feat
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The terminal board cannot show or make releases (ADR 0033).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A view lists releases, with notes and unreleased changes
- [x] #2 The spec is updated and a test names the requirement
- [x] #3 A release can be made after a confirmation, with the same result as release create
- [x] #4 Composite releases are shown as release show gives them (REL-006); there is no command that makes one
- [x] #5 A planned release's goal, version and draft notes can be edited, from Planning with e too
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
Spec required, and a UX design. Ambiguity high, impact low, a pushed tag is hard to reverse, UI impact new.

Corrected with TASK-108: composite releases are hand-written files that devkit only shows.

UX design drafted in docs/design/tui-views-ux.md, not committed. Waiting for the user's approval before the spec and the build (flow-deliver Gate B).

Implemented in 3e9b57a. Independent review: two blockers (unused notes came back over newer ones; a long question was cut off) and three should-fix, all fixed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
View 3 of the terminal UI lists and opens releases, edits plans and makes a release after a question, as release create does (TUI-016).
<!-- SECTION:FINAL_SUMMARY:END -->
