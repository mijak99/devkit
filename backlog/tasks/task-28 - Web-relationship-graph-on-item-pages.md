---
id: TASK-28
title: 'Web: relationship graph on item pages'
status: To Do
assignee: []
created_date: '2026-11-14T17:31:00Z'
updated_date: '2026-11-14T17:31:00Z'
labels:
  - feat
dependencies:
  - TASK-25
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Item pages list an item's relations (WEB-008). Now that pages draw Mermaid (WEB-013, ADR 0019), also show them as a graph generated from the same relations: the item in the middle, related items around it, edges named by relation type (blocked by, covered by, implemented by, ...). Works for every item kind: tickets, requirements, ADRs, design documents, tests and commits. Open decisions: how many hops to show (direct only, or a depth control) and how to cap large graphs; whether nodes link to their pages. ADR 0019 shows diagrams as images, so clickable nodes need a different display for this graph, or links beside it. That decision needs an ADR if it changes 0019.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An item page with relations shows a graph of the item and its related items, with each edge labelled by its relation name as the Relations list shows it
- [ ] #2 The graph is generated from the same relations as the Relations list, so they never disagree
- [ ] #3 An item without relations shows no graph
- [ ] #4 Titles and IDs from files appear only as text in the graph; nothing in them can change the diagram's structure or run script
- [ ] #5 The graph follows the light or dark theme like other diagrams
- [ ] #6 A large graph stays readable: a set limit on nodes, with what is left out said beneath it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
