---
capability: Command line
code: CLI
---
# Command line

Purpose: the ticket commands the flow skills and people use, with output for both.

## Requirements

### CLI-001: Ticket commands
Ticket: TASK-3 · Status: approved
devkit SHALL provide `task create`, `task <id>` (view), `task list` and `task edit`, accepting Backlog.md's flags for the operations the flow skills use: status (`-s`), labels (`-l`), plan (`--plan`), notes (`--append-notes`, `--notes`), final summary (`--final-summary`), acceptance criteria (`--ac`, `--check-ac`), assignee (`-a`), milestone and dependencies.

### CLI-002: Append never overwrites
Ticket: TASK-3 · Status: approved
`--append-notes` SHALL add to existing implementation notes and SHALL NOT remove or alter earlier notes.

### CLI-003: Machine output
Ticket: TASK-3 · Status: approved
Every read command SHALL support `--plain` (stable text) and `--json` (a documented, versioned schema).

### CLI-004: Errors
Ticket: TASK-3 · Status: approved
A failed command SHALL exit non-zero and state what failed and which file or ID was involved. It SHALL leave every file unchanged.

### CLI-005: Speed
Ticket: TASK-3 · Status: approved
`task list` over 5,000 tickets SHALL complete in under 50 ms when the index is current.

### CLI-006: MCP adapter
Status: future
The CLI's operations SHALL be available as an MCP server for agents without a shell.
