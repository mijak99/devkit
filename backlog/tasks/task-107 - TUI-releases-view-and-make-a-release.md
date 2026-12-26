---
id: TASK-107
title: 'TUI: releases view, and make a release'
status: In Progress
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T20:24:00Z'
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
- [ ] #1 A view lists releases, with notes and unreleased changes
- [ ] #2 The spec is updated and a test names the requirement
- [ ] #3 A release can be made after a confirmation, with the same result as release create
- [ ] #4 Composite releases are shown as release show gives them (REL-006); there is no command that makes one
- [ ] #5 A planned release's goal, version and draft notes can be edited, from Planning with e too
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
Spec required, and a UX design. Ambiguity high, impact low, a pushed tag is hard to reverse, UI impact new.

Corrected with TASK-108: composite releases are hand-written files that devkit only shows.

UX design drafted in docs/design/tui-views-ux.md, not committed. Waiting for the user's approval before the spec and the build (flow-deliver Gate B).
<!-- SECTION:NOTES:END -->
