---
id: TASK-5
title: Index, trace and matrix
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
SQLite index under .devkit/ with incremental refresh, petgraph queries, and the trace and matrix commands. Lift what fits from openreq's vaultgraph.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Deleting .devkit/ and rerunning any command gives identical results
- [ ] #2 trace follows relations across systems to --depth (TRACE-001)
- [ ] #3 matrix lists gaps as in the TRACE-002 scenario
- [ ] #4 trace and matrix output text, markdown and JSON (TRACE-003)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: TRACE-001..003
Risk: ambiguity low, impact low, reversibility easy, UI none
<!-- SECTION:NOTES:END -->
