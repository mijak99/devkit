---
id: TASK-10
title: Schema version and migration framework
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
Schema integer in devkit.toml, write refusal for newer repositories, ordered migrations with shape recognisers, migrate and --dry-run, and the outdated-shape check rule. Ship with one test migration to prove the mechanism.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An older binary refuses writes on a newer-schema repository and still lists tickets (SCH-002)
- [ ] #2 Running the test migration twice changes nothing the second time (SCH-003)
- [ ] #3 migrate --dry-run prints the diff and writes nothing (SCH-004)
- [ ] #4 A file in the old shape merged into a current repository is flagged by check and fixed by migrate (SCH-005, CHK-010)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: SCH-001..005, CHK-010
Risk: ambiguity low, impact low, reversibility easy, UI none
<!-- SECTION:NOTES:END -->
