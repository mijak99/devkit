# 0016. Board order stays in ticket ordinals, written sparingly
Status: Accepted
Date: 2026-11-13
Specs: WEB-002, WEB-004, CLI-008

## Context
The board's order within a column is Backlog.md's `ordinal` frontmatter key. Backlog.md gives every ticket in a column an ordinal on each drag, and since its BACK-454 gives new tickets a tail ordinal. A first reorder in a column without ordinals therefore rewrites every ticket in it, with a new `updated_date` on each, which floods diffs and invites merge conflicts.

## Decision
- Order stays in each ticket's `ordinal`. No separate order file or index.
- Moving a ticket to another column changes only its status and removes its ordinal. Any status change does this, from the board, the edit panel or `task edit -s`, so web and CLI write the same bytes.
- Only a reorder within a column sets ordinals: the moved ticket's, and those of tickets above it that have none. When neighbours leave no room, only a window around the moved ticket is respaced.
- An edit that only sets the ordinal leaves `updated_date` unchanged.
- `task create` does not assign an ordinal.

## Alternatives
- A separate order file in the repository: one write per move, but every reorder by anyone edits the same file, so concurrent work conflicts, and Backlog.md would neither see nor keep the order.
- Order in `.devkit/index.db`: the index is a deletable cache ([ADR 0006](0006-index-as-cache.md)), and order is data.
- Backlog.md's behaviour (renumber the column, tail ordinals on create): identical to Backlog.md, at the cost of rewriting whole columns.

## Consequences
- In a repository shared with Backlog.md users, tickets created there carry ordinals and those created by devkit do not; both sort correctly, unordered ones last.
- A ticket moved to another column loses its hand-made place. Placing it at a chosen position across columns is a separate feature.
- Ordinals can become dense where tickets are often reordered; respacing stays local to that spot.
