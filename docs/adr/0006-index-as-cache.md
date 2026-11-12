# 0006. The index is a disposable cache
Status: Accepted
Date: 2026-11-12
Ticket: TASK-5
Specs: CLI-005, TRACE-001

## Context
Listing, search and graph queries over thousands of files must be fast, but the markdown files are the only source of truth and are changed by editors, git and other tools.

## Decision
A SQLite index under `.devkit/` (gitignored) holds parsed items and relations. It is refreshed incrementally from file modification times and content hashes before each command, and rebuilt from scratch whenever its format or the binary version changes.

## Alternatives
- No index, parse on every call: simplest; too slow at scale for agent loops.
- Committed index: merge conflicts, and a second source of truth.

## Consequences
- Deleting `.devkit/` is always safe.
