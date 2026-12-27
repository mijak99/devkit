---
id: TASK-114
title: Tests are run too often
status: Review
assignee: []
created_date: '2026-12-27T09:21:00Z'
updated_date: '2026-12-27T09:28:00Z'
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
- [x] #1 cargo test passes
- [x] #2 cargo clippy -- -D warnings passes
- [x] #3 cargo fmt --check passes
- [x] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: chore, no spec (docs/specs/agents.md covers shipping the skills, not their wording). Ambiguity low, impact radius low, reversibility easy, UI impact none.

Commit 634f7cf. flow-deliver Verify: narrow runs touched modules and direct callers, wide the full suite; the full suite runs once before a push, PR or release unless CI does. The stop-gate's push item points back to it (review finding).

Tests run: cargo test --all, clippy, fmt and devkit check on the Verify change; after the review fix, the devkit-cli skill tests and devkit check.

Review: no blockers. Should-fix left open: this repo's CLAUDE.md Checks and definition_of_done in backlog/config.yml still ask for the full cargo test on every ticket, so devkit itself does not get the saving. Left for the user to decide, since it changes this repo's definition of done.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
flow-deliver runs the full test suite for wide changes and once before a push, PR or release unless CI does, instead of on every ticket. Open: whether devkit's own per-ticket definition of done should follow.
<!-- SECTION:FINAL_SUMMARY:END -->
