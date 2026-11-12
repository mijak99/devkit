# 0005. Ticket relations in Backlog.md fields first
Status: Accepted
Date: 2026-11-12
Ticket: TASK-4
Specs: LINK-003, LINK-004

## Context
Backlog.md has `dependencies` and `parent_task_id` and validates them as local task IDs. devkit needs more relation types and references to other systems.

## Decision
Local blocking and parent relations use Backlog.md's fields, so Backlog.md shows them. All other ticket relations, and every cross-system one, go in a `relations:` list of `<type> <ref>` strings. Specs, ADRs and design docs keep flow's header lines.

## Alternatives
- Everything in `relations:`: one mechanism, but Backlog.md users lose dependencies.
- Qualified IDs in `dependencies`: Backlog.md may reject them.

## Consequences
- Two storage places for ticket relations; the core hides the difference.
