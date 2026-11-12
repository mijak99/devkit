---
capability: Commits
code: GIT
---
# Commits

Purpose: link commits to tickets, requirements and ADRs.

## Requirements

### GIT-001: Trailers
Ticket: TASK-8 · Status: approved
devkit SHALL read the trailers `Task:`, `Req:` and `ADR:`, each holding one or more comma-separated references, as `implements` relations from the commit.

### GIT-002: System of a commit
Ticket: TASK-8 · Status: approved
Unqualified trailer references SHALL resolve in the system whose path contains the commit's changed files. A commit changing files in more than one system SHALL use qualified references.

### GIT-003: Commit-message hook
Ticket: TASK-8 · Status: approved
`hook commit-msg <file>` SHALL reject a message whose trailers do not resolve or that breaks GIT-002, and `hook install` SHALL install it.

### GIT-004: Earlier formats
Ticket: TASK-8 · Status: approved
References written in the commit subject as `[TASK-n]` and `[CAP-NNN]` SHALL be read as trailers are.
