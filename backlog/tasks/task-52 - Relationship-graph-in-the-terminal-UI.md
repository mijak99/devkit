---
id: TASK-52
title: Relationship graph in the terminal UI
status: In Progress
assignee: []
created_date: '2026-11-19T19:54:00Z'
updated_date: '2026-11-19T19:54:00Z'
labels:
  - feat
dependencies:
  - TASK-50
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
View an item's relationships in `devkit tui` as the item page's graph: the ticket at the centre, related items to its left and right with the relation names on arrows. Single hop and view only. The rules that decide the graph (lifecycle order, the 25-item limit, status and done marks) move into core so the web page and the terminal share them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A key in the ticket view shows the ticket's relations as a picture: earlier or incoming items on the left, later or outgoing items on the right, arrows labelled with the relation name
- [ ] #2 A ticket node shows its status and a done ticket is marked; at most 25 related items are drawn and the rest counted
- [ ] #3 When the terminal is too narrow for the picture the relations are listed instead
- [ ] #4 The web graph is built from the same core model and its output is unchanged
- [ ] #5 TUI-009 and tui-ux.md describe it and a test names TUI-009
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core star.rs: Star, Label, star(ws, n, links); web graph.rs builds mermaid from it, web test unchanged.
2. devkit-tui graph.rs: layout to toned lines (picture, list fallback); ticket view key r toggles it.
3. TUI-009, tui-ux.md, tui.md; tests on the drawn text.
<!-- SECTION:PLAN:END -->
