---
capability: Relations
code: LINK
---
# Relations

Purpose: typed, directed links between items, navigable in both directions.

## Requirements

### LINK-001: Configurable types
Ticket: TASK-4 · Status: approved
Relation types SHALL be defined in `devkit.toml`, each with a name, a reverse name and the item kinds allowed at each end.

### LINK-002: Default types
Ticket: TASK-4 · Status: approved
Without configuration, devkit SHALL provide:

| Relation | Reverse | From → To |
|---|---|---|
| blocks | blocked by | ticket → ticket |
| parent | child | ticket → ticket |
| relates | relates | any → any |
| refines | refined by | requirement → requirement |
| uses | used by | requirement → requirement |
| supersedes | superseded by | ADR → ADR |
| implements | implemented by | commit → ticket, requirement |
| verifies | verified by | test → requirement |

### LINK-003: Ticket relations
Ticket: TASK-4 · Status: approved
Backlog.md's `dependencies` SHALL be read and written as `blocked by` and `parent_task_id` as `parent`, for references within the system. Every other ticket relation, and every cross-system ticket relation, SHALL be stored in a `relations:` frontmatter list of `<type> <ref>` entries.

### LINK-004: Document relations
Ticket: TASK-4 · Status: approved
Requirements, ADRs and design documents SHALL declare relations as header lines (`Refines:`, `Uses:`, `Supersedes:`, `Specs:`, `Ticket:`, `Tickets:`) holding comma-separated references.

### LINK-005: Test references
Ticket: TASK-4 · Status: approved
A requirement ID appearing in a file under a system's configured test paths SHALL create a `verifies` relation from that test file to the requirement.

### LINK-006: Both directions
Ticket: TASK-4 · Status: approved
Every relation SHALL be queryable from either end, shown with its name from the source and its reverse name from the target.
