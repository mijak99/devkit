---
capability: Consistency check
code: CHECK
---
# Consistency check

Purpose: make flow's rules and the graph's integrity machine-checkable, locally and in CI.

## Requirements

### CHECK-001: Report and exit status
Ticket: TASK-6 · Status: active
`check` SHALL report each finding with rule, severity (error or warning), file and line, and SHALL exit non-zero when any error is found.

### CHECK-002: Dangling references
Ticket: TASK-6 · Status: active
A reference to an item that does not exist SHALL be an error.

### CHECK-003: Duplicate IDs
Ticket: TASK-6 · Status: active
Two items of the same kind with the same ID in one system SHALL be an error naming both files.

### CHECK-004: Accepted ADRs are immutable
Ticket: TASK-6 · Status: active
A change to an ADR after the commit that set it to `Accepted`, other than setting `Status: Superseded by NNNN`, SHALL be an error.

### CHECK-005: Supersession consistency
Ticket: TASK-6 · Status: active
An ADR with `Supersedes: NNNN` whose target does not read `Superseded by` it, or the reverse, SHALL be an error.

### CHECK-006: End-state prose
Ticket: TASK-6 · Status: active
Specs and design documents containing change wording from a configurable list (default: previously, used to, no longer, now, replaces, before this change) or ticket IDs outside their header lines SHALL produce a warning.

### CHECK-007: Unverified requirements
Ticket: TASK-6 · Status: active
An active requirement with no `verifies` relation SHALL produce a warning.

### CHECK-008: Commit references
Ticket: TASK-6 · Status: active
With `--since <rev>`, each commit after `rev` without a `Task:` trailer, or with a trailer that does not resolve, SHALL be an error.

### CHECK-009: Ticket hand-over
Ticket: TASK-6 · Status: active
A ticket in status `Review` or `Done` with no final summary or with unchecked acceptance criteria SHALL be an error.

### CHECK-010: Outdated file shapes
Ticket: TASK-10 · Status: active
A file matching the shape of an older schema SHALL be an error that names the migration that updates it.
