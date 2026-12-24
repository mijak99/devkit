---
id: TASK-52
title: Relationship graph in the terminal UI
status: Done
assignee: []
created_date: '2026-11-19T19:54:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-50
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
View an item's relationships in `devkit tui` as the item page's graph: the ticket at the centre, related items to its left and right with the relation names on arrows. Single hop and view only. The rules that decide the graph (lifecycle order, the 25-item limit, status and done marks) move into core so the web page and the terminal share them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A key in the ticket view shows the ticket's relations as a picture: earlier or incoming items on the left, later or outgoing items on the right, arrows labelled with the relation name
- [x] #2 A ticket node shows its status and a done ticket is marked; at most 25 related items are drawn and the rest counted
- [x] #3 When the terminal is too narrow for the picture the relations are listed instead
- [x] #4 The web graph is built from the same core model and its output is unchanged
- [x] #5 TUI-009 and tui-ux.md describe it and a test names TUI-009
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Delivered in the relationships commit. Core: new star.rs with Star, Edge, Label, star() and label(), taking the rules out of devkit-web graph.rs (LATER_FIRST flip and reverse names, the 25 limit with omitted count and edge dedupe, status label, done = last configured status); graph.rs now only writes mermaid from the Star, and the existing relationship_graph web test passes unchanged. One behaviour kept on purpose: an item related both ways appears on both sides. devkit-tui: graph.rs lays the Star out as rows of (text, tone) pieces, a three-part line (right-aligned left label and arrow, 24-wide centre box, arrow and right label) or, when a side would get under 16 characters, a one-line-per-relation list with arrows; the model counts the rows to bound scrolling and view.rs maps tones to styles (done green, not found red, arrows dim, the ticket's box bold). r toggles it in the ticket view. TUI-009, tui-ux.md (Relationships section with the real layout), tui.md and web.md updated. Four tests name TUI-009 and assert on the drawn text and colours. fmt, clippy -D warnings, cargo test --all and devkit check pass. Not covered: real terminal rendering (box and arrow glyphs depend on the terminal font), and labels are cut by character count, not display width, so wide characters can overrun a cell. By request there is no navigation to a related item, no multi-hop and no non-ticket item view.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In the ticket view of `devkit tui`, r now swaps the text for a picture of the ticket's relations: the ticket in a box, items before it or pointing at it on the left, items after it on the right, arrows named by relation, statuses shown, done tickets green, unresolved references red, at most 25 items with the rest counted. A terminal too narrow for it gets a list. It is single hop and view only. The rules behind it now live in core (star::star) and the web page's graph is built from the same model, with its output unchanged. TUI-009 and tui-ux.md describe it. Not covered: it has not been seen in a real terminal.
<!-- SECTION:FINAL_SUMMARY:END -->
