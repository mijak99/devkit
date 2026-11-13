---
id: TASK-23
title: Web planning view for milestones and releases
status: To Do
assignee: []
created_date: '2026-11-13T19:25:00Z'
updated_date: '2026-11-13T19:25:00Z'
labels:
  - feat
dependencies:
  - TASK-13
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A separate web view for planning milestones and releases, apart from the settings page. Settings keeps only the bare milestone list (add, rename, archive); planning happens here.

The view shows each milestone's tickets and progress, lets a person assign tickets to milestones and move them between milestones, and shows a release's planned content against what shipped (REL-002, REL-003, REL-005), with its release notes (REL-004).

Scope, spec and UX design are decided when the ticket is picked up.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Milestones can be planned in their own web view: tickets assigned, moved between milestones and their progress shown
- [ ] #2 A release's planned and shipped content and its notes can be viewed in the web UI, matching `release` in the CLI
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
Raised while delivering TASK-13: planning milestones and releases is wanted as its own UI later, not as part of the settings page. Needs triage (spec and UX design) when picked up.
<!-- SECTION:NOTES:END -->
