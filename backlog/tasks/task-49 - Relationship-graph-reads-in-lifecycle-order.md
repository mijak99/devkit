---
id: TASK-49
title: Relationship graph reads in lifecycle order
status: In Progress
assignee: []
created_date: '2026-11-18T20:26:00Z'
updated_date: '2026-11-18T20:26:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the item page's relationship graph, draw implements, verifies, covers and supersedes with the earlier artifact on the left and the reverse name, so it reads left to right in the order work happens: SPEC -implemented by-> commit, SPEC -verified by-> test, SPEC -covered by-> ADR/design, old ADR -superseded by-> new ADR. Other relations keep their direction. Changes WEB-014 (placement of related items); record in an ADR (amend or supersede 0020).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 WEB-014 states placement by lifecycle order
- [ ] #2 graph.rs flips implements, verifies, covers, supersedes and uses the reverse name
- [ ] #3 relationship_graph test covers a flipped edge
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
