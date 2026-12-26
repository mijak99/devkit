---
capability: Identifiers
code: IDS
---
# Identifiers

Purpose: allocate readable IDs and repair collisions that branching produces.

## Requirements

### IDS-001: Allocation
Status: approved
`next task|adr|req <CAP>` SHALL return the highest ID of that kind in use in the system, plus one. IDs in the system's files are in use, archived and completed tickets included. In a Git repository, so is every ticket and ADR number committed on a local or remote-tracking branch, including one whose file was deleted. Requirement IDs are read from the files only. `task create` and `renumber` SHALL allocate the same way. Allocation SHALL NOT use the network, and outside a Git repository it SHALL read the files only.

#### Scenario: Number taken on another branch
- GIVEN the working tree's highest ticket is `TASK-5`, and a commit on another branch adds `TASK-6`
- WHEN a ticket is created
- THEN it gets `TASK-7`

#### Scenario: Collision repaired before merging
- GIVEN a branch and `main` each hold a different `TASK-6`, and `main` also holds `TASK-7`
- WHEN `renumber` for that ticket runs on the branch
- THEN the branch's ticket becomes `TASK-8` and every reference to it on the branch is rewritten

### IDS-002: No gap filling
Status: approved
Gaps in the numbering SHALL NOT be filled.

### IDS-003: Renumber
Status: approved
`renumber <ref>` SHALL give the named ticket, requirement or ADR the ID `next` returns and rewrite every reference to it, in every system, in one operation. A reference is an entry in a ticket's `dependencies`, `parent_task_id` or `relations:`, a header line naming a relation, an ADR's `Status: Superseded by`, a design document's link to an ADR's file (LINK-007), or a mention in a test file. With two items sharing the ID, the file to renumber SHALL be given explicitly; the references to the shared ID cannot be told apart, so they SHALL be left unchanged and listed with file and line, except in the files named with `--rewrite`. A link names its ADR's file, so it SHALL be rewritten even when the ID is shared.

#### Scenario: Collision after merge
- GIVEN two branches each created a ticket with the same ID, and both are merged
- WHEN `renumber` runs naming one of the two files, with `--rewrite` naming the files that refer to that ticket
- THEN that ticket gets the highest ID plus one, the references in the named files are rewritten, the other references are listed, and the other ticket is unchanged

### IDS-004: Commit history untouched
Status: approved
`renumber` SHALL NOT rewrite commits. It SHALL record the old and new ID in the renumbered ticket's notes so trailers in earlier commits still resolve.

### IDS-005: Renumber commits
Status: approved
`renumber` SHALL commit the files it wrote, and only those files, as CLI-010 commits a ticket change, with the subject `chore(backlog): renumber <OLD> to <NEW>` and, for a ticket, a `Task: <NEW>` trailer, qualified as GIT-002 says when files of several systems change. The `auto_commit` and `bypass_git_hooks` settings of the item's system SHALL decide, also when files of other systems change. When git refuses the commit the files stay written and the command SHALL print a warning and exit 0.

#### Scenario: A renumbered ticket is committed
- GIVEN `auto_commit: true`, a ticket `TASK-2` that depends on `TASK-1`, and another file staged
- WHEN `renumber TASK-1` gives it `TASK-3`
- THEN one commit holds the renamed ticket file and `TASK-2`'s file, and the other file is still staged
