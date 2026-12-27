---
id: TASK-22
title: Consider a resolution for closed tickets
status: To Do
assignee: []
created_date: '2026-11-13T07:39:00Z'
updated_date: '2026-12-27T09:37:00Z'
labels: []
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A closed ticket says nothing about how it closed: done, won't fix, duplicate, obsolete. Consider a resolution separate from status, e.g. Done/done vs Done/won't fix.
To settle at triage: whether it is a field, a status or a label; the allowed values and where they are configured; Backlog.md compatibility of an extra frontmatter key; how CLI and web set it (on close, on archive); and what release notes, matrix and check do with tickets that did not resolve as done.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo clippy -- -D warnings passes
- [ ] #2 cargo fmt --check passes
- [ ] #3 devkit check passes
- [ ] #4 tests selected by flow-deliver pass
<!-- DOD:END -->
