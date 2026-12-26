# 0012. ID allocation reads files only
Status: Superseded by 0032
Date: 2026-11-12
Specs: IDS-001, IDS-002

## Context
IDs could be allocated more safely by also scanning other worktrees and git history, which would catch deleted requirements and work on other branches. That makes allocation depend on git and on repository state outside the working tree.

## Decision
`next` returns the highest ID present in the system's files plus one, never filling gaps. An ID is reused only if the item holding the highest ID is deleted, and parallel branches can allocate the same ID.

## Alternatives
- Scan worktrees and git history: fewer collisions, a git dependency in a basic operation.
- Tombstones for deleted requirements: no reuse, but removed requirements stay on main.

## Consequences
- Collisions are expected now and then; `check` finds them (CHECK-003) and `renumber` fixes them (IDS-003).
- When the highest-numbered item is deleted, its ID is handed out again and old commit trailers can point at the new item.
