---
id: TASK-49
title: Relationship graph reads in lifecycle order
status: Done
assignee: []
created_date: '2026-11-18T20:26:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - feat
milestone: m-1
dependencies: []
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the item page's relationship graph, draw implements, verifies, covers and supersedes with the earlier artifact on the left and the reverse name, so it reads left to right in the order work happens: SPEC -implemented by-> commit, SPEC -verified by-> test, SPEC -covered by-> ADR/design, old ADR -superseded by-> new ADR. Other relations keep their direction. Changes WEB-014 (placement of related items); record in an ADR (amend or supersede 0020).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 WEB-014 states placement by lifecycle order
- [x] #2 graph.rs flips implements, verifies, covers, supersedes and uses the reverse name
- [x] #3 relationship_graph test covers a flipped edge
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
Flipped by type name (LATER_FIRST in graph.rs) rather than by kind rank, because supersedes is adr-to-adr and kind rank cannot tell old from new. Custom relation types are not flipped; add a field on the type if that is needed. No ADR: 0020 does not decide placement, WEB-014 and the design docs carry it. The Relations list is unchanged and still reads as seen from the item.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
WEB-014 now says the graph reads in the order work happens. implements, verifies, covers and supersedes are drawn earlier-to-later with the reverse name; all other relations keep their direction. graph.rs, WEB-014 (plus two scenarios), web.md, web-ux.md and the relationship_graph test are updated. fmt, clippy and tests pass; devkit check has one existing warning (SYS-003).
<!-- SECTION:FINAL_SUMMARY:END -->
