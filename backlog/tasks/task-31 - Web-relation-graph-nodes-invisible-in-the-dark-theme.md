---
id: TASK-31
title: 'Web: relation graph nodes invisible in the dark theme'
status: Done
assignee: []
created_date: '2026-11-14T19:48:00Z'
updated_date: '2026-11-14T20:25:00Z'
labels:
  - fix
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On a requirement's item page (e.g. #/item/devkit/requirement/WEB-015) in the dark theme, the relation graph shows only the edge labels ("covered by") and arrows; the node boxes and their text are not visible. Seen in a headless Chrome screenshot at 1400x900 with prefers-color-scheme: dark, after TASK-29. Not yet checked whether it predates TASK-29, whether the light theme is affected, or whether it is the dark mermaid SVG itself (rendered with theme dark and inserted inline, ADR 0020) or the page CSS (.graph .default/.dark switching in app.css). Repro: run devkit serve, open the page above with the OS or browser in dark mode. Start by opening the page in a real browser and inspecting the SVG's node fill, stroke and text colours.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Nodes and their text are visible in the dark theme on every item kind that has relations
- [x] #2 The light theme still shows them
- [x] #3 A test or documented check covers the cause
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
Cause found while adding the theme toggle in TASK-29: Mermaid's flowchart nodes carry the class 'default', so '.graph .default { display: none }' under prefers-color-scheme: dark hid every node. TASK-29 renames the theme classes to t-light and t-dark, and nodes show in both themes. Still open here: node labels show raw entity codes such as WEB&#45;015&#58; (the server's escaping is shown literally); the ACs for visibility and the light theme can be checked once that is looked at.

Fixed. Nodes: the theme classes were renamed to t-light and t-dark in TASK-29 (commit 38e8e6b). Labels: the page decodes the server's entity codes in the graph's text nodes (decodeEntities, set as text so nothing becomes markup). Checked in headless Chrome in dark and light. Tests: the CSS must not hide by the class name default, and the page must decode the labels.

Follow-up: codes split by mermaid word-breaking (chore(backlog): on commit nodes) were shown raw; decodeEntities now joins an unfinished code with the next line of the same label. Swept every ticket, ADR and design page in headless Chrome: no raw codes left.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Relation graph nodes were hidden in the dark theme because Mermaid's own 'default' node class matched the theme rule; the theme classes are renamed. Node labels showed raw entity codes; they are now decoded as text. Checks pass.
<!-- SECTION:FINAL_SUMMARY:END -->
