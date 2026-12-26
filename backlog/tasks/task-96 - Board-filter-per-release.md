---
id: TASK-96
title: Board filter per release
status: Review
assignee: []
created_date: '2026-12-26T12:49:00Z'
updated_date: '2026-12-26T15:07:00Z'
labels:
  - feat
dependencies: []
release: 0.3.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The web board can be filtered on release, as the terminal board can (TASK-80). The matching is already in devkit-core.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The web UI has a Release filter offering the releases the selected systems' tickets name, highest version first
- [x] #2 It narrows the board, planning and search to the tickets in that release, and combines with the other filters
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
Read release in the web server's filter and add it to the facets, sorted with releases::compare; add it to the UI's filter list. Update WEB-006, web-ux.md, web-workspace-ux.md and web.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat, spec needed (WEB-006 changes). Risk: ambiguity low, impact radius low, reversibility easy, UI impact adjust.

Spec: WEB-006. fmt, clippy, the full test suite and devkit check pass; the filter was also tried in headless Chrome or Edge on the board and in planning. Independent review: no findings to fix.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The web UI has a Release filter: the releases the selected systems' tickets name, highest version first. It narrows the board, planning and search and combines with the other filters. Follow-up candidate: devkit search has no --release, although CLI-009 says it and the web search give the same results.
<!-- SECTION:FINAL_SUMMARY:END -->
