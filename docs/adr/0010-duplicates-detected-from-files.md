# 0010. Duplicate IDs detected from files, no hidden UUID
Status: Accepted
Date: 2026-11-12
Ticket: TASK-7
Specs: CHECK-003, IDS-003

## Context
Sequential IDs collide when people create items on separate branches. openreq proposed a hidden UUID per item to tell collisions from renames. In git, a rename of the same file merges as a rename; two items with one ID are two files (or two requirement headings), which is visible without extra data.

## Decision
Duplicates are detected from the files and headings themselves. `renumber` resolves them and rewrites references.

## Alternatives
- Hidden UUID per item: more data in every file for a case the file system already shows.

## Consequences
- References written on another branch to a renumbered ID point at the wrong item after merge; `check` cannot tell. The renumbered ticket's notes record the change (IDS-004).
