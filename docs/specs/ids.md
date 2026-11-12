---
capability: Identifiers
code: IDS
---
# Identifiers

Purpose: allocate readable IDs and repair collisions that branching produces.

## Requirements

### IDS-001: Allocation
Status: approved
`next task|adr|req <CAP>` SHALL return the highest ID of that kind present in the system's files, archived and completed tickets included, plus one. Allocation SHALL NOT read git.

### IDS-002: No gap filling
Status: approved
Gaps in the numbering SHALL NOT be filled.

### IDS-003: Renumber
Status: approved
`renumber <ref>` SHALL give the named item the ID `next` returns and rewrite every reference to it, in every system, in one operation. With two items sharing the ID, the file to renumber SHALL be given explicitly.

#### Scenario: Collision after merge
- GIVEN two branches each created a ticket with the same ID, and both are merged
- WHEN `renumber` runs on that ID, naming one of the two files
- THEN that ticket gets the highest ID plus one, references to it are rewritten, and the other ticket and its references are unchanged

### IDS-004: Commit history untouched
Status: approved
`renumber` SHALL NOT rewrite commits. It SHALL record the old and new ID in the renumbered ticket's notes so trailers in earlier commits still resolve.
