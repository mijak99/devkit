---
id: TASK-95
title: devkit init sets up a Review status in new repositories
status: Review
assignee: []
created_date: '2026-12-26T12:39:00Z'
updated_date: '2026-12-26T12:49:00Z'
labels:
  - feat
dependencies: []
release: 0.3.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The flow skills hand tickets over in Review, but Backlog.md's default statuses are To Do, In Progress and Done, so the first delivered ticket in a new repository cannot be handed over. When init sets up a repository, it should also write a backlog/config.yml with the four statuses flow uses.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After init in a folder without devkit.toml and backlog/config.yml, a ticket can be created and set to Review
- [x] #2 An existing backlog/config.yml is left unchanged, and nothing is written when devkit.toml already exists
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat, spec required (AGENT-009). Risk: ambiguity low, impact radius low, reversibility easy, UI impact none.

Spec: AGENT-009. Independent review: no findings on this ticket.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
init writes backlog/config.yml with To Do, In Progress, Review and Done together with a new devkit.toml, and leaves an existing config alone. Follow-up candidate: without a .gitignore, .devkit/index.db can be committed by accident; the cache folder could hold its own .gitignore.
<!-- SECTION:FINAL_SUMMARY:END -->
