---
capability: Consistency check
code: CHECK
---
# Consistency check

Purpose: make flow's rules and the graph's integrity machine-checkable, locally and in CI.

## Requirements

### CHECK-001: Report and exit status
Status: approved
`check` SHALL report each finding with rule, severity (error or warning), file and line, and SHALL exit non-zero when any error is found.

### CHECK-002: Dangling references
Status: approved
A reference to an item that does not exist SHALL be an error.

### CHECK-003: Duplicate IDs
Status: approved
Two items of the same kind with the same ID in one system SHALL be an error naming both files.

### CHECK-004: Accepted ADRs are immutable
Status: approved
A change to an ADR after the commit that set it to `Accepted`, other than setting `Status: Superseded by NNNN` or a change made by a migration commit (MIGR-004), SHALL be an error. Uncommitted changes count. A difference in line endings alone is not a change. Changes in commits up to the revision named by `adr_baseline` in the `[check]` section of `devkit.toml` SHALL NOT be reported; an ADR accepted at that revision counts as accepted there.

### CHECK-005: Supersession consistency
Status: approved
An ADR with `Supersedes: NNNN` whose target does not read `Superseded by` it, or the reverse, SHALL be an error.

### CHECK-006: End-state prose
Status: approved
Specs and design documents containing change wording or ticket IDs SHALL produce a warning per line. The wording is the list `end_state_words` in the `[check]` section of `devkit.toml`, by default `previously`, `used to`, `no longer`, `now`, `replaces`, `before this change`, matched as whole words regardless of case. Fenced code and inline code are not prose and SHALL NOT be checked.

### CHECK-007: Unverified requirements
Status: approved
An `approved` requirement with no `verifies` relation SHALL produce a warning. `future` requirements SHALL NOT be reported.

### CHECK-008: Commit references
Status: approved
With `--since <rev>`, each commit after `rev` without a `Task:` trailer, or with a trailer that does not resolve, SHALL be an error.

### CHECK-009: Ticket hand-over
Status: approved
A ticket in status `Review` or `Done` with no final summary or with unchecked acceptance criteria SHALL be an error.

### CHECK-010: Outdated file shapes
Status: approved
A file matching the shape of an older schema SHALL be an error that names the migration that updates it.

### CHECK-011: Requirement status values
Status: approved
A requirement with a status other than `approved` or `future` SHALL be an error.
