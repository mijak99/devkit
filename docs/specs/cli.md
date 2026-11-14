---
capability: Command line
code: CLI
---
# Command line

Purpose: the ticket commands the flow skills and people use, with output for both.

## Requirements

### CLI-001: Ticket commands
Status: approved
devkit SHALL provide `task create`, `task <id>` (view), `task list` and `task edit`, accepting Backlog.md's flags for the operations the flow skills use: status (`-s`), labels (`-l`), plan (`--plan`), notes (`--append-notes`, `--notes`), final summary (`--final-summary`), acceptance criteria (`--ac`, `--check-ac`), assignee (`-a`), milestone, priority (`--priority high|medium|low`, any case, written lowercase as Backlog.md does) and dependencies. An unknown priority SHALL be an error with nothing written; an empty one clears it.

### CLI-002: Append never overwrites
Status: approved
`--append-notes` SHALL add to existing implementation notes and SHALL NOT remove or alter earlier notes.

### CLI-003: Machine output
Status: approved
Every read command SHALL support `--plain` (stable text) and `--json` (a documented, versioned schema, `docs/schema/v<N>.json`).

### CLI-004: Errors
Status: approved
A failed command SHALL exit non-zero and state what failed and which file or ID was involved. It SHALL leave every file unchanged.

### CLI-005: Speed
Status: approved
`task list` over 5,000 tickets SHALL complete in under 50 ms when the index is current.

### CLI-007: Archive
Status: approved
`task archive <id>` SHALL move a ticket's file to its system's `backlog/archive/tasks` and `task unarchive <id>` SHALL move it back to `backlog/tasks`, leaving the content unchanged. Tickets are archived, not deleted.

### CLI-008: Status change and board position
Status: approved
Changing a ticket's status with `task edit -s` SHALL remove its ordinal, as moving it to another column on the board does (WEB-002). Setting the status it already has SHALL leave the ordinal.

### CLI-006: MCP adapter
Status: future
The CLI's operations SHALL be available as an MCP server for agents without a shell.
