---
id: TASK-2
title: Systems configuration and item discovery
status: To Do
assignee: []
created_date: '2026-11-12 15:40'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-1
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read devkit.toml, resolve systems by path (deepest wins), and discover each system's tickets, specs (requirements by heading), ADRs and design docs. Resolve unqualified and system-qualified references.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A repository with one root system and one with nested worker/ and frontend/ systems both load; each item reports its owning system (SYS-002)
- [ ] #2 An undeclared folder with a backlog/ is ignored (SYS-001)
- [ ] #3 Unqualified and `system:ID` references resolve as in the SYS-004 scenario
- [ ] #4 Backlog.md decisions/ files are not loaded as items (STORE-005)
- [ ] #5 Requirement status is parsed as approved or future (STORE-006)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: SYS-001..004, STORE-005..006
Risk: ambiguity low, impact low, reversibility easy, UI none
<!-- SECTION:NOTES:END -->
