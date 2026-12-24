---
capability: Relations
code: LINK
---
# Relations

Purpose: typed, directed links between items, navigable in both directions.

## Requirements

### LINK-001: Configurable types
Status: approved
Relation types SHALL be definable in `devkit.toml`, each with a name, a reverse name and the item kinds allowed at each end. A configured type SHALL be added to the default types; one with a default type's name SHALL replace that default.

### LINK-002: Default types
Status: approved
devkit SHALL provide:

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
| changes | changed by | ticket → requirement, ADR, design document |
| covers | covered by | ADR, design document → requirement |
| cites | cited by | design document → ADR |

### LINK-003: Ticket relations
Status: approved
Backlog.md's `dependencies` SHALL be read and written as `blocked by` and `parent_task_id` as `parent`, for references within the system. Every other ticket relation, and every cross-system ticket relation, SHALL be stored in a `relations:` frontmatter list of `<type> <ref>` entries.

### LINK-004: Document relations
Status: approved
Requirements, ADRs and design documents SHALL declare relations as header lines directly under their heading, holding comma-separated references: `Refines:`, `Uses:` and `Supersedes:` for those types, `Specs:` for `covers`, and a line named after any other type or reverse name for that relation. A capability code as a reference SHALL stand for every requirement of that capability.

#### Scenario: Design document covering a capability
- GIVEN a design document with the header line `Specs: STORE, CLI-001`
- WHEN the workspace is read
- THEN the document covers every `STORE` requirement and `CLI-001`

### LINK-005: Test references
Status: approved
A requirement ID appearing in a file matched by a system's `tests` paths SHALL create a `verifies` relation from that test file to the requirement. `tests` SHALL be a list of paths relative to the system's path, where `*` matches within one path segment and `**` across segments, and a matched folder includes every file below it, but a `**` SHALL NOT descend into a folder named `.git`, `.devkit`, `node_modules` or `target`, at any depth, unless the pattern spells out the folder's path (`node_modules/**/*.test.ts`); unset, it SHALL be `["tests"]`.

### LINK-007: Links to ADRs
Status: approved
An inline Markdown link in a design document to an ADR's file SHALL create one `cites` relation from the document to that ADR, however many links there are and even when a header line names it too. The ADR is the one whose file the link names, in any system. Links in code SHALL NOT count. A link to a file that would be an ADR (`NNNN-title.md` directly in a system's ADR folder) and does not exist SHALL be a dangling reference (CHECK-002).

#### Scenario: Design documents resting on a decision
- GIVEN a design document holding `[ADR 0007](../adr/0007-storage.md)`
- WHEN `trace 0007` runs
- THEN the document is listed as `cited by`

### LINK-006: Both directions
Status: approved
Every relation SHALL be queryable from either end, shown with its name from the source and its reverse name from the target.
