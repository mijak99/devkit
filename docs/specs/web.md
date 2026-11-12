---
capability: Web UI
code: WEB
---
# Web UI

Purpose: a local browser interface for planning and browsing, with the same semantics as the CLI.

## Requirements

### WEB-001: Local server
Ticket: TASK-11 · Status: approved
`serve` SHALL start the web UI from the same binary on a local port, with no other runtime required.

### WEB-002: Board
Ticket: TASK-11 · Status: approved
The board SHALL show tickets in one column per configured status. Moving a ticket to another column SHALL change its status; moving it within a column SHALL change its order.

### WEB-003: Create and edit tickets
Ticket: TASK-11 · Status: approved
A user SHALL be able to create a ticket and edit every field the CLI can edit, including acceptance criteria, labels, milestone and relations.

### WEB-004: Same writes as the CLI
Ticket: TASK-11 · Status: approved
An edit made in the web UI SHALL produce the same file content as the equivalent CLI command.

### WEB-005: Changes on disk
Ticket: TASK-11 · Status: approved
Changes to files made outside the web UI SHALL appear in open views without a reload. Saving an item whose file changed after it was opened SHALL be refused, with the current version shown.

### WEB-006: Search and filter
Ticket: TASK-12 · Status: approved
A user SHALL be able to search the text of tickets, requirements, ADRs and design documents, and filter tickets by status, label, milestone, assignee and priority.

### WEB-007: System filter
Ticket: TASK-12 · Status: approved
Every view SHALL be filterable to one system, several systems or all systems, and SHALL show each item's system.

### WEB-008: Item pages
Ticket: TASK-12 · Status: approved
Each item SHALL have a page showing its content and its relations in both directions, each relation leading to the related item's page.

### WEB-009: Configuration
Ticket: TASK-13 · Status: approved
A user SHALL be able to view and edit statuses, labels, milestones, systems, relation types and tag patterns. A change that would leave the configuration invalid SHALL be refused with the reason.
