---
id: TASK-9
title: Releases
status: To Do
assignee: []
created_date: '2026-11-12 15:40'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-8
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Tag patterns per system, planned content from milestones, shipped content from commits in the tag range, notes, diff, and reading composite release files.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 release notes groups shipped tickets by class label with their requirements (RLS-004)
- [ ] #2 release diff lists planned-not-shipped and shipped-not-planned (RLS-005)
- [ ] #3 Only commits touching the system's paths count towards its release (RLS-003)
- [ ] #4 A composite release file is displayed and never validated (RLS-006)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: RLS-001..006
Risk: ambiguity low, impact low, reversibility easy, UI none
<!-- SECTION:NOTES:END -->
