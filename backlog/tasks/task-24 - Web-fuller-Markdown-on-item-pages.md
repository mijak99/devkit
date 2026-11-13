---
id: TASK-24
title: 'Web: fuller Markdown on item pages'
status: To Do
assignee: []
created_date: '2026-11-13T20:35:00Z'
updated_date: '2026-11-13T20:35:00Z'
labels:
  - feat
dependencies:
  - TASK-18
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Item pages render Markdown (WEB-010), with gaps left from TASK-18. A link to a heading (#section, or file.md#section) does not scroll to it: headings have no anchors, and a bare #fragment is read as a route. A link to a spec file stays as written and 404s, though the spec's requirements are items. HTML that GitHub renders, such as <details> and <br>, shows as text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Headings get anchors, and #section links, within the page or to another item's file, scroll to the heading
- [ ] #2 A link to a spec file, or to a requirement's heading in it, leads to that requirement's page, or to the first one for the bare file
- [ ] #3 A small allowlist of harmless HTML (details, summary, br, kbd, sub, sup) renders, with no attributes kept; everything else still shows as text
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
