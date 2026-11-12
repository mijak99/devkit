---
id: TASK-6
title: Consistency check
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
The check command with one rule per requirement, severities, file:line findings and exit status, suitable as a CI step.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each rule CHK-002..009 has a failing and a passing fixture
- [ ] #2 Exit status is non-zero only when an error-level finding exists (CHK-001)
- [ ] #3 The ADR immutability rule uses git history to find the acceptance commit (CHK-004)
- [ ] #4 The end-state word list is configurable in devkit.toml (CHK-006)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: CHK-001..009
Risk: ambiguity low, impact low, reversibility easy, UI none
<!-- SECTION:NOTES:END -->
