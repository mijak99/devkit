---
id: TASK-13
title: Web configuration UI
status: To Do
assignee: []
created_date: '2026-11-12 15:40'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-11
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Edit statuses, labels, milestones, systems, relation types and tag patterns through core validation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each listed setting can be viewed and changed (WEB-009)
- [ ] #2 An invalid change (e.g. removing a status in use, duplicate system path) is refused with the reason (WEB-009)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: WEB-009
Risk: ambiguity low, impact low, reversibility easy, UI new
<!-- SECTION:NOTES:END -->
