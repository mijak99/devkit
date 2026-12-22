---
id: TASK-83
title: Markdown rendering in tui
status: In Progress
assignee: []
created_date: '2026-12-22T07:23:00Z'
updated_date: '2026-12-22T07:33:00Z'
labels:
  - feat
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Render tables and basic markdown in ticket details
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
<!-- SECTION:NOTES:END -->
