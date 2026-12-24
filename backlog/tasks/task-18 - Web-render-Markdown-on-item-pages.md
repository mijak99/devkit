---
id: TASK-18
title: 'Web: render Markdown on item pages'
status: Done
assignee: []
created_date: '2026-11-13T07:19:00Z'
updated_date: '2026-11-13T20:54:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-12
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Item pages show an item's text as Markdown source. Render it instead (headings, lists, tables, code, links, checklists), with no external runtime, keeping the source viewable. IDs in the text could link to their item pages.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Item page content is rendered Markdown, with a way to see the source
- [x] #2 Rendering never runs HTML or scripts from the file
- [x] #3 Item IDs in the text link to their item pages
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
Rendered server-side with pulldown-cmark (ADR 0018) so ID resolution can use the workspace; the page inserts the HTML. Safety lives in the renderer's event filter (raw HTML -> text, comments dropped, link/image schemes limited to http/https/mailto/relative) plus a CSP header (script-src 'self'). Beyond the ACs: relative links to item files (e.g. design docs linking each other) resolve to item pages, since rendering would otherwise turn them into dead links; frontmatter shows as a YAML code block; the item's own ID is not linked. Not done: '#fragment' links within a doc and links to spec files stay as written; HTML that GitHub renders (<details>, <br>) shows as text. Tests: markdown.rs unit tests + web.rs item_content_is_rendered (WEB-010). Checks: fmt, clippy -D warnings, cargo test --all, devkit check (0 errors) all pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Item pages render Markdown items (headings, lists, checklists, tables, code, links) with a Source/Rendered toggle kept per browser. Rendering is server-side (pulldown-cmark, ADR 0018): file HTML shows as text, comments are hidden, unsafe link schemes are stripped, and a CSP blocks any script but app.js. Other items' IDs and relative links to item files lead to their pages. Spec WEB-010; design web.md and web-ux.md updated.
<!-- SECTION:FINAL_SUMMARY:END -->
