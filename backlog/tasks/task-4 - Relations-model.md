---
id: TASK-4
title: Relations model
status: To Do
assignee: []
created_date: '2026-11-12 15:40'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-2
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Relation types from configuration with defaults; collect relations from ticket frontmatter (dependencies, parent_task_id, relations:), document header lines, and test files under configured test paths.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Default relation table applies when devkit.toml defines none (LINK-002)
- [ ] #2 A configured custom type with a reverse name is collected and queryable from both ends (LINK-001, LINK-006)
- [ ] #3 Local blockers round-trip through dependencies; a cross-system blocker is written to relations: (LINK-003)
- [ ] #4 Refines/Uses/Supersedes/Specs/Ticket header lines produce relations (LINK-004)
- [ ] #5 A requirement ID in a test file creates a verifies relation (LINK-005)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: LINK-001..006
Risk: ambiguity low, impact low, reversibility easy, UI none
<!-- SECTION:NOTES:END -->
