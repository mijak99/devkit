# 0002. Backlog.md file compatibility
Status: Accepted
Date: 2026-11-12
Ticket: TASK-1
Specs: STORE-001, STORE-002, STORE-003, STORE-004

## Context
The flow skills and existing repositories use Backlog.md's ticket files. Collaborators may keep using Backlog.md itself on the same files. Backlog.md preserves frontmatter keys it does not know.

## Decision
devkit reads and writes Backlog.md's layout and file format, losslessly, and adds data only as extra frontmatter keys. The binary is named `devkit` and does not impersonate the `backlog` command.

## Alternatives
- Own ticket format: cleaner model, but forces migration and breaks Backlog.md users on the same repository.
- Answering to `backlog` as well: confusing when both tools are installed.

## Consequences
- Backlog.md's own repository is a ready golden-file fixture.
- Format changes in Backlog.md must be tracked; a lossless round trip limits the damage of fields devkit does not know yet.
