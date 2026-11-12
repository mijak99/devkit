---
id: TASK-8
title: Commit trailers and hook
status: To Do
assignee: []
created_date: '2026-11-12 15:40'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-4
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read Task/Req/ADR trailers and legacy subject references from git history as implements relations; commit-msg hook and installer.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Trailers and legacy [TASK-n] subjects both yield implements relations (GIT-001, GIT-004)
- [ ] #2 Unqualified references resolve by the commit's changed paths; a multi-system commit without qualified references is rejected by the hook (GIT-002, GIT-003)
- [ ] #3 hook install writes a working commit-msg hook (GIT-003)
- [ ] #4 A commit changing a requirement, ADR or design doc yields changes relations from its Task: tickets (GIT-005)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: GIT-001..005
Risk: ambiguity low, impact low, reversibility easy, UI none
<!-- SECTION:NOTES:END -->
