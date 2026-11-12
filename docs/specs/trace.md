---
capability: Traceability
code: TRACE
---
# Traceability

Purpose: answer "what is connected to this" and "what covers that" across the whole graph.

## Requirements

### TRACE-001: Item trace
Ticket: TASK-5 · Status: approved
`trace <ref>` SHALL list the item's incoming and outgoing relations, following them transitively up to `--depth` (default 1), across systems.

### TRACE-002: Matrix
Ticket: TASK-5 · Status: approved
`matrix <from-kind> <to-kind>` SHALL list every item of the source kind with every item of the target kind reachable from it, and the path between them. Source items with no reachable target SHALL be listed as gaps. `future` requirements SHALL be left out unless `--future` is given.

#### Scenario: Requirement without test
- GIVEN a requirement with no `verifies` relation
- WHEN `matrix requirement test` runs
- THEN that requirement is listed with no test and is counted as a gap

### TRACE-003: Output formats
Ticket: TASK-5 · Status: approved
`trace` and `matrix` SHALL output plain text, markdown tables and JSON.
