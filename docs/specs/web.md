---
capability: Web UI
code: WEB
---
# Web UI

Purpose: a local browser interface for planning and browsing, with the same semantics as the CLI.

## Requirements

### WEB-001: Local server
Status: approved
`serve` SHALL start the web UI from the same binary on a local port, with no other runtime required.

### WEB-002: Board
Status: approved
The board SHALL show tickets in one column per configured status. Moving a ticket to another column SHALL change only its status and remove its ordinal, so it takes its place there by priority and ID. Moving it within a column SHALL change its order, writing the moved ticket and only those other tickets whose ordinal must change for the new order to hold.

#### Scenario: First reorder in a column without ordinals
- GIVEN a column whose tickets have no ordinal
- WHEN a ticket is moved to the top of it
- THEN only that ticket's file is written

#### Scenario: Drop that keeps the order
- GIVEN a ticket in a column
- WHEN it is dropped where it already is
- THEN no file is written

### WEB-003: Create and edit tickets
Status: approved
A user SHALL be able to create a ticket, edit every field the CLI can edit, including acceptance criteria, labels, milestone and relations, and archive and unarchive it (CLI-007).

### WEB-004: Same writes as the CLI
Status: approved
An edit made in the web UI SHALL produce the same file content as the equivalent CLI command.

### WEB-005: Changes on disk
Status: approved
Changes to files made outside the web UI SHALL appear in open views without a reload. Saving an item whose file changed after it was opened SHALL be refused, with the current version shown.

### WEB-006: Search and filter
Status: approved
A user SHALL be able to search the text of tickets, requirements, ADRs and design documents, and filter tickets by status, label, milestone, assignee and priority.

### WEB-007: System filter
Status: approved
Every view SHALL be filterable to one system, several systems or all systems, and SHALL show each item's system.

### WEB-008: Item pages
Status: approved
Each item SHALL have a page showing its content and its relations in both directions, each relation leading to the related item's page.

### WEB-009: Configuration
Status: approved
A user SHALL be able to view and edit statuses, labels, milestones, systems, relation types and tag patterns. A change that would leave the configuration invalid SHALL be refused with the reason. A change is invalid when the edited file would not load, or when it would change what existing files mean: a status, label or milestone that an active or completed ticket uses is removed, a relation type or name that a relation uses is removed, or an existing item would belong to another system.

#### Scenario: Removing a status in use
- GIVEN a ticket with status `Review`
- WHEN `Review` is removed from the statuses
- THEN the change is refused, naming the ticket, and no file is written

#### Scenario: Duplicate system path
- GIVEN a system with path `worker`
- WHEN another system is given the path `./worker`
- THEN the change is refused, naming both systems
