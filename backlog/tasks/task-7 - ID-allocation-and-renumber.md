---
id: TASK-7
title: ID allocation and renumber
status: To Do
assignee: []
created_date: '2026-11-12 15:40'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-2
  - TASK-4
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
next for tickets, ADRs and requirement codes, counting worktrees and archived items; renumber with reference rewriting across systems.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 next counts IDs in other worktrees and archived items (ID-001)
- [ ] #2 An archived highest ID is not handed out again (ID-002)
- [ ] #3 The ID-003 collision scenario passes end to end
- [ ] #4 renumber writes the old and new ID into the ticket notes and leaves commits untouched (ID-004)
- [ ] #5 renumber is all-or-nothing: an injected failure leaves every file unchanged
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: ID-001..004
Risk: ambiguity low, impact low, reversibility easy, UI none
<!-- SECTION:NOTES:END -->
