---
capability: Systems
code: SYS
---
# Systems

Purpose: one repository holds one or more systems; each owns its items, and all systems are treated alike.

## Requirements

### SYS-001: Explicit declaration
Ticket: TASK-2 · Status: approved
Systems SHALL be declared in `devkit.toml` at the repository root, each with a unique `name` and a `path`. A folder not declared as a system SHALL NOT be treated as one.

### SYS-002: Ownership
Ticket: TASK-2 · Status: approved
Every ticket, requirement, ADR, design document and release SHALL belong to exactly one system: the system whose path contains its file. Where paths nest, the deepest declared path wins.

### SYS-003: Uniform systems
Ticket: TASK-2 · Status: approved
All systems SHALL have the same capabilities and rules. A relationship between systems SHALL exist only as relations between their items.

### SYS-004: Scoped IDs
Ticket: TASK-2 · Status: approved
Item IDs SHALL be unique within a system. A reference written as `ID` SHALL resolve within the referring item's system; a reference to another system SHALL be written `system:ID`.

#### Scenario: Cross-system reference
- GIVEN systems `worker` and `frontend`, each with a requirement of the same ID
- WHEN a `frontend` requirement references that ID qualified with `worker:`
- THEN it resolves to the `worker` requirement, and the unqualified ID in `frontend` resolves to the `frontend` one

### SYS-005: Command scope
Ticket: TASK-3 · Status: approved
A command SHALL act on the system named by `--system`, otherwise on the system containing the working directory, otherwise on all systems for read commands. A write command with no resolvable system SHALL fail with a message listing the systems.
