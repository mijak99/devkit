---
id: TASK-51
title: Colour in the terminal UI
status: In Progress
assignee: []
created_date: '2026-11-19T19:38:00Z'
updated_date: '2026-11-19T19:38:00Z'
labels:
  - feat
dependencies:
  - TASK-50
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
`devkit tui` is monochrome apart from reverse video. Add colour with the terminal's named ANSI colours, so it follows the user's theme, and honour NO_COLOR.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Columns are coloured by role (first, middle, last, unlisted status), priority marks are coloured, and completed acceptance criteria are green
- [ ] #2 Messages are coloured: errors red, confirmations green
- [ ] #3 The ticket view colours its headings and checked items
- [ ] #4 NO_COLOR set to a non-empty value turns every colour off and keeps bold and reverse video
- [ ] #5 TUI-008 and tui-ux.md state it, and a test names TUI-008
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
Add App.color (from NO_COLOR in run) and App.configured; restyle view.rs with Spans; TUI-008 in the spec; Colour section in tui-ux.md; one test on the drawn buffer.
<!-- SECTION:PLAN:END -->
