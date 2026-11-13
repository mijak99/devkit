---
id: TASK-18
title: 'Web: render Markdown on item pages'
status: In Progress
assignee: []
created_date: '2026-11-13T07:19:00Z'
updated_date: '2026-11-13T20:16:00Z'
labels:
  - feat
dependencies:
  - TASK-12
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Item pages show an item's text as Markdown source. Render it instead (headings, lists, tables, code, links, checklists), with no external runtime, keeping the source viewable. IDs in the text could link to their item pages.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Item page content is rendered Markdown, with a way to see the source
- [ ] #2 Rendering never runs HTML or scripts from the file
- [ ] #3 Item IDs in the text link to their item pages
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
