---
capability: Releases
code: REL
---
# Releases

Purpose: what a system intends to ship, what it shipped, and the difference.

## Requirements

### REL-001: Release tags
Ticket: TASK-9 · Status: active
Each system's release tags SHALL follow the `tag` pattern declared for it in `devkit.toml` (e.g. `worker/v{version}`).

### REL-002: Planned content
Ticket: TASK-9 · Status: active
A release's planned content SHALL be the tickets assigned to the milestone with the release's name.

### REL-003: Shipped content
Ticket: TASK-9 · Status: active
A release's shipped content SHALL be the commits between the previous release tag and the release tag (or `HEAD`) that change files in the system, and the tickets and requirements their references name.

### REL-004: Release notes
Ticket: TASK-9 · Status: active
`release notes <system> <version>` SHALL list the shipped tickets grouped by class label, with the requirements each one added or changed.

### REL-005: Planned versus shipped
Ticket: TASK-9 · Status: active
`release diff <system> <version>` SHALL list planned tickets not shipped and shipped tickets not planned.

### REL-006: Composite releases
Ticket: TASK-9 · Status: active
A system MAY define a release as a file in its `releases/` folder listing `system = version` pairs. devkit SHALL read and display such files and SHALL NOT validate compatibility between the listed versions.
