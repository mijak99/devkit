---
capability: Commits
code: CMT
---
# Commits

Purpose: link commits to tickets, requirements and ADRs.

## Requirements

### CMT-001: Trailers
Ticket: TASK-8 · Status: active
devkit SHALL read the trailers `Task:`, `Req:` and `ADR:`, each holding one or more comma-separated references, as `implements` relations from the commit.

### CMT-002: System of a commit
Ticket: TASK-8 · Status: active
Unqualified trailer references SHALL resolve in the system whose path contains the commit's changed files. A commit changing files in more than one system SHALL use qualified references.

### CMT-003: Commit-message hook
Ticket: TASK-8 · Status: active
`hook commit-msg <file>` SHALL reject a message whose trailers do not resolve or that breaks CMT-002, and `hook install` SHALL install it.

### CMT-004: Earlier formats
Ticket: TASK-8 · Status: active
References written in the commit subject as `[TASK-n]` and `[CAP-NNN]` SHALL be read as trailers are.
