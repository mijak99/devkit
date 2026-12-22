---
id: TASK-84
title: 'TUI: Notepad saves typed Markdown as escaped text'
status: In Progress
assignee: []
created_date: '2026-12-22T07:50:00Z'
updated_date: '2026-12-22T07:50:00Z'
labels:
  - fix
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With VISUAL and EDITOR unset, E in the terminal board opens the description in Windows Notepad as a .md file. Notepad shows it formatted and saves typed Markdown symbols escaped (\*word\*) with a blank line between lines, so a typed table is not a table and the ticket view shows the symbols instead of rendering them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Notepad is given the description as a plain text file; other editors get a Markdown file
- [ ] #2 Markdown typed in Notepad is saved as typed (checked by hand on Windows 11)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->
