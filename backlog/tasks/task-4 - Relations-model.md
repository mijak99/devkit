---
id: TASK-4
title: Relations model
status: Done
assignee: []
created_date: '2026-11-12 15:40'
updated_date: '2026-11-13T18:55:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-2
priority: medium
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Relation types from configuration with defaults; collect relations from ticket frontmatter (dependencies, parent_task_id, relations:), document header lines, and test files under configured test paths.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Default relation table applies when devkit.toml defines none (LINK-002)
- [x] #2 A configured custom type with a reverse name is collected and queryable from both ends (LINK-001, LINK-006)
- [x] #3 Local blockers round-trip through dependencies; a cross-system blocker is written to relations: (LINK-003)
- [x] #4 Refines/Uses/Supersedes/Specs header lines produce relations (LINK-004)
- [x] #5 A requirement ID in a test file creates a verifies relation (LINK-005)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: LINK-001..006
Risk: ambiguity low, impact low, reversibility easy, UI none

Gate A decisions (user): Specs: lines create a new default type covers / covered by (ADR, design -> requirement), and a capability code stands for all its requirements; Ticket dropped from AC #4 (TASK-17 removes Ticket: lines); tests are per-system globs, default [tests], this repo crates/*/tests/*.rs; configured relation types add to the defaults, same name replaces. Spec LINK-001/002/004/005 rewritten accordingly.
Header lines are generic: any Key: directly under a requirement heading or document title that names a type or reverse name declares that relation, so custom types work in documents too.
Test files are Kind::Test items (ID = path). Kind constraints of types are recorded, not enforced (check, TASK-6). Unresolved references are kept as End::Missing for check.
CLI: --dep writes through relations::set_blockers; cross-system blockers go to relations:.
Probe on this repo: 115 items, 166 relations (125 covers, 21 verifies, 20 blocks), no problems, no missing references; 50 approved requirements have no test, all for unbuilt capabilities.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Relation types (defaults plus [[relation]] config, new covers type), collected from ticket dependencies/parent_task_id/relations:, header lines under requirement headings and document titles, and requirement IDs in files matched by per-system tests globs; queryable from both ends via Workspace::links. --dep splits local and cross-system blockers. Tests cover LINK-001..006.
<!-- SECTION:FINAL_SUMMARY:END -->
