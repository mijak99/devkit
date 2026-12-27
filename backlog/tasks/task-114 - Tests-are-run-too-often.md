---
id: TASK-114
title: Tests are run too often
status: In Progress
assignee: []
created_date: '2026-12-27T09:21:00Z'
updated_date: '2026-12-27T09:25:00Z'
labels:
  - chore
dependencies: []
release: 0.4.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
flow-deliver currently says: 
> wide or releasing → the full suite. The full suite must run somewhere, so if no CI or merge check runs it, or it is fast, run it whatever the size.

this means every ticket leads to a full suit test if there is no Ci check. This makes a time and token cost on each ticket unnecessarily

Suggested change: 

 narrow → the touched modules and their direct callers; wide → the full suite. Before a push, PR or release, run the full suite once for everything in it, unless CI does. Say in the ticket notes which tests ran.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: chore, no spec (docs/specs/agents.md covers shipping the skills, not their wording). Ambiguity low, impact radius low, reversibility easy, UI impact none.
<!-- SECTION:NOTES:END -->
