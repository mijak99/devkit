---
id: TASK-83
title: Markdown rendering in tui
status: Done
assignee: []
created_date: '2026-12-22T07:23:00Z'
updated_date: '2026-12-24T20:29:00Z'
labels:
  - feat
dependencies: []
release: 0.2.0
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Render *tables* and **basic markdown** in ~~ticket~~ details


| table | field
|----|----|
| value | another|
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 cargo test passes
- [ ] #2 cargo clippy -- -D warnings passes
- [ ] #3 cargo fmt --check passes
- [ ] #4 devkit check passes
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
ticket_lines returns width-independent parts; a new devkit-tui/src/markdown.rs renders the free-text sections with pulldown-cmark and wraps them to the screen on each draw. is_comment moves to core so the web and terminal boards share it.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Triage: feat, spec required. TUI-004 currently shows the ticket text "as written in the file", so it has to change; WEB-010 lists the elements the web board renders (headings, lists, checklists, tables, code, links) and is the natural scope for "basic markdown". pulldown-cmark is already a workspace dependency.
Risk: ambiguity low, impact radius low (terminal ticket view), reversibility easy (display only), UI impact adjust.

Delivered. Single line breaks are kept, unlike the web board, because ticket notes rely on them. Acceptance criteria and Definition of Done stay as written, as the web ticket view shows them.
Review: two blockers (heading glued onto a list item; TUI-004 overstated what a table keeps) and two should-fixes (control characters; empty section heading) fixed; re-review of the fixes clean.
Known limits left: cells beyond the header's column count are dropped (as on web); text after a comment on the same line shows the comment (shared with web); a link definition beside other text is hidden (as on web); nesting deeper than the view is wide clips; a section of a comment plus only a link definition is shown as written, comment included; a comment opening a quote after other text leaves one extra quote row.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The terminal ticket view renders Markdown in the description, plan, notes and final summary (TUI-004), using pulldown-cmark, which the web board already uses. Narrow tables wrap inside their cells. fmt, clippy and cargo test --all pass. devkit check fails only on TASK-81 (Done without a final summary), which predates this change, so DoD #4 is not met as written.

Decisions: no show-source toggle; single line breaks are kept, unlike on the web; table cells beyond the header's column count are not shown (an unescaped | in a cell splits it, also inside code), as on the web, and TUI-004 is worded to allow it.

Follow-up candidates: '<!-- a --> trailing' still shows the comment on both boards, against the 'comments hidden' wording of TUI-004 and WEB-010; TASK-81 needs a final summary.
<!-- SECTION:FINAL_SUMMARY:END -->
