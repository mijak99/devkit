---
id: TASK-24
title: 'Web: fuller Markdown on item pages'
status: To Do
assignee: []
created_date: '2026-11-13T20:35:00Z'
updated_date: '2026-12-27T09:37:00Z'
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
- [ ] #4 An image with a relative path (![alt](img/x.png)) shows inline: the server serves image files under the repository root, by type (png, jpg, gif, webp, svg), and refuses paths that leave the root
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo clippy -- -D warnings passes
- [ ] #2 cargo fmt --check passes
- [ ] #3 devkit check passes
- [ ] #4 tests selected by flow-deliver pass
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Relative images: rendering keeps the src as written, so it resolves against the server root and 404s. Rewrite the src to a server route over the repository, e.g. /files/<path from root>. Only http(s) images work today.
<!-- SECTION:NOTES:END -->
