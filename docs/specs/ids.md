---
capability: Identifiers
code: IDS
---
# Identifiers

Purpose: allocate readable IDs and repair collisions that branching produces.

## Requirements

### IDS-001: Allocation
Ticket: TASK-7 · Status: approved
`next task|adr|req <CAP>` SHALL return the lowest number above every ID of that kind in the system, counting the working tree, other worktrees of the repository, archived items, and requirement IDs that appear in the git history of the system's specs.

### IDS-002: No reuse
Ticket: TASK-7 · Status: approved
An ID SHALL NOT be allocated again after its item is archived, completed or deleted, including requirements removed from the specs.

### IDS-003: Renumber
Ticket: TASK-7 · Status: approved
`renumber <ref>` SHALL give the named item the next free ID and rewrite every reference to it, in every system, in one operation. With two items sharing the ID, the file to renumber SHALL be given explicitly.

#### Scenario: Collision after merge
- GIVEN two branches each created a ticket with the same ID, and both are merged
- WHEN `renumber` runs on that ID, naming one of the two files
- THEN that ticket gets the next free ID, references to it are rewritten, and the other ticket and its references are unchanged

### IDS-004: Commit history untouched
Ticket: TASK-7 · Status: approved
`renumber` SHALL NOT rewrite commits. It SHALL record the old and new ID in the renumbered ticket's notes so trailers in earlier commits still resolve.
