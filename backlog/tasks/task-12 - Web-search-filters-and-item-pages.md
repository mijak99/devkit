---
id: TASK-12
title: Web search, filters and item pages
status: Done
assignee: []
created_date: '2026-11-12 15:40'
updated_date: '2026-11-13T18:55:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-11
  - TASK-5
priority: medium
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Full-text search across item kinds, ticket filters, the system filter on every view, and item pages with both-direction relations.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Search finds text in tickets, requirements, ADRs and design docs (WEB-006)
- [x] #2 Status, label, milestone, assignee and priority filters combine (WEB-006)
- [x] #3 One, several or all systems can be selected on every view (WEB-007)
- [x] #4 Item pages list relations by name and reverse name and link to each related item (WEB-008)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. web server: a ticket Filter (status, label, milestone, assignee, priority; all set ones must match, ignoring case) applied by /api/board and /api/search; cards carry their system.
2. GET /api/search?q=&systems=&kind=&<filters>: scans tickets (all locations), requirements (their section), ADRs and design docs of the selected systems; every word must appear; title matches first, then kind, then ID; at most 200 plus the total; a snippet line per result.
3. GET /api/facets?systems=: the values the filters offer.
4. GET /api/items/<system>/<kind>/<id>: item, content (ticket/ADR/design/test file, requirement section, commit message) and relations from Workspace::links after add_history, outgoing first, each end as system/kind/id/title or a missing reference.
5. UI: hash routes (#/board, #/search, #/item/...), search box, systems dropdown (lanes per system on the board), filter row, search view, item page; panel works per the ticket's own system.
6. Docs: web.md API + search/content sections; web-ux.md (done). Tests: search per kind, filters combine on board and search, systems filter, item page relations both ways with names and links, result order.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat; spec written. Spec: WEB-006..008
Risk: ambiguity low, impact low, reversibility easy, UI new

Gate B: user approved the UX as designed (lanes per system, raw Markdown content for now; rendering comes later, item-page relations unaffected by the system filter, search without an index).

Built: devkit-web Filter (status, label, milestone, assignee, priority; ignore case; all must match) on /api/board and /api/search; /api/search (every word in ID, title or text; title hits, kind, ID order; 200 max with total; snippets); /api/facets; /api/items/<system>/<kind>/<id> with content and Workspace::links after add_history. UI: hash routes, search box, Systems dropdown with a lane per system on the board, filter row, search view with highlights, item pages with grouped relations beside the content; the edit panel works on the ticket's own system and links to its page.
Smoke test on this repo: search ~50 ms, WEB-008 page lists covered/verified/changed-by relations. UI check pending: the user tests it by hand.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
devkit serve gains search, ticket filters, a system filter and item pages. Search finds every word across tickets, requirements, ADRs and design docs of the selected systems, title matches first, with highlighted snippets. Status, label, milestone, assignee and priority filters combine on the board and in search. With several systems the board shows a lane per system. Item pages show the item's text as written and its relations in both directions, grouped by name and linking to each related item, commits included. No ADR: same stack, search reads files per query (ponytail-marked).
<!-- SECTION:FINAL_SUMMARY:END -->
