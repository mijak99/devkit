---
capability: Commits
code: GIT
---
# Commits

Purpose: link commits to tickets, requirements and ADRs.

## Requirements

### GIT-001: Trailers
Status: approved
devkit SHALL read the trailers `Task:`, `Req:` and `ADR:`, each holding one or more comma-separated references, as `implements` relations from the commit.

### GIT-002: System of a commit
Status: approved
Unqualified trailer references SHALL resolve in the system whose path contains the commit's changed files, or in the repository's only system when the commit changes no system's files. A commit changing files in more than one system SHALL use qualified references.

### GIT-003: Commit-message hook
Status: approved
`hook commit-msg <file>` SHALL reject a message whose trailers do not resolve or that breaks GIT-002, and `hook install` SHALL install it.

### GIT-004: Earlier formats
Status: approved
References written in the commit subject as `[TASK-n]` and `[CAP-NNN]` SHALL be read as trailers are.

### GIT-005: Ticket provenance from history
Status: approved
Each ticket named in a commit's `Task:` trailer SHALL get a `changes` relation to every requirement, ADR and design document whose text the commit changes. Documents SHALL NOT carry ticket references of their own.
