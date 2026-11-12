---
id: TASK-3
title: Ticket CLI for the flow skills
status: To Do
assignee: []
created_date: '2026-11-12 15:40'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-1
  - TASK-2
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Implement task create, view, list and edit with the Backlog.md flags the flow skills use, --plain and --json output, system scoping, and error handling.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every backlog command used in ai-skills/flow/skills runs unchanged against devkit with only the binary name changed (CLI-001)
- [ ] #2 --append-notes keeps earlier notes intact, covered by a test (CLI-002)
- [ ] #3 --json output validates against a schema file in the repository (CLI-003)
- [ ] #4 A failing edit leaves the file byte-identical and exits non-zero (CLI-004)
- [ ] #5 Benchmark: task list over 5,000 generated tickets under 50 ms with a warm index (CLI-005)
- [ ] #6 --system, working-directory and all-systems scoping behave as SYS-005 states
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: CLI-001..005, SYS-005
Risk: ambiguity low, impact low, reversibility easy, UI none
<!-- SECTION:NOTES:END -->
