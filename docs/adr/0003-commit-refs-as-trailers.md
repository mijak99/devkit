# 0003. Commit references as git trailers
Status: Accepted
Date: 2026-11-12
Ticket: TASK-8
Specs: CMT-001, CMT-004

## Context
flow writes references in the commit subject: `type(scope): subject [TASK-12] [AUTH-003]`. Subjects get long and the references are parsed out of prose.

## Decision
References go in trailers: `Task:`, `Req:`, `ADR:`. Subject-style references in existing history are still read.

## Alternatives
- Keep subject references: no change to flow, but noisy subjects and ad hoc parsing.

## Consequences
- `git interpret-trailers` and the commit-msg hook validate them.
- flow's deliver skill and conventions change to trailers.
