---
capability: Identifiers
code: IDS
---
# Identifiers

Purpose: allocate readable IDs and repair collisions that branching produces.

## Requirements

### IDS-001: Allocation
Ticket: TASK-7 · Status: active
`next task|adr|req <CAP>` SHALL return the lowest number above every ID of that kind in the system, counting the working tree, other worktrees of the repository and archived items.

### IDS-002: No reuse
Ticket: TASK-7 · Status: active
An ID SHALL NOT be allocated again after its item is archived, completed, retired or deleted while its number is still the highest ever used.

### IDS-003: Renumber
Ticket: TASK-7 · Status: active
`renumber <ref>` SHALL give the named item the next free ID and rewrite every reference to it, in every system, in one operation. With two items sharing the ID, the file to renumber SHALL be given explicitly.

#### Scenario: Collision after merge
- GIVEN two branches each created a ticket with the same ID, and both are merged
- WHEN `renumber` runs on that ID, naming one of the two files
- THEN that ticket gets the next free ID, references to it are rewritten, and the other ticket and its references are unchanged

### IDS-004: Commit history untouched
Ticket: TASK-7 · Status: active
`renumber` SHALL NOT rewrite commits. It SHALL record the old and new ID in the renumbered ticket's notes so trailers in earlier commits still resolve.
