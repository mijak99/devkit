---
id: TASK-107
title: 'TUI: releases view, and make a release'
status: To Do
assignee: []
created_date: '2026-12-26T17:58:00Z'
updated_date: '2026-12-26T18:13:00Z'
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
- [ ] #2 A release and a composite release can be made after a confirmation
- [ ] #3 The result is the same as release create and the composite release command
- [ ] #4 The spec is updated and a test names the requirement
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
<!-- SECTION:NOTES:END -->
