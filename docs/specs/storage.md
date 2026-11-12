---
capability: Storage
code: STORE
---
# Storage

Purpose: where each item lives on disk and how devkit reads and writes it without disturbing other tools.

## Requirements

### STORE-001: Backlog.md ticket layout
Ticket: TASK-1 · Status: active
Each system's tickets, drafts, milestones and archived or completed tickets SHALL be read from and written to the Backlog.md layout under that system's `backlog/` folder, including Backlog.md's `config.yml`.

### STORE-002: Lossless round trip
Ticket: TASK-1 · Status: active
Reading an item and writing it back without changes SHALL produce a byte-identical file.

#### Scenario: Unchanged ticket
- GIVEN any ticket file produced by Backlog.md
- WHEN devkit parses it and serialises it with no edits
- THEN the output equals the input byte for byte

### STORE-003: Unknown content preserved
Ticket: TASK-1 · Status: active
devkit SHALL preserve frontmatter keys, body sections and marker blocks it does not interpret, in their original order, on every write.

### STORE-004: Minimal edits
Ticket: TASK-1 · Status: active
An edit to one field or section SHALL change only the bytes of that field or section.

### STORE-005: Document locations
Ticket: TASK-2 · Status: active
Within a system, specs SHALL be read from `docs/specs/`, ADRs from `docs/adr/` and design documents from `docs/design/`, relative to the system's path. Backlog.md's `decisions/` folder SHALL NOT be an item source.
