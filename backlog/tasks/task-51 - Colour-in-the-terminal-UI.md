---
id: TASK-51
title: Colour in the terminal UI
status: Done
assignee: []
created_date: '2026-11-19T19:38:00Z'
updated_date: '2026-12-09T19:18:00Z'
labels:
  - feat
milestone: m-1
dependencies:
  - TASK-50
release: 0.1.1
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
`devkit tui` is monochrome apart from reverse video. Add colour with the terminal's named ANSI colours, so it follows the user's theme, and honour NO_COLOR.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Columns are coloured by role (first, middle, last, unlisted status), priority marks are coloured, and completed acceptance criteria are green
- [x] #2 Messages are coloured: errors red, confirmations green
- [x] #3 The ticket view colours its headings and checked items
- [x] #4 NO_COLOR set to a non-empty value turns every colour off and keeps bold and reverse video
- [x] #5 TUI-008 and tui-ux.md state it, and a test names TUI-008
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Delivered in the colour commit. App gains `color` (set from NO_COLOR in run) and `configured` (how many columns are configured statuses); view.rs routes every colour through one fg() helper so NO_COLOR leaves bold, dim and reverse video. Colours are the named ANSI ones, so the terminal theme decides the shades: first column blue, last green, between yellow, unlisted red; high priority red bold, medium yellow; ID cyan; AC progress green when complete; ticket-view headings cyan bold, checked items green; errors red bold, confirmations green; the selected card stays plain reverse video. TUI-008 and the Colour section of tui-ux.md describe it; two tests (columns_are_coloured_by_role, no_color_removes_colour_and_keeps_reverse_video) read the drawn buffer. fmt, clippy -D warnings, cargo test --all and devkit check pass; one run of a_move_on_a_large_repository_is_quick in devkit-web failed on timing while the machine was loaded (suites took 10-30 s instead of 1 s), and passed alone and in the next full run. Not covered: how it looks in a real terminal and theme, which I could not see; only the drawn cells' colours are asserted.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
`devkit tui` is now coloured with the terminal's named colours: columns by role (first blue, last green, between yellow, unlisted status red), priority marks, completed acceptance criteria, ticket-view headings and messages. NO_COLOR turns colour off and keeps bold and reverse video. TUI-008 and tui-ux.md describe it and two tests check the drawn colours. Not covered: I have not seen it in a real terminal, so the shades depend on your theme and may want tuning.
<!-- SECTION:FINAL_SUMMARY:END -->
