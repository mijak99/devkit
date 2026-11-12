---
capability: Storage
code: STORE
---
# Storage

Purpose: where each item lives on disk and how devkit reads and writes it without disturbing other tools.

## Requirements

### STORE-001: Backlog.md ticket layout
Status: approved
Each system's tickets, drafts, milestones and archived or completed tickets SHALL be read from and written to the Backlog.md layout under that system's `backlog/` folder, including Backlog.md's `config.yml`.

### STORE-002: Lossless round trip
Status: approved
Reading an item and writing it back without changes SHALL produce a byte-identical file.

#### Scenario: Unchanged ticket
- GIVEN any ticket file produced by Backlog.md
- WHEN devkit parses it and serialises it with no edits
- THEN the output equals the input byte for byte

### STORE-003: Unknown content preserved
Status: approved
devkit SHALL preserve frontmatter keys, body sections and marker blocks it does not interpret, in their original order, on every write.

### STORE-004: Minimal edits
Status: approved
An edit to one field or section SHALL change only the bytes of that field or section.

### STORE-005: Document locations
Status: approved
Within a system, specs SHALL be read from `docs/specs/`, ADRs from `docs/adr/` and design documents from `docs/design/`, relative to the system's path. Backlog.md's `decisions/` folder SHALL NOT be an item source.

### STORE-006: Requirement status
Status: approved
A requirement's status SHALL be `approved` (in the current approved scope) or `future` (context for later scopes, not committed).

### STORE-007: Configurable locations
Status: approved
A system MAY set, in `devkit.toml`, the folder of its Backlog.md files and the folders of its specs, ADRs and design documents, each relative to the system's path and inside the repository; a location MAY lie outside the system's own folder. A location left unset SHALL default to the location in STORE-001 and STORE-005.
