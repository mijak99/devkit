---
id: TASK-84
title: 'TUI: Notepad saves typed Markdown as escaped text'
status: Done
assignee: []
created_date: '2026-12-22T07:50:00Z'
updated_date: '2026-12-24T20:29:00Z'
labels:
  - fix
dependencies: []
release: 0.2.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With VISUAL and EDITOR unset, E in the terminal board opens the description in Windows Notepad as a .md file. Notepad shows it formatted and saves typed Markdown symbols escaped (\*word\*) with a blank line between lines, so a typed table is not a table and the ticket view shows the symbols instead of rendering them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Notepad is given the description as a plain text file; other editors get a Markdown file
- [x] #2 Markdown typed in Notepad is saved as typed (checked by hand on Windows 11)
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
Review: no blockers or should-fixes. Nit left: a wrapper such as VISUAL="cmd /c notepad" still gets .md. Open: AC #2 needs a hand check in Notepad before Review; whether Notepad saves a .txt as typed is not verified by any test. Descriptions already saved escaped are not repaired.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
E in the terminal board gives Windows Notepad the description as a .txt file, so typed Markdown is saved as typed; other editors get a .md file (TUI-005). The user confirmed by hand in Notepad that it works. fmt, clippy and cargo test --all pass. Descriptions saved escaped before this fix are not repaired.

Decisions: the choice goes by the program name 'notepad', so it applies to the default and to VISUAL/EDITOR alike; a wrapper such as 'cmd /c notepad' still gets .md.
<!-- SECTION:FINAL_SUMMARY:END -->
